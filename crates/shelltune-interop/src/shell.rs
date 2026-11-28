use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_CANCELLED, SYSTEMTIME};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
use windows_sys::Win32::UI::Shell::{
    SHChangeNotify, ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHCNE_ASSOCCHANGED, SHCNF_IDLIST,
    SHELLEXECUTEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElevationOutcome {
    Success(u32),
    Cancelled,
    Failed(String),
}

pub fn local_timestamp() -> (String, String) {
    let mut st: SYSTEMTIME = unsafe { core::mem::zeroed() };
    unsafe { GetLocalTime(&mut st) };
    let id = format!(
        "{:04}{:02}{:02}_{:02}{:02}{:02}_{:03}",
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond, st.wMilliseconds
    );
    let display = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond
    );
    (id, display)
}

pub fn notify_shell_assoc_changed() {
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            core::ptr::null(),
            core::ptr::null(),
        );
    }
}

pub fn run_elevated_and_wait(exe_path: &str, params: &str) -> ElevationOutcome {
    let verb_w = to_wide("runas");
    let file_w = to_wide(exe_path);
    let params_w = to_wide(params);

    let mut sei: SHELLEXECUTEINFOW = unsafe { core::mem::zeroed() };
    sei.cbSize = core::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    sei.fMask = SEE_MASK_NOCLOSEPROCESS;
    sei.lpVerb = verb_w.as_ptr();
    sei.lpFile = file_w.as_ptr();
    sei.lpParameters = params_w.as_ptr();
    sei.nShow = SW_HIDE;

    let ok = unsafe { ShellExecuteExW(&mut sei) };
    if ok == 0 {
        let code = unsafe { GetLastError() };
        if code == ERROR_CANCELLED {
            return ElevationOutcome::Cancelled;
        }
        return ElevationOutcome::Failed(format!("ShellExecuteExW failed with error {code}"));
    }

    if sei.hProcess.is_null() {
        return ElevationOutcome::Success(0);
    }

    unsafe {
        WaitForSingleObject(sei.hProcess, INFINITE);
    }

    let mut exit_code = 0u32;
    unsafe {
        GetExitCodeProcess(sei.hProcess, &mut exit_code);
        CloseHandle(sei.hProcess);
    }

    ElevationOutcome::Success(exit_code)
}

pub fn reveal_in_explorer(path: &str) {
    let arg = format!("/select,\"{path}\"");
    let _ = Command::new("explorer.exe").raw_arg(arg).spawn();
}

pub fn open_folder(path: &str) {
    let _ = Command::new("explorer.exe").arg(path).spawn();
}

pub fn restart_explorer() -> Result<(), String> {
    let status = Command::new("taskkill.exe")
        .args(["/F", "/IM", "explorer.exe"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;

    if !status.success() {
        let code = status.code().unwrap_or(-1);
        if code != 128 {
            return Err(format!("taskkill exited with code {code}"));
        }
    }

    std::thread::sleep(Duration::from_millis(350));
    Command::new("explorer.exe")
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_shell_cache_file(path: &Path) -> Result<bool, String> {
    if !path.exists() {
        return Ok(false);
    }

    if std::fs::remove_file(path).is_ok() {
        return Ok(false);
    }

    let _ = Command::new("taskkill.exe")
        .args(["/F", "/IM", "explorer.exe"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();

    std::thread::sleep(Duration::from_millis(400));
    let remove_res =
        std::fs::remove_file(path).map_err(|e| format!("Failed to delete cache file: {e}"));
    let _ = Command::new("explorer.exe").spawn();

    remove_res.map(|()| true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_local_timestamp() {
        let (id, display) = local_timestamp();
        println!("Timestamp id={id}, display={display}");
        assert_eq!(id.len(), 19);
        assert_eq!(display.len(), 19);
    }
}