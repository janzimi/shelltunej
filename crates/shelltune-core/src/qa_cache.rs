use crate::navigation::quick_access_cache_path;
use serde::{Deserialize, Serialize};
use shelltune_interop::{delete_shell_cache_file, local_timestamp};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickAccessResetReport {
    pub backed_up_path: Option<String>,
    pub removed: bool,
    pub explorer_restarted: bool,
}

fn allocate_cache_backup_path(backups_dir: &Path) -> PathBuf {
    let (ts, _) = local_timestamp();
    let first = backups_dir.join(format!("qa_cache_{ts}.automaticDestinations-ms"));
    if !first.exists() {
        return first;
    }
    for n in 1..=999 {
        let candidate = backups_dir.join(format!("qa_cache_{ts}_{n:02}.automaticDestinations-ms"));
        if !candidate.exists() {
            return candidate;
        }
    }
    backups_dir.join(format!(
        "qa_cache_{ts}_{}.automaticDestinations-ms",
        std::process::id()
    ))
}

fn reset_cache_file_at(
    cache_path: &Path,
    backups_dir: &Path,
) -> Result<QuickAccessResetReport, String> {
    if !cache_path.exists() {
        return Ok(QuickAccessResetReport {
            backed_up_path: None,
            removed: false,
            explorer_restarted: false,
        });
    }

    fs::create_dir_all(backups_dir)
        .map_err(|e| format!("Failed to create backups directory: {e}"))?;

    let backup_path = allocate_cache_backup_path(backups_dir);
    if let Err(e) = fs::copy(cache_path, &backup_path) {
        if e.kind() == ErrorKind::NotFound {
            return Ok(QuickAccessResetReport {
                backed_up_path: None,
                removed: false,
                explorer_restarted: false,
            });
        }
        return Err(format!("Failed to back up Quick Access cache: {e}"));
    }

    let explorer_restarted = delete_shell_cache_file(cache_path)?;

    Ok(QuickAccessResetReport {
        backed_up_path: Some(backup_path.to_string_lossy().into_owned()),
        removed: true,
        explorer_restarted,
    })
}

pub fn reset_quick_access_cache(backups_dir: &Path) -> Result<QuickAccessResetReport, String> {
    let cache_path = quick_access_cache_path();
    reset_cache_file_at(&cache_path, backups_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backs_up_and_removes_temp_cache_file() {
        let base = std::env::temp_dir().join("shelltunej_qa_cache_test");
        let _ = fs::remove_dir_all(&base);
        let backups = base.join("backups");
        let fake_cache = base.join("f01b4d95cf55d32a.automaticDestinations-ms");
        fs::create_dir_all(&base).unwrap();
        fs::write(&fake_cache, b"dummy-jumplist").unwrap();

        let report = reset_cache_file_at(&fake_cache, &backups).unwrap();
        assert!(report.removed);
        assert!(!report.explorer_restarted);
        assert!(!fake_cache.exists());
        let backup_file = report.backed_up_path.expect("expected backup path");
        assert!(Path::new(&backup_file).exists());

        let _ = fs::remove_dir_all(&base);
    }
}