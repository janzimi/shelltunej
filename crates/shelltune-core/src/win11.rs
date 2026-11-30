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
    pub logo_path: Option<String>,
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
    square44_logo: Option<String>,
    package_logo: Option<String>,
    verbs: Vec<ManifestVerb>,
}

pub fn lookup_win11_meta(clsid: &str) -> Option<Win11KnownMeta> {
    match clsid.to_ascii_uppercase().as_str() {
        "{9F156763-7844-4DC4-B2B1-901F640F5155}" => Some(Win11KnownMeta {
            title_ru: "Открыть в Терминале",
            title_en: "Open in Terminal",
            desc_ru: "Запуск Windows Terminal прямо в выбранной папке.",
            desc_en: "Opens Windows Terminal in the selected folder.",
            risk: RiskLevel::Safe,
        }),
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
        "{1C6DF0C0-192A-4451-BE36-6A59A86A692E}" => Some(Win11KnownMeta {
            title_ru: "Открыть с помощью Code",
            title_en: "Open with Code",
            desc_ru: "Открывает выбранный файл или папку в Visual Studio Code.",
            desc_en: "Opens the selected file or folder in Visual Studio Code.",
            risk: RiskLevel::Safe,
        }),
        _ => None,
    }
}

fn item_type_matches_category(item_type_lower: &str, scope_id: &str) -> bool {
    match scope_id {
        "images" => matches!(
            item_type_lower,
            r"systemfileassociations\image"
                | ".jpg"
                | ".jpeg"
                | ".jpe"
                | ".jfif"
                | ".png"
                | ".webp"
                | ".bmp"
                | ".dib"
                | ".gif"
                | ".tif"
                | ".tiff"
                | ".heic"
                | ".heif"
                | ".hif"
                | ".avif"
                | ".ico"
                | ".jxl"
                | ".svg"
                | ".raw"
                | ".dng"
        ),
        "videos" => matches!(
            item_type_lower,
            r"systemfileassociations\video"
                | ".mp4"
                | ".mkv"
                | ".avi"
                | ".mov"
                | ".wmv"
                | ".webm"
                | ".m4v"
                | ".mpg"
                | ".mpeg"
                | ".flv"
                | ".3gp"
                | ".ts"
        ),
        "audio" => matches!(
            item_type_lower,
            r"systemfileassociations\audio"
                | ".mp3"
                | ".wav"
                | ".flac"
                | ".ogg"
                | ".m4a"
                | ".aac"
                | ".wma"
                | ".opus"
                | ".mid"
                | ".midi"
        ),
        "documents" => matches!(
            item_type_lower,
            r"systemfileassociations\document"
                | r"systemfileassociations\text"
                | ".docx"
                | ".doc"
                | ".xlsx"
                | ".xls"
                | ".pptx"
                | ".ppt"
                | ".pdf"
                | ".txt"
                | ".rtf"
                | ".odt"
                | ".ods"
                | ".odp"
                | ".csv"
                | ".md"
        ),
        _ => false,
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
            "recycle_bin" => t == r"clsid\{645ff040-5081-101b-9f08-00aa002f954e}",
            "images" | "videos" | "audio" | "documents" => {
                item_type_matches_category(&t, scope_id)
            }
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
            r"clsid\{645ff040-5081-101b-9f08-00aa002f954e}" => Some("recycle_bin"),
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

fn unescape_xml(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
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
                let text = unescape_xml(xml[pos..pos + close_rel].trim());
                if !text.is_empty() && !text.starts_with("ms-resource:") {
                    parsed.display_name = Some(text);
                }
            }
            continue;
        }

        if local.eq_ignore_ascii_case("Logo") && parsed.package_logo.is_none() && !self_closing {
            if let Some(close_rel) = xml[pos..].find('<') {
                let text = unescape_xml(xml[pos..pos + close_rel].trim());
                if !text.is_empty() {
                    parsed.package_logo = Some(text);
                }
            }
            continue;
        }

        if local.eq_ignore_ascii_case("Application") && parsed.executable.is_none() {
            let attrs = parse_attributes(attr_part);
            if let Some(exe) = attrs.get("executable") {
                let cleaned = unescape_xml(exe.trim());
                if !cleaned.is_empty() && !cleaned.contains('$') {
                    parsed.executable = Some(cleaned);
                }
            }
            continue;
        }

        if local.eq_ignore_ascii_case("VisualElements") {
            let attrs = parse_attributes(attr_part);
            if parsed.display_name.is_none() {
                if let Some(dn) = attrs.get("displayname") {
                    let cleaned = unescape_xml(dn.trim());
                    if !cleaned.is_empty() && !cleaned.starts_with("ms-resource:") {
                        parsed.display_name = Some(cleaned);
                    }
                }
            }
            if parsed.square44_logo.is_none() {
                if let Some(logo) = attrs
                    .get("square44x44logo")
                    .or_else(|| attrs.get("square150x150logo"))
                {
                    let cleaned = unescape_xml(logo.trim());
                    if !cleaned.is_empty() {
                        parsed.square44_logo = Some(cleaned);
                    }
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

fn windows_apps_dir() -> PathBuf {
    std::env::var_os("ProgramW6432")
        .or_else(|| std::env::var_os("ProgramFiles"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"))
        .join("WindowsApps")
}

fn load_package_manifest(
    pkg_name: &str,
    reg_root: Option<&Path>,
    reg_external: Option<PathBuf>,
) -> Option<(PathBuf, String, Option<PathBuf>)> {
    if let Some(root) = reg_root {
        if let Ok(xml) = fs::read_to_string(root.join("AppxManifest.xml")) {
            return Some((root.to_path_buf(), xml, reg_external));
        }
    }

    let wa_root = windows_apps_dir().join(pkg_name);
    if reg_root != Some(wa_root.as_path()) {
        if let Ok(xml) = fs::read_to_string(wa_root.join("AppxManifest.xml")) {
            let external = reg_external.or_else(|| reg_root.map(Path::to_path_buf));
            return Some((wa_root, xml, external));
        }
    }

    None
}

fn resolve_pkg_relative(
    raw: &str,
    external_root: Option<&Path>,
    package_root: &Path,
    require_exists: bool,
) -> Option<String> {
    let clean = raw.trim().trim_matches('"');
    if clean.is_empty() || clean.contains('$') {
        return None;
    }
    let p = Path::new(clean);
    if p.is_absolute() {
        if !require_exists || p.exists() {
            return Some(clean.to_string());
        }
        return None;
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
    if require_exists {
        None
    } else {
        Some(
            external_root
                .unwrap_or(package_root)
                .join(p)
                .to_string_lossy()
                .into_owned(),
        )
    }
}

fn has_mrt_variant(base_file: &Path) -> bool {
    let Some(parent) = base_file.parent() else {
        return false;
    };
    let Some(stem) = base_file.file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    let Some(ext) = base_file.extension().and_then(|s| s.to_str()) else {
        return false;
    };
    let prefix = format!("{}.", stem.to_ascii_lowercase());
    let Ok(entries) = fs::read_dir(parent) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(file_ext) = path.extension().and_then(|s| s.to_str()) else {
            continue;
        };
        if !file_ext.eq_ignore_ascii_case(ext) {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if file_name.to_ascii_lowercase().starts_with(&prefix) {
            return true;
        }
    }
    false
}

fn resolve_pkg_asset(
    raw: &str,
    external_root: Option<&Path>,
    package_root: &Path,
) -> Option<String> {
    let trimmed = raw.trim().trim_matches('"');
    let stripped = trimmed
        .strip_prefix("ms-appx:///")
        .or_else(|| trimmed.strip_prefix("ms-appx://"))
        .unwrap_or(trimmed);
    let normalized = stripped.replace('/', "\\");
    let clean = normalized.trim_start_matches('\\');
    if clean.is_empty() {
        return None;
    }

    let p = Path::new(clean);
    if p.is_absolute() {
        return Some(clean.to_string());
    }

    let pkg_candidate = package_root.join(p);
    if pkg_candidate.exists() {
        return Some(pkg_candidate.to_string_lossy().into_owned());
    }

    if let Some(ext) = external_root {
        let ext_candidate = ext.join(p);
        if ext_candidate.exists() {
            return Some(ext_candidate.to_string_lossy().into_owned());
        }
    }

    if has_mrt_variant(&pkg_candidate) {
        return Some(pkg_candidate.to_string_lossy().into_owned());
    }

    if let Some(ext) = external_root {
        let ext_candidate = ext.join(p);
        if has_mrt_variant(&ext_candidate) {
            return Some(ext_candidate.to_string_lossy().into_owned());
        }
    }

    None
}

fn parse_package_version(package_full_name: &str) -> (u64, u64, u64, u64) {
    let Some(ver_part) = package_full_name.split('_').nth(1) else {
        return (0, 0, 0, 0);
    };
    let mut nums = ver_part
        .split('.')
        .map(|s| s.parse::<u64>().unwrap_or(0));
    (
        nums.next().unwrap_or(0),
        nums.next().unwrap_or(0),
        nums.next().unwrap_or(0),
        nums.next().unwrap_or(0),
    )
}

fn read_packaged_com_class(
    package_full_name: &str,
    clsid: &str,
    external_root: Option<&Path>,
    package_root: &Path,
) -> (bool, Option<String>) {
    let subkey = format!(r"{PACKAGED_COM_SUBKEY}\{package_full_name}\Class\{clsid}");
    let mut registered = false;
    for root in [
        RegKey::predef(HKEY_CURRENT_USER),
        RegKey::predef(HKEY_LOCAL_MACHINE),
    ] {
        if let Ok(key) = root.open_subkey_with_flags(&subkey, KEY_READ) {
            registered = true;
            if let Ok(raw_dll) = key.get_value::<String, _>("DllPath") {
                if let Some(resolved) =
                    resolve_pkg_relative(&raw_dll, external_root, package_root, false)
                {
                    return (true, Some(resolved));
                }
            }
        }
    }
    (registered, None)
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

    type PkgRank = (bool, (u64, u64, u64, u64));
    let mut grouped: BTreeMap<String, (Win11MenuEntry, BTreeSet<String>, PkgRank)> =
        BTreeMap::new();

    for pkg_name in packages_key.enum_keys().flatten() {
        let Ok(pkg_key) = packages_key.open_subkey_with_flags(&pkg_name, KEY_READ) else {
            continue;
        };
        let reg_root = pkg_key
            .get_value::<String, _>("PackageRootFolder")
            .ok()
            .map(|s| PathBuf::from(s.trim()))
            .filter(|p| !p.as_os_str().is_empty());
        let reg_external = pkg_key
            .get_value::<String, _>("ExternalLocation")
            .ok()
            .map(|s| PathBuf::from(s.trim()))
            .filter(|p| !p.as_os_str().is_empty());

        let Some((root_path, xml, external_root)) =
            load_package_manifest(&pkg_name, reg_root.as_deref(), reg_external)
        else {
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

        let exe_path = parsed
            .executable
            .as_deref()
            .and_then(|e| resolve_pkg_relative(e, external_root.as_deref(), &root_path, true));
        let logo_path = parsed
            .square44_logo
            .as_deref()
            .and_then(|l| resolve_pkg_asset(l, external_root.as_deref(), &root_path))
            .or_else(|| {
                parsed
                    .package_logo
                    .as_deref()
                    .and_then(|l| resolve_pkg_asset(l, external_root.as_deref(), &root_path))
            });
        let is_win_pkg = is_builtin_windows_package(&pkg_name);
        let pkg_version = parse_package_version(&pkg_name);

        for verb in parsed.verbs {
            if let Some(existing) = grouped.get_mut(&verb.clsid) {
                if existing.0.package_full_name == pkg_name {
                    existing.1.insert(verb.item_type);
                    continue;
                }
                let (registered, dll_path) = read_packaged_com_class(
                    &pkg_name,
                    &verb.clsid,
                    external_root.as_deref(),
                    &root_path,
                );
                let rank = (registered, pkg_version);
                if rank > existing.2 {
                    let mut types = BTreeSet::new();
                    types.insert(verb.item_type);
                    *existing = (
                        Win11MenuEntry {
                            package_full_name: pkg_name.clone(),
                            package_display_name: display_name.clone(),
                            verb_id: verb.verb_id,
                            clsid: verb.clsid,
                            item_types: Vec::new(),
                            dll_path,
                            exe_path: exe_path.clone(),
                            logo_path: logo_path.clone(),
                            is_windows_package: is_win_pkg,
                        },
                        types,
                        rank,
                    );
                }
                continue;
            }

            let (registered, dll_path) = read_packaged_com_class(
                &pkg_name,
                &verb.clsid,
                external_root.as_deref(),
                &root_path,
            );
            let mut types = BTreeSet::new();
            types.insert(verb.item_type);
            grouped.insert(
                verb.clsid.clone(),
                (
                    Win11MenuEntry {
                        package_full_name: pkg_name.clone(),
                        package_display_name: display_name.clone(),
                        verb_id: verb.verb_id,
                        clsid: verb.clsid,
                        item_types: Vec::new(),
                        dll_path,
                        exe_path: exe_path.clone(),
                        logo_path: logo_path.clone(),
                        is_windows_package: is_win_pkg,
                    },
                    types,
                    (registered, pkg_version),
                ),
            );
        }
    }

    let mut result: Vec<Win11MenuEntry> = grouped
        .into_values()
        .map(|(mut entry, types, _)| {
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
          <Properties>
            <DisplayName>SampleApp</DisplayName>
            <Logo>Assets\StoreLogo.png</Logo>
          </Properties>
          <Applications>
            <Application Id="App" Executable="SampleApp.exe">
              <uap:VisualElements DisplayName="SampleApp" Square44x44Logo="Assets\AppList.png" />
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
        assert_eq!(parsed.square44_logo.as_deref(), Some(r"Assets\AppList.png"));
        assert_eq!(parsed.package_logo.as_deref(), Some(r"Assets\StoreLogo.png"));
        assert_eq!(parsed.verbs.len(), 2);
        assert_eq!(parsed.verbs[0].clsid, "{11112222-3333-4444-5555-666677778888}");
        assert!(
            parse_package_version("Microsoft.Paint_11.2508.2.0_x64__8wekyb3d8bbwe")
                > parse_package_version("Microsoft.Paint_11.2409.1.0_x64__8wekyb3d8bbwe")
        );
        let fallback_xml = r#"<Package><Properties><DisplayName>ms-resource:Name</DisplayName></Properties><Applications><Application Executable="$targetnametoken$.exe"><uap:VisualElements DisplayName="Docs &amp; Tools" /></Application></Applications></Package>"#;
        let parsed_fb = parse_manifest(fallback_xml);
        assert_eq!(parsed_fb.display_name.as_deref(), Some("Docs & Tools"));
        assert!(parsed_fb.executable.is_none());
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
            logo_path: None,
            is_windows_package: true,
        };
        assert!(entry_matches_scope(&entry, "win11_all"));
        assert!(entry_matches_scope(&entry, "ext:.jpg"));
        assert!(entry_matches_scope(&entry, "images"));
        assert!(!entry_matches_scope(&entry, "videos"));
        assert!(!entry_matches_scope(&entry, "audio"));
        assert!(!entry_matches_scope(&entry, "documents"));
        assert!(!entry_matches_scope(&entry, "all_files"));
        let wildcard_entry = Win11MenuEntry {
            item_types: vec!["*".into()],
            ..entry.clone()
        };
        assert!(entry_matches_scope(&wildcard_entry, "all_files"));
        assert!(!entry_matches_scope(&wildcard_entry, "images"));
        assert_eq!(summarize_win11_scopes(&entry.item_types), vec![".bmp, .jpg (+2)"]);
        assert_eq!(lookup_win11_meta(&entry.clsid).unwrap().title_ru, "Изменить в Paint");
        assert!(lookup_win11_meta("{E2BF9676-5F8F-435C-97EB-11607A5BEDF7}").is_none());
        assert_eq!(
            lookup_win11_meta("{9F156763-7844-4DC4-B2B1-901F640F5155}").unwrap().title_en,
            "Open in Terminal"
        );
    }

    #[test]
    fn scans_real_win11_modern_context_menus() {
        let entries = scan_win11_context_menus();
        println!("Win11 modern context menu entries: {}", entries.len());
        for e in &entries {
            let meta = lookup_win11_meta(&e.clsid);
            println!(
                "  {} | scopes={:?} | logo={:?}",
                meta.map(|m| m.title_ru).unwrap_or(&e.package_display_name),
                summarize_win11_scopes(&e.item_types),
                e.logo_path
            );
        }
    }
}