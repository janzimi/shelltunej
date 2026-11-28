use crate::known::{lookup_clsid, lookup_verb, RiskLevel};
use crate::win11::{
    entry_matches_scope, lookup_win11_meta, scan_win11_context_menus, summarize_win11_scopes,
};
use serde::{Deserialize, Serialize};
use shelltune_interop::{expand_env_vars, resolve_mui_string};
use std::collections::{BTreeSet, HashMap, HashSet};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

const BLOCKED_SUBKEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextScope {
    AllFiles,
    Directory,
    DirectoryBackground,
    DesktopBackground,
    Drive,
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
        ]
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim() {
            "all_files" => ContextScope::AllFiles,
            "directory" => ContextScope::Directory,
            "directory_background" => ContextScope::DirectoryBackground,
            "desktop_background" => ContextScope::DesktopBackground,
            "drive" => ContextScope::Drive,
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
            ContextScope::Win11All => "win11_all".to_string(),
            ContextScope::Extension(ext) => format!("ext:{}", normalize_extension(ext)),
        }
    }

    pub fn registry_roots(&self) -> Vec<String> {
        match self {
            ContextScope::AllFiles => vec!["*".to_string(), "AllFilesystemObjects".to_string()],
            ContextScope::Directory => vec!["Directory".to_string(), "Folder".to_string()],
            ContextScope::DirectoryBackground => vec![r"Directory\Background".to_string()],
            ContextScope::DesktopBackground => vec!["DesktopBackground".to_string()],
            ContextScope::Drive => vec!["Drive".to_string()],
            ContextScope::Win11All => Vec::new(),
            ContextScope::Extension(ext) => resolve_extension_roots(ext),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
    pub requires_elevation: bool,
    pub command: Option<String>,
    pub icon_source: Option<String>,
    pub clsid: Option<String>,
    pub dll_path: Option<String>,
    pub shared_scopes: Vec<String>,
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
    let user_choice_path = format!(
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\{norm}\UserChoice"
    );
    if let Ok(uc) = hkcu.open_subkey_with_flags(&user_choice_path, KEY_READ) {
        if let Ok(prog_id) = uc.get_value::<String, _>("ProgId") {
            push_unique(prog_id);
        }
    }

    for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
        let ext_path = format!(r"Software\Classes\{norm}");
        if let Ok(key) = hive.root_key().open_subkey_with_flags(&ext_path, KEY_READ) {
            if let Ok(prog_id) = key.get_value::<String, _>("") {
                push_unique(prog_id);
            }
        }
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
    s.len() == 38 && s.starts_with('{') && s.ends_with('}')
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

fn extract_exe_from_command(cmd: &str) -> Option<String> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        trimmed.split_whitespace().next().unwrap_or("")
    };
    let clean = candidate.trim();
    if clean.is_empty() {
        None
    } else {
        Some(expand_env_vars(clean))
    }
}

fn is_windows_binary(path: Option<&str>) -> bool {
    let Some(p) = path else {
        return false;
    };
    let lower = p.to_ascii_lowercase();
    lower.contains(r"\windows\") || lower.contains("%systemroot%") || lower.contains("%windir%")
}

fn lookup_clsid_metadata(clsid: &str) -> (Option<String>, Option<String>) {
    let mut friendly: Option<String> = None;
    let mut dll: Option<String> = None;

    for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
        let path = format!(r"Software\Classes\CLSID\{clsid}");
        if let Ok(key) = hive.root_key().open_subkey_with_flags(&path, KEY_READ) {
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
        }
    }

    (friendly, dll)
}

fn collect_clsid_scope_map() -> HashMap<String, BTreeSet<String>> {
    let mut map: HashMap<String, BTreeSet<String>> = HashMap::new();
    for scope in ContextScope::base_scopes() {
        let scope_id = scope.id();
        for root in scope.registry_roots() {
            for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
                let handlers_path = format!(r"Software\Classes\{root}\shellex\ContextMenuHandlers");
                let Ok(handlers_key) = hive.root_key().open_subkey_with_flags(&handlers_path, KEY_READ) else {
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
                    map.entry(clsid).or_default().insert(scope_id.clone());
                }
            }
        }
    }
    map
}

fn scan_shell_verbs(
    hive: RegistryHive,
    scope_root: &str,
    items: &mut Vec<ContextMenuItem>,
) {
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

        let command_raw = verb_key
            .open_subkey_with_flags("command", KEY_READ)
            .ok()
            .and_then(|c| c.get_value::<String, _>("").ok())
            .map(|s| expand_env_vars(&s));

        let has_delegate = verb_key
            .open_subkey_with_flags("command", KEY_READ)
            .ok()
            .and_then(|c| c.get_value::<String, _>("DelegateExecute").ok())
            .is_some();

        let has_submenu = verb_key.get_raw_value("SubCommands").is_ok()
            || verb_key.get_raw_value("ExtendedSubCommandsKey").is_ok()
            || verb_key.open_subkey_with_flags("shell", KEY_READ).is_ok();

        if command_raw.is_none() && !has_delegate && !has_submenu {
            continue;
        }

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

        let icon_source = verb_key
            .get_value::<String, _>("Icon")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(|s| expand_env_vars(s.trim()))
            .or_else(|| command_raw.as_deref().and_then(extract_exe_from_command));

        let has_prog_only = verb_key.get_raw_value("ProgrammaticAccessOnly").is_ok();
        let has_legacy_disable = verb_key.get_raw_value("LegacyDisable").is_ok();
        let is_extended = verb_key.get_raw_value("Extended").is_ok();

        let (enabled, disable_reason) = if has_prog_only {
            (false, DisableReason::ProgrammaticAccessOnly)
        } else if has_legacy_disable {
            (false, DisableReason::LegacyDisable)
        } else {
            (true, DisableReason::None)
        };

        let verb_lower = verb_name.to_ascii_lowercase();
        let is_default_verb = default_verb.as_deref() == Some(verb_lower.as_str())
            || matches!(verb_lower.as_str(), "open" | "explore");

        let (risk, desc_ru, desc_en) = if let Some(known) = lookup_verb(&verb_lower) {
            (known.risk, known.desc_ru.clone(), known.desc_en.clone())
        } else if is_default_verb {
            (
                RiskLevel::Critical,
                "Действие по умолчанию для этого типа объектов. Отключение может сломать двойной клик.".to_string(),
                "Default action for this object type. Disabling may break double-click.".to_string(),
            )
        } else if is_windows_binary(command_raw.as_deref()) || is_windows_binary(icon_source.as_deref()) {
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

        let registry_path = format!(r"{}\{verb_name}", shell_path);
        items.push(ContextMenuItem {
            id: format!("shell:{}:{}:{}", hive.as_str(), scope_root, verb_name),
            kind: ItemKind::ShellVerb,
            hive,
            scope_root: scope_root.to_string(),
            key_name: verb_name,
            registry_path,
            title,
            title_ru: None,
            title_en: None,
            description_ru: desc_ru,
            description_en: desc_en,
            risk,
            enabled,
            disable_reason,
            is_extended,
            is_default_verb,
            has_submenu,
            requires_elevation: hive == RegistryHive::Hklm,
            command: command_raw,
            icon_source,
            clsid: None,
            dll_path: None,
            shared_scopes: Vec::new(),
        });
    }
}

fn scan_shellex_handlers(
    hive: RegistryHive,
    scope_root: &str,
    blocked_hkcu: &HashSet<String>,
    blocked_hklm: &HashSet<String>,
    clsid_scopes: &HashMap<String, BTreeSet<String>>,
    items: &mut Vec<ContextMenuItem>,
) {
    let handlers_path = format!(r"Software\Classes\{scope_root}\shellex\ContextMenuHandlers");
    let Ok(handlers_key) = hive.root_key().open_subkey_with_flags(&handlers_path, KEY_READ) else {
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

        let (friendly_name, dll_path) = lookup_clsid_metadata(&clsid);
        let known = lookup_clsid(&clsid);

        let title_ru = known.and_then(|k| k.title_ru.clone());
        let title_en = known.and_then(|k| k.title_en.clone());
        let title = friendly_name
            .or_else(|| title_en.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| handler_name.clone());

        let (enabled, disable_reason) = if blocked_hkcu.contains(&clsid) {
            (false, DisableReason::BlockedHkcu)
        } else if blocked_hklm.contains(&clsid) {
            (false, DisableReason::BlockedHklm)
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

        let requires_elevation = disable_reason == DisableReason::BlockedHklm;
        let registry_path = format!(r"{}\{handler_name}", handlers_path);

        items.push(ContextMenuItem {
            id: format!("shellex:{}:{}:{}", hive.as_str(), scope_root, handler_name),
            kind: ItemKind::ShellExHandler,
            hive,
            scope_root: scope_root.to_string(),
            key_name: handler_name,
            registry_path,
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
            requires_elevation,
            command: None,
            icon_source: dll_path.clone(),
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

        let (enabled, disable_reason) = if blocked_hkcu.contains(&entry.clsid) {
            (false, DisableReason::BlockedHkcu)
        } else if blocked_hklm.contains(&entry.clsid) {
            (false, DisableReason::BlockedHklm)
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

        let icon_source = entry.exe_path.clone().or_else(|| entry.dll_path.clone());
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
            requires_elevation: disable_reason == DisableReason::BlockedHklm,
            command: entry.exe_path,
            icon_source,
            clsid: Some(entry.clsid),
            dll_path: entry.dll_path,
            shared_scopes,
        });
    }
}

pub fn scan_context_menu(scope: &ContextScope) -> Vec<ContextMenuItem> {
    let blocked_hkcu = read_blocked_set(RegistryHive::Hkcu);
    let blocked_hklm = read_blocked_set(RegistryHive::Hklm);

    let mut items = Vec::new();
    let roots = scope.registry_roots();
    if !roots.is_empty() {
        let clsid_scopes = collect_clsid_scope_map();
        for root in roots {
            for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
                scan_shell_verbs(hive, &root, &mut items);
                scan_shellex_handlers(
                    hive,
                    &root,
                    &blocked_hkcu,
                    &blocked_hklm,
                    &clsid_scopes,
                    &mut items,
                );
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
        risk_rank(a.risk)
            .cmp(&risk_rank(b.risk))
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
    fn scans_real_all_files_and_directory_bg() {
        let files = scan_context_menu(&ContextScope::AllFiles);
        let bg = scan_context_menu(&ContextScope::DirectoryBackground);
        println!("AllFiles count: {}", files.len());
        for item in files.iter().take(12) {
            println!(
                "  [{:?} | {:?} | {:?}] {} (enabled={}, clsid={:?}, scopes={:?})",
                item.risk, item.kind, item.hive, item.title, item.enabled, item.clsid, item.shared_scopes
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
    fn resolves_txt_extension_roots() {
        let roots = ContextScope::Extension("txt".to_string()).registry_roots();
        println!(".txt roots: {:?}", roots);
        assert!(roots.iter().any(|r| r == ".txt"));
    }

    #[test]
    fn scans_win11_all_scope() {
        assert_eq!(ContextScope::parse("win11_all"), ContextScope::Win11All);
        let items = scan_context_menu(&ContextScope::Win11All);
        println!("Win11All count: {}", items.len());
        for item in &items {
            println!(
                "  [{:?}] {} | enabled={} | clsid={:?} | scopes={:?}",
                item.kind,
                item.title_ru.as_deref().unwrap_or(&item.title),
                item.enabled,
                item.clsid,
                item.shared_scopes
            );
        }
        assert!(items.iter().all(|i| i.kind == ItemKind::Win11Command));
    }
}