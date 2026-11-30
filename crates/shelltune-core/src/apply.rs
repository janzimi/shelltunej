use crate::scanner::{
    ContextMenuItem, DisableReason, ItemKind, OrphanBlockedEntry, RegistryHive,
};
use serde::{Deserialize, Serialize};
use shelltune_interop::{expand_env_vars, local_timestamp, notify_shell_assoc_changed};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use winreg::enums::{
    RegType, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, KEY_WRITE,
};
use winreg::{RegKey, RegValue};

const BLOCKED_SUBKEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked";
const WIN11_CLASSIC_MENU_INPROC_SUBKEY: &str =
    r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Win11ClassicMenuStatus {
    pub enabled: bool,
    pub blocked_by_external: bool,
    pub external_handler_name: Option<String>,
    pub external_handler_path: Option<String>,
    pub external_handler_hive: Option<RegistryHive>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum RegValueSnapshot {
    Missing,
    String(String),
    ExpandString(String),
    Dword(u32),
    Qword(u64),
    Binary(Vec<u8>),
    Raw { reg_type: u32, bytes: Vec<u8> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegMutation {
    pub hive: RegistryHive,
    pub subkey: String,
    pub value_name: String,
    pub target: RegValueSnapshot,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyPlan {
    pub summary_ru: String,
    pub summary_en: String,
    pub backups_dir: PathBuf,
    pub mutations: Vec<RegMutation>,
    pub needs_explorer_restart: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupEntry {
    pub hive: RegistryHive,
    pub subkey: String,
    pub value_name: String,
    pub before: RegValueSnapshot,
    pub after: RegValueSnapshot,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupSnapshot {
    pub id: String,
    pub created_at: String,
    pub summary_ru: String,
    pub summary_en: String,
    pub reg_file: String,
    pub entries: Vec<BackupEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyReport {
    pub ok: bool,
    pub backup_id: Option<String>,
    pub reg_path: Option<String>,
    pub applied_count: usize,
    pub needs_explorer_restart: bool,
    pub error: Option<String>,
}

fn hive_root(hive: RegistryHive) -> RegKey {
    match hive {
        RegistryHive::Hkcu => RegKey::predef(HKEY_CURRENT_USER),
        RegistryHive::Hklm => RegKey::predef(HKEY_LOCAL_MACHINE),
    }
}

fn hive_full_name(hive: RegistryHive) -> &'static str {
    match hive {
        RegistryHive::Hkcu => "HKEY_CURRENT_USER",
        RegistryHive::Hklm => "HKEY_LOCAL_MACHINE",
    }
}

fn reg_type_to_u32(rt: RegType) -> u32 {
    match rt {
        RegType::REG_NONE => 0,
        RegType::REG_SZ => 1,
        RegType::REG_EXPAND_SZ => 2,
        RegType::REG_BINARY => 3,
        RegType::REG_DWORD => 4,
        RegType::REG_DWORD_BIG_ENDIAN => 5,
        RegType::REG_LINK => 6,
        RegType::REG_MULTI_SZ => 7,
        RegType::REG_RESOURCE_LIST => 8,
        RegType::REG_FULL_RESOURCE_DESCRIPTOR => 9,
        RegType::REG_RESOURCE_REQUIREMENTS_LIST => 10,
        RegType::REG_QWORD => 11,
    }
}

fn u32_to_reg_type(code: u32) -> RegType {
    match code {
        0 => RegType::REG_NONE,
        1 => RegType::REG_SZ,
        2 => RegType::REG_EXPAND_SZ,
        3 => RegType::REG_BINARY,
        4 => RegType::REG_DWORD,
        5 => RegType::REG_DWORD_BIG_ENDIAN,
        6 => RegType::REG_LINK,
        7 => RegType::REG_MULTI_SZ,
        8 => RegType::REG_RESOURCE_LIST,
        9 => RegType::REG_FULL_RESOURCE_DESCRIPTOR,
        10 => RegType::REG_RESOURCE_REQUIREMENTS_LIST,
        11 => RegType::REG_QWORD,
        _ => RegType::REG_BINARY,
    }
}

fn decode_utf16_bytes(bytes: &[u8]) -> String {
    let mut units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    if let Some(pos) = units.iter().position(|&c| c == 0) {
        units.truncate(pos);
    }
    String::from_utf16_lossy(&units)
}

fn encode_utf16_nul_bytes(s: &str) -> Vec<u8> {
    s.encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect()
}

pub fn read_reg_value(hive: RegistryHive, subkey: &str, value_name: &str) -> RegValueSnapshot {
    let Ok(key) = hive_root(hive).open_subkey_with_flags(subkey, KEY_READ) else {
        return RegValueSnapshot::Missing;
    };
    let Ok(raw) = key.get_raw_value(value_name) else {
        return RegValueSnapshot::Missing;
    };

    match raw.vtype {
        RegType::REG_SZ => RegValueSnapshot::String(decode_utf16_bytes(&raw.bytes)),
        RegType::REG_EXPAND_SZ => RegValueSnapshot::ExpandString(decode_utf16_bytes(&raw.bytes)),
        RegType::REG_DWORD if raw.bytes.len() >= 4 => RegValueSnapshot::Dword(u32::from_le_bytes([
            raw.bytes[0],
            raw.bytes[1],
            raw.bytes[2],
            raw.bytes[3],
        ])),
        RegType::REG_QWORD if raw.bytes.len() >= 8 => RegValueSnapshot::Qword(u64::from_le_bytes([
            raw.bytes[0],
            raw.bytes[1],
            raw.bytes[2],
            raw.bytes[3],
            raw.bytes[4],
            raw.bytes[5],
            raw.bytes[6],
            raw.bytes[7],
        ])),
        RegType::REG_BINARY => RegValueSnapshot::Binary(raw.bytes),
        other => RegValueSnapshot::Raw {
            reg_type: reg_type_to_u32(other),
            bytes: raw.bytes,
        },
    }
}

fn subkey_exists(hive: RegistryHive, subkey: &str) -> bool {
    hive_root(hive)
        .open_subkey_with_flags(subkey, KEY_READ)
        .is_ok()
}

fn is_hkcu_clsid_subkey(hive: RegistryHive, subkey: &str) -> bool {
    hive == RegistryHive::Hkcu
        && subkey
            .to_ascii_lowercase()
            .starts_with(r"software\classes\clsid\{")
}

fn is_hkcu_custom_subkey(hive: RegistryHive, subkey: &str) -> bool {
    if hive != RegistryHive::Hkcu {
        return false;
    }
    let lower = subkey.to_ascii_lowercase();
    lower.starts_with(r"software\classes\") && lower.contains(r"\shell\shelltunej_")
}

fn is_removable_hkcu_subkey(hive: RegistryHive, subkey: &str) -> bool {
    is_hkcu_clsid_subkey(hive, subkey) || is_hkcu_custom_subkey(hive, subkey)
}

fn cleanup_empty_hkcu_clsid_key(subkey: &str) -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let mut removed = false;
    let mut current = subkey.to_string();

    loop {
        if !current
            .to_ascii_lowercase()
            .starts_with(r"software\classes\clsid\{")
        {
            break;
        }
        let is_empty = match hkcu.open_subkey_with_flags(&current, KEY_READ) {
            Ok(key) => key.enum_keys().next().is_none() && key.enum_values().next().is_none(),
            Err(_) => false,
        };
        if !is_empty {
            break;
        }
        if hkcu.delete_subkey(&current).is_ok() {
            removed = true;
            if let Some((parent, _)) = current.rsplit_once('\\') {
                current = parent.to_string();
                continue;
            }
        }
        break;
    }

    removed
}

fn cleanup_empty_hkcu_custom_key(subkey: &str) -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let mut removed = false;
    let mut current = subkey.to_string();

    loop {
        if !is_hkcu_custom_subkey(RegistryHive::Hkcu, &current) {
            break;
        }
        let is_empty = match hkcu.open_subkey_with_flags(&current, KEY_READ) {
            Ok(key) => key.enum_keys().next().is_none() && key.enum_values().next().is_none(),
            Err(_) => false,
        };
        if !is_empty {
            break;
        }
        if hkcu.delete_subkey(&current).is_ok() {
            removed = true;
            if let Some((parent, _)) = current.rsplit_once('\\') {
                current = parent.to_string();
                continue;
            }
        }
        break;
    }

    removed
}

fn cleanup_empty_target_keys(mutations: &[RegMutation]) -> usize {
    let mut cleaned = 0usize;
    for m in mutations {
        if m.target != RegValueSnapshot::Missing {
            continue;
        }
        if read_reg_value(m.hive, &m.subkey, &m.value_name) != RegValueSnapshot::Missing {
            continue;
        }
        if is_hkcu_clsid_subkey(m.hive, &m.subkey) && cleanup_empty_hkcu_clsid_key(&m.subkey) {
            cleaned += 1;
        } else if is_hkcu_custom_subkey(m.hive, &m.subkey)
            && cleanup_empty_hkcu_custom_key(&m.subkey)
        {
            cleaned += 1;
        }
    }
    cleaned
}

fn write_reg_value(
    hive: RegistryHive,
    subkey: &str,
    value_name: &str,
    value: &RegValueSnapshot,
) -> Result<(), String> {
    let root = hive_root(hive);
    match value {
        RegValueSnapshot::Missing => {
            let res = match root.open_subkey_with_flags(subkey, KEY_SET_VALUE) {
                Ok(key) => match key.delete_value(value_name) {
                    Ok(()) => Ok(()),
                    Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
                    Err(e) => Err(format!(
                        "Failed to delete {hive:?}\\{subkey}\\{value_name}: {e}"
                    )),
                },
                Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
                Err(e) => Err(format!("Failed to open {hive:?}\\{subkey}: {e}")),
            };
            if res.is_ok() {
                if is_hkcu_clsid_subkey(hive, subkey) {
                    cleanup_empty_hkcu_clsid_key(subkey);
                } else if is_hkcu_custom_subkey(hive, subkey) {
                    cleanup_empty_hkcu_custom_key(subkey);
                }
            }
            res
        }
        RegValueSnapshot::String(s) => {
            let (key, _) = root
                .create_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
                .map_err(|e| format!("Failed to open/create {hive:?}\\{subkey}: {e}"))?;
            key.set_value(value_name, s)
                .map_err(|e| format!("Failed to write {hive:?}\\{subkey}\\{value_name}: {e}"))
        }
        RegValueSnapshot::ExpandString(s) => {
            let (key, _) = root
                .create_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
                .map_err(|e| format!("Failed to open/create {hive:?}\\{subkey}: {e}"))?;
            let raw = RegValue {
                vtype: RegType::REG_EXPAND_SZ,
                bytes: encode_utf16_nul_bytes(s),
            };
            key.set_raw_value(value_name, &raw)
                .map_err(|e| format!("Failed to write {hive:?}\\{subkey}\\{value_name}: {e}"))
        }
        RegValueSnapshot::Dword(v) => {
            let (key, _) = root
                .create_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
                .map_err(|e| format!("Failed to open/create {hive:?}\\{subkey}: {e}"))?;
            key.set_value(value_name, v)
                .map_err(|e| format!("Failed to write {hive:?}\\{subkey}\\{value_name}: {e}"))
        }
        RegValueSnapshot::Qword(v) => {
            let (key, _) = root
                .create_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
                .map_err(|e| format!("Failed to open/create {hive:?}\\{subkey}: {e}"))?;
            key.set_value(value_name, v)
                .map_err(|e| format!("Failed to write {hive:?}\\{subkey}\\{value_name}: {e}"))
        }
        RegValueSnapshot::Binary(bytes) => {
            let (key, _) = root
                .create_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
                .map_err(|e| format!("Failed to open/create {hive:?}\\{subkey}: {e}"))?;
            let raw = RegValue {
                vtype: RegType::REG_BINARY,
                bytes: bytes.clone(),
            };
            key.set_raw_value(value_name, &raw)
                .map_err(|e| format!("Failed to write {hive:?}\\{subkey}\\{value_name}: {e}"))
        }
        RegValueSnapshot::Raw { reg_type, bytes } => {
            let (key, _) = root
                .create_subkey_with_flags(subkey, KEY_READ | KEY_WRITE)
                .map_err(|e| format!("Failed to open/create {hive:?}\\{subkey}: {e}"))?;
            let raw = RegValue {
                vtype: u32_to_reg_type(*reg_type),
                bytes: bytes.clone(),
            };
            key.set_raw_value(value_name, &raw)
                .map_err(|e| format!("Failed to write {hive:?}\\{subkey}\\{value_name}: {e}"))
        }
    }
}

fn escape_reg_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            other => out.push(other),
        }
    }
    out
}

fn format_hex_bytes(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn format_reg_line(value_name: &str, value: &RegValueSnapshot) -> String {
    let lhs = if value_name.is_empty() {
        "@".to_string()
    } else {
        format!("\"{}\"", escape_reg_string(value_name))
    };

    match value {
        RegValueSnapshot::Missing => format!("{lhs}=-"),
        RegValueSnapshot::String(s) => {
            if s.contains(['\r', '\n', '\0']) {
                let bytes = encode_utf16_nul_bytes(s);
                format!("{lhs}=hex(1):{}", format_hex_bytes(&bytes))
            } else {
                format!("{lhs}=\"{}\"", escape_reg_string(s))
            }
        }
        RegValueSnapshot::ExpandString(s) => {
            let bytes = encode_utf16_nul_bytes(s);
            format!("{lhs}=hex(2):{}", format_hex_bytes(&bytes))
        }
        RegValueSnapshot::Dword(v) => format!("{lhs}=dword:{v:08x}"),
        RegValueSnapshot::Qword(v) => {
            format!("{lhs}=hex(b):{}", format_hex_bytes(&v.to_le_bytes()))
        }
        RegValueSnapshot::Binary(bytes) => format!("{lhs}=hex:{}", format_hex_bytes(bytes)),
        RegValueSnapshot::Raw { reg_type, bytes } => {
            format!("{lhs}=hex({reg_type:x}):{}", format_hex_bytes(bytes))
        }
    }
}

fn is_covered_by_roots(
    hive: RegistryHive,
    subkey: &str,
    roots: &[(RegistryHive, String)],
) -> bool {
    let sub_lower = subkey.to_ascii_lowercase();
    roots.iter().any(|(rh, rk)| {
        if *rh != hive {
            return false;
        }
        let rk_lower = rk.to_ascii_lowercase();
        sub_lower == rk_lower
            || (sub_lower.starts_with(&rk_lower)
                && sub_lower.as_bytes().get(rk_lower.len()) == Some(&b'\\'))
    })
}

fn collect_new_removable_roots(entries: &[BackupEntry]) -> Vec<(RegistryHive, String)> {
    let mut missing_keys: Vec<(RegistryHive, String)> = Vec::new();

    for entry in entries {
        if entry.after == RegValueSnapshot::Missing
            || !is_removable_hkcu_subkey(entry.hive, &entry.subkey)
        {
            continue;
        }
        let mut current = entry.subkey.clone();
        loop {
            if !is_removable_hkcu_subkey(entry.hive, &current) {
                break;
            }
            if !subkey_exists(entry.hive, &current) {
                let already = missing_keys
                    .iter()
                    .any(|(h, k)| *h == entry.hive && k.eq_ignore_ascii_case(&current));
                if !already {
                    missing_keys.push((entry.hive, current.clone()));
                }
            }
            match current.rsplit_once('\\') {
                Some((parent, _)) => current = parent.to_string(),
                None => break,
            }
        }
    }

    missing_keys.sort_by(|a, b| {
        a.1.len()
            .cmp(&b.1.len())
            .then_with(|| a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase()))
    });

    let mut roots: Vec<(RegistryHive, String)> = Vec::new();
    for (hive, key) in missing_keys {
        if !is_covered_by_roots(hive, &key, &roots) {
            roots.push((hive, key));
        }
    }

    roots
}

fn render_reg_file_utf16le(
    entries: &[BackupEntry],
    new_removable_roots: &[(RegistryHive, String)],
) -> Vec<u8> {
    let mut grouped: BTreeMap<(String, String), Vec<&BackupEntry>> = BTreeMap::new();
    for entry in entries {
        if is_covered_by_roots(entry.hive, &entry.subkey, new_removable_roots) {
            continue;
        }
        grouped
            .entry((hive_full_name(entry.hive).to_string(), entry.subkey.clone()))
            .or_default()
            .push(entry);
    }

    let mut text = String::from("Windows Registry Editor Version 5.00\r\n\r\n");
    for (hive, root) in new_removable_roots {
        text.push_str(&format!("[-{}\\{root}]\r\n\r\n", hive_full_name(*hive)));
    }
    for ((hive_name, subkey), group) in grouped {
        text.push_str(&format!("[{hive_name}\\{subkey}]\r\n"));
        for entry in group {
            text.push_str(&format_reg_line(&entry.value_name, &entry.before));
            text.push_str("\r\n");
        }
        text.push_str("\r\n");
    }

    let mut out = Vec::with_capacity(2 + text.len() * 2);
    out.push(0xFF);
    out.push(0xFE);
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

pub fn build_toggle_mutations(item: &ContextMenuItem, enable: bool) -> (Vec<RegMutation>, bool) {
    match item.kind {
        ItemKind::ShellVerb => {
            let mut muts = Vec::new();
            let paths = std::iter::once(item.registry_path.as_str())
                .chain(item.extra_registry_paths.iter().map(String::as_str));
            for subkey in paths {
                if enable {
                    muts.push(RegMutation {
                        hive: item.hive,
                        subkey: subkey.to_string(),
                        value_name: "ProgrammaticAccessOnly".to_string(),
                        target: RegValueSnapshot::Missing,
                        label: item.title.clone(),
                    });
                    muts.push(RegMutation {
                        hive: item.hive,
                        subkey: subkey.to_string(),
                        value_name: "LegacyDisable".to_string(),
                        target: RegValueSnapshot::Missing,
                        label: item.title.clone(),
                    });
                } else {
                    muts.push(RegMutation {
                        hive: item.hive,
                        subkey: subkey.to_string(),
                        value_name: "ProgrammaticAccessOnly".to_string(),
                        target: RegValueSnapshot::String(String::new()),
                        label: item.title.clone(),
                    });
                }
            }
            (muts, false)
        }
        ItemKind::ShellExHandler | ItemKind::Win11Command => {
            let Some(clsid) = item.clsid.as_ref() else {
                return (Vec::new(), false);
            };
            let mut muts = Vec::new();
            if enable {
                muts.push(RegMutation {
                    hive: RegistryHive::Hkcu,
                    subkey: BLOCKED_SUBKEY.to_string(),
                    value_name: clsid.clone(),
                    target: RegValueSnapshot::Missing,
                    label: item.title.clone(),
                });
                if item.disable_reason == DisableReason::BlockedHklm
                    || read_reg_value(RegistryHive::Hklm, BLOCKED_SUBKEY, clsid)
                        != RegValueSnapshot::Missing
                {
                    muts.push(RegMutation {
                        hive: RegistryHive::Hklm,
                        subkey: BLOCKED_SUBKEY.to_string(),
                        value_name: clsid.clone(),
                        target: RegValueSnapshot::Missing,
                        label: item.title.clone(),
                    });
                }
            } else {
                muts.push(RegMutation {
                    hive: RegistryHive::Hkcu,
                    subkey: BLOCKED_SUBKEY.to_string(),
                    value_name: clsid.clone(),
                    target: RegValueSnapshot::String(String::new()),
                    label: item.title.clone(),
                });
            }
            (muts, true)
        }
    }
}

pub fn build_clean_orphaned_blocked_plan(
    backups_dir: &Path,
    entries: &[OrphanBlockedEntry],
) -> ApplyPlan {
    let mutations = entries
        .iter()
        .map(|entry| RegMutation {
            hive: entry.hive,
            subkey: BLOCKED_SUBKEY.to_string(),
            value_name: entry.clsid.clone(),
            target: RegValueSnapshot::Missing,
            label: format!("Blocked CLSID {}", entry.clsid),
        })
        .collect();

    let count = entries.len();
    ApplyPlan {
        summary_ru: format!("Очистка осиротевших Blocked CLSID ({count})"),
        summary_en: format!("Clean orphaned Blocked CLSIDs ({count})"),
        backups_dir: backups_dir.to_path_buf(),
        mutations,
        needs_explorer_restart: false,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum InprocState {
    Absent,
    Empty,
    Handler(String),
}

fn is_builtin_win11_handler(raw_path: &str) -> bool {
    raw_path
        .trim()
        .trim_matches('"')
        .to_ascii_lowercase()
        .ends_with("windows.ui.fileexplorer.dll")
}

fn detect_external_handler_name(raw_path: &str) -> String {
    let expanded = expand_env_vars(raw_path.trim().trim_matches('"'));
    let clean = expanded.trim().trim_matches('"');
    let lower = clean.to_ascii_lowercase();
    if lower.contains("nilesoft") {
        return "Nilesoft Shell".to_string();
    }
    if lower.contains("explorerpatcher")
        || lower.contains("ep_gui")
        || lower.contains("ep_taskbar")
    {
        return "ExplorerPatcher".to_string();
    }
    if lower.contains("startallback") || lower.contains("startisback") {
        return "StartAllBack".to_string();
    }
    Path::new(clean)
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(clean)
        .to_string()
}

fn read_inproc_state(hive: RegistryHive, subkey: &str) -> InprocState {
    if !subkey_exists(hive, subkey) {
        return InprocState::Absent;
    }
    match read_reg_value(hive, subkey, "") {
        RegValueSnapshot::Missing => InprocState::Empty,
        RegValueSnapshot::String(s) | RegValueSnapshot::ExpandString(s) => {
            let trimmed = s.trim().trim_matches('"');
            if trimmed.is_empty() {
                InprocState::Empty
            } else if is_builtin_win11_handler(trimmed) {
                InprocState::Absent
            } else {
                InprocState::Handler(trimmed.to_string())
            }
        }
        _ => InprocState::Absent,
    }
}

fn detect_classic_menu_status_at(hkcu_subkey: &str, hklm_subkey: &str) -> Win11ClassicMenuStatus {
    let hkcu_state = read_inproc_state(RegistryHive::Hkcu, hkcu_subkey);
    let hklm_state = read_inproc_state(RegistryHive::Hklm, hklm_subkey);

    match hkcu_state {
        InprocState::Handler(path) => Win11ClassicMenuStatus {
            enabled: false,
            blocked_by_external: true,
            external_handler_name: Some(detect_external_handler_name(&path)),
            external_handler_path: Some(path),
            external_handler_hive: Some(RegistryHive::Hkcu),
        },
        InprocState::Empty => match hklm_state {
            InprocState::Handler(path) => Win11ClassicMenuStatus {
                enabled: true,
                blocked_by_external: false,
                external_handler_name: Some(detect_external_handler_name(&path)),
                external_handler_path: Some(path),
                external_handler_hive: Some(RegistryHive::Hklm),
            },
            _ => Win11ClassicMenuStatus {
                enabled: true,
                blocked_by_external: false,
                external_handler_name: None,
                external_handler_path: None,
                external_handler_hive: None,
            },
        },
        InprocState::Absent => match hklm_state {
            InprocState::Handler(path) => Win11ClassicMenuStatus {
                enabled: false,
                blocked_by_external: true,
                external_handler_name: Some(detect_external_handler_name(&path)),
                external_handler_path: Some(path),
                external_handler_hive: Some(RegistryHive::Hklm),
            },
            InprocState::Empty => Win11ClassicMenuStatus {
                enabled: true,
                blocked_by_external: true,
                external_handler_name: None,
                external_handler_path: None,
                external_handler_hive: Some(RegistryHive::Hklm),
            },
            InprocState::Absent => Win11ClassicMenuStatus {
                enabled: false,
                blocked_by_external: false,
                external_handler_name: None,
                external_handler_path: None,
                external_handler_hive: None,
            },
        },
    }
}

pub fn win11_classic_menu_status() -> Win11ClassicMenuStatus {
    detect_classic_menu_status_at(
        WIN11_CLASSIC_MENU_INPROC_SUBKEY,
        WIN11_CLASSIC_MENU_INPROC_SUBKEY,
    )
}

pub fn is_win11_classic_context_menu_enabled() -> bool {
    win11_classic_menu_status().enabled
}

fn build_classic_menu_plan_at(
    backups_dir: &Path,
    hkcu_subkey: &str,
    hklm_subkey: &str,
    enable: bool,
) -> Result<ApplyPlan, String> {
    let status = detect_classic_menu_status_at(hkcu_subkey, hklm_subkey);
    if status.blocked_by_external {
        let hive = match status.external_handler_hive {
            Some(RegistryHive::Hklm) => "HKLM",
            _ => "HKCU",
        };
        if let Some(path) = status.external_handler_path {
            let name = status.external_handler_name.unwrap_or_else(|| path.clone());
            return Err(format!(
                "CLSID {{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}} is managed by {name} ({hive}: {path}); toggle blocked to avoid breaking it"
            ));
        }
        return Err(format!(
            "Windows 11 classic context menu is enforced in {hive} and cannot be toggled from HKCU"
        ));
    }

    let (target, summary_ru, summary_en) = if enable {
        (
            RegValueSnapshot::String(String::new()),
            "Включение классического контекстного меню Windows 11".to_string(),
            "Enable Windows 11 classic context menu".to_string(),
        )
    } else {
        (
            RegValueSnapshot::Missing,
            "Возврат современного контекстного меню Windows 11".to_string(),
            "Restore Windows 11 modern context menu".to_string(),
        )
    };

    Ok(ApplyPlan {
        summary_ru,
        summary_en,
        backups_dir: backups_dir.to_path_buf(),
        mutations: vec![RegMutation {
            hive: RegistryHive::Hkcu,
            subkey: hkcu_subkey.to_string(),
            value_name: String::new(),
            target,
            label: "Windows 11 Classic Context Menu".to_string(),
        }],
        needs_explorer_restart: true,
    })
}

pub fn build_win11_classic_menu_plan(backups_dir: &Path, enable: bool) -> Result<ApplyPlan, String> {
    build_classic_menu_plan_at(
        backups_dir,
        WIN11_CLASSIC_MENU_INPROC_SUBKEY,
        WIN11_CLASSIC_MENU_INPROC_SUBKEY,
        enable,
    )
}

fn is_protected_policy_subkey(subkey: &str) -> bool {
    let lower = subkey.to_ascii_lowercase();
    lower == r"software\policies"
        || lower.starts_with(r"software\policies\")
        || lower == r"software\microsoft\windows\currentversion\policies"
        || lower.starts_with(r"software\microsoft\windows\currentversion\policies\")
}

pub fn plan_requires_elevation(mutations: &[RegMutation]) -> bool {
    mutations
        .iter()
        .any(|m| m.hive == RegistryHive::Hklm || is_protected_policy_subkey(&m.subkey))
}

fn allocate_backup_id(backups_dir: &Path) -> (String, String) {
    let (base_id, created_at) = local_timestamp();
    if !backups_dir.join(format!("{base_id}.reg")).exists()
        && !backups_dir.join(format!("{base_id}.json")).exists()
    {
        return (base_id, created_at);
    }
    for n in 1..=999 {
        let candidate = format!("{base_id}_{n:02}");
        if !backups_dir.join(format!("{candidate}.reg")).exists()
            && !backups_dir.join(format!("{candidate}.json")).exists()
        {
            return (candidate, created_at);
        }
    }
    (format!("{base_id}_{}", std::process::id()), created_at)
}

fn is_valid_backup_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}

pub fn apply_plan(plan: &ApplyPlan) -> ApplyReport {
    let mut entries = Vec::new();
    for m in &plan.mutations {
        let before = read_reg_value(m.hive, &m.subkey, &m.value_name);
        if before == m.target {
            continue;
        }
        entries.push(BackupEntry {
            hive: m.hive,
            subkey: m.subkey.clone(),
            value_name: m.value_name.clone(),
            before,
            after: m.target.clone(),
            label: m.label.clone(),
        });
    }

    if entries.is_empty() {
        let cleaned_empty_keys = cleanup_empty_target_keys(&plan.mutations);
        if cleaned_empty_keys > 0 {
            notify_shell_assoc_changed();
        }
        return ApplyReport {
            ok: true,
            backup_id: None,
            reg_path: None,
            applied_count: cleaned_empty_keys,
            needs_explorer_restart: cleaned_empty_keys > 0 && plan.needs_explorer_restart,
            error: None,
        };
    }

    if let Err(e) = fs::create_dir_all(&plan.backups_dir) {
        return ApplyReport {
            ok: false,
            backup_id: None,
            reg_path: None,
            applied_count: 0,
            needs_explorer_restart: false,
            error: Some(format!("Failed to create backups directory: {e}")),
        };
    }

    let (id, created_at) = allocate_backup_id(&plan.backups_dir);
    let reg_filename = format!("{id}.reg");
    let json_filename = format!("{id}.json");
    let reg_path = plan.backups_dir.join(&reg_filename);
    let json_path = plan.backups_dir.join(&json_filename);

    let snapshot = BackupSnapshot {
        id: id.clone(),
        created_at,
        summary_ru: plan.summary_ru.clone(),
        summary_en: plan.summary_en.clone(),
        reg_file: reg_path.to_string_lossy().into_owned(),
        entries: entries.clone(),
    };

    let new_removable_roots = collect_new_removable_roots(&entries);
    let reg_bytes = render_reg_file_utf16le(&entries, &new_removable_roots);
    if let Err(e) = fs::write(&reg_path, reg_bytes) {
        return ApplyReport {
            ok: false,
            backup_id: None,
            reg_path: None,
            applied_count: 0,
            needs_explorer_restart: false,
            error: Some(format!("Failed to save .reg backup: {e}")),
        };
    }

    match serde_json::to_string_pretty(&snapshot) {
        Ok(json_text) => {
            if let Err(e) = fs::write(&json_path, json_text) {
                let _ = fs::remove_file(&reg_path);
                return ApplyReport {
                    ok: false,
                    backup_id: None,
                    reg_path: None,
                    applied_count: 0,
                    needs_explorer_restart: false,
                    error: Some(format!("Failed to save JSON backup: {e}")),
                };
            }
        }
        Err(e) => {
            let _ = fs::remove_file(&reg_path);
            return ApplyReport {
                ok: false,
                backup_id: None,
                reg_path: None,
                applied_count: 0,
                needs_explorer_restart: false,
                error: Some(format!("Failed to serialize backup: {e}")),
            };
        }
    }

    let mut applied = 0usize;
    for entry in &entries {
        if let Err(e) = write_reg_value(entry.hive, &entry.subkey, &entry.value_name, &entry.after)
        {
            return ApplyReport {
                ok: false,
                backup_id: Some(id),
                reg_path: Some(reg_path.to_string_lossy().into_owned()),
                applied_count: applied,
                needs_explorer_restart: plan.needs_explorer_restart,
                error: Some(e),
            };
        }
        applied += 1;
    }

    cleanup_empty_target_keys(&plan.mutations);
    notify_shell_assoc_changed();

    ApplyReport {
        ok: true,
        backup_id: Some(id),
        reg_path: Some(reg_path.to_string_lossy().into_owned()),
        applied_count: applied,
        needs_explorer_restart: plan.needs_explorer_restart,
        error: None,
    }
}

pub fn list_backups(backups_dir: &Path) -> Vec<BackupSnapshot> {
    let Ok(read_dir) = fs::read_dir(backups_dir) else {
        return Vec::new();
    };

    let mut list = Vec::new();
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut snap) = serde_json::from_str::<BackupSnapshot>(&raw) {
                let reg_candidate = backups_dir.join(format!("{}.reg", snap.id));
                snap.reg_file = reg_candidate.to_string_lossy().into_owned();
                list.push(snap);
            }
        }
    }

    list.sort_by(|a, b| b.id.cmp(&a.id));
    list
}

pub fn build_rollback_plan(backups_dir: &Path, backup_id: &str) -> Result<ApplyPlan, String> {
    if !is_valid_backup_id(backup_id) {
        return Err(format!("Invalid backup id: {backup_id}"));
    }
    let json_path = backups_dir.join(format!("{backup_id}.json"));
    let raw = fs::read_to_string(&json_path)
        .map_err(|e| format!("Backup {backup_id} not found: {e}"))?;
    let snap: BackupSnapshot =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid backup JSON: {e}"))?;

    let mut needs_restart = false;
    let mutations: Vec<RegMutation> = snap
        .entries
        .iter()
        .rev()
        .map(|entry| {
            let lower = entry.subkey.to_ascii_lowercase();
            if entry.subkey.eq_ignore_ascii_case(BLOCKED_SUBKEY)
                || lower.contains(r"\desktop\namespace")
                || lower.contains(r"\policies\nonenum")
                || lower.contains(r"\modules\navpane")
                || lower.starts_with(r"software\classes\clsid\{")
                || entry.value_name.eq_ignore_ascii_case("Start_TrackDocs")
                || entry.value_name.eq_ignore_ascii_case("HubMode")
                || entry.value_name.eq_ignore_ascii_case("NoRecentDocsHistory")
            {
                needs_restart = true;
            }
            RegMutation {
                hive: entry.hive,
                subkey: entry.subkey.clone(),
                value_name: entry.value_name.clone(),
                target: entry.before.clone(),
                label: entry.label.clone(),
            }
        })
        .collect();

    Ok(ApplyPlan {
        summary_ru: format!("Откат снимка: {}", snap.summary_ru),
        summary_en: format!("Rollback: {}", snap.summary_en),
        backups_dir: backups_dir.to_path_buf(),
        mutations,
        needs_explorer_restart: needs_restart,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_creates_double_backup_and_rolls_back() {
        let test_subkey = r"Software\ShellTuneJ_Test_1_4";
        let temp_dir = std::env::temp_dir().join("shelltunej_test_backups_1_4");
        let _ = fs::remove_dir_all(&temp_dir);

        let plan = ApplyPlan {
            summary_ru: "Тест отключения".to_string(),
            summary_en: "Test disable".to_string(),
            backups_dir: temp_dir.clone(),
            mutations: vec![RegMutation {
                hive: RegistryHive::Hkcu,
                subkey: test_subkey.to_string(),
                value_name: "ProgrammaticAccessOnly".to_string(),
                target: RegValueSnapshot::String(String::new()),
                label: "TestVerb".to_string(),
            }],
            needs_explorer_restart: false,
        };

        let report = apply_plan(&plan);
        assert!(report.ok, "apply failed: {:?}", report.error);
        assert_eq!(report.applied_count, 1);
        let backup_id = report.backup_id.expect("expected backup id");

        assert_eq!(
            read_reg_value(RegistryHive::Hkcu, test_subkey, "ProgrammaticAccessOnly"),
            RegValueSnapshot::String(String::new())
        );

        let reg_bytes = fs::read(temp_dir.join(format!("{backup_id}.reg"))).unwrap();
        assert_eq!(&reg_bytes[..2], &[0xFF, 0xFE]);
        let reg_text = decode_utf16_bytes(&reg_bytes[2..]);
        println!("Generated .reg:\n{reg_text}");
        assert!(reg_text.contains("Windows Registry Editor Version 5.00"));
        assert!(reg_text.contains("\"ProgrammaticAccessOnly\"=-"));

        let backups = list_backups(&temp_dir);
        assert_eq!(backups.len(), 1);

        let rollback_plan = build_rollback_plan(&temp_dir, &backup_id).unwrap();
        let rb_report = apply_plan(&rollback_plan);
        assert!(rb_report.ok, "rollback failed: {:?}", rb_report.error);
        assert_eq!(
            read_reg_value(RegistryHive::Hkcu, test_subkey, "ProgrammaticAccessOnly"),
            RegValueSnapshot::Missing
        );

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(test_subkey);
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn emits_key_deletion_reg_and_cleans_empty_custom_tree_on_rollback() {
        let test_root = r"Software\Classes\ShellTuneJ_ApplyTestScope";
        let item_subkey = format!(r"{test_root}\shell\ShellTuneJ_Sample");
        let cmd_subkey = format!(r"{item_subkey}\command");
        let temp_dir = std::env::temp_dir().join("shelltunej_test_custom_cleanup");

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(test_root);
        let _ = fs::remove_dir_all(&temp_dir);

        let plan = ApplyPlan {
            summary_ru: "Тест создания".to_string(),
            summary_en: "Test create".to_string(),
            backups_dir: temp_dir.clone(),
            mutations: vec![
                RegMutation {
                    hive: RegistryHive::Hkcu,
                    subkey: item_subkey.clone(),
                    value_name: "MUIVerb".to_string(),
                    target: RegValueSnapshot::String("Sample".to_string()),
                    label: "Sample".to_string(),
                },
                RegMutation {
                    hive: RegistryHive::Hkcu,
                    subkey: item_subkey.clone(),
                    value_name: "ShellTuneJManaged".to_string(),
                    target: RegValueSnapshot::String("1".to_string()),
                    label: "Sample".to_string(),
                },
                RegMutation {
                    hive: RegistryHive::Hkcu,
                    subkey: cmd_subkey.clone(),
                    value_name: String::new(),
                    target: RegValueSnapshot::String("notepad.exe \"%1\"".to_string()),
                    label: "Sample".to_string(),
                },
            ],
            needs_explorer_restart: false,
        };

        let report = apply_plan(&plan);
        assert!(report.ok, "apply failed: {:?}", report.error);
        let backup_id = report.backup_id.expect("expected backup id");

        let reg_bytes = fs::read(temp_dir.join(format!("{backup_id}.reg"))).unwrap();
        let reg_text = decode_utf16_bytes(&reg_bytes[2..]);
        assert!(reg_text.contains(&format!("[-HKEY_CURRENT_USER\\{item_subkey}]")));
        assert!(!reg_text.contains(&format!("[HKEY_CURRENT_USER\\{cmd_subkey}]")));

        let rb_plan = build_rollback_plan(&temp_dir, &backup_id).unwrap();
        let rb_report = apply_plan(&rb_plan);
        assert!(rb_report.ok, "rollback failed: {:?}", rb_report.error);
        assert!(!subkey_exists(RegistryHive::Hkcu, &cmd_subkey));
        assert!(!subkey_exists(RegistryHive::Hkcu, &item_subkey));
        assert!(subkey_exists(RegistryHive::Hkcu, &format!(r"{test_root}\shell")));

        let _ = hkcu.delete_subkey_all(test_root);
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn toggles_win11_classic_menu_clsid_with_clean_reg_and_empty_key_cleanup() {
        let test_clsid = r"Software\Classes\CLSID\{00000000-0000-0000-0000-5348544A5453}";
        let test_inproc = format!(r"{test_clsid}\InprocServer32");
        let temp_dir = std::env::temp_dir().join("shelltunej_test_win11_classic_menu");

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(test_clsid);
        let _ = fs::remove_dir_all(&temp_dir);

        assert!(!detect_classic_menu_status_at(&test_inproc, &test_inproc).enabled);

        let enable_plan =
            build_classic_menu_plan_at(&temp_dir, &test_inproc, &test_inproc, true).unwrap();
        assert!(!plan_requires_elevation(&enable_plan.mutations));
        let enable_rep = apply_plan(&enable_plan);
        assert!(enable_rep.ok, "enable failed: {:?}", enable_rep.error);
        assert!(enable_rep.needs_explorer_restart);
        assert!(detect_classic_menu_status_at(&test_inproc, &test_inproc).enabled);

        let enable_backup_id = enable_rep.backup_id.expect("expected enable backup id");
        let reg_bytes = fs::read(temp_dir.join(format!("{enable_backup_id}.reg"))).unwrap();
        let reg_text = decode_utf16_bytes(&reg_bytes[2..]);
        assert!(reg_text.contains(&format!("[-HKEY_CURRENT_USER\\{test_clsid}]")));

        let disable_plan =
            build_classic_menu_plan_at(&temp_dir, &test_inproc, &test_inproc, false).unwrap();
        let disable_rep = apply_plan(&disable_plan);
        assert!(disable_rep.ok, "disable failed: {:?}", disable_rep.error);
        assert!(disable_rep.needs_explorer_restart);
        assert!(!detect_classic_menu_status_at(&test_inproc, &test_inproc).enabled);
        assert!(!subkey_exists(RegistryHive::Hkcu, &test_inproc));
        assert!(!subkey_exists(RegistryHive::Hkcu, test_clsid));

        let disable_backup_id = disable_rep.backup_id.expect("expected disable backup id");
        let rb_disable = build_rollback_plan(&temp_dir, &disable_backup_id).unwrap();
        assert!(rb_disable.needs_explorer_restart);
        let rb_disable_rep = apply_plan(&rb_disable);
        assert!(rb_disable_rep.ok);
        assert!(detect_classic_menu_status_at(&test_inproc, &test_inproc).enabled);

        let rb_enable = build_rollback_plan(&temp_dir, &enable_backup_id).unwrap();
        let rb_enable_rep = apply_plan(&rb_enable);
        assert!(rb_enable_rep.ok);
        assert!(!subkey_exists(RegistryHive::Hkcu, test_clsid));

        let _ = hkcu.create_subkey(&test_inproc).unwrap();
        assert!(detect_classic_menu_status_at(&test_inproc, &test_inproc).enabled);
        let empty_cleanup_rep = apply_plan(
            &build_classic_menu_plan_at(&temp_dir, &test_inproc, &test_inproc, false).unwrap(),
        );
        assert!(empty_cleanup_rep.ok);
        assert_eq!(empty_cleanup_rep.applied_count, 1);
        assert!(empty_cleanup_rep.needs_explorer_restart);
        assert!(!subkey_exists(RegistryHive::Hkcu, test_clsid));

        let _ = hkcu.delete_subkey_all(test_clsid);
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn blocks_classic_menu_toggle_when_external_handler_registered() {
        let test_clsid = r"Software\Classes\CLSID\{00000000-0000-0000-0000-5348544A5454}";
        let test_inproc = format!(r"{test_clsid}\InprocServer32");
        let temp_dir = std::env::temp_dir().join("shelltunej_test_win11_nilesoft");

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(test_clsid);
        let (key, _) = hkcu.create_subkey(&test_inproc).unwrap();
        key.set_value("", &r"C:\Program Files\Nilesoft Shell\shell.dll")
            .unwrap();

        let status = detect_classic_menu_status_at(&test_inproc, &test_inproc);
        assert!(!status.enabled);
        assert!(status.blocked_by_external);
        assert_eq!(
            status.external_handler_name.as_deref(),
            Some("Nilesoft Shell")
        );
        assert_eq!(status.external_handler_hive, Some(RegistryHive::Hkcu));
        assert!(build_classic_menu_plan_at(&temp_dir, &test_inproc, &test_inproc, true).is_err());
        assert!(build_classic_menu_plan_at(&temp_dir, &test_inproc, &test_inproc, false).is_err());

        let _ = hkcu.delete_subkey_all(test_clsid);
    }

    #[test]
    fn encodes_multiline_strings_as_hex1_and_rejects_bad_backup_id() {
        let line = format_reg_line("Multi", &RegValueSnapshot::String("line1\nline2".to_string()));
        assert!(line.starts_with("\"Multi\"=hex(1):"), "got {line}");
        assert!(build_rollback_plan(&std::env::temp_dir(), r"..\evil").is_err());
    }

    #[test]
    fn builds_toggle_mutations_for_all_merged_verb_paths() {
        let item = ContextMenuItem {
            id: "shell_cat:images:hklm:sfa:setdesktopwallpaper".to_string(),
            kind: ItemKind::ShellVerb,
            hive: RegistryHive::Hklm,
            scope_root: r"SystemFileAssociations\.jpg".to_string(),
            key_name: "setdesktopwallpaper".to_string(),
            registry_path: r"Software\Classes\SystemFileAssociations\.jpg\shell\setdesktopwallpaper"
                .to_string(),
            extra_registry_paths: vec![
                r"Software\Classes\SystemFileAssociations\.png\shell\setdesktopwallpaper"
                    .to_string(),
            ],
            title: "Set as desktop background".to_string(),
            title_ru: None,
            title_en: None,
            description_ru: String::new(),
            description_en: String::new(),
            risk: crate::known::RiskLevel::Safe,
            enabled: true,
            disable_reason: DisableReason::None,
            is_extended: false,
            is_default_verb: false,
            has_submenu: false,
            is_custom: false,
            position: None,
            requires_elevation: true,
            is_missing_binary: false,
            command: None,
            icon_source: None,
            clsid: None,
            dll_path: None,
            shared_scopes: vec![".jpg".to_string(), ".png".to_string()],
        };

        let (disable_muts, restart_dis) = build_toggle_mutations(&item, false);
        assert!(!restart_dis);
        assert_eq!(disable_muts.len(), 2);
        assert_eq!(disable_muts[0].subkey, item.registry_path);
        assert_eq!(disable_muts[1].subkey, item.extra_registry_paths[0]);

        let (enable_muts, restart_en) = build_toggle_mutations(&item, true);
        assert!(!restart_en);
        assert_eq!(enable_muts.len(), 4);
    }
}