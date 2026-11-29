use crate::apply::{read_reg_value, ApplyPlan, RegMutation, RegValueSnapshot};
use crate::scanner::RegistryHive;
use serde::{Deserialize, Serialize};
use shelltune_interop::{expand_env_vars, resolve_mui_string, windows_version};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

const EXPLORER_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer";
const EXPLORER_ADV_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const NAV_PANE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Modules\NavPane";
const POLICIES_EXPLORER_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer";
const NON_ENUM_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\NonEnum";
const DESKTOP_NS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Desktop\NameSpace";
const NS_HOME_WIN11_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Desktop\NameSpace_36354489";
const NS_GALLERY_WIN11_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Desktop\NameSpace_41040327";

const CLSID_HOME: &str = "{f874310e-b6b7-47dc-bc84-b9e6b38f5903}";
const CLSID_QUICK_ACCESS: &str = "{679f85cb-0220-4080-b29b-5540cc05aab6}";
const CLSID_GALLERY: &str = "{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}";
const CLSID_THIS_PC: &str = "{20D04FE0-3AEA-1069-A2D8-08002B30309D}";
const CLSID_LIBRARIES: &str = "{031E4825-7B94-4dc3-B131-E946B44C8DD5}";
const CLSID_NETWORK: &str = "{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}";
const CLSID_RECYCLE_BIN: &str = "{645FF040-5081-101B-9F08-00AA002F954E}";
const CLSID_LINUX_WSL: &str = "{B2B4A4D1-2754-4140-A2EB-9A76D9D7CDC6}";
const CLSID_ONEDRIVE: &str = "{018D5C66-4533-4307-9B53-224DE2ED1FE6}";

const BUILD_WIN11_22H2: u32 = 22621;
const BUILD_WIN11_24H2: u32 = 26100;

const QA_ATTRIBUTES_NORMAL: u32 = 0xa010_0000;
const QA_JUMPLIST_FILE: &str = "f01b4d95cf55d32a.automaticDestinations-ms";
const QA_CACHE_WARN_BYTES: u64 = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NavNodeGroup {
    Core,
    Cloud,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NavHealth {
    Ok,
    Conflict,
    Broken,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavNode {
    pub id: String,
    pub clsid: String,
    pub group: NavNodeGroup,
    pub title_ru: String,
    pub title_en: String,
    pub desc_ru: String,
    pub desc_en: String,
    pub visible: bool,
    pub factory_default: bool,
    pub health: NavHealth,
    pub issues_ru: Vec<String>,
    pub issues_en: Vec<String>,
    pub requires_elevation_to_toggle: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavBehavior {
    pub open_to_this_pc: bool,
    pub show_recent_files: bool,
    pub show_frequent_folders: bool,
    pub show_all_folders: bool,
    pub expand_to_current: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavAnomaly {
    pub code: String,
    pub severity: NavHealth,
    pub title_ru: String,
    pub title_en: String,
    pub detail_ru: String,
    pub detail_en: String,
    pub auto_fixable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickAccessCacheInfo {
    pub path: String,
    pub exists: bool,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigationState {
    pub is_win11: bool,
    pub os_build: u32,
    pub nodes: Vec<NavNode>,
    pub behavior: NavBehavior,
    pub anomalies: Vec<NavAnomaly>,
    pub qa_cache: QuickAccessCacheInfo,
}

fn hive_root(hive: RegistryHive) -> RegKey {
    match hive {
        RegistryHive::Hkcu => RegKey::predef(HKEY_CURRENT_USER),
        RegistryHive::Hklm => RegKey::predef(HKEY_LOCAL_MACHINE),
    }
}

fn subkey_exists(hive: RegistryHive, subkey: &str) -> bool {
    hive_root(hive)
        .open_subkey_with_flags(subkey, KEY_READ)
        .is_ok()
}

fn has_win11_home(is_win11: bool, os_build: u32) -> bool {
    is_win11 && os_build >= BUILD_WIN11_22H2
}

fn has_hidden_by_default(subkey: &str) -> bool {
    match read_reg_value(RegistryHive::Hklm, subkey, "HiddenByDefault") {
        RegValueSnapshot::Dword(v) => v != 0,
        RegValueSnapshot::String(s) => s.trim() == "1",
        _ => false,
    }
}

fn is_home_namespace_ok(
    is_win11: bool,
    os_build: u32,
    primary_exists: bool,
    primary_hidden: bool,
    win11_exists: bool,
    win11_hidden: bool,
) -> bool {
    if !has_win11_home(is_win11, os_build) {
        return true;
    }
    if os_build >= BUILD_WIN11_24H2 {
        primary_exists && !primary_hidden
    } else {
        (win11_exists && !win11_hidden) || (primary_exists && !primary_hidden)
    }
}

fn is_gallery_namespace_ok(
    os_build: u32,
    desktop_exists: bool,
    desktop_hidden: bool,
    win11_exists: bool,
    win11_hidden: bool,
) -> bool {
    if os_build >= BUILD_WIN11_24H2 {
        desktop_exists && !desktop_hidden
    } else {
        (win11_exists && !win11_hidden) || (desktop_exists && !desktop_hidden)
    }
}

fn is_empty_hkcu_subkey(subkey: &str) -> bool {
    match hive_root(RegistryHive::Hkcu).open_subkey_with_flags(subkey, KEY_READ) {
        Ok(key) => key.enum_keys().next().is_none() && key.enum_values().next().is_none(),
        Err(_) => false,
    }
}

fn is_empty_hkcu_clsid_residue(clsid: &str) -> bool {
    is_empty_hkcu_subkey(&clsid_hkcu_path(clsid))
}

fn read_dword(hive: RegistryHive, subkey: &str, value: &str) -> Option<u32> {
    match read_reg_value(hive, subkey, value) {
        RegValueSnapshot::Dword(v) => Some(v),
        _ => None,
    }
}

fn clsid_hkcu_path(clsid: &str) -> String {
    format!(r"Software\Classes\CLSID\{clsid}")
}

fn clsid_pinned_override(clsid: &str) -> Option<bool> {
    read_dword(
        RegistryHive::Hkcu,
        &clsid_hkcu_path(clsid),
        "System.IsPinnedToNameSpaceTree",
    )
    .map(|v| v != 0)
}

fn clsid_pinned_hklm_disabled(clsid: &str) -> bool {
    read_dword(
        RegistryHive::Hklm,
        &format!(r"Software\Classes\CLSID\{clsid}"),
        "System.IsPinnedToNameSpaceTree",
    ) == Some(0)
}

fn clsid_pinned_effective(clsid: &str, default_val: bool) -> bool {
    if let Some(v) = clsid_pinned_override(clsid) {
        return v;
    }
    if let Some(v) = read_dword(
        RegistryHive::Hklm,
        &format!(r"Software\Classes\CLSID\{clsid}"),
        "System.IsPinnedToNameSpaceTree",
    ) {
        return v != 0;
    }
    default_val
}

fn non_enum_hidden(clsid: &str) -> (bool, bool) {
    let hkcu = matches!(read_dword(RegistryHive::Hkcu, NON_ENUM_KEY, clsid), Some(v) if v != 0);
    let hklm = matches!(read_dword(RegistryHive::Hklm, NON_ENUM_KEY, clsid), Some(v) if v != 0);
    (hkcu, hklm)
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

fn is_usable_display_name(s: &str) -> bool {
    let trimmed = s.trim();
    !trimmed.is_empty()
        && trimmed != "."
        && trimmed != ".."
        && !is_clsid(trimmed)
        && !trimmed.starts_with('@')
}

fn folder_name_from_target_path(raw: &str) -> Option<String> {
    let expanded = expand_env_vars(raw.trim().trim_matches('"'));
    let cleaned = expanded.trim().trim_end_matches(['\\', '/']);
    let name = Path::new(cleaned).file_name()?.to_str()?.trim();
    if is_usable_display_name(name) {
        Some(name.to_string())
    } else {
        None
    }
}

fn read_clsid_display_name(clsid: &str) -> Option<String> {
    for hive in [RegistryHive::Hkcu, RegistryHive::Hklm] {
        let path = format!(r"Software\Classes\CLSID\{clsid}");
        let Ok(key) = hive_root(hive).open_subkey_with_flags(&path, KEY_READ) else {
            continue;
        };
        if let Ok(raw) = key.get_value::<String, _>("LocalizedString") {
            let resolved = resolve_mui_string(&raw).trim().to_string();
            if is_usable_display_name(&resolved) {
                return Some(resolved);
            }
        }
        if let Ok(raw) = key.get_value::<String, _>("") {
            let resolved = resolve_mui_string(&raw).trim().to_string();
            if is_usable_display_name(&resolved) {
                return Some(resolved);
            }
        }
        if let Ok(bag) = key.open_subkey_with_flags(r"Instance\InitPropertyBag", KEY_READ) {
            if let Ok(target) = bag.get_value::<String, _>("TargetFolderPath") {
                if let Some(name) = folder_name_from_target_path(&target) {
                    return Some(name);
                }
            }
        }
    }
    None
}

fn resolve_dynamic_node_meta(
    clsid: &str,
    raw_ns_default: Option<&str>,
) -> (String, String, String, String) {
    let clsid_name = read_clsid_display_name(clsid);
    let raw_fb = raw_ns_default.unwrap_or("").trim();
    let is_cross_device = raw_fb.to_ascii_lowercase().starts_with("crossdevice!");

    if is_cross_device {
        let (title_ru, title_en) = match clsid_name {
            Some(name) => (
                format!("{name} · Связь с телефоном"),
                format!("{name} · Phone Link"),
            ),
            None => ("Связь с телефоном".to_string(), "Phone Link".to_string()),
        };
        return (
            title_ru,
            title_en,
            "Подключённый смартфон (CrossDevice). Безопасно скрывается в HKCU без отвязки телефона.".to_string(),
            "Connected smartphone (CrossDevice). Safely hidden in HKCU without unlinking the phone.".to_string(),
        );
    }

    let title = clsid_name
        .or_else(|| {
            let head = raw_fb.split('!').next().unwrap_or(raw_fb).trim();
            if is_usable_display_name(head) {
                Some(head.to_string())
            } else {
                None
            }
        })
        .unwrap_or_else(|| clsid.to_string());

    (
        title.clone(),
        title,
        "Пользовательский узел облака или приложения (HKCU). Безопасно скрывается через IsPinnedToNameSpaceTree.".to_string(),
        "User cloud or app namespace root (HKCU). Safely hidden via IsPinnedToNameSpaceTree.".to_string(),
    )
}

pub fn quick_access_cache_path() -> PathBuf {
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(|p| PathBuf::from(p).join("AppData").join("Roaming"))
        })
        .unwrap_or_else(|| PathBuf::from("."));
    appdata
        .join("Microsoft")
        .join("Windows")
        .join("Recent")
        .join("AutomaticDestinations")
        .join(QA_JUMPLIST_FILE)
}

fn inspect_qa_cache() -> QuickAccessCacheInfo {
    let path = quick_access_cache_path();
    match fs::metadata(&path) {
        Ok(meta) => QuickAccessCacheInfo {
            path: path.to_string_lossy().into_owned(),
            exists: true,
            size_bytes: meta.len(),
        },
        Err(_) => QuickAccessCacheInfo {
            path: path.to_string_lossy().into_owned(),
            exists: false,
            size_bytes: 0,
        },
    }
}

fn filter_noop_mutations(mutations: Vec<RegMutation>) -> Vec<RegMutation> {
    mutations
        .into_iter()
        .filter(|m| {
            if read_reg_value(m.hive, &m.subkey, &m.value_name) != m.target {
                return true;
            }
            m.hive == RegistryHive::Hkcu
                && m.target == RegValueSnapshot::Missing
                && m.subkey
                    .to_ascii_lowercase()
                    .starts_with(r"software\classes\clsid\{")
                && is_empty_hkcu_subkey(&m.subkey)
        })
        .collect()
}

pub fn scan_navigation_pane() -> NavigationState {
    let win = windows_version();
    let is_win11 = win.is_win11;
    let is_win11_22h2_plus = has_win11_home(is_win11, win.build);
    let is_win11_24h2_plus = is_win11 && win.build >= BUILD_WIN11_24H2;
    let is_win11_feature_gated = is_win11_22h2_plus && !is_win11_24h2_plus;

    let mut anomalies = Vec::new();
    let mut nodes = Vec::new();

    let hub_hkcu = read_dword(RegistryHive::Hkcu, EXPLORER_KEY, "HubMode");
    let hub_hklm = read_dword(RegistryHive::Hklm, EXPLORER_KEY, "HubMode");
    let hub_hidden = if is_win11_22h2_plus {
        hub_hkcu == Some(1) || hub_hklm == Some(1)
    } else {
        hub_hklm == Some(1)
    };

    let ns_home_primary = format!(r"{DESKTOP_NS_KEY}\{CLSID_HOME}");
    let ns_home_win11 = format!(r"{NS_HOME_WIN11_KEY}\{CLSID_HOME}");
    let ns_home_disabled_dash = format!(r"{DESKTOP_NS_KEY}\-{CLSID_HOME}");
    let ns_home_win11_dash = format!(r"{NS_HOME_WIN11_KEY}\-{CLSID_HOME}");

    let home_ns_primary_exists = subkey_exists(RegistryHive::Hklm, &ns_home_primary);
    let home_ns_primary_hidden = has_hidden_by_default(&ns_home_primary);
    let home_ns_win11_exists = subkey_exists(RegistryHive::Hklm, &ns_home_win11);
    let home_ns_win11_hidden = has_hidden_by_default(&ns_home_win11);
    let home_ns_dash_exists = is_win11_22h2_plus
        && (subkey_exists(RegistryHive::Hklm, &ns_home_disabled_dash)
            || subkey_exists(RegistryHive::Hklm, &ns_home_win11_dash));

    let home_nav_ns_ok = is_home_namespace_ok(
        is_win11,
        win.build,
        home_ns_primary_exists,
        home_ns_primary_hidden,
        home_ns_win11_exists,
        home_ns_win11_hidden,
    );

    let (ne_home_cu, ne_home_lm) = non_enum_hidden(CLSID_HOME);
    let (ne_qa_cu, ne_qa_lm) = non_enum_hidden(CLSID_QUICK_ACCESS);
    let home_pinned_override = clsid_pinned_override(CLSID_HOME);
    let home_pinned_eff = clsid_pinned_effective(CLSID_HOME, true);
    let qa_pinned_eff = clsid_pinned_effective(CLSID_QUICK_ACCESS, true);

    let qa_attr_hkcu = read_dword(
        RegistryHive::Hkcu,
        &format!(r"Software\Classes\CLSID\{CLSID_QUICK_ACCESS}\ShellFolder"),
        "Attributes",
    );
    let qa_attr_hklm = read_dword(
        RegistryHive::Hklm,
        &format!(r"Software\Classes\CLSID\{CLSID_QUICK_ACCESS}\ShellFolder"),
        "Attributes",
    );

    let mut home_issues_ru = Vec::new();
    let mut home_issues_en = Vec::new();
    let mut home_health = NavHealth::Ok;

    if is_win11_22h2_plus && !home_nav_ns_ok {
        home_health = NavHealth::Broken;
        if is_win11_24h2_plus && home_ns_primary_exists && home_ns_primary_hidden {
            home_issues_ru.push(
                "В Desktop\\NameSpace\\{f874310e-...} остался флаг HiddenByDefault=1 от старых сборок или твикера — в Windows 11 24H2+ он полностью скрывает «Главную» и вызывает всплытие призрачного узла с разделителем."
                    .to_string(),
            );
            home_issues_en.push(
                "Legacy HiddenByDefault=1 remains in Desktop\\NameSpace\\{f874310e-...} — on Windows 11 24H2+ it hides Home and causes phantom Home/separator glitches."
                    .to_string(),
            );
            anomalies.push(NavAnomaly {
                code: "home_hidden_by_default_24h2".to_string(),
                severity: NavHealth::Broken,
                title_ru: "Лишний флаг HiddenByDefault=1 у «Главной» (Win11 24H2+)".to_string(),
                title_en: "Legacy HiddenByDefault=1 on Home (Win11 24H2+)".to_string(),
                detail_ru: "В Windows 11 24H2+ Проводник больше не читает NameSpace_36354489, поэтому флаг HiddenByDefault=1 в Desktop\\NameSpace\\{f874310e-...} скрывает «Главную» и ломает обновление Быстрого доступа. Заводской сброс удалит этот флаг.".to_string(),
                detail_en: "Windows 11 24H2+ no longer reads NameSpace_36354489, so HiddenByDefault=1 in Desktop\\NameSpace\\{f874310e-...} hides Home and breaks Quick Access live updates. Factory reset removes this flag.".to_string(),
                auto_fixable: true,
            });
        } else if is_win11_feature_gated && home_ns_primary_exists && home_ns_primary_hidden {
            home_issues_ru.push(
                "Удалён или скрыт ключ NameSpace_36354489\\{f874310e-...} при сохранившемся Desktop\\NameSpace с HiddenByDefault=1 — причина призрачной «Главной» с разделителем и задержек закрепления папок."
                    .to_string(),
            );
            home_issues_en.push(
                "NameSpace_36354489\\{f874310e-...} is missing or hidden while Desktop\\NameSpace keeps HiddenByDefault=1 — causes phantom Home/separator glitches and delayed folder pinning."
                    .to_string(),
            );
            anomalies.push(NavAnomaly {
                code: "home_win11_namespace_missing".to_string(),
                severity: NavHealth::Broken,
                title_ru: "Удалена ветка «Главной» (NameSpace_36354489)".to_string(),
                title_en: "Missing Win11 Home branch (NameSpace_36354489)".to_string(),
                detail_ru: "Сторонний твикер удалил или скрыл NameSpace_36354489\\{f874310e-...}, оставив HiddenByDefault=1 в Desktop\\NameSpace. Заводской сброс восстановит ключ и вернёт корректное поведение Быстрого доступа.".to_string(),
                detail_en: "A tweaker deleted or hid NameSpace_36354489\\{f874310e-...} while leaving HiddenByDefault=1 in Desktop\\NameSpace. Factory reset restores the key and fixes Quick Access glitches.".to_string(),
                auto_fixable: true,
            });
        } else {
            home_issues_ru.push(
                "Удалена или скрыта системная регистрация узла «Главная» в Desktop\\NameSpace."
                    .to_string(),
            );
            home_issues_en.push(
                "System Desktop\\NameSpace registration for Home is missing or hidden.".to_string(),
            );
            anomalies.push(NavAnomaly {
                code: "home_namespace_missing".to_string(),
                severity: NavHealth::Broken,
                title_ru: "Удалена системная регистрация узла «Главная»".to_string(),
                title_en: "Missing Home NameSpace registration".to_string(),
                detail_ru: "Отсутствует или скрыта регистрация {f874310e-...} в реестре. Заводской сброс восстановит её.".to_string(),
                detail_en: "{f874310e-...} registration is missing or hidden in the registry. Factory reset will restore it.".to_string(),
                auto_fixable: true,
            });
        }
    }

    if is_win11_feature_gated && !home_ns_win11_exists && home_pinned_override == Some(true) {
        home_health = NavHealth::Broken;
        home_issues_ru.push(
            "В HKCU принудительно выставлен IsPinnedToNameSpaceTree=1 при удалённом NameSpace_36354489 — при откреплении папки Проводник временно возвращает «Главную»."
                .to_string(),
        );
        home_issues_en.push(
            "HKCU forces IsPinnedToNameSpaceTree=1 while NameSpace_36354489 is missing — unpinning folders temporarily revives the phantom Home node."
                .to_string(),
        );
    }

    if home_ns_dash_exists {
        if home_health == NavHealth::Ok {
            home_health = NavHealth::Conflict;
        }
        home_issues_ru.push("Обнаружен переименованный твикером ключ -{f874310e-...}.".to_string());
        home_issues_en.push("Found tweaker-renamed key -{f874310e-...}.".to_string());
    }

    let mut hide_layers = 0u8;
    if hub_hidden {
        hide_layers += 1;
    }
    if (is_win11_22h2_plus && !home_pinned_eff) || !qa_pinned_eff {
        hide_layers += 1;
    }
    if (is_win11_22h2_plus && (ne_home_cu || ne_home_lm)) || ne_qa_cu || ne_qa_lm {
        hide_layers += 1;
    }
    if is_win11_22h2_plus && !home_nav_ns_ok {
        hide_layers += 1;
    }

    if is_win11_22h2_plus && hub_hidden {
        if home_health == NavHealth::Ok {
            home_health = NavHealth::Conflict;
        }
        home_issues_ru.push(
            "Активен параметр HubMode=1 (устаревший способ скрытия, ломает обновление Быстрого доступа в Windows 11)."
                .to_string(),
        );
        home_issues_en.push(
            "HubMode=1 is active (legacy hide flag that breaks Quick Access live updates on Windows 11)."
                .to_string(),
        );
        anomalies.push(NavAnomaly {
            code: "hub_mode_enabled".to_string(),
            severity: NavHealth::Conflict,
            title_ru: "Включён устаревший флаг HubMode=1".to_string(),
            title_en: "Legacy HubMode=1 flag is set".to_string(),
            detail_ru: "Значение Explorer\\HubMode=1 отключает Главную/Быстрый доступ и задерживает обновление закреплённых папок.".to_string(),
            detail_en: "Explorer\\HubMode=1 disables Home/Quick Access and delays updates to pinned folders.".to_string(),
            auto_fixable: true,
        });
    }

    if hide_layers >= 2 {
        home_health = NavHealth::Broken;
        anomalies.push(NavAnomaly {
            code: "home_conflicting_layers".to_string(),
            severity: NavHealth::Broken,
            title_ru: "Конфликт нескольких способов скрытия «Главной»".to_string(),
            title_en: "Conflicting Home/Quick Access hide methods".to_string(),
            detail_ru: "Найдено несколько одновременных правок от разных утилит (HubMode / NameSpace / NonEnum / IsPinned). Рекомендуется заводской сброс.".to_string(),
            detail_en: "Multiple tweaker overrides (HubMode / NameSpace / NonEnum / IsPinned) conflict with each other. Factory reset is recommended.".to_string(),
            auto_fixable: true,
        });
    }

    if qa_attr_hkcu.is_some() {
        home_health = NavHealth::Broken;
        home_issues_ru.push("Найдено переопределение ShellFolder\\Attributes в HKCU.".to_string());
        home_issues_en.push("Found HKCU ShellFolder\\Attributes override for Quick Access.".to_string());
        anomalies.push(NavAnomaly {
            code: "qa_attributes_hkcu".to_string(),
            severity: NavHealth::Broken,
            title_ru: "Переопределены биты ShellFolder\\Attributes (HKCU)".to_string(),
            title_en: "Overridden Quick Access ShellFolder\\Attributes (HKCU)".to_string(),
            detail_ru: "Пользовательский ключ HKCU меняет системные атрибуты Быстрого доступа. Сброс удалит его.".to_string(),
            detail_en: "A per-user HKCU override alters Quick Access ShellFolder attributes. Reset will remove it.".to_string(),
            auto_fixable: true,
        });
    }

    if let Some(attr) = qa_attr_hklm {
        if attr != QA_ATTRIBUTES_NORMAL && (attr & 0x0040_0000) != 0 {
            home_health = NavHealth::Broken;
            let hex = format!("0x{attr:08x}");
            home_issues_ru.push(format!(
                "В HKLM изменён системный ShellFolder\\Attributes ({hex} вместо 0xa0100000; ключ защищён TrustedInstaller)."
            ));
            home_issues_en.push(format!(
                "System HKLM ShellFolder\\Attributes was altered ({hex} instead of 0xa0100000; owned by TrustedInstaller)."
            ));
            anomalies.push(NavAnomaly {
                code: "qa_attributes_hklm".to_string(),
                severity: NavHealth::Broken,
                title_ru: "Изменён защищённый ключ ShellFolder\\Attributes (HKLM)".to_string(),
                title_en: "Protected HKLM ShellFolder\\Attributes was modified".to_string(),
                detail_ru: format!(
                    "Текущее значение {hex} (норма 0xa0100000). Этот ключ принадлежит TrustedInstaller — для возврата требуется смена владельца в regedit или sfc /scannow."
                ),
                detail_en: format!(
                    "Current value is {hex} (default 0xa0100000). Owned by TrustedInstaller — requires taking ownership in regedit or running sfc /scannow."
                ),
                auto_fixable: false,
            });
        }
    }

    let start_track_docs_disabled =
        read_dword(RegistryHive::Hkcu, EXPLORER_ADV_KEY, "Start_TrackDocs") == Some(0);
    if start_track_docs_disabled {
        if home_health == NavHealth::Ok {
            home_health = NavHealth::Conflict;
        }
        home_issues_ru.push(
            "Отключён системный трекинг списков переходов (Start_TrackDocs=0) — закреплённые папки не обновляются до повторного открытия Проводника."
                .to_string(),
        );
        home_issues_en.push(
            "Jump Lists tracking is disabled (Start_TrackDocs=0) — pinned folders do not refresh until Explorer is reopened."
                .to_string(),
        );
        anomalies.push(NavAnomaly {
            code: "start_track_docs_disabled".to_string(),
            severity: NavHealth::Conflict,
            title_ru: "Отключено отслеживание списков переходов (Start_TrackDocs=0)".to_string(),
            title_en: "Jump Lists tracking is disabled (Start_TrackDocs=0)".to_string(),
            detail_ru: "Параметр Explorer\\Advanced\\Start_TrackDocs=0 блокирует обновление кэша AutomaticDestinations на лету, из-за чего новые закреплённые папки появляются только после перезакрытия Проводника.".to_string(),
            detail_en: "Explorer\\Advanced\\Start_TrackDocs=0 blocks live AutomaticDestinations cache updates, causing newly pinned folders to appear only after reopening Explorer.".to_string(),
            auto_fixable: true,
        });
    }

    let no_recent_docs_hkcu =
        read_dword(RegistryHive::Hkcu, POLICIES_EXPLORER_KEY, "NoRecentDocsHistory") == Some(1);
    let no_recent_docs_hklm =
        read_dword(RegistryHive::Hklm, POLICIES_EXPLORER_KEY, "NoRecentDocsHistory") == Some(1);
    if no_recent_docs_hkcu || no_recent_docs_hklm {
        if home_health == NavHealth::Ok {
            home_health = NavHealth::Conflict;
        }
        home_issues_ru.push(
            "Активна политика Policies\\Explorer\\NoRecentDocsHistory=1 — блокирует живое обновление Быстрого доступа и недавних файлов."
                .to_string(),
        );
        home_issues_en.push(
            "Policy Policies\\Explorer\\NoRecentDocsHistory=1 is active — blocks live Quick Access and recent files updates."
                .to_string(),
        );
        anomalies.push(NavAnomaly {
            code: "no_recent_docs_policy".to_string(),
            severity: NavHealth::Conflict,
            title_ru: "Активна политика NoRecentDocsHistory=1".to_string(),
            title_en: "NoRecentDocsHistory=1 policy is active".to_string(),
            detail_ru: "Параметр Policies\\Explorer\\NoRecentDocsHistory=1 отключает историю недавних документов и нарушает обновление закреплённых папок. Заводской сброс удалит его.".to_string(),
            detail_en: "Policies\\Explorer\\NoRecentDocsHistory=1 disables recent document history and breaks Quick Access updates. Factory reset will remove it.".to_string(),
            auto_fixable: true,
        });
    }

    let home_clsid_residue = is_empty_hkcu_clsid_residue(CLSID_HOME)
        || is_empty_hkcu_clsid_residue(CLSID_QUICK_ACCESS);
    let gallery_clsid_residue = is_win11_22h2_plus && is_empty_hkcu_clsid_residue(CLSID_GALLERY);
    if home_clsid_residue {
        if home_health == NavHealth::Ok {
            home_health = NavHealth::Conflict;
        }
        home_issues_ru.push(
            "В HKCU\\Software\\Classes\\CLSID остался пустой ключ-переопределение узла «Главная / Быстрый доступ»."
                .to_string(),
        );
        home_issues_en.push(
            "Empty override subkey for Home / Quick Access remains in HKCU\\Software\\Classes\\CLSID."
                .to_string(),
        );
    }
    if home_clsid_residue || gallery_clsid_residue {
        anomalies.push(NavAnomaly {
            code: "hkcu_clsid_residue".to_string(),
            severity: NavHealth::Conflict,
            title_ru: "Пустые ключи-остатки в HKCU\\Software\\Classes\\CLSID".to_string(),
            title_en: "Empty residue keys in HKCU\\Software\\Classes\\CLSID".to_string(),
            detail_ru: "После предыдущих правок остались пустые пользовательские ключи CLSID «Главной»/«Галереи». Заводской сброс полностью удалит их.".to_string(),
            detail_en: "Empty per-user CLSID subkeys remain for Home/Gallery. Factory reset will remove them cleanly.".to_string(),
            auto_fixable: true,
        });
    }

    if is_win11_22h2_plus && !home_pinned_eff {
        if home_health == NavHealth::Ok {
            home_health = NavHealth::Conflict;
        }
        home_issues_ru.push(
            "Ограничение Windows 11: пока «Главная» скрыта, новые закрепления и открепления папок появляются только после переоткрытия или перезапуска Проводника."
                .to_string(),
        );
        home_issues_en.push(
            "Windows 11 limitation: while Home is hidden, newly pinned or unpinned folders only update after reopening or restarting Explorer."
                .to_string(),
        );
    }

    let home_visible = if is_win11_22h2_plus {
        !hub_hidden
            && home_nav_ns_ok
            && !ne_home_cu
            && !ne_home_lm
            && !ne_qa_cu
            && !ne_qa_lm
            && home_pinned_eff
            && qa_pinned_eff
    } else {
        !hub_hidden && !ne_qa_cu && !ne_qa_lm && qa_pinned_eff
    };

    let home_needs_uac = !is_win11_22h2_plus
        || (!home_visible
            && (hub_hklm == Some(1)
                || ne_home_cu
                || ne_home_lm
                || ne_qa_cu
                || ne_qa_lm
                || !home_nav_ns_ok
                || no_recent_docs_hkcu
                || no_recent_docs_hklm));

    nodes.push(NavNode {
        id: "home".to_string(),
        clsid: if is_win11_22h2_plus {
            CLSID_HOME.to_string()
        } else {
            CLSID_QUICK_ACCESS.to_string()
        },
        group: NavNodeGroup::Core,
        title_ru: if is_win11_22h2_plus {
            "Главная (Быстрый доступ)".to_string()
        } else {
            "Быстрый доступ".to_string()
        },
        title_en: if is_win11_22h2_plus {
            "Home (Quick Access)".to_string()
        } else {
            "Quick Access".to_string()
        },
        desc_ru: if is_win11_22h2_plus {
            "Верхний узел с закреплёнными папками и недавними файлами. В Windows 11 его скрытие отключает мгновенное обновление закреплённых папок до переоткрытия Проводника."
                .to_string()
        } else {
            "Верхний узел с закреплёнными папками и недавними файлами. Включение автоматически снимает конфликты реестра."
                .to_string()
        },
        desc_en: if is_win11_22h2_plus {
            "Top node with pinned folders and recent files. On Windows 11, hiding it disables live updates for pinned folders until Explorer is reopened."
                .to_string()
        } else {
            "Top node with pinned folders and recent files. Enabling automatically clears registry conflicts."
                .to_string()
        },
        visible: home_visible,
        factory_default: true,
        health: home_health,
        issues_ru: home_issues_ru,
        issues_en: home_issues_en,
        requires_elevation_to_toggle: home_needs_uac,
    });

    if is_win11_22h2_plus {
        let gal_ns = format!(r"{NS_GALLERY_WIN11_KEY}\{CLSID_GALLERY}");
        let gal_ns_desktop = format!(r"{DESKTOP_NS_KEY}\{CLSID_GALLERY}");
        let gal_ns_win11_exists = subkey_exists(RegistryHive::Hklm, &gal_ns);
        let gal_ns_win11_hidden = has_hidden_by_default(&gal_ns);
        let gal_ns_desktop_exists = subkey_exists(RegistryHive::Hklm, &gal_ns_desktop);
        let gal_ns_desktop_hidden = has_hidden_by_default(&gal_ns_desktop);
        let gal_ns_ok = is_gallery_namespace_ok(
            win.build,
            gal_ns_desktop_exists,
            gal_ns_desktop_hidden,
            gal_ns_win11_exists,
            gal_ns_win11_hidden,
        );
        let (ne_cu, ne_lm) = non_enum_hidden(CLSID_GALLERY);
        let pinned = clsid_pinned_effective(CLSID_GALLERY, true);
        let gal_visible = gal_ns_ok && pinned && !ne_cu && !ne_lm;
        let mut issues_ru = Vec::new();
        let mut issues_en = Vec::new();
        let mut health = NavHealth::Ok;

        if is_win11_24h2_plus && !gal_ns_ok {
            health = NavHealth::Broken;
            if gal_ns_desktop_exists && gal_ns_desktop_hidden {
                issues_ru.push(
                    "В Desktop\\NameSpace\\{e88865ea-...} остался флаг HiddenByDefault=1 — в Windows 11 24H2+ он полностью скрывает «Галерею»."
                        .to_string(),
                );
                issues_en.push(
                    "Legacy HiddenByDefault=1 remains in Desktop\\NameSpace\\{e88865ea-...} — hides Gallery on Windows 11 24H2+."
                        .to_string(),
                );
                anomalies.push(NavAnomaly {
                    code: "gallery_hidden_by_default_24h2".to_string(),
                    severity: NavHealth::Broken,
                    title_ru: "Лишний флаг HiddenByDefault=1 у «Галереи» (Win11 24H2+)".to_string(),
                    title_en: "Legacy HiddenByDefault=1 on Gallery (Win11 24H2+)".to_string(),
                    detail_ru: "В Windows 11 24H2+ Проводник больше не читает NameSpace_41040327, поэтому флаг HiddenByDefault=1 в Desktop\\NameSpace\\{e88865ea-...} скрывает «Галерею». Включение узла или заводской сброс удалит этот флаг.".to_string(),
                    detail_en: "Windows 11 24H2+ no longer reads NameSpace_41040327, so HiddenByDefault=1 in Desktop\\NameSpace\\{e88865ea-...} hides Gallery. Enabling Gallery or Factory Reset removes this flag.".to_string(),
                    auto_fixable: true,
                });
            } else {
                issues_ru.push(
                    "Удалена системная регистрация «Галереи» в Desktop\\NameSpace.".to_string(),
                );
                issues_en.push("Gallery registration is missing in Desktop\\NameSpace.".to_string());
                anomalies.push(NavAnomaly {
                    code: "gallery_namespace_missing".to_string(),
                    severity: NavHealth::Broken,
                    title_ru: "Удалена системная регистрация «Галереи»".to_string(),
                    title_en: "Missing Gallery NameSpace registration".to_string(),
                    detail_ru: "Ключ {e88865ea-...} отсутствует в Desktop\\NameSpace. Включение узла или заводской сброс восстановит его.".to_string(),
                    detail_en: "{e88865ea-...} is missing from Desktop\\NameSpace. Enabling Gallery or Factory Reset restores it.".to_string(),
                    auto_fixable: true,
                });
            }
        } else if is_win11_feature_gated && (!gal_ns_win11_exists || gal_ns_win11_hidden) {
            health = if gal_ns_ok {
                NavHealth::Conflict
            } else {
                NavHealth::Broken
            };
            issues_ru.push(
                "Удалён или скрыт системный ключ Галереи в NameSpace_41040327.".to_string(),
            );
            issues_en.push("Gallery key is missing or hidden in NameSpace_41040327.".to_string());
            anomalies.push(NavAnomaly {
                code: "gallery_namespace_missing".to_string(),
                severity: health,
                title_ru: "Удалён ключ «Галереи» (NameSpace_41040327)".to_string(),
                title_en: "Gallery key missing (NameSpace_41040327)".to_string(),
                detail_ru: "Регистрация {e88865ea-...} отсутствует или скрыта в NameSpace_41040327. Включение узла или заводской сброс восстановит её.".to_string(),
                detail_en: "{e88865ea-...} is missing or hidden in NameSpace_41040327. Enabling Gallery or Factory Reset restores it.".to_string(),
                auto_fixable: true,
            });
        }

        if ne_lm {
            if health == NavHealth::Ok {
                health = NavHealth::Conflict;
            }
            issues_ru.push(
                "Галерея заблокирована системной политикой HKLM\\Policies\\NonEnum.".to_string(),
            );
            issues_en.push("Gallery is blocked by HKLM\\Policies\\NonEnum policy.".to_string());
        }

        let gal_needs_uac = !gal_visible
            && (if is_win11_24h2_plus {
                !gal_ns_ok || ne_cu || ne_lm
            } else {
                !gal_ns_win11_exists || gal_ns_win11_hidden || ne_cu || ne_lm
            });

        nodes.push(NavNode {
            id: "gallery".to_string(),
            clsid: CLSID_GALLERY.to_string(),
            group: NavNodeGroup::Core,
            title_ru: "Галерея".to_string(),
            title_en: "Gallery".to_string(),
            desc_ru: "Хронологическая лента фотографий в Windows 11. Безопасно скрывается в HKCU без удаления системных ключей.".to_string(),
            desc_en: "Chronological photo feed in Windows 11. Safely hidden in HKCU without deleting system keys.".to_string(),
            visible: gal_visible,
            factory_default: true,
            health,
            issues_ru,
            issues_en,
            requires_elevation_to_toggle: gal_needs_uac,
        });
    }

    {
        let (ne_cu, ne_lm) = non_enum_hidden(CLSID_THIS_PC);
        let visible = clsid_pinned_effective(CLSID_THIS_PC, true) && !ne_cu && !ne_lm;
        nodes.push(NavNode {
            id: "this_pc".to_string(),
            clsid: CLSID_THIS_PC.to_string(),
            group: NavNodeGroup::Core,
            title_ru: "Этот компьютер".to_string(),
            title_en: "This PC".to_string(),
            desc_ru: "Диски, подключённые устройства и сетевые тома.".to_string(),
            desc_en: "Drives, connected devices, and network volumes.".to_string(),
            visible,
            factory_default: true,
            health: NavHealth::Ok,
            issues_ru: Vec::new(),
            issues_en: Vec::new(),
            requires_elevation_to_toggle: !visible && (ne_cu || ne_lm),
        });
    }

    {
        let (ne_cu, ne_lm) = non_enum_hidden(CLSID_LIBRARIES);
        let visible = clsid_pinned_effective(CLSID_LIBRARIES, false) && !ne_cu && !ne_lm;
        nodes.push(NavNode {
            id: "libraries".to_string(),
            clsid: CLSID_LIBRARIES.to_string(),
            group: NavNodeGroup::Core,
            title_ru: "Библиотеки".to_string(),
            title_en: "Libraries".to_string(),
            desc_ru: "Виртуальные коллекции Windows (Документы, Изображения, Музыка, Видео). По умолчанию скрыты.".to_string(),
            desc_en: "Windows virtual Libraries (Documents, Pictures, Music, Videos). Hidden by default.".to_string(),
            visible,
            factory_default: false,
            health: NavHealth::Ok,
            issues_ru: Vec::new(),
            issues_en: Vec::new(),
            requires_elevation_to_toggle: !visible && (ne_cu || ne_lm),
        });
    }

    {
        let (ne_cu, ne_lm) = non_enum_hidden(CLSID_NETWORK);
        let visible = clsid_pinned_effective(CLSID_NETWORK, true) && !ne_cu && !ne_lm;
        nodes.push(NavNode {
            id: "network".to_string(),
            clsid: CLSID_NETWORK.to_string(),
            group: NavNodeGroup::Core,
            title_ru: "Сеть".to_string(),
            title_en: "Network".to_string(),
            desc_ru: "Обнаружение компьютеров, NAS и общих папок в локальной сети.".to_string(),
            desc_en: "Discovery of PCs, NAS devices, and shared folders on the local network.".to_string(),
            visible,
            factory_default: true,
            health: NavHealth::Ok,
            issues_ru: Vec::new(),
            issues_en: Vec::new(),
            requires_elevation_to_toggle: !visible && (ne_cu || ne_lm),
        });
    }

    {
        let (ne_cu, ne_lm) = non_enum_hidden(CLSID_RECYCLE_BIN);
        let visible = clsid_pinned_effective(CLSID_RECYCLE_BIN, false) && !ne_cu && !ne_lm;
        nodes.push(NavNode {
            id: "recycle_bin".to_string(),
            clsid: CLSID_RECYCLE_BIN.to_string(),
            group: NavNodeGroup::Core,
            title_ru: "Корзина (в боковой панели)".to_string(),
            title_en: "Recycle Bin (in sidebar)".to_string(),
            desc_ru: "Быстрый доступ к Корзине прямо из дерева Проводника. По умолчанию скрыта.".to_string(),
            desc_en: "Quick access to Recycle Bin directly in Explorer's sidebar. Hidden by default.".to_string(),
            visible,
            factory_default: false,
            health: NavHealth::Ok,
            issues_ru: Vec::new(),
            issues_en: Vec::new(),
            requires_elevation_to_toggle: !visible && (ne_cu || ne_lm),
        });
    }

    let wsl_ns = format!(r"{DESKTOP_NS_KEY}\{CLSID_LINUX_WSL}");
    if subkey_exists(RegistryHive::Hklm, &wsl_ns) || subkey_exists(RegistryHive::Hkcu, &wsl_ns) {
        let (ne_cu, ne_lm) = non_enum_hidden(CLSID_LINUX_WSL);
        let visible = clsid_pinned_effective(CLSID_LINUX_WSL, true) && !ne_cu && !ne_lm;
        nodes.push(NavNode {
            id: "linux_wsl".to_string(),
            clsid: CLSID_LINUX_WSL.to_string(),
            group: NavNodeGroup::Cloud,
            title_ru: "Linux (WSL)".to_string(),
            title_en: "Linux (WSL)".to_string(),
            desc_ru: "Файловые системы установленных дистрибутивов WSL.".to_string(),
            desc_en: "File systems of installed WSL Linux distributions.".to_string(),
            visible,
            factory_default: true,
            health: NavHealth::Ok,
            issues_ru: Vec::new(),
            issues_en: Vec::new(),
            requires_elevation_to_toggle: !visible && (ne_cu || ne_lm),
        });
    }

    let mut seen_clsids: HashSet<String> = nodes
        .iter()
        .map(|n| n.clsid.to_ascii_uppercase())
        .collect();
    seen_clsids.insert(CLSID_HOME.to_ascii_uppercase());
    seen_clsids.insert(CLSID_QUICK_ACCESS.to_ascii_uppercase());

    if let Ok(ns_key) =
        hive_root(RegistryHive::Hkcu).open_subkey_with_flags(DESKTOP_NS_KEY, KEY_READ)
    {
        for sub_name in ns_key.enum_keys().flatten() {
            let trimmed = sub_name.trim();
            if !is_clsid(trimmed) {
                continue;
            }
            let upper = trimmed.to_ascii_uppercase();
            if !seen_clsids.insert(upper.clone()) {
                continue;
            }
            let raw_default = ns_key
                .open_subkey_with_flags(trimmed, KEY_READ)
                .ok()
                .and_then(|k| k.get_value::<String, _>("").ok());
            let (title_ru, title_en, desc_ru, desc_en) =
                resolve_dynamic_node_meta(trimmed, raw_default.as_deref());
            let (ne_cu, ne_lm) = non_enum_hidden(trimmed);
            let visible = clsid_pinned_effective(trimmed, true) && !ne_cu && !ne_lm;

            nodes.push(NavNode {
                id: format!("cloud:{upper}"),
                clsid: trimmed.to_string(),
                group: NavNodeGroup::Cloud,
                title_ru,
                title_en,
                desc_ru,
                desc_en,
                visible,
                factory_default: true,
                health: NavHealth::Ok,
                issues_ru: Vec::new(),
                issues_en: Vec::new(),
                requires_elevation_to_toggle: !visible && (ne_cu || ne_lm),
            });
        }
    }

    let onedrive_upper = CLSID_ONEDRIVE.to_ascii_uppercase();
    let onedrive_bag = format!(r"{}\Instance\InitPropertyBag", clsid_hkcu_path(CLSID_ONEDRIVE));
    if !seen_clsids.contains(&onedrive_upper) && subkey_exists(RegistryHive::Hkcu, &onedrive_bag) {
        let (ne_cu, ne_lm) = non_enum_hidden(CLSID_ONEDRIVE);
        let visible = clsid_pinned_effective(CLSID_ONEDRIVE, true) && !ne_cu && !ne_lm;
        nodes.push(NavNode {
            id: format!("cloud:{onedrive_upper}"),
            clsid: CLSID_ONEDRIVE.to_string(),
            group: NavNodeGroup::Cloud,
            title_ru: "OneDrive".to_string(),
            title_en: "OneDrive".to_string(),
            desc_ru: "Встроенный узел облака OneDrive в боковой панели Проводника.".to_string(),
            desc_en: "Built-in OneDrive node in Explorer's navigation pane.".to_string(),
            visible,
            factory_default: true,
            health: NavHealth::Ok,
            issues_ru: Vec::new(),
            issues_en: Vec::new(),
            requires_elevation_to_toggle: !visible && (ne_cu || ne_lm),
        });
    }

    let behavior = NavBehavior {
        open_to_this_pc: read_dword(RegistryHive::Hkcu, EXPLORER_ADV_KEY, "LaunchTo") == Some(1),
        show_recent_files: read_dword(RegistryHive::Hkcu, EXPLORER_KEY, "ShowRecent") != Some(0),
        show_frequent_folders: read_dword(RegistryHive::Hkcu, EXPLORER_KEY, "ShowFrequent")
            != Some(0),
        show_all_folders: read_dword(RegistryHive::Hkcu, EXPLORER_ADV_KEY, "NavPaneShowAllFolders")
            == Some(1),
        expand_to_current: read_dword(
            RegistryHive::Hkcu,
            EXPLORER_ADV_KEY,
            "NavPaneExpandToCurrentFolder",
        ) == Some(1),
    };

    let qa_cache = inspect_qa_cache();
    if qa_cache.exists && qa_cache.size_bytes >= QA_CACHE_WARN_BYTES {
        let kb = (qa_cache.size_bytes + 512) / 1024;
        anomalies.push(NavAnomaly {
            code: "qa_cache_bloated".to_string(),
            severity: NavHealth::Conflict,
            title_ru: format!("Кэш Быстрого доступа разросся ({kb} КБ)"),
            title_en: format!("Quick Access cache is oversized ({kb} KB)"),
            detail_ru: "Файл f01b4d95cf55d32a.automaticDestinations-ms превышает обычный размер и может вызывать задержку появления новых закреплённых папок. Сброс кэша (с авто-бэкапом) решает проблему.".to_string(),
            detail_en: "f01b4d95cf55d32a.automaticDestinations-ms is unusually large and may delay newly pinned folders. Resetting the cache (with auto-backup) fixes this.".to_string(),
            auto_fixable: true,
        });
    }

    NavigationState {
        is_win11,
        os_build: win.build,
        nodes,
        behavior,
        anomalies,
        qa_cache,
    }
}

fn clear_non_enum(clsid: &str, label: &str, out: &mut Vec<RegMutation>) {
    out.push(RegMutation {
        hive: RegistryHive::Hkcu,
        subkey: NON_ENUM_KEY.to_string(),
        value_name: clsid.to_string(),
        target: RegValueSnapshot::Missing,
        label: label.to_string(),
    });
    out.push(RegMutation {
        hive: RegistryHive::Hklm,
        subkey: NON_ENUM_KEY.to_string(),
        value_name: clsid.to_string(),
        target: RegValueSnapshot::Missing,
        label: label.to_string(),
    });
}

fn clear_no_recent_docs_policy(label: &str, out: &mut Vec<RegMutation>) {
    out.push(RegMutation {
        hive: RegistryHive::Hkcu,
        subkey: POLICIES_EXPLORER_KEY.to_string(),
        value_name: "NoRecentDocsHistory".to_string(),
        target: RegValueSnapshot::Missing,
        label: label.to_string(),
    });
    out.push(RegMutation {
        hive: RegistryHive::Hklm,
        subkey: POLICIES_EXPLORER_KEY.to_string(),
        value_name: "NoRecentDocsHistory".to_string(),
        target: RegValueSnapshot::Missing,
        label: label.to_string(),
    });
}

fn ensure_win11_home_namespaces(os_build: u32, label: &str, out: &mut Vec<RegMutation>) {
    if os_build < BUILD_WIN11_22H2 {
        return;
    }

    let ns_primary = format!(r"{DESKTOP_NS_KEY}\{CLSID_HOME}");

    if os_build >= BUILD_WIN11_24H2 {
        if !subkey_exists(RegistryHive::Hklm, &ns_primary) {
            out.push(RegMutation {
                hive: RegistryHive::Hklm,
                subkey: ns_primary.clone(),
                value_name: String::new(),
                target: RegValueSnapshot::String("CLSID_MSGraphHomeFolder".to_string()),
                label: label.to_string(),
            });
        }
        out.push(RegMutation {
            hive: RegistryHive::Hklm,
            subkey: ns_primary,
            value_name: "HiddenByDefault".to_string(),
            target: RegValueSnapshot::Missing,
            label: label.to_string(),
        });
        return;
    }

    let ns_win11 = format!(r"{NS_HOME_WIN11_KEY}\{CLSID_HOME}");
    if !subkey_exists(RegistryHive::Hklm, &ns_win11) {
        out.push(RegMutation {
            hive: RegistryHive::Hklm,
            subkey: ns_win11.clone(),
            value_name: String::new(),
            target: RegValueSnapshot::String("CLSID_MSGraphHomeFolder".to_string()),
            label: label.to_string(),
        });
    }
    out.push(RegMutation {
        hive: RegistryHive::Hklm,
        subkey: ns_win11,
        value_name: "HiddenByDefault".to_string(),
        target: RegValueSnapshot::Missing,
        label: label.to_string(),
    });
    if !subkey_exists(RegistryHive::Hklm, &ns_primary) {
        out.push(RegMutation {
            hive: RegistryHive::Hklm,
            subkey: ns_primary.clone(),
            value_name: String::new(),
            target: RegValueSnapshot::String("CLSID_MSGraphHomeFolder".to_string()),
            label: label.to_string(),
        });
        out.push(RegMutation {
            hive: RegistryHive::Hklm,
            subkey: ns_primary,
            value_name: "HiddenByDefault".to_string(),
            target: RegValueSnapshot::Dword(1),
            label: label.to_string(),
        });
    }
}

fn ensure_win11_gallery_namespaces(os_build: u32, label: &str, out: &mut Vec<RegMutation>) {
    if os_build < BUILD_WIN11_22H2 {
        return;
    }

    let gal_ns_desktop = format!(r"{DESKTOP_NS_KEY}\{CLSID_GALLERY}");

    if os_build >= BUILD_WIN11_24H2 {
        if !subkey_exists(RegistryHive::Hklm, &gal_ns_desktop) {
            out.push(RegMutation {
                hive: RegistryHive::Hklm,
                subkey: gal_ns_desktop.clone(),
                value_name: String::new(),
                target: RegValueSnapshot::String(CLSID_GALLERY.to_string()),
                label: label.to_string(),
            });
        }
        out.push(RegMutation {
            hive: RegistryHive::Hklm,
            subkey: gal_ns_desktop,
            value_name: "HiddenByDefault".to_string(),
            target: RegValueSnapshot::Missing,
            label: label.to_string(),
        });
        return;
    }

    let gal_ns_win11 = format!(r"{NS_GALLERY_WIN11_KEY}\{CLSID_GALLERY}");
    if !subkey_exists(RegistryHive::Hklm, &gal_ns_win11) {
        out.push(RegMutation {
            hive: RegistryHive::Hklm,
            subkey: gal_ns_win11.clone(),
            value_name: String::new(),
            target: RegValueSnapshot::String("Gallery".to_string()),
            label: label.to_string(),
        });
    }
    out.push(RegMutation {
        hive: RegistryHive::Hklm,
        subkey: gal_ns_win11,
        value_name: "HiddenByDefault".to_string(),
        target: RegValueSnapshot::Missing,
        label: label.to_string(),
    });
    if !subkey_exists(RegistryHive::Hklm, &gal_ns_desktop) {
        out.push(RegMutation {
            hive: RegistryHive::Hklm,
            subkey: gal_ns_desktop.clone(),
            value_name: String::new(),
            target: RegValueSnapshot::String(CLSID_GALLERY.to_string()),
            label: label.to_string(),
        });
        out.push(RegMutation {
            hive: RegistryHive::Hklm,
            subkey: gal_ns_desktop,
            value_name: "HiddenByDefault".to_string(),
            target: RegValueSnapshot::Dword(1),
            label: label.to_string(),
        });
    }
}

fn pinned_restore_target(clsid: &str) -> RegValueSnapshot {
    if clsid_pinned_hklm_disabled(clsid) {
        RegValueSnapshot::Dword(1)
    } else {
        RegValueSnapshot::Missing
    }
}

pub fn build_nav_node_toggle_plan(
    backups_dir: &Path,
    node_id: &str,
    enable: bool,
) -> Result<ApplyPlan, String> {
    let state = scan_navigation_pane();
    let is_win11_home = has_win11_home(state.is_win11, state.os_build);
    let node = state
        .nodes
        .iter()
        .find(|n| n.id == node_id)
        .ok_or_else(|| format!("Navigation node not found: {node_id}"))?;

    let mut mutations = Vec::new();
    let label = node.title_en.clone();

    match node.id.as_str() {
        "home" => {
            if enable {
                mutations.push(RegMutation {
                    hive: RegistryHive::Hkcu,
                    subkey: EXPLORER_KEY.to_string(),
                    value_name: "HubMode".to_string(),
                    target: RegValueSnapshot::Missing,
                    label: label.clone(),
                });
                mutations.push(RegMutation {
                    hive: RegistryHive::Hklm,
                    subkey: EXPLORER_KEY.to_string(),
                    value_name: "HubMode".to_string(),
                    target: RegValueSnapshot::Missing,
                    label: label.clone(),
                });
                if is_win11_home {
                    clear_non_enum(CLSID_HOME, &label, &mut mutations);
                }
                clear_non_enum(CLSID_QUICK_ACCESS, &label, &mut mutations);
                clear_no_recent_docs_policy("NoRecentDocsHistory", &mut mutations);
                if is_win11_home {
                    mutations.push(RegMutation {
                        hive: RegistryHive::Hkcu,
                        subkey: clsid_hkcu_path(CLSID_HOME),
                        value_name: "System.IsPinnedToNameSpaceTree".to_string(),
                        target: pinned_restore_target(CLSID_HOME),
                        label: label.clone(),
                    });
                }
                mutations.push(RegMutation {
                    hive: RegistryHive::Hkcu,
                    subkey: clsid_hkcu_path(CLSID_QUICK_ACCESS),
                    value_name: "System.IsPinnedToNameSpaceTree".to_string(),
                    target: pinned_restore_target(CLSID_QUICK_ACCESS),
                    label: label.clone(),
                });
                mutations.push(RegMutation {
                    hive: RegistryHive::Hkcu,
                    subkey: format!(r"Software\Classes\CLSID\{CLSID_QUICK_ACCESS}\ShellFolder"),
                    value_name: "Attributes".to_string(),
                    target: RegValueSnapshot::Missing,
                    label: label.clone(),
                });
                if is_win11_home {
                    ensure_win11_home_namespaces(state.os_build, &label, &mut mutations);
                }
                if read_dword(RegistryHive::Hkcu, EXPLORER_ADV_KEY, "Start_TrackDocs") == Some(0) {
                    mutations.push(RegMutation {
                        hive: RegistryHive::Hkcu,
                        subkey: EXPLORER_ADV_KEY.to_string(),
                        value_name: "Start_TrackDocs".to_string(),
                        target: RegValueSnapshot::Dword(1),
                        label: "Start_TrackDocs".to_string(),
                    });
                }
            } else if is_win11_home {
                mutations.push(RegMutation {
                    hive: RegistryHive::Hkcu,
                    subkey: clsid_hkcu_path(CLSID_HOME),
                    value_name: "System.IsPinnedToNameSpaceTree".to_string(),
                    target: RegValueSnapshot::Dword(0),
                    label: label.clone(),
                });
            } else {
                mutations.push(RegMutation {
                    hive: RegistryHive::Hklm,
                    subkey: EXPLORER_KEY.to_string(),
                    value_name: "HubMode".to_string(),
                    target: RegValueSnapshot::Dword(1),
                    label: label.clone(),
                });
            }
        }
        "gallery" => {
            if enable {
                clear_non_enum(CLSID_GALLERY, &label, &mut mutations);
                mutations.push(RegMutation {
                    hive: RegistryHive::Hkcu,
                    subkey: clsid_hkcu_path(CLSID_GALLERY),
                    value_name: "System.IsPinnedToNameSpaceTree".to_string(),
                    target: pinned_restore_target(CLSID_GALLERY),
                    label: label.clone(),
                });
                ensure_win11_gallery_namespaces(state.os_build, &label, &mut mutations);
            } else {
                mutations.push(RegMutation {
                    hive: RegistryHive::Hkcu,
                    subkey: clsid_hkcu_path(CLSID_GALLERY),
                    value_name: "System.IsPinnedToNameSpaceTree".to_string(),
                    target: RegValueSnapshot::Dword(0),
                    label: label.clone(),
                });
            }
        }
        "libraries" | "recycle_bin" => {
            if enable {
                clear_non_enum(&node.clsid, &label, &mut mutations);
            }
            mutations.push(RegMutation {
                hive: RegistryHive::Hkcu,
                subkey: clsid_hkcu_path(&node.clsid),
                value_name: "System.IsPinnedToNameSpaceTree".to_string(),
                target: if enable {
                    RegValueSnapshot::Dword(1)
                } else {
                    RegValueSnapshot::Missing
                },
                label: label.clone(),
            });
        }
        _ => {
            if enable {
                clear_non_enum(&node.clsid, &label, &mut mutations);
            }
            mutations.push(RegMutation {
                hive: RegistryHive::Hkcu,
                subkey: clsid_hkcu_path(&node.clsid),
                value_name: "System.IsPinnedToNameSpaceTree".to_string(),
                target: if enable && node.group == NavNodeGroup::Core {
                    pinned_restore_target(&node.clsid)
                } else {
                    RegValueSnapshot::Dword(if enable { 1 } else { 0 })
                },
                label: label.clone(),
            });
        }
    }

    let filtered = filter_noop_mutations(mutations);
    let (summary_ru, summary_en) = if enable {
        (
            format!("Навигация · показать: {}", node.title_ru),
            format!("Navigation · show: {}", node.title_en),
        )
    } else {
        (
            format!("Навигация · скрыть: {}", node.title_ru),
            format!("Navigation · hide: {}", node.title_en),
        )
    };

    Ok(ApplyPlan {
        summary_ru,
        summary_en,
        backups_dir: backups_dir.to_path_buf(),
        mutations: filtered,
        needs_explorer_restart: true,
    })
}

pub fn build_nav_behavior_plan(
    backups_dir: &Path,
    key_id: &str,
    enabled: bool,
) -> Result<ApplyPlan, String> {
    let (subkey, value_name, target_dword, title_ru, title_en) = match key_id {
        "open_to_this_pc" => (
            EXPLORER_ADV_KEY,
            "LaunchTo",
            if enabled { 1 } else { 2 },
            "Открывать Проводник в «Этот компьютер»",
            "Open File Explorer to This PC",
        ),
        "show_recent_files" => (
            EXPLORER_KEY,
            "ShowRecent",
            if enabled { 1 } else { 0 },
            "Показывать недавние файлы",
            "Show recently used files",
        ),
        "show_frequent_folders" => (
            EXPLORER_KEY,
            "ShowFrequent",
            if enabled { 1 } else { 0 },
            "Показывать частые папки",
            "Show frequently used folders",
        ),
        "show_all_folders" => (
            EXPLORER_ADV_KEY,
            "NavPaneShowAllFolders",
            if enabled { 1 } else { 0 },
            "Показывать все папки в дереве",
            "Show all folders in navigation pane",
        ),
        "expand_to_current" => (
            EXPLORER_ADV_KEY,
            "NavPaneExpandToCurrentFolder",
            if enabled { 1 } else { 0 },
            "Раскрывать до открытой папки",
            "Expand to open folder",
        ),
        other => return Err(format!("Unknown navigation behavior key: {other}")),
    };

    let mutations = filter_noop_mutations(vec![RegMutation {
        hive: RegistryHive::Hkcu,
        subkey: subkey.to_string(),
        value_name: value_name.to_string(),
        target: RegValueSnapshot::Dword(target_dword),
        label: title_en.to_string(),
    }]);

    Ok(ApplyPlan {
        summary_ru: format!("Навигация · {title_ru}"),
        summary_en: format!("Navigation · {title_en}"),
        backups_dir: backups_dir.to_path_buf(),
        mutations,
        needs_explorer_restart: false,
    })
}

pub fn build_navigation_factory_reset_plan(backups_dir: &Path) -> ApplyPlan {
    let state = scan_navigation_pane();
    let is_win11_home = has_win11_home(state.is_win11, state.os_build);
    let mut mutations = Vec::new();

    mutations.push(RegMutation {
        hive: RegistryHive::Hkcu,
        subkey: EXPLORER_KEY.to_string(),
        value_name: "HubMode".to_string(),
        target: RegValueSnapshot::Missing,
        label: "HubMode (HKCU)".to_string(),
    });
    mutations.push(RegMutation {
        hive: RegistryHive::Hklm,
        subkey: EXPLORER_KEY.to_string(),
        value_name: "HubMode".to_string(),
        target: RegValueSnapshot::Missing,
        label: "HubMode (HKLM)".to_string(),
    });
    clear_no_recent_docs_policy("NoRecentDocsHistory", &mut mutations);

    for clsid in [
        CLSID_HOME,
        CLSID_QUICK_ACCESS,
        CLSID_GALLERY,
        CLSID_THIS_PC,
        CLSID_LIBRARIES,
        CLSID_NETWORK,
        CLSID_LINUX_WSL,
    ] {
        clear_non_enum(clsid, "Policies\\NonEnum", &mut mutations);
    }

    for clsid in [
        CLSID_HOME,
        CLSID_QUICK_ACCESS,
        CLSID_GALLERY,
        CLSID_THIS_PC,
        CLSID_LIBRARIES,
        CLSID_NETWORK,
        CLSID_RECYCLE_BIN,
        CLSID_LINUX_WSL,
    ] {
        mutations.push(RegMutation {
            hive: RegistryHive::Hkcu,
            subkey: clsid_hkcu_path(clsid),
            value_name: "System.IsPinnedToNameSpaceTree".to_string(),
            target: RegValueSnapshot::Missing,
            label: format!("IsPinned {clsid}"),
        });
    }

    mutations.push(RegMutation {
        hive: RegistryHive::Hkcu,
        subkey: format!(r"Software\Classes\CLSID\{CLSID_QUICK_ACCESS}\ShellFolder"),
        value_name: "Attributes".to_string(),
        target: RegValueSnapshot::Missing,
        label: "Quick Access Attributes (HKCU)".to_string(),
    });

    if is_win11_home {
        ensure_win11_home_namespaces(state.os_build, "Restore Home NameSpace", &mut mutations);
        ensure_win11_gallery_namespaces(
            state.os_build,
            "Restore Gallery NameSpace",
            &mut mutations,
        );
    }

    for node in &state.nodes {
        if node.group == NavNodeGroup::Cloud && node.id.starts_with("cloud:") {
            clear_non_enum(&node.clsid, &node.title_en, &mut mutations);
            mutations.push(RegMutation {
                hive: RegistryHive::Hkcu,
                subkey: clsid_hkcu_path(&node.clsid),
                value_name: "System.IsPinnedToNameSpaceTree".to_string(),
                target: RegValueSnapshot::Dword(1),
                label: node.title_en.clone(),
            });
        }
    }

    if state.behavior.open_to_this_pc {
        mutations.push(RegMutation {
            hive: RegistryHive::Hkcu,
            subkey: EXPLORER_ADV_KEY.to_string(),
            value_name: "LaunchTo".to_string(),
            target: RegValueSnapshot::Dword(2),
            label: "LaunchTo (Home / Quick Access)".to_string(),
        });
    }
    if !state.behavior.show_recent_files {
        mutations.push(RegMutation {
            hive: RegistryHive::Hkcu,
            subkey: EXPLORER_KEY.to_string(),
            value_name: "ShowRecent".to_string(),
            target: RegValueSnapshot::Dword(1),
            label: "ShowRecent".to_string(),
        });
    }
    if !state.behavior.show_frequent_folders {
        mutations.push(RegMutation {
            hive: RegistryHive::Hkcu,
            subkey: EXPLORER_KEY.to_string(),
            value_name: "ShowFrequent".to_string(),
            target: RegValueSnapshot::Dword(1),
            label: "ShowFrequent".to_string(),
        });
    }
    if state.behavior.show_all_folders {
        mutations.push(RegMutation {
            hive: RegistryHive::Hkcu,
            subkey: EXPLORER_ADV_KEY.to_string(),
            value_name: "NavPaneShowAllFolders".to_string(),
            target: RegValueSnapshot::Dword(0),
            label: "NavPaneShowAllFolders".to_string(),
        });
    }
    if state.behavior.expand_to_current {
        mutations.push(RegMutation {
            hive: RegistryHive::Hkcu,
            subkey: EXPLORER_ADV_KEY.to_string(),
            value_name: "NavPaneExpandToCurrentFolder".to_string(),
            target: RegValueSnapshot::Dword(0),
            label: "NavPaneExpandToCurrentFolder".to_string(),
        });
    }

    if read_dword(RegistryHive::Hkcu, EXPLORER_ADV_KEY, "Start_TrackDocs") == Some(0) {
        mutations.push(RegMutation {
            hive: RegistryHive::Hkcu,
            subkey: EXPLORER_ADV_KEY.to_string(),
            value_name: "Start_TrackDocs".to_string(),
            target: RegValueSnapshot::Dword(1),
            label: "Start_TrackDocs".to_string(),
        });
    }

    mutations.push(RegMutation {
        hive: RegistryHive::Hkcu,
        subkey: NAV_PANE_KEY.to_string(),
        value_name: "ExpandedState".to_string(),
        target: RegValueSnapshot::Missing,
        label: "NavPane ExpandedState".to_string(),
    });

    ApplyPlan {
        summary_ru: "Заводской сброс области навигации Проводника".to_string(),
        summary_en: "Explorer navigation pane factory reset".to_string(),
        backups_dir: backups_dir.to_path_buf(),
        mutations: filter_noop_mutations(mutations),
        needs_explorer_restart: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_win10_and_win11_namespace_matrix() {
        assert!(is_home_namespace_ok(false, 19045, false, true, false, true));
        assert!(is_home_namespace_ok(true, 22000, false, false, false, false));

        assert!(is_home_namespace_ok(true, 22631, true, true, true, false));
        assert!(!is_home_namespace_ok(true, 22631, true, true, false, false));
        assert!(!is_home_namespace_ok(true, 22631, true, true, true, true));

        assert!(!is_home_namespace_ok(true, 26100, true, true, true, false));
        assert!(is_home_namespace_ok(true, 26100, true, false, false, false));
        assert!(!is_home_namespace_ok(true, 26300, false, false, true, false));

        assert!(is_gallery_namespace_ok(22631, true, true, true, false));
        assert!(!is_gallery_namespace_ok(22631, true, true, false, false));
        assert!(!is_gallery_namespace_ok(26100, true, true, true, false));
        assert!(is_gallery_namespace_ok(26300, true, false, false, false));

        assert!(is_clsid(CLSID_HOME));
        assert!(!is_clsid("{not-a-valid-guid-with-38-characters!}"));
    }

    #[test]
    fn scans_real_navigation_pane_and_diagnostics() {
        let state = scan_navigation_pane();
        println!(
            "OS: Win{} build {} | nodes={} | anomalies={}",
            if state.is_win11 { 11 } else { 10 },
            state.os_build,
            state.nodes.len(),
            state.anomalies.len()
        );
        for node in &state.nodes {
            println!(
                "  [{:?} | {:?}] {} -> visible={} (uac={}) issues={:?}",
                node.group,
                node.health,
                node.title_ru,
                node.visible,
                node.requires_elevation_to_toggle,
                node.issues_ru
            );
        }
        for anomaly in &state.anomalies {
            println!(
                "  ANOMALY [{:?} | fix={}] {}: {}",
                anomaly.severity, anomaly.auto_fixable, anomaly.title_ru, anomaly.detail_ru
            );
        }
        println!(
            "  QA Cache: exists={} size={} path={}",
            state.qa_cache.exists, state.qa_cache.size_bytes, state.qa_cache.path
        );

        let reset_plan = build_navigation_factory_reset_plan(&std::env::temp_dir());
        println!(
            "  Factory reset would change {} registry values",
            reset_plan.mutations.len()
        );
        for m in &reset_plan.mutations {
            println!(
                "    -> {:?}\\{}\\{} => {:?}",
                m.hive, m.subkey, m.value_name, m.target
            );
        }

        assert!(state.nodes.iter().any(|n| n.id == "home"));
        assert!(state.nodes.iter().any(|n| n.id == "this_pc"));
    }

    #[test]
    fn filters_dot_names_and_extracts_target_folder_name() {
        assert!(!is_usable_display_name("."));
        assert!(!is_usable_display_name(".."));
        assert!(!is_usable_display_name("@shell32.dll,-1"));
        assert!(is_usable_display_name("Galaxy S24"));
        assert_eq!(
            folder_name_from_target_path(r"C:\Users\User\CrossDevice\Galaxy S24\storage\"),
            Some("storage".to_string())
        );
        assert_eq!(
            folder_name_from_target_path(r"C:\Users\User\CrossDevice\Pixel 8"),
            Some("Pixel 8".to_string())
        );
    }
}