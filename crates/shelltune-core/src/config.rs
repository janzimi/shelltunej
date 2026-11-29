use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub language: String,
    pub theme: String,
    pub preview_style: String,
    pub show_critical_items: bool,
    pub hint_dismissed: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: "auto".to_string(),
            theme: "system".to_string(),
            preview_style: "auto".to_string(),
            show_critical_items: false,
            hint_dismissed: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub base_dir: PathBuf,
    pub config_file: PathBuf,
    pub backups_dir: PathBuf,
    pub webview_dir: PathBuf,
    pub is_portable: bool,
}

impl AppPaths {
    pub fn resolve() -> Self {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));

        let is_portable = exe_dir.join("portable").exists();
        let base_dir = if is_portable {
            exe_dir
        } else {
            std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or(exe_dir)
                .join("ShellTuneJ")
        };

        let backups_dir = base_dir.join("backups");
        let webview_dir = base_dir.join("webview2");
        let config_file = base_dir.join("config.json");

        let _ = fs::create_dir_all(&base_dir);
        let _ = fs::create_dir_all(&backups_dir);
        let _ = fs::create_dir_all(&webview_dir);

        Self {
            base_dir,
            config_file,
            backups_dir,
            webview_dir,
            is_portable,
        }
    }
}

pub fn load_config(paths: &AppPaths) -> AppConfig {
    fs::read_to_string(&paths.config_file)
        .ok()
        .and_then(|raw| serde_json::from_str::<AppConfig>(raw.trim_start_matches('\u{FEFF}')).ok())
        .unwrap_or_default()
}

pub fn save_config(paths: &AppPaths, config: &AppConfig) -> Result<(), String> {
    if let Some(parent) = paths.config_file.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    let tmp_path = paths.config_file.with_extension("json.tmp");
    fs::write(&tmp_path, json).map_err(|e| e.to_string())?;
    if let Err(e) = fs::rename(&tmp_path, &paths.config_file) {
        let _ = fs::remove_file(&tmp_path);
        return Err(e.to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_config_with_utf8_bom_and_saves_atomically() {
        let base = std::env::temp_dir().join("shelltunej_config_test");
        let _ = fs::remove_dir_all(&base);
        let paths = AppPaths {
            config_file: base.join("config.json"),
            backups_dir: base.join("backups"),
            webview_dir: base.join("webview2"),
            base_dir: base.clone(),
            is_portable: true,
        };
        let mut cfg = AppConfig::default();
        cfg.language = "ru".to_string();
        cfg.hint_dismissed = true;
        save_config(&paths, &cfg).unwrap();

        let loaded = load_config(&paths);
        assert_eq!(loaded.language, "ru");
        assert!(loaded.hint_dismissed);

        let raw = fs::read_to_string(&paths.config_file).unwrap();
        fs::write(&paths.config_file, format!("\u{FEFF}{raw}")).unwrap();
        let loaded_bom = load_config(&paths);
        assert_eq!(loaded_bom.language, "ru");
        assert!(loaded_bom.hint_dismissed);

        let _ = fs::remove_dir_all(&base);
    }
}