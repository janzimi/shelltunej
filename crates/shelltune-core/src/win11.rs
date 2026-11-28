use crate::known::RiskLevel;
use serde::{Deserialize, Serialize};
use shelltune_interop::{resolve_mui_string, windows_version};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

const PACKAGES_SUBKEY: &str =
    r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";
const PACKAGED_COM_SUBKEY: &str = r"Software\Classes\PackagedCom\Package";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Win11MenuEntry {
    pub package_full_name: String,
    pub package_display_name: String,
    pub verb_id: String,
    pub clsid: String,
    pub item_types: Vec<String>,
    pub dll_path: Option<String>,
    pub exe_path: Option<String>,
    pub is_windows_package: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Win11KnownMeta {
    pub title_ru: &'static str,
    pub title_en: &'static str,
    pub desc_ru: &'static str,
    pub desc_en: &'static str,
    pub risk: RiskLevel,
}

#[derive(Debug)]
struct ManifestVerb {
    item_type: String,
    verb_id: String,
    clsid: String,
}

#[derive(Debug, Default)]
struct ParsedManifest {
    display_name: Option<String>,
    executable: Option<String>,
    verbs: Vec<ManifestVerb>,
}

pub fn lookup_win11_meta(clsid: &str) -> Option<Win11KnownMeta> {
    match clsid.to_ascii_uppercase().as_str() {
        "{9F156763-7844-4DC4-B2B1-901F640F5155}" | "{E2BF9676-5F8F-435C-97EB-11607A5BEDF7}" => {
            Some(Win11KnownMeta {
                title_ru: "Открыть в Терминале",
                title_en: "Open in Terminal",
                desc_ru: "Запуск Windows Terminal прямо в выбранной папке.",
                desc_en: "Opens Windows Terminal in the selected folder.",
                risk: RiskLevel::Safe,
            })
        }
        "{CA6CC9F1-867A-481E-951E-A28C5E4F01EA}" => Some(Win11KnownMeta {
            title_ru: "Изменить в Блокноте",
            title_en: "Edit in Notepad",
            desc_ru: "Быстрое открытие файла в современном Блокноте Windows 11.",
            desc_en: "Opens the selected file in Windows 11 Notepad.",
            risk: RiskLevel::Safe,
        }),
        "{2430F218-B743-4FD6-97BF-5C76541B4AE9}" => Some(Win11KnownMeta {
            title_ru: "Изменить в Paint",
            title_en: "Edit with Paint",
            desc_ru: "Открытие изображения в графическом редакторе Paint.",
            desc_en: "Opens the image in Microsoft Paint.",
            risk: RiskLevel::Safe,
        }),
        "{BFE0E2A4-C70C-4AD7-AC3D-10D1ECEBB5B4}" => Some(Win11KnownMeta {
            title_ru: "Изменить в «Фотографиях»",
            title_en: "Edit with Photos",
            desc_ru: "Редактирование и просмотр изображений в приложении «Фотографии».",
            desc_en: "Edits images using the Microsoft Photos app.",
            risk: RiskLevel::Safe,
        }),
        "{15589FA6-768B-4826-97B8-D12DE265B3BB}" => Some(Win11KnownMeta {
            title_ru: "Bing Wallpaper",
            title_en: "Bing Wallpaper",
            desc_ru: "Управление обоями дня Bing из контекстного меню Рабочего стола.",
            desc_en: "Bing daily wallpaper controls in the background context menu.",
            risk: RiskLevel::Safe,
        }),
        "{8AB635F8-9A67-4698-AB99-784AD929F3B4}" => Some(Win11KnownMeta {
            title_ru: "Изменить в Clipchamp",
            title_en: "Edit with Clipchamp",
            desc_ru: "Открытие видеофайла во встроенном видеоредакторе Clipchamp.",
            desc_en: "Opens video files in Microsoft Clipchamp.",
            risk: RiskLevel::Safe,
        }),
        "{51B4D7E5-7568-4234-B4BB-47FB3C016A69}" => Some(Win11KnownMeta {
            title_ru: "Изменить размер изображений (PowerToys)",
            title_en: "Resize with Image Resizer (PowerToys)",
            desc_ru: "Пакетное изменение размера картинок через PowerToys.",
            desc_en: "Batch-resizes selected images via PowerToys.",
            risk: RiskLevel::Safe,
        }),
        "{0440049F-D1DC-4E46-B27B-98393D79486B}" => Some(Win11KnownMeta {
            title_ru: "PowerRename (PowerToys)",
            title_en: "PowerRename (PowerToys)",
            desc_ru: "Массовое переименование файлов по шаблону и регулярным выражениям.",
            desc_en: "Bulk file renaming using search/replace and regex.",
            risk: RiskLevel::Safe,
        }),
        "{84D68575-E186-46AD-B0CB-BAEB45EE29C0}" => Some(Win11KnownMeta {
            title_ru: "Разблокировать с File Locksmith (PowerToys)",
            title_en: "Unlock with File Locksmith (PowerToys)",
            desc_ru: "Показывает, какие процессы удерживают выбранный файл или папку.",
            desc_en: "Shows which processes are locking the selected file or folder.",
            risk: RiskLevel::Safe,
        }),
        _ => None,
    }
}

pub fn entry_matches_scope(entry: &Win11MenuEntry, scope_id: &str) -> bool {
    if scope_id == "win11_all" {
        return true;
    }

    for raw in &entry.item_types {
        let t = raw.trim().to_ascii_lowercase();
        let matched = match scope_id {
            "all_files" => t == "*" || t == "allfilesystemobjects",
            "directory" => t == "directory" || t == "folder" || t == "allfilesystemobjects",
            "directory_background" => t == r"directory\background",
            "desktop_background" => t == "desktopbackground" || t == r"directory\background",
            "drive" => t == "drive" || t == "folder" || t == "allfilesystemobjects",
            other => {
                if let Some(ext) = other.strip_prefix("ext:") {
                    t == ext.to_ascii_lowercase()
                } else {
                    false
                }
            }
        };
        if matched {
            return true;
        }
    }

    false
}

pub fn summarize_win11_scopes(item_types: &[String]) -> Vec<String> {
    let mut scopes = Vec::new();
    let mut exts = Vec::new();

    for raw in item_types {
        let t = raw.trim();
        let lower = t.to_ascii_lowercase();
        let mapped = match lower.as_str() {
            "*" => Some("all_files"),
            "directory" | "folder" => Some("directory"),
            r"directory\background" => Some("directory_background"),
            "desktopbackground" => Some("desktop_background"),
            "drive" => Some("drive"),
            "allfilesystemobjects" => {
                if !scopes.iter().any(|s| s == "all_files") {
                    scopes.push("all_files".to_string());
                }
                Some("directory")
            }
            _ if lower.starts_with('.') => {
                exts.push(lower);
                None
            }
            _ => None,
        };
        if let Some(s) = mapped {
            if !scopes.iter().any(|x| x == s) {
                scopes.push(s.to_string());
            }
        }
    }

    if !exts.is_empty() {
        exts.sort();
        exts.dedup();
        if exts.len() <= 3 {
            scopes.extend(exts);
        } else {
            let preview = exts[..2].join(", ");
            scopes.push(format!("{preview} (+{})", exts.len() - 2));
        }
    }

    scopes
}

fn normalize_clsid(raw: &str) -> Option<String> {
    let stripped = raw.trim().trim_start_matches('{').trim_end_matches('}');
    if stripped.len() != 36 {
        return None;
    }
    let bytes = stripped.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        let is_dash = matches!(i, 8 | 13 | 18 | 23);
        if is_dash {
            if b != b'-' {
                return None;
            }
        } else if !b.is_ascii_hexdigit() {
            return None;
        }
    }
    Some(format!("{{{}}}", stripped.to_ascii_uppercase()))
}

fn strip_xml_comments(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 4..];
        if let Some(end) = after.find("-->") {
            rest = &after[end + 3..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn find_tag_end(s: &str, start: usize) -> Option<usize> {
    let mut quote: Option<char> = None;
    for (rel, ch) in s[start..].char_indices() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
        } else if ch == '"' || ch == '\'' {
            quote = Some(ch);
        } else if ch == '>' {
            return Some(start + rel);
        }
    }
    None
}

fn parse_attributes(attr_str: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let bytes = attr_str.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    while i < len {
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let name_start = i;
        while i < len && !bytes[i].is_ascii_whitespace() && bytes[i] != b'=' && bytes[i] != b'/' {
            i += 1;
        }
        if name_start == i {
            i += 1;
            continue;
        }
        let name = attr_str[name_start..i].to_ascii_lowercase();

        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= len || (bytes[i] != b'"' && bytes[i] != b'\'') {
            continue;
        }
        let quote = bytes[i];
        i += 1;
        let val_start = i;
        while i < len && bytes[i] != quote {
            i += 1;
        }
        if i <= len {
            map.insert(name, attr_str[val_start..i].to_string());
        }
        if i < len {
            i += 1;
        }
    }

    map
}

fn local_tag_name(raw_name: &str) -> &str {
    raw_name.rsplit(':').next().unwrap_or(raw_name)
}

fn parse_manifest(xml_raw: &str) -> ParsedManifest {
    let xml = strip_xml_comments(xml_raw.trim_start_matches('\u{FEFF}'));
    let mut parsed = ParsedManifest::default();
    let mut current_item_type: Option<String> = None;
    let mut pos = 0usize;

    while let Some(rel_lt) = xml[pos..].find('<') {
        let lt = pos + rel_lt;
        let Some(gt) = find_tag_end(&xml, lt + 1) else {
            break;
        };
        let inner = xml[lt + 1..gt].trim();
        pos = gt + 1;

        if inner.is_empty() || inner.starts_with('?') || inner.starts_with('!') {
            continue;
        }

        if let Some(closing) = inner.strip_prefix('/') {
            let name = closing.split_whitespace().next().unwrap_or("");
            if local_tag_name(name).eq_ignore_ascii_case("ItemType") {
                current_item_type = None;
            }
            continue;
        }

        let self_closing = inner.ends_with('/');
        let body = if self_closing {
            inner[..inner.len() - 1].trim_end()
        } else {
            inner
        };

        let mut split_idx = body.len();
        for (idx, ch) in body.char_indices() {
            if ch.is_whitespace() {
                split_idx = idx;
                break;
            }
        }
        let tag_name = &body[..split_idx];
        let attr_part = &body[split_idx..];
        let local = local_tag_name(tag_name);

        if local.eq_ignore_ascii_case("DisplayName")
            && parsed.display_name.is_none()
            && !self_closing
        {
            if let Some(close_rel) = xml[pos..].find('<') {
                let text = xml[pos..pos + close_rel].trim();
                if !text.is_empty() && !text.starts_with("ms-resource:") {
                    parsed.display_name = Some(text.to_string());
                }
            }
            continue;
        }

        if local.eq_ignore_ascii_case("Application") && parsed.executable.is_none() {
            let attrs = parse_attributes(attr_part);
            if let Some(exe) = attrs.get("executable") {
                let trimmed = exe.trim();
                if !trimmed.is_empty() {
                    parsed.executable = Some(trimmed.to_string());
                }
            }
            continue;
        }

        if local.eq_ignore_ascii_case("ItemType") {
            let attrs = parse_attributes(attr_part);
            if !self_closing {
                current_item_type = attrs
                    .get("type")
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
            }
            continue;
        }

        if local.eq_ignore_ascii_case("Verb") {
            if let Some(ref item_type) = current_item_type {
                let attrs = parse_attributes(attr_part);
                if let Some(clsid) = attrs.get("clsid").and_then(|v| normalize_clsid(v)) {
                    let verb_id = attrs
                        .get("id")
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| clsid.clone());
                    parsed.verbs.push(ManifestVerb {
                        item_type: item_type.clone(),
                        verb_id,
                        clsid,
                    });
                }
            }
        }
    }

    parsed
}

fn resolve_pkg_relative(
    raw: &str,
    external_root: Option<&Path>,
    package_root: &Path,
) -> Option<String> {
    let clean = raw.trim().trim_matches('"');
    if clean.is_empty() {
        return None;
    }
    let p = Path::new(clean);
    if p.is_absolute() {
        return Some(clean.to_string());
    }
    if let Some(ext) = external_root {
        let candidate = ext.join(p);
        if candidate.exists() {
            return Some(candidate.to_string_lossy().into_owned());
        }
    }
    let candidate = package_root.join(p);
    if candidate.exists() {
        return Some(candidate.to_string_lossy().into_owned());
    }
    Some(
        external_root
            .unwrap_or(package_root)
            .join(p)
            .to_string_lossy()
            .into_owned(),
    )
}

fn read_packaged_com_dll(
    package_full_name: &str,
    clsid: &str,
    external_root: Option<&Path>,
    package_root: &Path,
) -> Option<String> {
    let subkey = format!(r"{PACKAGED_COM_SUBKEY}\{package_full_name}\Class\{clsid}");
    for root in [
        RegKey::predef(HKEY_CURRENT_USER),
        RegKey::predef(HKEY_LOCAL_MACHINE),
    ] {
        if let Ok(key) = root.open_subkey_with_flags(&subkey, KEY_READ) {
            if let Ok(raw_dll) = key.get_value::<String, _>("DllPath") {
                if let Some(resolved) = resolve_pkg_relative(&raw_dll, external_root, package_root)
                {
                    return Some(resolved);
                }
            }
        }
    }
    None
}

fn is_builtin_windows_package(pkg_name: &str) -> bool {
    let lower = pkg_name.to_ascii_lowercase();
    lower.starts_with("microsoft.windows")
        || lower.starts_with("microsoft.paint")
        || lower.starts_with("microsoft.screensketch")
        || lower.starts_with("microsoft.sechealthui")
        || lower.starts_with("microsoft.desktopappinstaller")
        || lower.starts_with("microsoftwindows.")
        || lower.starts_with("clipchamp.")
}

fn clean_package_display_name(
    raw_reg: Option<&str>,
    manifest_name: Option<&str>,
    pkg_name: &str,
) -> String {
    if let Some(raw) = raw_reg {
        let resolved = resolve_mui_string(raw).trim().to_string();
        if !resolved.is_empty()
            && !resolved.starts_with('@')
            && !resolved.starts_with("ms-resource:")
        {
            return resolved;
        }
    }
    if let Some(m) = manifest_name {
        let trimmed = m.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    pkg_name.split('_').next().unwrap_or(pkg_name).to_string()
}

pub fn scan_win11_context_menus() -> Vec<Win11MenuEntry> {
    if !windows_version().is_win11 {
        return Vec::new();
    }

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(packages_key) = hkcu.open_subkey_with_flags(PACKAGES_SUBKEY, KEY_READ) else {
        return Vec::new();
    };

    let mut grouped: BTreeMap<String, (Win11MenuEntry, BTreeSet<String>)> = BTreeMap::new();

    for pkg_name in packages_key.enum_keys().flatten() {
        let Ok(pkg_key) = packages_key.open_subkey_with_flags(&pkg_name, KEY_READ) else {
            continue;
        };
        let Ok(root_str) = pkg_key.get_value::<String, _>("PackageRootFolder") else {
            continue;
        };
        let root_path = PathBuf::from(root_str.trim());
        let manifest_path = root_path.join("AppxManifest.xml");
        let Ok(xml) = fs::read_to_string(&manifest_path) else {
            continue;
        };
        if !xml.contains("FileExplorerContextMenus") {
            continue;
        }

        let parsed = parse_manifest(&xml);
        if parsed.verbs.is_empty() {
            continue;
        }

        let reg_display = pkg_key.get_value::<String, _>("DisplayName").ok();
        let display_name = clean_package_display_name(
            reg_display.as_deref(),
            parsed.display_name.as_deref(),
            &pkg_name,
        );
        let external_root = pkg_key
            .get_value::<String, _>("ExternalLocation")
            .ok()
            .map(|s| PathBuf::from(s.trim()))
            .filter(|p| !p.as_os_str().is_empty());

        let exe_path = parsed
            .executable
            .as_deref()
            .and_then(|e| resolve_pkg_relative(e, external_root.as_deref(), &root_path));
        let is_win_pkg = is_builtin_windows_package(&pkg_name);

        for verb in parsed.verbs {
            let entry = grouped.entry(verb.clsid.clone()).or_insert_with(|| {
                let dll_path = read_packaged_com_dll(
                    &pkg_name,
                    &verb.clsid,
                    external_root.as_deref(),
                    &root_path,
                );
                (
                    Win11MenuEntry {
                        package_full_name: pkg_name.clone(),
                        package_display_name: display_name.clone(),
                        verb_id: verb.verb_id.clone(),
                        clsid: verb.clsid.clone(),
                        item_types: Vec::new(),
                        dll_path,
                        exe_path: exe_path.clone(),
                        is_windows_package: is_win_pkg,
                    },
                    BTreeSet::new(),
                )
            });
            entry.1.insert(verb.item_type);
        }
    }

    let mut result: Vec<Win11MenuEntry> = grouped
        .into_values()
        .map(|(mut entry, types)| {
            entry.item_types = types.into_iter().collect();
            entry
        })
        .collect();

    result.sort_by(|a, b| {
        a.package_display_name
            .to_ascii_lowercase()
            .cmp(&b.package_display_name.to_ascii_lowercase())
            .then_with(|| {
                a.verb_id
                    .to_ascii_lowercase()
                    .cmp(&b.verb_id.to_ascii_lowercase())
            })
    });

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_msix_context_menu_manifest() {
        let sample = r#"<?xml version="1.0" encoding="utf-8"?>
        <Package>
          <Properties><DisplayName>SampleApp</DisplayName></Properties>
          <Applications>
            <Application Id="App" Executable="SampleApp.exe">
              <Extensions>
                <desktop4:Extension Category="windows.fileExplorerContextMenus">
                  <desktop4:FileExplorerContextMenus>
                    <desktop4:ItemType Type="*">
                      <desktop4:Verb Id="OpenWithSample" Clsid="11112222-3333-4444-5555-666677778888" />
                    </desktop4:ItemType>
                    <desktop5:ItemType Type="Directory\Background">
                      <desktop5:Verb Id="OpenBg" Clsid="{11112222-3333-4444-5555-666677778888}" />
                    </desktop5:ItemType>
                  </desktop4:FileExplorerContextMenus>
                </desktop4:Extension>
              </Extensions>
            </Application>
          </Applications>
        </Package>"#;

        let parsed = parse_manifest(sample);
        assert_eq!(parsed.display_name.as_deref(), Some("SampleApp"));
        assert_eq!(parsed.executable.as_deref(), Some("SampleApp.exe"));
        assert_eq!(parsed.verbs.len(), 2);
        assert_eq!(parsed.verbs[0].clsid, "{11112222-3333-4444-5555-666677778888}");
    }

    #[test]
    fn matches_scopes_and_summarizes_extensions() {
        let entry = Win11MenuEntry {
            package_full_name: "Microsoft.Paint".into(),
            package_display_name: "Microsoft.Paint".into(),
            verb_id: "EditInPaint".into(),
            clsid: "{2430F218-B743-4FD6-97BF-5C76541B4AE9}".into(),
            item_types: vec![".bmp".into(), ".jpg".into(), ".png".into(), ".webp".into()],
            dll_path: None,
            exe_path: None,
            is_windows_package: true,
        };
        assert!(entry_matches_scope(&entry, "win11_all"));
        assert!(entry_matches_scope(&entry, "ext:.jpg"));
        assert!(!entry_matches_scope(&entry, "all_files"));
        assert_eq!(summarize_win11_scopes(&entry.item_types), vec![".bmp, .jpg (+2)"]);
        assert_eq!(lookup_win11_meta(&entry.clsid).unwrap().title_ru, "Изменить в Paint");
    }

    #[test]
    fn scans_real_win11_modern_context_menus() {
        let entries = scan_win11_context_menus();
        println!("Win11 modern context menu entries: {}", entries.len());
        for e in &entries {
            let meta = lookup_win11_meta(&e.clsid);
            println!(
                "  {} | scopes={:?}",
                meta.map(|m| m.title_ru).unwrap_or(&e.package_display_name),
                summarize_win11_scopes(&e.item_types)
            );
        }
    }
}