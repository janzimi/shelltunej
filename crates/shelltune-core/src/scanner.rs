use crate::known::{lookup_clsid, lookup_verb, RiskLevel};
use crate::win11::{
    entry_matches_scope, lookup_win11_meta, scan_win11_context_menus, summarize_win11_scopes,
};
use serde::{Deserialize, Serialize};
use shelltune_interop::{binary_exists, expand_env_vars, resolve_mui_string};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

const BLOCKED_SUBKEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked";
const RECYCLE_BIN_ROOT: &str = r"CLSID\{645FF040-5081-101B-9F08-00AA002F954E}";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextScope {
    AllFiles,
    Directory,
    DirectoryBackground,
    DesktopBackground,
    Drive,
    RecycleBin,
    Images,
    Videos,
    Audio,
    Documents,
    Win11All,
    Extension(String),
}

impl ContextScope {
    pub fn base_scopes() -> &'static [ContextScope] {
        &[
            ContextScope::AllFiles,
            ContextScope::Directory,
            ContextScope::DirectoryBackground,
            ContextScope::DesktopBackground,
            ContextScope::Drive,
            ContextScope::RecycleBin,
        ]
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim() {
            "all_files" => ContextScope::AllFiles,
            "directory" => ContextScope::Directory,
            "directory_background" => ContextScope::DirectoryBackground,
            "desktop_background" => ContextScope::DesktopBackground,
            "drive" => ContextScope::Drive,
            "recycle_bin" => ContextScope::RecycleBin,
            "images" | "cat:images" => ContextScope::Images,
            "videos" | "cat:videos" => ContextScope::Videos,
            "audio" | "cat:audio" => ContextScope::Audio,
            "documents" | "cat:documents" => ContextScope::Documents,
            "win11_all" => ContextScope::Win11All,
            other => {
                let ext = other.strip_prefix("ext:").unwrap_or(other);
                ContextScope::Extension(ext.to_string())
            }
        }
    }

    pub fn id(&self) -> String {
        match self {
            ContextScope::AllFiles => "all_files".to_string(),
            ContextScope::Directory => "directory".to_string(),
            ContextScope::DirectoryBackground => "directory_background".to_string(),
            ContextScope::DesktopBackground => "desktop_background".to_string(),
            ContextScope::Drive => "drive".to_string(),
            ContextScope::RecycleBin => "recycle_bin".to_string(),
            ContextScope::Images => "images".to_string(),
            ContextScope::Videos => "videos".to_string(),
            ContextScope::Audio => "audio".to_string(),
            ContextScope::Documents => "documents".to_string(),
            ContextScope::Win11All => "win11_all".to_string(),
            ContextScope::Extension(ext) => format!("ext:{}", normalize_extension(ext)),
        }
    }

    fn category_definition(
        &self,
    ) -> Option<(&'static [(&'static str, &'static str)], &'static [&'static str])> {
        match self {
            ContextScope::Images => Some((
                &[
                    (r"SystemFileAssociations\image", "images"),
                    (r"SystemFileAssociations\Directory.Image", "directory"),
                ],
                &[
                    ".jpg", ".jpeg", ".png", ".webp", ".bmp", ".gif", ".tif", ".tiff", ".heic",
                    ".ico",
                ],
            )),
            ContextScope::Videos => Some((
                &[
                    (r"SystemFileAssociations\video", "videos"),
                    (r"SystemFileAssociations\Directory.Video", "directory"),
                ],
                &[".mp4", ".mkv", ".avi", ".mov", ".wmv", ".webm", ".m4v"],
            )),
            ContextScope::Audio => Some((
                &[
                    (r"SystemFileAssociations\audio", "audio"),
                    (r"SystemFileAssociations\Directory.Audio", "directory"),
                ],
                &[".mp3", ".wav", ".flac", ".ogg", ".m4a", ".aac", ".wma"],
            )),
            ContextScope::Documents => Some((
                &[
                    (r"SystemFileAssociations\document", "documents"),
                    (r"SystemFileAssociations\text", "documents"),
                ],
                &[
                    ".docx", ".doc", ".xlsx", ".xls", ".pptx", ".ppt", ".pdf", ".txt", ".rtf",
                ],
            )),
            _ => None,
        }
    }

    fn category_root_entries(&self) -> Vec<(String, BTreeSet<String>)> {
        let Some((shared_roots, extensions)) = self.category_definition() else {
            return Vec::new();
        };
        let mut entries: Vec<(String, BTreeSet<String>)> = Vec::new();
        let mut index_by_lower: HashMap<String, usize> = HashMap::new();
        let mut shared_set: HashSet<String> = HashSet::new();

        for (root, origin) in shared_roots {
            let lower = root.to_ascii_lowercase();
            shared_set.insert(lower.clone());
            if let Some(&idx) = index_by_lower.get(&lower) {
                entries[idx].1.insert((*origin).to_string());
            } else {
                let idx = entries.len();
                entries.push(((*root).to_string(), BTreeSet::from([(*origin).to_string()])));
                index_by_lower.insert(lower, idx);
            }
        }

        for ext in extensions {
            for root in resolve_extension_roots(ext) {
                let lower = root.to_ascii_lowercase();
                if shared_set.contains(&lower) {
                    continue;
                }
                if let Some(&idx) = index_by_lower.get(&lower) {
                    entries[idx].1.insert((*ext).to_string());
                } else {
                    let idx = entries.len();
                    entries.push((root, BTreeSet::from([(*ext).to_string()])));
                    index_by_lower.insert(lower, idx);
                }
            }
        }

        entries
    }

    pub fn registry_roots(&self) -> Vec<String> {
        match self {
            ContextScope::AllFiles => vec!["*".to_string(), "AllFilesystemObjects".to_string()],
            ContextScope::Directory => vec![
                "Directory".to_string(),
                "Folder".to_string(),
                "AllFilesystemObjects".to_string(),
            ],
            ContextScope::DirectoryBackground => vec![r"Directory\Background".to_string()],
            ContextScope::DesktopBackground => vec![
                "DesktopBackground".to_string(),
                r"Directory\Background".to_string(),
            ],
            ContextScope::Drive => vec![
                "Drive".to_string(),
                "Folder".to_string(),
                "AllFilesystemObjects".to_string(),
            ],
            ContextScope::RecycleBin => vec![RECYCLE_BIN_ROOT.to_string()],
            ContextScope::Images
            | ContextScope::Videos
            | ContextScope::Audio
            | ContextScope::Documents => self
                .category_root_entries()
                .into_iter()
                .map(|(root, _)| root)
                .collect(),
            ContextScope::Win11All => Vec::new(),
            ContextScope::Extension(ext) => resolve_extension_roots(ext),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegistryHive {
    Hkcu,
    Hklm,
}

impl RegistryHive {
    pub fn as_str(self) -> &'static str {
        match self {
            RegistryHive::Hkcu => "hkcu",
            RegistryHive::Hklm => "hklm",
        }
    }

    fn root_key(self) -> RegKey {
        match self {
            RegistryHive::Hkcu => RegKey::predef(HKEY_CURRENT_USER),
            RegistryHive::Hklm => RegKey::predef(HKEY_LOCAL_MACHINE),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    ShellVerb,
    ShellExHandler,
    Win11Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisableReason {
    None,
    ProgrammaticAccessOnly,
    LegacyDisable,
    BlockedHkcu,
    BlockedHklm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextMenuItem {
    pub id: String,
    pub kind: ItemKind,
    pub hive: RegistryHive,
    pub scope_root: String,
    pub key_name: String,
    pub registry_path: String,
    #[serde(default)]
    pub extra_registry_paths: Vec<String>,
    pub title: String,
    pub title_ru: Option<String>,
    pub title_en: Option<String>,
    pub description_ru: String,
    pub description_en: String,
    pub risk: RiskLevel,
    pub enabled: bool,
    pub disable_reason: DisableReason,
    pub is_extended: bool,
    pub is_default_verb: bool,
    pub has_submenu: bool,
    pub is_custom: bool,
    pub position: Option<String>,
    pub requires_elevation: bool,
    pub is_missing_binary: bool,
    pub command: Option<String>,
    pub icon_source: Option<String>,
    pub clsid: Option<String>,
    pub dll_path: Option<String>,
    pub shared_scopes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrphanBlockedEntry {
    pub hive: RegistryHive,
    pub clsid: String,
    pub value_data: String,
    pub requires_elevation: bool,
}

fn normalize_extension(ext: &str) -> String {
    let trimmed = ext.trim().to_ascii_lowercase();
    if trimmed.starts_with('.') {
        trimmed
    } else {
        format!(".{trimmed}")
    }
}

fn resolve_extension_roots(ext: &str) -> Vec<String> {
    let norm = normalize_extension(ext);
    let body = norm.strip_prefix('.').unwrap_or("");
    if body.is_empty()
        || body.len() > 32
        || !body
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+'))
    {
        return Vec::new();
    }
    let mut roots = vec![norm.clone()];
    let mut seen = HashSet::new();
    seen.insert(norm.to_ascii_lowercase());

    let mut push_unique = |candidate: String| {
        let trimmed = candidate.trim().to_string();
        if !trimmed.is_empty() && seen.insert(trimmed.to_ascii_lowercase()) {
            roots.push(trimmed);
        }
    };

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let user_choice_latest_path = format!(
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\{norm}\UserChoiceLatest\ProgId"
    );
    if let Ok(ucl) = hkcu.open_subkey_with_flags(&user_choice_latest_path, KEY_READ) {
        if let Ok(prog_id) = ucl.get_value::<String, _>("ProgId") {
            push_unique(prog_id);
        }
    }

    let user_choice_path = format!(
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\{norm}\UserChoice"
    );
    if let Ok(uc) = hkcu.open_subkey_with_flags(&user_choice_path, KEY_READ) {
        if let Ok(prog_id) = uc.get_value::<String, _>("ProgId") {
            push_unique(prog_id);
        }
    }

    let mut perceived_type: Option<String> = None;
    for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
        let ext_path = format!(r"Software\Classes\{norm}");
        if let Ok(key) = hive.root_key().open_subkey_with_flags(&ext_path, KEY_READ) {
            if let Ok(prog_id) = key.get_value::<String, _>("") {
                push_unique(prog_id);
            }
            if perceived_type.is_none() {
                if let Ok(pt) = key.get_value::<String, _>("PerceivedType") {
                    let clean = pt.trim().to_string();
                    if !clean.is_empty() {
                        perceived_type = Some(clean);
                    }
                }
            }
        }
    }

    push_unique(format!(r"SystemFileAssociations\{norm}"));
    if let Some(pt) = perceived_type {
        push_unique(format!(r"SystemFileAssociations\{pt}"));
    }

    roots
}

fn read_blocked_set(hive: RegistryHive) -> HashSet<String> {
    let mut set = HashSet::new();
    if let Ok(key) = hive.root_key().open_subkey_with_flags(BLOCKED_SUBKEY, KEY_READ) {
        for value in key.enum_values().flatten() {
            let norm = value.0.trim().to_ascii_uppercase();
            if is_clsid(&norm) {
                set.insert(norm);
            }
        }
    }
    set
}

fn is_clsid(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() != 38 || bytes[0] != b'{' || bytes[37] != b'}' {
        return false;
    }
    for (i, &b) in bytes[1..37].iter().enumerate() {
        if matches!(i, 8 | 13 | 18 | 23) {
            if b != b'-' {
                return false;
            }
        } else if !b.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

fn is_clsid_registered(clsid: &str) -> bool {
    let clsid_path = format!(r"Software\Classes\CLSID\{clsid}");
    let wow64_path = format!(r"Software\Classes\WOW6432Node\CLSID\{clsid}");
    let packaged_path = format!(r"Software\Classes\PackagedCom\ClassIndex\{clsid}");
    for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
        let root = hive.root_key();
        if root.open_subkey_with_flags(&clsid_path, KEY_READ).is_ok()
            || root.open_subkey_with_flags(&wow64_path, KEY_READ).is_ok()
            || root.open_subkey_with_flags(&packaged_path, KEY_READ).is_ok()
        {
            return true;
        }
    }
    false
}

pub fn scan_orphaned_blocked_clsids() -> Vec<OrphanBlockedEntry> {
    let mut orphans = Vec::new();
    for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
        let Ok(key) = hive.root_key().open_subkey_with_flags(BLOCKED_SUBKEY, KEY_READ) else {
            continue;
        };
        for (name, _) in key.enum_values().flatten() {
            if !is_clsid(&name) {
                continue;
            }
            let norm = name.to_ascii_uppercase();
            if is_clsid_registered(&norm) {
                continue;
            }
            let value_data = key
                .get_value::<String, _>(&name)
                .unwrap_or_default()
                .trim()
                .to_string();
            orphans.push(OrphanBlockedEntry {
                hive,
                clsid: name,
                value_data,
                requires_elevation: hive == RegistryHive::Hklm,
            });
        }
    }
    orphans.sort_by(|a, b| {
        a.hive
            .as_str()
            .cmp(b.hive.as_str())
            .then_with(|| a.clsid.to_ascii_uppercase().cmp(&b.clsid.to_ascii_uppercase()))
    });
    orphans
}

fn clean_menu_title(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '&' {
            if chars.peek() == Some(&'&') {
                out.push('&');
                chars.next();
            }
        } else {
            out.push(c);
        }
    }
    out.trim().to_string()
}

fn shared_scopes_for_root(scope_root: &str) -> Vec<String> {
    match scope_root.to_ascii_lowercase().as_str() {
        "allfilesystemobjects" => vec![
            "all_files".to_string(),
            "directory".to_string(),
            "drive".to_string(),
        ],
        "folder" => vec!["directory".to_string(), "drive".to_string()],
        r"directory\background" => vec![
            "directory_background".to_string(),
            "desktop_background".to_string(),
        ],
        _ => Vec::new(),
    }
}

fn extract_exe_from_command(cmd: &str) -> Option<String> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(rest) = trimmed.strip_prefix('"') {
        let candidate = rest.split('"').next().unwrap_or("").trim();
        if candidate.is_empty() {
            return None;
        }
        let expanded = expand_env_vars(candidate);
        let clean = expanded.trim();
        if clean.is_empty() || clean.starts_with('%') {
            return None;
        }
        return Some(clean.to_string());
    }

    let expanded = expand_env_vars(trimmed);
    let clean = expanded.trim();
    if clean.is_empty() || clean.starts_with('%') {
        return None;
    }

    for (idx, ch) in clean.char_indices() {
        if ch.is_ascii_whitespace() {
            let candidate = clean[..idx].trim();
            if !candidate.is_empty() && binary_exists(candidate) {
                return Some(candidate.to_string());
            }
        }
    }

    if binary_exists(clean) {
        return Some(clean.to_string());
    }

    let first = clean.split_whitespace().next().unwrap_or("").trim();
    if first.is_empty() || first.starts_with('%') {
        None
    } else {
        Some(first.to_string())
    }
}

fn command_executable_missing(cmd: &str) -> bool {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return false;
    }

    if let Some(rest) = trimmed.strip_prefix('"') {
        let exe = rest.split('"').next().unwrap_or("").trim();
        if exe.is_empty() {
            return false;
        }
        return !binary_exists(exe);
    }

    let expanded = expand_env_vars(trimmed);
    let clean = expanded.trim();
    if clean.is_empty() || clean.starts_with('%') || clean.starts_with(r"\\") {
        return false;
    }

    for (idx, ch) in clean.char_indices() {
        if ch.is_ascii_whitespace() {
            let candidate = clean[..idx].trim();
            if !candidate.is_empty() && binary_exists(candidate) {
                return false;
            }
        }
    }

    !binary_exists(clean)
}

fn is_windows_binary(path: Option<&str>) -> bool {
    let Some(p) = path else {
        return false;
    };
    let lower = p.to_ascii_lowercase();
    lower.contains(r"\windows\")
        || lower.contains(r"\windows defender\")
        || lower.contains("%systemroot%")
        || lower.contains("%windir%")
}

fn system_clsid_fallback_icon(clsid: &str) -> Option<&'static str> {
    match clsid.to_ascii_uppercase().as_str() {
        "{09799AFB-AD67-11D1-ABCD-00C04FC30936}" => Some(r"%SystemRoot%\System32\imageres.dll,-15"),
        "{7BA4C740-9E81-11CF-99D3-00AA004AE837}" => Some(r"%SystemRoot%\System32\imageres.dll,-185"),
        "{596AB062-B4D2-4215-9F74-E9109B0A8153}" => Some(r"%SystemRoot%\System32\shell32.dll,-238"),
        "{F81E9010-6EA4-11CE-A7FF-00AA003CA9F6}"
        | "{E2BF9676-5F8F-435C-97EB-11607A5BEDF7}" => Some(r"%SystemRoot%\System32\shell32.dll,-275"),
        "{90AA3A4E-1CBA-4233-B8BB-535773D48449}"
        | "{A2A9545D-A0C2-42B4-9708-A0B2BADD77C8}" => Some(r"%SystemRoot%\System32\shell32.dll,-44"),
        "{474C98EE-CF3D-41F5-80E3-4AAB0AB04301}" => Some(r"%SystemRoot%\System32\shell32.dll,-238"),
        "{09A47860-11B0-4DA5-AFA5-26D86198A780}" => Some(r"%SystemRoot%\System32\imageres.dll,-102"),
        "{59099400-57FF-11CE-BD94-0020AF85B590}" => Some(r"%SystemRoot%\System32\imageres.dll,-32"),
        "{A470F8CF-A1E8-4F65-8335-227475AA5C46}" => Some(r"%SystemRoot%\System32\shell32.dll,-48"),
        _ => None,
    }
}

fn system_verb_fallback_icon(verb_lower: &str) -> Option<&'static str> {
    match verb_lower {
        "print" | "windows.print" => Some(r"%SystemRoot%\System32\imageres.dll,-51"),
        "find" => Some(r"%SystemRoot%\System32\imageres.dll,-177"),
        "properties" => Some(r"%SystemRoot%\System32\imageres.dll,-114"),
        "windows.modernshare" => Some(r"%SystemRoot%\System32\shell32.dll,-275"),
        "setdesktopwallpaper" | "windows.rotate90" | "windows.rotate270" => {
            Some(r"%SystemRoot%\System32\imageres.dll,-72")
        }
        "pintohome" | "pintostartscreen" => Some(r"%SystemRoot%\System32\shell32.dll,-51380"),
        "copyaspath" => Some(r"%SystemRoot%\System32\imageres.dll,-5302"),
        "format" | "eject" | "mount" => Some(r"%SystemRoot%\System32\imageres.dll,-32"),
        "playto" => Some(r"%SystemRoot%\System32\imageres.dll,-108"),
        _ => None,
    }
}

fn normalize_alnum(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn is_generic_parent_dir(dir: &Path) -> bool {
    if dir.parent().is_none() {
        return true;
    }
    let Some(name) = dir.file_name().and_then(|s| s.to_str()) else {
        return true;
    };
    matches!(
        name.to_ascii_lowercase().as_str(),
        "program files"
            | "program files (x86)"
            | "common files"
            | "windows"
            | "system32"
            | "syswow64"
            | "appdata"
            | "local"
            | "roaming"
            | "programdata"
            | "users"
    )
}

fn is_excluded_sibling_exe(stem_lower: &str) -> bool {
    const EXCLUDED: &[&str] = &[
        "unins",
        "uninstall",
        "update",
        "crash",
        "elevat",
        "setup",
        "redist",
        "helper",
        "daemon",
        "service",
        "report",
        "bug",
    ];
    EXCLUDED.iter().any(|p| stem_lower.contains(p))
}

fn pick_exe_in_dir(dir: &Path, dll_norm: &str) -> Option<String> {
    let entries = fs::read_dir(dir).ok()?;
    let dir_norm = dir
        .file_name()
        .and_then(|s| s.to_str())
        .map(normalize_alnum)
        .unwrap_or_default();

    let mut best: Option<(i32, u64, PathBuf)> = None;

    for entry in entries.flatten() {
        let path = entry.path();
        let Some(ext) = path.extension().and_then(|s| s.to_str()) else {
            continue;
        };
        if !ext.eq_ignore_ascii_case("exe") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let stem_lower = stem.to_ascii_lowercase();
        if is_excluded_sibling_exe(&stem_lower) {
            continue;
        }

        let exe_norm = normalize_alnum(stem);
        let mut score = 0i32;

        if !dir_norm.is_empty() {
            if exe_norm == dir_norm {
                score += 1000;
            } else if exe_norm.starts_with(&dir_norm)
                || (exe_norm.len() >= 3 && dir_norm.starts_with(&exe_norm))
            {
                score += 400;
            }
        }

        if dll_norm.len() >= 2 && exe_norm.starts_with(&dll_norm[..2]) {
            score += 250;
        }

        if stem_lower.ends_with("fm")
            || stem_lower.ends_with("gui")
            || stem_lower.ends_with("ui")
        {
            score += 150;
        }

        if stem_lower.ends_with("cli")
            || stem_lower.ends_with("cmd")
            || stem_lower.ends_with("console")
        {
            score -= 200;
        }

        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        let replace = match &best {
            None => true,
            Some((best_score, best_size, _)) => {
                score > *best_score || (score == *best_score && size > *best_size)
            }
        };
        if replace {
            best = Some((score, size, path));
        }
    }

    best.map(|(_, _, p)| p.to_string_lossy().into_owned())
}

fn find_sibling_exe(dll_path: &str) -> Option<String> {
    if is_windows_binary(Some(dll_path)) {
        return None;
    }
    let path = Path::new(dll_path);
    let dir = path.parent()?;
    if is_generic_parent_dir(dir) {
        return None;
    }

    let dll_norm = path
        .file_stem()
        .and_then(|s| s.to_str())
        .map(normalize_alnum)
        .unwrap_or_default();

    if let Some(found) = pick_exe_in_dir(dir, &dll_norm) {
        return Some(found);
    }

    if let Some(parent) = dir.parent() {
        if !is_generic_parent_dir(parent) {
            if let Some(found) = pick_exe_in_dir(parent, &dll_norm) {
                return Some(found);
            }
        }
    }

    None
}

fn lookup_clsid_metadata(clsid: &str) -> (Option<String>, Option<String>, Option<String>, bool) {
    let mut friendly: Option<String> = None;
    let mut dll: Option<String> = None;
    let mut default_icon: Option<String> = None;
    let mut found_key = false;

    for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
        let path = format!(r"Software\Classes\CLSID\{clsid}");
        if let Ok(key) = hive.root_key().open_subkey_with_flags(&path, KEY_READ) {
            found_key = true;
            if friendly.is_none() {
                if let Ok(val) = key.get_value::<String, _>("") {
                    let resolved = clean_menu_title(&resolve_mui_string(&val));
                    if !resolved.is_empty() && !is_clsid(&resolved) {
                        friendly = Some(resolved);
                    }
                }
            }
            if dll.is_none() {
                if let Ok(inproc) = key.open_subkey_with_flags("InprocServer32", KEY_READ) {
                    if let Ok(raw_dll) = inproc.get_value::<String, _>("") {
                        let expanded = expand_env_vars(raw_dll.trim().trim_matches('"'));
                        if !expanded.is_empty() {
                            dll = Some(expanded);
                        }
                    }
                }
            }
            if default_icon.is_none() {
                if let Ok(icon_key) = key.open_subkey_with_flags("DefaultIcon", KEY_READ) {
                    if let Ok(raw_icon) = icon_key.get_value::<String, _>("") {
                        let expanded = expand_env_vars(raw_icon.trim());
                        if !expanded.is_empty() {
                            default_icon = Some(expanded);
                        }
                    }
                }
            }
        }
    }

    if !found_key {
        let pkg_path = format!(r"Software\Classes\PackagedCom\ClassIndex\{clsid}");
        for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
            if hive
                .root_key()
                .open_subkey_with_flags(&pkg_path, KEY_READ)
                .is_ok()
            {
                found_key = true;
                break;
            }
        }
    }

    (friendly, dll, default_icon, found_key)
}

fn resolve_shellex_icon(
    clsid: &str,
    default_icon: Option<String>,
    dll_path: Option<&str>,
) -> Option<String> {
    if let Some(icon) = default_icon {
        return Some(icon);
    }
    if let Some(sys_icon) = system_clsid_fallback_icon(clsid) {
        return Some(expand_env_vars(sys_icon));
    }
    if let Some(dll) = dll_path {
        if let Some(exe) = find_sibling_exe(dll) {
            return Some(exe);
        }
        return Some(dll.to_string());
    }
    None
}

fn collect_clsid_handlers_for_root(
    scope_id: &str,
    root: &str,
    map: &mut HashMap<String, BTreeSet<String>>,
) {
    for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
        let handlers_path = format!(r"Software\Classes\{root}\shellex\ContextMenuHandlers");
        let Ok(handlers_key) = hive
            .root_key()
            .open_subkey_with_flags(&handlers_path, KEY_READ)
        else {
            continue;
        };
        for name in handlers_key.enum_keys().flatten() {
            let Ok(sub) = handlers_key.open_subkey_with_flags(&name, KEY_READ) else {
                continue;
            };
            let clsid = if is_clsid(name.trim()) {
                name.trim().to_ascii_uppercase()
            } else {
                match sub.get_value::<String, _>("") {
                    Ok(v) if is_clsid(v.trim()) => v.trim().to_ascii_uppercase(),
                    _ => continue,
                }
            };
            map.entry(clsid).or_default().insert(scope_id.to_string());
        }
    }
}

fn collect_clsid_scope_map() -> HashMap<String, BTreeSet<String>> {
    let mut map: HashMap<String, BTreeSet<String>> = HashMap::new();
    for scope in ContextScope::base_scopes() {
        let scope_id = scope.id();
        for root in scope.registry_roots() {
            collect_clsid_handlers_for_root(&scope_id, &root, &mut map);
        }
    }
    for (scope_id, root) in [
        ("images", r"SystemFileAssociations\image"),
        ("videos", r"SystemFileAssociations\video"),
        ("audio", r"SystemFileAssociations\audio"),
        ("documents", r"SystemFileAssociations\document"),
    ] {
        collect_clsid_handlers_for_root(scope_id, root, &mut map);
    }
    map
}

fn scan_shell_verbs(hive: RegistryHive, scope_root: &str, items: &mut Vec<ContextMenuItem>) {
    let shell_path = format!(r"Software\Classes\{scope_root}\shell");
    let Ok(shell_key) = hive.root_key().open_subkey_with_flags(&shell_path, KEY_READ) else {
        return;
    };

    let default_verb = shell_key
        .get_value::<String, _>("")
        .ok()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty());

    for verb_name in shell_key.enum_keys().flatten() {
        let Ok(verb_key) = shell_key.open_subkey_with_flags(&verb_name, KEY_READ) else {
            continue;
        };

        let command_key = verb_key.open_subkey_with_flags("command", KEY_READ).ok();

        let command_raw = command_key
            .as_ref()
            .and_then(|c| c.get_value::<String, _>("").ok())
            .map(|s| expand_env_vars(&s))
            .filter(|s| !s.trim().is_empty());

        let explorer_cmd_raw = verb_key
            .get_value::<String, _>("ExplorerCommandHandler")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let delegate_raw = verb_key
            .get_value::<String, _>("DelegateExecute")
            .ok()
            .or_else(|| {
                command_key
                    .as_ref()
                    .and_then(|c| c.get_value::<String, _>("DelegateExecute").ok())
            })
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let has_handler = explorer_cmd_raw.is_some() || delegate_raw.is_some();

        let has_submenu = verb_key.get_raw_value("SubCommands").is_ok()
            || verb_key.get_raw_value("ExtendedSubCommandsKey").is_ok()
            || verb_key.open_subkey_with_flags("shell", KEY_READ).is_ok();

        if command_raw.is_none() && !has_handler && !has_submenu {
            continue;
        }

        let handler_clsid = explorer_cmd_raw
            .as_deref()
            .or(delegate_raw.as_deref())
            .filter(|s| is_clsid(s))
            .map(|s| s.to_ascii_uppercase());

        let (_, handler_dll, handler_icon, handler_clsid_found) = match handler_clsid.as_deref() {
            Some(cid) => lookup_clsid_metadata(cid),
            None => (None, None, None, false),
        };

        let raw_title = verb_key
            .get_value::<String, _>("MUIVerb")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                verb_key
                    .get_value::<String, _>("")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
            })
            .unwrap_or_else(|| verb_name.clone());

        let title = {
            let resolved = clean_menu_title(&resolve_mui_string(&raw_title));
            if resolved.is_empty() {
                verb_name.clone()
            } else {
                resolved
            }
        };

        let verb_lower = verb_name.to_ascii_lowercase();
        let icon_source = verb_key
            .get_value::<String, _>("Icon")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(|s| expand_env_vars(s.trim()))
            .or_else(|| command_raw.as_deref().and_then(extract_exe_from_command))
            .or(handler_icon)
            .or_else(|| system_verb_fallback_icon(&verb_lower).map(expand_env_vars))
            .or_else(|| {
                handler_clsid
                    .as_deref()
                    .and_then(|cid| resolve_shellex_icon(cid, None, handler_dll.as_deref()))
            });

        let has_prog_only = verb_key.get_raw_value("ProgrammaticAccessOnly").is_ok();
        let has_legacy_disable = verb_key.get_raw_value("LegacyDisable").is_ok();
        let is_extended = verb_key.get_raw_value("Extended").is_ok();
        let is_custom = hive == RegistryHive::Hkcu
            && verb_lower.starts_with("shelltunej_")
            && verb_key
                .get_value::<String, _>("ShellTuneJManaged")
                .ok()
                .map(|s| s.trim() == "1")
                .unwrap_or(false);
        let position = verb_key
            .get_value::<String, _>("Position")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| s.eq_ignore_ascii_case("top") || s.eq_ignore_ascii_case("bottom"));

        let (enabled, disable_reason) = if has_prog_only {
            (false, DisableReason::ProgrammaticAccessOnly)
        } else if has_legacy_disable {
            (false, DisableReason::LegacyDisable)
        } else {
            (true, DisableReason::None)
        };

        let is_default_verb = default_verb.as_deref() == Some(verb_lower.as_str())
            || matches!(verb_lower.as_str(), "open" | "explore");

        let known = lookup_verb(&verb_lower);
        let title_ru = known.and_then(|k| k.title_ru.clone());
        let title_en = known.and_then(|k| k.title_en.clone());

        let (risk, desc_ru, desc_en) = if is_custom {
            (
                RiskLevel::Safe,
                "Пользовательский пункт ShellTuneJ (HKCU). Можно редактировать, скрывать или удалить."
                    .to_string(),
                "Custom ShellTuneJ menu item (HKCU). Safe to edit, hide, or delete.".to_string(),
            )
        } else if let Some(k) = known {
            (k.risk, k.desc_ru.clone(), k.desc_en.clone())
        } else if is_default_verb {
            (
                RiskLevel::Critical,
                "Действие по умолчанию для этого типа объектов. Отключение может сломать двойной клик.".to_string(),
                "Default action for this object type. Disabling may break double-click.".to_string(),
            )
        } else if is_windows_binary(command_raw.as_deref())
            || is_windows_binary(icon_source.as_deref())
            || is_windows_binary(handler_dll.as_deref())
        {
            (
                RiskLevel::Caution,
                "Встроенная команда Windows. Отключение скроет пункт из меню, не удаляя его.".to_string(),
                "Built-in Windows command. Disabling hides it from the menu without deleting it.".to_string(),
            )
        } else {
            (
                RiskLevel::Safe,
                "Сторонний пункт меню. Можно безопасно скрыть и вернуть обратно.".to_string(),
                "Third-party menu item. Safe to hide and restore anytime.".to_string(),
            )
        };

        let is_missing_binary = match command_raw.as_deref() {
            Some(cmd) => command_executable_missing(cmd),
            None => match handler_dll.as_deref() {
                Some(dll) => !binary_exists(dll),
                None => handler_clsid.is_some() && !handler_clsid_found,
            },
        };

        let registry_path = format!(r"{}\{verb_name}", shell_path);
        items.push(ContextMenuItem {
            id: format!("shell:{}:{}:{}", hive.as_str(), scope_root, verb_name),
            kind: ItemKind::ShellVerb,
            hive,
            scope_root: scope_root.to_string(),
            key_name: verb_name,
            registry_path,
            extra_registry_paths: Vec::new(),
            title,
            title_ru,
            title_en,
            description_ru: desc_ru,
            description_en: desc_en,
            risk,
            enabled,
            disable_reason,
            is_extended,
            is_default_verb,
            has_submenu,
            is_custom,
            position,
            requires_elevation: hive == RegistryHive::Hklm,
            is_missing_binary,
            command: command_raw,
            icon_source,
            clsid: handler_clsid,
            dll_path: handler_dll,
            shared_scopes: shared_scopes_for_root(scope_root),
        });
    }
}

fn scan_shellex_handlers(
    hive: RegistryHive,
    scope_root: &str,
    blocked_hkcu: &HashSet<String>,
    blocked_hklm: &HashSet<String>,
    clsid_scopes: &HashMap<String, BTreeSet<String>>,
    seen_clsids: &mut HashSet<String>,
    items: &mut Vec<ContextMenuItem>,
) {
    let handlers_path = format!(r"Software\Classes\{scope_root}\shellex\ContextMenuHandlers");
    let Ok(handlers_key) = hive
        .root_key()
        .open_subkey_with_flags(&handlers_path, KEY_READ)
    else {
        return;
    };

    for handler_name in handlers_key.enum_keys().flatten() {
        let Ok(sub) = handlers_key.open_subkey_with_flags(&handler_name, KEY_READ) else {
            continue;
        };

        let clsid = if is_clsid(handler_name.trim()) {
            handler_name.trim().to_ascii_uppercase()
        } else {
            match sub.get_value::<String, _>("") {
                Ok(v) if is_clsid(v.trim()) => v.trim().to_ascii_uppercase(),
                _ => continue,
            }
        };

        if !seen_clsids.insert(clsid.clone()) {
            continue;
        }

        let (friendly_name, dll_path, default_icon, clsid_found) = lookup_clsid_metadata(&clsid);
        let is_missing_binary = match dll_path.as_deref() {
            Some(dll) => !binary_exists(dll),
            None => !clsid_found,
        };
        let known = lookup_clsid(&clsid);

        let title_ru = known.and_then(|k| k.title_ru.clone());
        let title_en = known.and_then(|k| k.title_en.clone());
        let title = friendly_name
            .or_else(|| title_en.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| handler_name.clone());

        let (enabled, disable_reason) = if blocked_hklm.contains(&clsid) {
            (false, DisableReason::BlockedHklm)
        } else if blocked_hkcu.contains(&clsid) {
            (false, DisableReason::BlockedHkcu)
        } else {
            (true, DisableReason::None)
        };

        let (risk, desc_ru, desc_en) = if let Some(k) = known {
            (k.risk, k.desc_ru.clone(), k.desc_en.clone())
        } else if is_windows_binary(dll_path.as_deref()) {
            (
                RiskLevel::Caution,
                "Системное COM-расширение Windows. Блокируется безопасно через Shell Extensions\\Blocked.".to_string(),
                "System Windows COM handler. Safely blocked via Shell Extensions\\Blocked.".to_string(),
            )
        } else {
            (
                RiskLevel::Safe,
                "Стороннее COM-расширение. Безопасно отключается без прав администратора (HKCU).".to_string(),
                "Third-party COM extension. Safely disabled without admin rights (HKCU).".to_string(),
            )
        };

        let shared_scopes = clsid_scopes
            .get(&clsid)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default();

        let icon_source = resolve_shellex_icon(&clsid, default_icon, dll_path.as_deref());
        let requires_elevation = disable_reason == DisableReason::BlockedHklm;
        let registry_path = format!(r"{}\{handler_name}", handlers_path);

        items.push(ContextMenuItem {
            id: format!("shellex:{}:{}:{}", hive.as_str(), scope_root, handler_name),
            kind: ItemKind::ShellExHandler,
            hive,
            scope_root: scope_root.to_string(),
            key_name: handler_name,
            registry_path,
            extra_registry_paths: Vec::new(),
            title,
            title_ru,
            title_en,
            description_ru: desc_ru,
            description_en: desc_en,
            risk,
            enabled,
            disable_reason,
            is_extended: false,
            is_default_verb: false,
            has_submenu: false,
            is_custom: false,
            position: None,
            requires_elevation,
            is_missing_binary,
            command: None,
            icon_source,
            clsid: Some(clsid),
            dll_path,
            shared_scopes,
        });
    }
}

fn scan_win11_items(
    scope_id: &str,
    blocked_hkcu: &HashSet<String>,
    blocked_hklm: &HashSet<String>,
    items: &mut Vec<ContextMenuItem>,
) {
    for entry in scan_win11_context_menus() {
        if !entry_matches_scope(&entry, scope_id) {
            continue;
        }

        let (enabled, disable_reason) = if blocked_hklm.contains(&entry.clsid) {
            (false, DisableReason::BlockedHklm)
        } else if blocked_hkcu.contains(&entry.clsid) {
            (false, DisableReason::BlockedHkcu)
        } else {
            (true, DisableReason::None)
        };

        let meta = lookup_win11_meta(&entry.clsid);
        let title_ru = meta.map(|m| m.title_ru.to_string());
        let title_en = meta.map(|m| m.title_en.to_string());
        let title = title_en
            .clone()
            .unwrap_or_else(|| entry.package_display_name.clone());

        let (risk, desc_ru, desc_en) = if let Some(m) = meta {
            (m.risk, m.desc_ru.to_string(), m.desc_en.to_string())
        } else if entry.is_windows_package {
            (
                RiskLevel::Caution,
                "Встроенная команда современного меню Windows 11. Безопасно скрывается через HKCU\\...\\Blocked.".to_string(),
                "Built-in Windows 11 modern context menu command. Safely hidden via HKCU\\...\\Blocked.".to_string(),
            )
        } else {
            (
                RiskLevel::Safe,
                "Команда MSIX-приложения в современном меню Windows 11. Безопасно скрывается без прав администратора (HKCU).".to_string(),
                "MSIX app command in Windows 11 modern context menu. Safely hidden without admin rights (HKCU).".to_string(),
            )
        };

        let icon_source = entry
            .logo_path
            .clone()
            .or_else(|| entry.exe_path.clone())
            .or_else(|| entry.dll_path.clone());
        let shared_scopes = summarize_win11_scopes(&entry.item_types);
        let registry_path = format!(
            r"Software\Classes\PackagedCom\Package\{}\Class\{}",
            entry.package_full_name, entry.clsid
        );

        items.push(ContextMenuItem {
            id: format!("win11:{}:{}", entry.clsid, entry.verb_id),
            kind: ItemKind::Win11Command,
            hive: RegistryHive::Hkcu,
            scope_root: "Win11/MSIX".to_string(),
            key_name: entry.verb_id,
            registry_path,
            extra_registry_paths: Vec::new(),
            title,
            title_ru,
            title_en,
            description_ru: desc_ru,
            description_en: desc_en,
            risk,
            enabled,
            disable_reason,
            is_extended: false,
            is_default_verb: false,
            has_submenu: false,
            is_custom: false,
            position: None,
            requires_elevation: disable_reason == DisableReason::BlockedHklm,
            is_missing_binary: false,
            command: entry.exe_path,
            icon_source,
            clsid: Some(entry.clsid),
            dll_path: entry.dll_path,
            shared_scopes,
        });
    }
}

fn format_category_origins(origins: &BTreeSet<String>) -> Vec<String> {
    let mut named = Vec::new();
    let mut exts = Vec::new();
    for origin in origins {
        if origin.starts_with('.') {
            exts.push(origin.clone());
        } else {
            named.push(origin.clone());
        }
    }
    if !exts.is_empty() {
        if exts.len() <= 3 {
            named.extend(exts);
        } else {
            let preview = exts[..2].join(", ");
            named.push(format!("{preview} (+{})", exts.len() - 2));
        }
    }
    named
}

fn verb_merge_signature(item: &ContextMenuItem) -> Option<(RegistryHive, String, String)> {
    if item.is_custom || item.kind != ItemKind::ShellVerb {
        return None;
    }
    let verb_lower = item.key_name.to_ascii_lowercase();
    let target_id = if let Some(clsid) = item.clsid.as_deref() {
        format!("clsid:{}", clsid.to_ascii_lowercase())
    } else if let Some(cmd) = item.command.as_deref() {
        let exe_lower = extract_exe_from_command(cmd)
            .unwrap_or_else(|| cmd.trim().to_string())
            .to_ascii_lowercase();
        let is_generic_host = exe_lower.ends_with("rundll32.exe")
            || exe_lower.ends_with("cmd.exe")
            || exe_lower.ends_with("powershell.exe")
            || exe_lower.ends_with("wscript.exe")
            || exe_lower.ends_with("cscript.exe");
        if is_generic_host {
            format!("cmd:{}", cmd.trim().to_ascii_lowercase())
        } else {
            format!("exe:{exe_lower}")
        }
    } else if item.has_submenu {
        format!("submenu:{}", item.title.to_ascii_lowercase())
    } else {
        return None;
    };
    Some((item.hive, verb_lower, target_id))
}

fn merge_category_verbs(
    scope_id: &str,
    raw_verbs: Vec<(ContextMenuItem, BTreeSet<String>)>,
) -> Vec<ContextMenuItem> {
    let mut merged: Vec<(ContextMenuItem, BTreeSet<String>)> = Vec::new();
    let mut index_by_sig: HashMap<(RegistryHive, String, String), usize> = HashMap::new();

    for (item, origins) in raw_verbs {
        if let Some(sig) = verb_merge_signature(&item) {
            if let Some(&idx) = index_by_sig.get(&sig) {
                let (ref mut existing, ref mut existing_origins) = merged[idx];
                let already_present = existing
                    .registry_path
                    .eq_ignore_ascii_case(&item.registry_path)
                    || existing
                        .extra_registry_paths
                        .iter()
                        .any(|p| p.eq_ignore_ascii_case(&item.registry_path));
                if !already_present {
                    existing.extra_registry_paths.push(item.registry_path);
                }
                existing_origins.extend(origins);
                if item.enabled {
                    existing.enabled = true;
                    existing.disable_reason = DisableReason::None;
                }
                if !item.is_missing_binary {
                    existing.is_missing_binary = false;
                }
                if !item.is_extended {
                    existing.is_extended = false;
                }
                if existing.icon_source.is_none() {
                    existing.icon_source = item.icon_source;
                }
                continue;
            }
            let idx = merged.len();
            merged.push((item, origins));
            index_by_sig.insert(sig, idx);
        } else {
            merged.push((item, origins));
        }
    }

    merged
        .into_iter()
        .map(|(mut item, origins)| {
            if !item.extra_registry_paths.is_empty() {
                item.id = format!(
                    "shell_cat:{}:{}:{}:{}",
                    scope_id,
                    item.hive.as_str(),
                    item.scope_root,
                    item.key_name
                );
            }
            for tag in format_category_origins(&origins) {
                if !item
                    .shared_scopes
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(&tag))
                {
                    item.shared_scopes.push(tag);
                }
            }
            item
        })
        .collect()
}

pub fn scan_context_menu(scope: &ContextScope) -> Vec<ContextMenuItem> {
    let blocked_hkcu = read_blocked_set(RegistryHive::Hkcu);
    let blocked_hklm = read_blocked_set(RegistryHive::Hklm);

    let mut items = Vec::new();
    let clsid_scopes = collect_clsid_scope_map();
    let mut seen_shellex_clsids = HashSet::new();

    if scope.category_definition().is_some() {
        let mut raw_verbs: Vec<(ContextMenuItem, BTreeSet<String>)> = Vec::new();
        for (root, origins) in scope.category_root_entries() {
            for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
                let mut found_verbs = Vec::new();
                scan_shell_verbs(hive, &root, &mut found_verbs);
                for verb in found_verbs {
                    raw_verbs.push((verb, origins.clone()));
                }

                let before_len = items.len();
                scan_shellex_handlers(
                    hive,
                    &root,
                    &blocked_hkcu,
                    &blocked_hklm,
                    &clsid_scopes,
                    &mut seen_shellex_clsids,
                    &mut items,
                );
                for added in &mut items[before_len..] {
                    if added.shared_scopes.is_empty() {
                        added.shared_scopes = format_category_origins(&origins);
                    }
                }
            }
        }
        items.extend(merge_category_verbs(&scope.id(), raw_verbs));
    } else {
        let roots = scope.registry_roots();
        if !roots.is_empty() {
            for root in roots {
                for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
                    scan_shell_verbs(hive, &root, &mut items);
                    scan_shellex_handlers(
                        hive,
                        &root,
                        &blocked_hkcu,
                        &blocked_hklm,
                        &clsid_scopes,
                        &mut seen_shellex_clsids,
                        &mut items,
                    );
                }
            }
        }
    }

    scan_win11_items(&scope.id(), &blocked_hkcu, &blocked_hklm, &mut items);

    items.sort_by(|a, b| {
        let risk_rank = |r: RiskLevel| match r {
            RiskLevel::Safe => 0,
            RiskLevel::Caution => 1,
            RiskLevel::Critical => 2,
        };
        b.is_custom
            .cmp(&a.is_custom)
            .then_with(|| risk_rank(a.risk).cmp(&risk_rank(b.risk)))
            .then_with(|| a.title.to_ascii_lowercase().cmp(&b.title.to_ascii_lowercase()))
    });

    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_mnemonics() {
        assert_eq!(clean_menu_title("&Open with Code"), "Open with Code");
        assert_eq!(clean_menu_title("Copy && Paste"), "Copy & Paste");
    }

    #[test]
    fn includes_inherited_registry_roots() {
        assert!(ContextScope::Directory
            .registry_roots()
            .iter()
            .any(|r| r == "AllFilesystemObjects"));
        assert!(ContextScope::Drive
            .registry_roots()
            .iter()
            .any(|r| r == "AllFilesystemObjects"));
        assert!(ContextScope::Drive
            .registry_roots()
            .iter()
            .any(|r| r == "Folder"));
        assert!(ContextScope::DesktopBackground
            .registry_roots()
            .iter()
            .any(|r| r == r"Directory\Background"));
        assert_eq!(ContextScope::parse("recycle_bin"), ContextScope::RecycleBin);
        assert_eq!(
            ContextScope::RecycleBin.registry_roots(),
            vec![RECYCLE_BIN_ROOT.to_string()]
        );
    }

    #[test]
    fn detects_missing_command_executables_without_false_positives() {
        assert!(!command_executable_missing("cmd.exe /c echo ok"));
        assert!(!command_executable_missing("\"%1\" %*"));
        assert!(!command_executable_missing("ms-settings:display"));
        assert!(!command_executable_missing(r"\\server\share\tool.exe %1"));
        assert!(command_executable_missing(
            r#""C:\NonExistent_ShellTuneJ_Dir\lo_clean.exe" "%1""#
        ));
        assert!(command_executable_missing(
            r"C:\NonExistent ShellTuneJ Dir\lo_clean.exe %1"
        ));
    }

    #[test]
    fn picks_gui_sibling_exe_for_com_dll() {
        let base = std::env::temp_dir().join("shelltunej_sibling_exe_test");
        let _ = fs::remove_dir_all(&base);
        let app_dir = base.join("7-Zip");
        fs::create_dir_all(&app_dir).unwrap();
        let dll = app_dir.join("7-zip.dll");
        fs::write(&dll, b"dll").unwrap();
        fs::write(app_dir.join("7z.exe"), vec![0u8; 100]).unwrap();
        fs::write(app_dir.join("7zFM.exe"), vec![0u8; 200]).unwrap();
        fs::write(app_dir.join("Uninstall.exe"), vec![0u8; 500]).unwrap();

        let found = find_sibling_exe(&dll.to_string_lossy()).expect("expected sibling exe");
        assert!(found.ends_with("7zFM.exe"), "got {found}");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn scans_real_all_files_and_directory_bg() {
        let files = scan_context_menu(&ContextScope::AllFiles);
        let bg = scan_context_menu(&ContextScope::DirectoryBackground);
        println!("AllFiles count: {}", files.len());
        for item in files.iter().take(12) {
            println!(
                "  [{:?} | {:?} | {:?}] {} (enabled={}, icon={:?})",
                item.risk, item.kind, item.hive, item.title, item.enabled, item.icon_source
            );
        }
        println!("DirectoryBackground count: {}", bg.len());
        for item in bg.iter().take(8) {
            println!(
                "  [{:?} | {:?} | {:?}] {} (enabled={})",
                item.risk, item.kind, item.hive, item.title, item.enabled
            );
        }
        assert!(!files.is_empty() || !bg.is_empty());
    }

    #[test]
    fn resolves_extension_roots_with_sfa() {
        let roots = ContextScope::Extension("jpg".to_string()).registry_roots();
        println!(".jpg roots: {:?}", roots);
        assert!(roots.iter().any(|r| r == ".jpg"));
        assert!(roots
            .iter()
            .any(|r| r.eq_ignore_ascii_case(r"SystemFileAssociations\.jpg")));
        let items = scan_context_menu(&ContextScope::Extension("jpg".to_string()));
        println!(".jpg items count: {}", items.len());
        for item in items.iter().take(15) {
            println!(
                "  [{:?} | {}] {} -> icon={:?}",
                item.kind, item.scope_root, item.title, item.icon_source
            );
        }
    }

    #[test]
    fn scans_win11_all_scope() {
        assert_eq!(ContextScope::parse("win11_all"), ContextScope::Win11All);
        let items = scan_context_menu(&ContextScope::Win11All);
        println!("Win11All count: {}", items.len());
        for item in &items {
            println!(
                "  [{:?}] {} | enabled={} | icon={:?}",
                item.kind,
                item.title_ru.as_deref().unwrap_or(&item.title),
                item.enabled,
                item.icon_source
            );
        }
        assert!(items.iter().all(|i| i.kind == ItemKind::Win11Command));
    }

    #[test]
    fn scans_orphaned_blocked_clsids_without_false_positives() {
        let orphans = scan_orphaned_blocked_clsids();
        println!("Orphaned Blocked CLSIDs: {}", orphans.len());
        for entry in &orphans {
            println!(
                "  [{:?}] {} (data='{}', uac={})",
                entry.hive, entry.clsid, entry.value_data, entry.requires_elevation
            );
            assert!(is_clsid(&entry.clsid));
            assert!(!is_clsid_registered(&entry.clsid.to_ascii_uppercase()));
        }
    }

    #[test]
    fn validates_clsid_format_and_rejects_traversal_extensions() {
        assert!(is_clsid("{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}"));
        assert!(!is_clsid("{not-a-valid-guid-with-38-characters!}"));
        assert!(resolve_extension_roots(r"..\Directory").is_empty());
        assert!(resolve_extension_roots(".").is_empty());
        assert!(extract_exe_from_command("\"%1\" %*").is_none());
        assert_eq!(
            extract_exe_from_command("cmd.exe /c echo ok").as_deref(),
            Some("cmd.exe")
        );
    }

    #[test]
    fn merges_same_target_category_verbs_and_keeps_distinct_apps_separate() {
        assert_eq!(ContextScope::parse("images"), ContextScope::Images);
        assert_eq!(ContextScope::parse("cat:videos"), ContextScope::Videos);
        assert_eq!(ContextScope::parse("audio"), ContextScope::Audio);
        assert_eq!(ContextScope::parse("documents"), ContextScope::Documents);

        let make_verb =
            |root: &str, key: &str, cmd: Option<&str>, clsid: Option<&str>, enabled: bool| {
                ContextMenuItem {
                    id: format!("shell:hklm:{root}:{key}"),
                    kind: ItemKind::ShellVerb,
                    hive: RegistryHive::Hklm,
                    scope_root: root.to_string(),
                    key_name: key.to_string(),
                    registry_path: format!(r"Software\Classes\{root}\shell\{key}"),
                    extra_registry_paths: Vec::new(),
                    title: key.to_string(),
                    title_ru: None,
                    title_en: None,
                    description_ru: String::new(),
                    description_en: String::new(),
                    risk: RiskLevel::Safe,
                    enabled,
                    disable_reason: if enabled {
                        DisableReason::None
                    } else {
                        DisableReason::ProgrammaticAccessOnly
                    },
                    is_extended: false,
                    is_default_verb: false,
                    has_submenu: false,
                    is_custom: false,
                    position: None,
                    requires_elevation: true,
                    is_missing_binary: false,
                    command: cmd.map(str::to_string),
                    icon_source: None,
                    clsid: clsid.map(str::to_string),
                    dll_path: None,
                    shared_scopes: Vec::new(),
                }
            };

        let merged_images = merge_category_verbs(
            "images",
            vec![
                (
                    make_verb(
                        r"SystemFileAssociations\.jpg",
                        "setdesktopwallpaper",
                        None,
                        Some("{163FCC6C-2B70-4B18-8E38-64331124B049}"),
                        false,
                    ),
                    BTreeSet::from([".jpg".to_string()]),
                ),
                (
                    make_verb(
                        r"SystemFileAssociations\.png",
                        "setdesktopwallpaper",
                        None,
                        Some("{163FCC6C-2B70-4B18-8E38-64331124B049}"),
                        true,
                    ),
                    BTreeSet::from([".png".to_string()]),
                ),
            ],
        );
        assert_eq!(merged_images.len(), 1);
        assert!(merged_images[0].id.starts_with("shell_cat:images:"));
        assert!(merged_images[0].enabled);
        assert_eq!(merged_images[0].extra_registry_paths.len(), 1);
        assert_eq!(
            merged_images[0].shared_scopes,
            vec![".jpg".to_string(), ".png".to_string()]
        );

        let merged_docs = merge_category_verbs(
            "documents",
            vec![
                (
                    make_verb(
                        "Word.Document.12",
                        "New",
                        Some(r#""C:\Office\WINWORD.EXE" /n "%1""#),
                        None,
                        true,
                    ),
                    BTreeSet::from([".docx".to_string()]),
                ),
                (
                    make_verb(
                        "Excel.Sheet.12",
                        "New",
                        Some(r#""C:\Office\EXCEL.EXE" /t "%1""#),
                        None,
                        true,
                    ),
                    BTreeSet::from([".xlsx".to_string()]),
                ),
            ],
        );
        assert_eq!(merged_docs.len(), 2);
        assert!(merged_docs[0].extra_registry_paths.is_empty());
        assert!(merged_docs[1].extra_registry_paths.is_empty());
    }
}