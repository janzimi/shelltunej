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
        .and_then(|raw| serde_json::from_str::<AppConfig>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_config(paths: &AppPaths, config: &AppConfig) -> Result<(), String> {
    if let Some(parent) = paths.config_file.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    fs::write(&paths.config_file, json).map_err(|e| e.to_string())
}