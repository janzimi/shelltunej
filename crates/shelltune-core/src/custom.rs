use crate::apply::{read_reg_value, ApplyPlan, RegMutation, RegValueSnapshot};
use crate::scanner::RegistryHive;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
use winreg::RegKey;

pub const MAX_CUSTOM_SUBCOMMANDS: usize = 16;

const CUSTOM_KEY_PREFIX: &str = "ShellTuneJ_";
const MANAGED_VALUE_NAME: &str = "ShellTuneJManaged";
const MANAGED_VALUE_DATA: &str = "1";
const RECYCLE_BIN_ROOT: &str = r"CLSID\{645FF040-5081-101B-9F08-00AA002F954E}";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomSubcommand {
    pub title: String,
    pub executable: String,
    #[serde(default)]
    pub arguments: String,
    #[serde(default)]
    pub icon: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomItemSpec {
    #[serde(default)]
    pub original_registry_path: Option<String>,
    pub scope: String,
    pub title: String,
    #[serde(default)]
    pub executable: String,
    #[serde(default)]
    pub arguments: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub extended: bool,
    #[serde(default)]
    pub position: Option<String>,
    #[serde(default)]
    pub is_submenu: bool,
    #[serde(default)]
    pub subcommands: Vec<CustomSubcommand>,
}

fn hkcu_subkey_exists(subkey: &str) -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(subkey, KEY_READ)
        .is_ok()
}

fn read_hkcu_string(subkey: &str, value_name: &str) -> Option<String> {
    match read_reg_value(RegistryHive::Hkcu, subkey, value_name) {
        RegValueSnapshot::String(s) | RegValueSnapshot::ExpandString(s) => Some(s),
        _ => None,
    }
}

fn contains_env_var(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if let Some(rel_end) = bytes[i + 1..].iter().position(|&b| b == b'%') {
                let name = &bytes[i + 1..i + 1 + rel_end];
                if !name.is_empty()
                    && (name[0].is_ascii_alphabetic() || name[0] == b'_')
                    && name.iter().all(|&b| {
                        b.is_ascii_alphanumeric() || matches!(b, b'_' | b'(' | b')' | b'-')
                    })
                {
                    return true;
                }
                i += 1 + rel_end;
                continue;
            }
        }
        i += 1;
    }
    false
}

fn string_reg_value(s: &str) -> RegValueSnapshot {
    if contains_env_var(s) {
        RegValueSnapshot::ExpandString(s.to_string())
    } else {
        RegValueSnapshot::String(s.to_string())
    }
}

fn normalize_executable(raw: &str) -> Result<String, String> {
    let mut exe = raw.trim();
    if exe.starts_with('"') && exe.ends_with('"') && exe.len() >= 2 {
        exe = &exe[1..exe.len() - 1];
    }
    if exe.is_empty() {
        return Err("Executable or command cannot be empty".to_string());
    }
    if exe.contains('"') {
        return Err(
            "Executable path must not contain quotes; move parameters into Arguments".to_string(),
        );
    }
    Ok(exe.to_string())
}

fn format_command_line(executable: &str, arguments: &str) -> String {
    let mut exe = executable.trim();
    if exe.starts_with('"') && exe.ends_with('"') && exe.len() >= 2 {
        exe = &exe[1..exe.len() - 1];
    }
    let quoted = if exe.contains(char::is_whitespace) || contains_env_var(exe) {
        format!("\"{exe}\"")
    } else {
        exe.to_string()
    };
    let args = arguments.trim();
    if args.is_empty() {
        quoted
    } else {
        format!("{quoted} {args}")
    }
}

fn split_command_line(raw: &str) -> (String, String) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (String::new(), String::new());
    }
    if let Some(rest) = trimmed.strip_prefix('"') {
        if let Some(end_quote) = rest.find('"') {
            let exe = rest[..end_quote].to_string();
            let args = rest[end_quote + 1..].trim().to_string();
            return (exe, args);
        }
    }
    match trimmed.find(char::is_whitespace) {
        Some(idx) => (
            trimmed[..idx].to_string(),
            trimmed[idx..].trim().to_string(),
        ),
        None => (trimmed.to_string(), String::new()),
    }
}

fn validate_icon_value(raw: &str) -> Result<Option<String>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let mut path_part = trimmed.strip_prefix('@').map(str::trim).unwrap_or(trimmed);
    if path_part.starts_with('"') && path_part.ends_with('"') && path_part.len() >= 2 {
        path_part = &path_part[1..path_part.len() - 1];
    }
    if let Some((left, right)) = path_part.rsplit_once(',') {
        if right.trim().parse::<i32>().is_ok() {
            path_part = left.trim();
        }
    }
    let clean = path_part.trim_matches('"');
    if let Some(ext) = Path::new(clean).extension().and_then(|s| s.to_str()) {
        if ext.eq_ignore_ascii_case("png") {
            return Err(
                "Classic Explorer context menus do not support .png icons; use .ico, .exe, or .dll"
                    .to_string(),
            );
        }
    }
    Ok(Some(trimmed.to_string()))
}

fn normalize_position(raw: Option<&str>) -> Result<Option<&'static str>, String> {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        None => Ok(None),
        Some(v) if v.eq_ignore_ascii_case("top") => Ok(Some("Top")),
        Some(v) if v.eq_ignore_ascii_case("bottom") => Ok(Some("Bottom")),
        Some(other) => Err(format!("Invalid menu position: {other}")),
    }
}

fn normalize_ext_scope(raw_ext: &str) -> Result<String, String> {
    let trimmed = raw_ext.trim().to_ascii_lowercase();
    let without_dot = trimmed.strip_prefix('.').unwrap_or(&trimmed);
    if without_dot.is_empty() || without_dot.len() > 32 {
        return Err("File extension must be 1 to 32 characters long".to_string());
    }
    if !without_dot
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+'))
    {
        return Err(format!("Unsupported characters in extension: .{without_dot}"));
    }
    Ok(format!(".{without_dot}"))
}

fn scope_id_to_registry_root(scope: &str) -> Result<String, String> {
    match scope.trim() {
        "all_files" => Ok("*".to_string()),
        "directory" => Ok("Directory".to_string()),
        "directory_background" => Ok(r"Directory\Background".to_string()),
        "desktop_background" => Ok("DesktopBackground".to_string()),
        "drive" => Ok("Drive".to_string()),
        "recycle_bin" => Ok(RECYCLE_BIN_ROOT.to_string()),
        "win11_all" => Err("Select a concrete Explorer scope instead of Win 11".to_string()),
        other => {
            let ext_raw = other
                .strip_prefix("ext:")
                .or_else(|| other.starts_with('.').then_some(other))
                .ok_or_else(|| format!("Unsupported scope: {other}"))?;
            let ext = normalize_ext_scope(ext_raw)?;
            Ok(format!(r"SystemFileAssociations\{ext}"))
        }
    }
}

fn registry_root_to_scope_id(scope_root: &str) -> String {
    let lower = scope_root.trim().to_ascii_lowercase();
    match lower.as_str() {
        "*" | "allfilesystemobjects" => "all_files".to_string(),
        "directory" | "folder" => "directory".to_string(),
        r"directory\background" => "directory_background".to_string(),
        "desktopbackground" => "desktop_background".to_string(),
        "drive" => "drive".to_string(),
        r"clsid\{645ff040-5081-101b-9f08-00aa002f954e}" => "recycle_bin".to_string(),
        other => {
            if let Some(ext) = other.strip_prefix(r"systemfileassociations\.") {
                format!("ext:.{ext}")
            } else if other.starts_with('.') {
                format!("ext:{other}")
            } else {
                "all_files".to_string()
            }
        }
    }
}

fn translit_cyrillic(ch: char) -> Option<&'static str> {
    Some(match ch {
        'а' => "a",
        'б' => "b",
        'в' => "v",
        'г' => "g",
        'д' => "d",
        'е' | 'ё' => "e",
        'ж' => "zh",
        'з' => "z",
        'и' | 'й' => "i",
        'к' => "k",
        'л' => "l",
        'м' => "m",
        'н' => "n",
        'о' => "o",
        'п' => "p",
        'р' => "r",
        'с' => "s",
        'т' => "t",
        'у' => "u",
        'ф' => "f",
        'х' => "h",
        'ц' => "ts",
        'ч' => "ch",
        'ш' => "sh",
        'щ' => "sch",
        'ы' => "y",
        'э' => "e",
        'ю' => "yu",
        'я' => "ya",
        'ъ' | 'ь' => "",
        _ => return None,
    })
}

fn slugify(input: &str, max_len: usize) -> String {
    let mut out = String::new();
    let mut prev_sep = true;

    for ch in input.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_sep = false;
        } else if let Some(lat) = translit_cyrillic(ch) {
            if !lat.is_empty() {
                out.push_str(lat);
                prev_sep = false;
            }
        } else if !prev_sep {
            out.push('_');
            prev_sep = true;
        }
        if out.len() >= max_len {
            break;
        }
    }

    let trimmed = out.trim_matches('_').to_string();
    if trimmed.is_empty() {
        "item".to_string()
    } else {
        trimmed
    }
}

fn parse_managed_custom_path(registry_path: &str) -> Result<(String, String), String> {
    let trimmed = registry_path.trim().trim_end_matches('\\');
    let lower = trimmed.to_ascii_lowercase();
    let prefix = r"software\classes\";
    if !lower.starts_with(prefix) {
        return Err("Custom item path must reside under Software\\Classes".to_string());
    }
    let after_classes = &trimmed[prefix.len()..];
    let after_lower = &lower[prefix.len()..];
    let marker = r"\shell\";
    let Some(shell_idx) = after_lower.rfind(marker) else {
        return Err("Custom item path must point to a shell verb key".to_string());
    };
    let scope_root = &after_classes[..shell_idx];
    let key_name = &after_classes[shell_idx + marker.len()..];
    if scope_root.is_empty()
        || key_name.contains('\\')
        || !key_name
            .to_ascii_lowercase()
            .starts_with(&CUSTOM_KEY_PREFIX.to_ascii_lowercase())
    {
        return Err("Target registry key is not a ShellTuneJ custom item".to_string());
    }
    Ok((scope_root.to_string(), key_name.to_string()))
}

fn ensure_existing_managed_item(registry_path: &str) -> Result<(String, String), String> {
    let (scope_root, key_name) = parse_managed_custom_path(registry_path)?;
    match read_hkcu_string(registry_path, MANAGED_VALUE_NAME) {
        Some(v) if v.trim() == MANAGED_VALUE_DATA => Ok((scope_root, key_name)),
        _ => Err("Target key is missing or is not managed by ShellTuneJ".to_string()),
    }
}

fn allocate_custom_key_path(scope_root: &str, title: &str) -> Result<String, String> {
    let base_slug = slugify(title, 32);
    let shell_prefix = format!(r"Software\Classes\{scope_root}\shell");
    let first = format!(r"{shell_prefix}\{CUSTOM_KEY_PREFIX}{base_slug}");
    if !hkcu_subkey_exists(&first) {
        return Ok(first);
    }
    for n in 2..=999 {
        let candidate = format!(r"{shell_prefix}\{CUSTOM_KEY_PREFIX}{base_slug}_{n}");
        if !hkcu_subkey_exists(&candidate) {
            return Ok(candidate);
        }
    }
    Err("Too many custom items with the same name in this scope".to_string())
}

fn collect_existing_tree_values(subkey: &str, out: &mut Vec<(String, String)>) {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey_with_flags(subkey, KEY_READ) else {
        return;
    };
    let children: Vec<String> = key.enum_keys().flatten().collect();
    for child in &children {
        let child_path = format!(r"{subkey}\{child}");
        collect_existing_tree_values(&child_path, out);
    }
    let values: Vec<String> = key.enum_values().flatten().map(|(name, _)| name).collect();
    if values.is_empty() && children.is_empty() {
        out.push((subkey.to_string(), String::new()));
    } else {
        for val_name in values {
            out.push((subkey.to_string(), val_name));
        }
    }
}

pub fn read_custom_item(registry_path: &str) -> Result<CustomItemSpec, String> {
    let trimmed = registry_path.trim().trim_end_matches('\\');
    let (scope_root, key_name) = ensure_existing_managed_item(trimmed)?;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(trimmed, KEY_READ)
        .map_err(|e| format!("Failed to open custom item key: {e}"))?;

    let title = read_hkcu_string(trimmed, "MUIVerb")
        .filter(|s| !s.trim().is_empty())
        .or_else(|| read_hkcu_string(trimmed, "").filter(|s| !s.trim().is_empty()))
        .unwrap_or_else(|| key_name.clone());
    let icon = read_hkcu_string(trimmed, "Icon").unwrap_or_default();
    let extended = key.get_raw_value("Extended").is_ok();
    let position = read_hkcu_string(trimmed, "Position")
        .and_then(|p| normalize_position(Some(&p)).ok().flatten())
        .map(str::to_string);

    let sub_shell_path = format!(r"{trimmed}\shell");
    let has_subcommands =
        key.get_raw_value("SubCommands").is_ok() || hkcu_subkey_exists(&sub_shell_path);

    let mut executable = String::new();
    let mut arguments = String::new();
    let mut subcommands = Vec::new();

    if has_subcommands {
        if let Ok(sub_shell) = hkcu.open_subkey_with_flags(&sub_shell_path, KEY_READ) {
            let mut names: Vec<String> = sub_shell.enum_keys().flatten().collect();
            names.sort_by_key(|n| n.to_ascii_lowercase());

            for name in names {
                let child_path = format!(r"{sub_shell_path}\{name}");
                let sub_title = read_hkcu_string(&child_path, "MUIVerb")
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| read_hkcu_string(&child_path, "").filter(|s| !s.trim().is_empty()))
                    .unwrap_or_else(|| name.clone());
                let sub_icon = read_hkcu_string(&child_path, "Icon").unwrap_or_default();
                let cmd_path = format!(r"{child_path}\command");
                let raw_cmd = read_hkcu_string(&cmd_path, "").unwrap_or_default();
                let (sub_exe, sub_args) = split_command_line(&raw_cmd);
                subcommands.push(CustomSubcommand {
                    title: sub_title,
                    executable: sub_exe,
                    arguments: sub_args,
                    icon: sub_icon,
                });
            }
        }
    } else {
        let cmd_path = format!(r"{trimmed}\command");
        let raw_cmd = read_hkcu_string(&cmd_path, "").unwrap_or_default();
        let (exe, args) = split_command_line(&raw_cmd);
        executable = exe;
        arguments = args;
    }

    Ok(CustomItemSpec {
        original_registry_path: Some(trimmed.to_string()),
        scope: registry_root_to_scope_id(&scope_root),
        title,
        executable,
        arguments,
        icon,
        extended,
        position,
        is_submenu: has_subcommands,
        subcommands,
    })
}

pub fn build_save_custom_item_plan(
    backups_dir: &Path,
    spec: &CustomItemSpec,
) -> Result<(ApplyPlan, String), String> {
    let title = spec.title.trim();
    if title.is_empty() {
        return Err("Item title cannot be empty".to_string());
    }

    let scope_root = scope_id_to_registry_root(&spec.scope)?;
    let position = normalize_position(spec.position.as_deref())?;
    let icon = validate_icon_value(&spec.icon)?;

    if spec.is_submenu {
        if spec.subcommands.is_empty() {
            return Err("Submenu must contain at least one command".to_string());
        }
        if spec.subcommands.len() > MAX_CUSTOM_SUBCOMMANDS {
            return Err(format!(
                "Explorer supports at most {MAX_CUSTOM_SUBCOMMANDS} subcommands in a cascade menu"
            ));
        }
        for (idx, sub) in spec.subcommands.iter().enumerate() {
            if sub.title.trim().is_empty() {
                return Err(format!("Subcommand #{} title cannot be empty", idx + 1));
            }
            normalize_executable(&sub.executable)
                .map_err(|e| format!("Subcommand #{}: {e}", idx + 1))?;
            validate_icon_value(&sub.icon)?;
        }
    } else {
        normalize_executable(&spec.executable)?;
    }

    let old_path = match spec
        .original_registry_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(raw) => {
            let trimmed = raw.trim_end_matches('\\');
            ensure_existing_managed_item(trimmed)?;
            Some(trimmed.to_string())
        }
        None => None,
    };

    let target_path = if let Some(ref existing) = old_path {
        let (old_scope_root, _) = parse_managed_custom_path(existing)?;
        if old_scope_root.eq_ignore_ascii_case(&scope_root) {
            existing.clone()
        } else {
            allocate_custom_key_path(&scope_root, title)?
        }
    } else {
        allocate_custom_key_path(&scope_root, title)?
    };

    let mut desired: BTreeMap<(String, String), (String, String, RegValueSnapshot)> =
        BTreeMap::new();
    let mut set_desired = |subkey: String, val_name: String, target: RegValueSnapshot| {
        let key = (subkey.to_ascii_lowercase(), val_name.to_ascii_lowercase());
        desired.insert(key, (subkey, val_name, target));
    };

    set_desired(
        target_path.clone(),
        "MUIVerb".to_string(),
        RegValueSnapshot::String(title.to_string()),
    );
    set_desired(
        target_path.clone(),
        MANAGED_VALUE_NAME.to_string(),
        RegValueSnapshot::String(MANAGED_VALUE_DATA.to_string()),
    );

    if let Some(icon_val) = icon {
        set_desired(
            target_path.clone(),
            "Icon".to_string(),
            string_reg_value(&icon_val),
        );
    }
    if spec.extended {
        set_desired(
            target_path.clone(),
            "Extended".to_string(),
            RegValueSnapshot::String(String::new()),
        );
    }
    if let Some(pos) = position {
        set_desired(
            target_path.clone(),
            "Position".to_string(),
            RegValueSnapshot::String(pos.to_string()),
        );
    }

    if let Some(ref existing) = old_path {
        for flag in ["ProgrammaticAccessOnly", "LegacyDisable"] {
            let current = read_reg_value(RegistryHive::Hkcu, existing, flag);
            if current != RegValueSnapshot::Missing {
                set_desired(target_path.clone(), flag.to_string(), current);
            }
        }
    }

    if spec.is_submenu {
        set_desired(
            target_path.clone(),
            "SubCommands".to_string(),
            RegValueSnapshot::String(String::new()),
        );
        let mut used_subkeys = HashSet::new();
        for (idx, sub) in spec.subcommands.iter().enumerate() {
            let sub_title = sub.title.trim();
            let base_sub_slug = slugify(sub_title, 24);
            let mut sub_key_name = format!("{:02}_{base_sub_slug}", idx + 1);
            let mut suffix = 2usize;
            while !used_subkeys.insert(sub_key_name.to_ascii_lowercase()) {
                sub_key_name = format!("{:02}_{base_sub_slug}_{suffix}", idx + 1);
                suffix += 1;
            }
            let sub_path = format!(r"{target_path}\shell\{sub_key_name}");
            set_desired(
                sub_path.clone(),
                "MUIVerb".to_string(),
                RegValueSnapshot::String(sub_title.to_string()),
            );
            if let Some(sub_icon) = validate_icon_value(&sub.icon)? {
                set_desired(
                    sub_path.clone(),
                    "Icon".to_string(),
                    string_reg_value(&sub_icon),
                );
            }
            let cmd_line = format_command_line(&sub.executable, &sub.arguments);
            set_desired(
                format!(r"{sub_path}\command"),
                String::new(),
                string_reg_value(&cmd_line),
            );
        }
    } else {
        let cmd_line = format_command_line(&spec.executable, &spec.arguments);
        set_desired(
            format!(r"{target_path}\command"),
            String::new(),
            string_reg_value(&cmd_line),
        );
    }

    let mut mutations = Vec::new();
    let mut existing_values = Vec::new();
    if let Some(ref existing) = old_path {
        collect_existing_tree_values(existing, &mut existing_values);
    }

    existing_values.sort_by(|a, b| {
        b.0.matches('\\')
            .count()
            .cmp(&a.0.matches('\\').count())
            .then_with(|| b.0.len().cmp(&a.0.len()))
            .then_with(|| a.1.cmp(&b.1))
    });

    for (subkey, val_name) in existing_values {
        let key = (subkey.to_ascii_lowercase(), val_name.to_ascii_lowercase());
        if !desired.contains_key(&key) {
            mutations.push(RegMutation {
                hive: RegistryHive::Hkcu,
                subkey,
                value_name: val_name,
                target: RegValueSnapshot::Missing,
                label: title.to_string(),
            });
        }
    }

    for (_, (subkey, val_name, target)) in desired {
        mutations.push(RegMutation {
            hive: RegistryHive::Hkcu,
            subkey,
            value_name: val_name,
            target,
            label: title.to_string(),
        });
    }

    let (summary_ru, summary_en) = if old_path.is_some() {
        (
            format!("Изменение своего пункта: {title}"),
            format!("Edit custom item: {title}"),
        )
    } else {
        (
            format!("Добавление своего пункта: {title}"),
            format!("Add custom item: {title}"),
        )
    };

    let plan = ApplyPlan {
        summary_ru,
        summary_en,
        backups_dir: backups_dir.to_path_buf(),
        mutations,
        needs_explorer_restart: false,
    };

    Ok((plan, target_path))
}

pub fn build_delete_custom_item_plan(
    backups_dir: &Path,
    registry_path: &str,
) -> Result<ApplyPlan, String> {
    let trimmed = registry_path.trim().trim_end_matches('\\');
    let (_, key_name) = ensure_existing_managed_item(trimmed)?;
    let title = read_hkcu_string(trimmed, "MUIVerb")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(key_name);

    let mut existing_values = Vec::new();
    collect_existing_tree_values(trimmed, &mut existing_values);
    existing_values.sort_by(|a, b| {
        b.0.matches('\\')
            .count()
            .cmp(&a.0.matches('\\').count())
            .then_with(|| b.0.len().cmp(&a.0.len()))
            .then_with(|| a.1.cmp(&b.1))
    });

    let mutations = existing_values
        .into_iter()
        .map(|(subkey, val_name)| RegMutation {
            hive: RegistryHive::Hkcu,
            subkey,
            value_name: val_name,
            target: RegValueSnapshot::Missing,
            label: title.clone(),
        })
        .collect();

    Ok(ApplyPlan {
        summary_ru: format!("Удаление своего пункта: {title}"),
        summary_en: format!("Delete custom item: {title}"),
        backups_dir: backups_dir.to_path_buf(),
        mutations,
        needs_explorer_restart: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apply::{apply_plan, build_rollback_plan};
    use crate::known::RiskLevel;
    use crate::scanner::{scan_context_menu, ContextScope};
    use std::fs;

    #[test]
    fn formats_and_splits_command_lines_cleanly() {
        let cmd1 = format_command_line(r"C:\Program Files\App\tool.exe", r#""%1" --flag"#);
        assert_eq!(cmd1, r#""C:\Program Files\App\tool.exe" "%1" --flag"#);
        assert_eq!(
            split_command_line(&cmd1),
            (
                r"C:\Program Files\App\tool.exe".to_string(),
                r#""%1" --flag"#.to_string()
            )
        );

        let cmd2 = format_command_line("notepad.exe", "\"%1\"");
        assert_eq!(cmd2, "notepad.exe \"%1\"");
        assert_eq!(
            split_command_line(&cmd2),
            ("notepad.exe".to_string(), "\"%1\"".to_string())
        );
    }

    #[test]
    fn detects_env_vars_without_matching_shell_placeholders() {
        assert!(contains_env_var(r"%SystemRoot%\System32\cmd.exe"));
        assert!(contains_env_var(r"%ProgramFiles(x86)%\App\app.exe"));
        assert!(!contains_env_var(r#"notepad.exe "%1""#));
        assert!(!contains_env_var(r#"tool.exe "%1" "%V""#));
        assert_eq!(
            string_reg_value(r#"notepad.exe "%1""#),
            RegValueSnapshot::String(r#"notepad.exe "%1""#.to_string())
        );
        assert_eq!(
            string_reg_value(r"%SystemRoot%\System32\shell32.dll,-4"),
            RegValueSnapshot::ExpandString(r"%SystemRoot%\System32\shell32.dll,-4".to_string())
        );
    }

    #[test]
    fn transliterates_cyrillic_and_sanitizes_slugs() {
        assert_eq!(slugify("Открыть в Блокноте!", 32), "otkryt_v_bloknote");
        assert_eq!(slugify("  !!!  ", 32), "item");
    }

    #[test]
    fn rejects_invalid_specs() {
        let tmp = std::env::temp_dir();

        let png_spec = CustomItemSpec {
            original_registry_path: None,
            scope: "all_files".to_string(),
            title: "Test".to_string(),
            executable: "notepad.exe".to_string(),
            arguments: "\"%1\"".to_string(),
            icon: r"C:\icons\pic.png".to_string(),
            extended: false,
            position: None,
            is_submenu: false,
            subcommands: Vec::new(),
        };
        assert!(build_save_custom_item_plan(&tmp, &png_spec).is_err());

        let too_many_subs = CustomItemSpec {
            original_registry_path: None,
            scope: "directory".to_string(),
            title: "Cascade".to_string(),
            executable: String::new(),
            arguments: String::new(),
            icon: String::new(),
            extended: false,
            position: None,
            is_submenu: true,
            subcommands: (0..17)
                .map(|i| CustomSubcommand {
                    title: format!("Cmd {i}"),
                    executable: "cmd.exe".to_string(),
                    arguments: String::new(),
                    icon: String::new(),
                })
                .collect(),
        };
        assert!(build_save_custom_item_plan(&tmp, &too_many_subs).is_err());

        assert!(scope_id_to_registry_root("win11_all").is_err());
        assert!(scope_id_to_registry_root(r"ext:..\bad").is_err());
    }

    #[test]
    fn creates_edits_converts_to_submenu_and_deletes_custom_item_in_hkcu() {
        let test_ext = ".shelltunejtest";
        let sfa_root = format!(r"Software\Classes\SystemFileAssociations\{test_ext}");
        let backups_dir = std::env::temp_dir().join("shelltunej_custom_e2e_backups");

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(&sfa_root);
        let _ = fs::remove_dir_all(&backups_dir);

        let create_spec = CustomItemSpec {
            original_registry_path: None,
            scope: format!("ext:{test_ext}"),
            title: "Открыть в редакторе".to_string(),
            executable: r"%SystemRoot%\System32\notepad.exe".to_string(),
            arguments: "\"%1\"".to_string(),
            icon: r"%SystemRoot%\System32\shell32.dll,-70".to_string(),
            extended: true,
            position: Some("Top".to_string()),
            is_submenu: false,
            subcommands: Vec::new(),
        };

        let (create_plan, key_path) =
            build_save_custom_item_plan(&backups_dir, &create_spec).unwrap();
        let rep = apply_plan(&create_plan);
        assert!(rep.ok, "create failed: {:?}", rep.error);

        let loaded = read_custom_item(&key_path).unwrap();
        assert_eq!(loaded.title, "Открыть в редакторе");
        assert_eq!(loaded.scope, format!("ext:{test_ext}"));
        assert_eq!(loaded.executable, r"%SystemRoot%\System32\notepad.exe");
        assert_eq!(loaded.arguments, "\"%1\"");
        assert!(loaded.extended);
        assert_eq!(loaded.position.as_deref(), Some("Top"));
        assert!(!loaded.is_submenu);

        let scanned = scan_context_menu(&ContextScope::Extension(test_ext.to_string()));
        let found = scanned
            .iter()
            .find(|i| i.registry_path.eq_ignore_ascii_case(&key_path))
            .expect("custom item must appear in scanner");
        assert!(found.is_custom);
        assert_eq!(found.risk, RiskLevel::Safe);
        assert_eq!(found.position.as_deref(), Some("Top"));

        let submenu_spec = CustomItemSpec {
            original_registry_path: Some(key_path.clone()),
            scope: format!("ext:{test_ext}"),
            title: "Инструменты".to_string(),
            executable: String::new(),
            arguments: String::new(),
            icon: r"%SystemRoot%\System32\shell32.dll,-22".to_string(),
            extended: false,
            position: Some("Bottom".to_string()),
            is_submenu: true,
            subcommands: vec![
                CustomSubcommand {
                    title: "Блокнот".to_string(),
                    executable: "notepad.exe".to_string(),
                    arguments: "\"%1\"".to_string(),
                    icon: "notepad.exe".to_string(),
                },
                CustomSubcommand {
                    title: "Консоль".to_string(),
                    executable: "cmd.exe".to_string(),
                    arguments: "/k echo \"%1\"".to_string(),
                    icon: String::new(),
                },
            ],
        };

        let (edit_plan, edit_path) =
            build_save_custom_item_plan(&backups_dir, &submenu_spec).unwrap();
        assert_eq!(edit_path, key_path);
        let edit_rep = apply_plan(&edit_plan);
        assert!(edit_rep.ok, "edit to submenu failed: {:?}", edit_rep.error);
        assert!(!hkcu_subkey_exists(&format!(r"{key_path}\command")));

        let loaded_sub = read_custom_item(&key_path).unwrap();
        assert!(loaded_sub.is_submenu);
        assert_eq!(loaded_sub.subcommands.len(), 2);
        assert_eq!(loaded_sub.subcommands[0].title, "Блокнот");
        assert_eq!(loaded_sub.subcommands[1].title, "Консоль");

        let mut shrink_spec = loaded_sub.clone();
        shrink_spec.subcommands.pop();
        let (shrink_plan, _) = build_save_custom_item_plan(&backups_dir, &shrink_spec).unwrap();
        let shrink_rep = apply_plan(&shrink_plan);
        assert!(shrink_rep.ok, "shrink failed: {:?}", shrink_rep.error);
        let loaded_shrunk = read_custom_item(&key_path).unwrap();
        assert_eq!(loaded_shrunk.subcommands.len(), 1);

        let delete_plan = build_delete_custom_item_plan(&backups_dir, &key_path).unwrap();
        let del_rep = apply_plan(&delete_plan);
        assert!(del_rep.ok, "delete failed: {:?}", del_rep.error);
        assert!(!hkcu_subkey_exists(&key_path));

        let del_backup_id = del_rep.backup_id.expect("expected delete backup");
        let rb_plan = build_rollback_plan(&backups_dir, &del_backup_id).unwrap();
        let rb_rep = apply_plan(&rb_plan);
        assert!(rb_rep.ok, "rollback delete failed: {:?}", rb_rep.error);
        let restored = read_custom_item(&key_path).unwrap();
        assert!(restored.is_submenu);
        assert_eq!(restored.subcommands.len(), 1);

        let _ = hkcu.delete_subkey_all(&sfa_root);
        let _ = fs::remove_dir_all(&backups_dir);
    }

    #[test]
    fn quotes_env_var_executable_and_rejects_quoted_png_and_inner_quotes() {
        let cmd = format_command_line(r"%ProgramFiles%\App\tool.exe", "\"%1\"");
        assert_eq!(cmd, r#""%ProgramFiles%\App\tool.exe" "%1""#);
        assert!(normalize_executable(r#""C:\App\tool.exe" --arg"#).is_err());
        assert!(validate_icon_value(r#""C:\icons\pic.png,0""#).is_err());
    }
}