use crate::{expand_env_vars, is_elevated};
use core::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_CANCELLED, HANDLE, HWND, SYSTEMTIME,
};
use windows_sys::Win32::Security::{
    DuplicateTokenEx, SecurityImpersonation, TokenPrimary, TOKEN_ADJUST_DEFAULT,
    TOKEN_ADJUST_SESSIONID, TOKEN_ASSIGN_PRIMARY, TOKEN_DUPLICATE, TOKEN_QUERY,
};
use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::{
    GetExitCodeProcess, OpenProcess, OpenProcessToken, WaitForSingleObject, INFINITE,
    PROCESS_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION, STARTUPINFOW,
};
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_DONTADDTORECENT, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY,
    OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows_sys::Win32::UI::Shell::{
    SHChangeNotify, ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHCNE_ASSOCCHANGED,
    SHCNF_IDLIST, SHELLEXECUTEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetShellWindow, GetWindowThreadProcessId, SW_HIDE,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[link(name = "advapi32")]
extern "system" {
    fn CreateProcessWithTokenW(
        h_token: HANDLE,
        dw_logon_flags: u32,
        lp_application_name: *const u16,
        lp_command_line: *mut u16,
        dw_creation_flags: u32,
        lp_environment: *const c_void,
        lp_current_directory: *const u16,
        lp_startup_info: *const STARTUPINFOW,
        lp_process_information: *mut PROCESS_INFORMATION,
    ) -> i32;
}

struct HandleGuard(HANDLE);

impl Drop for HandleGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

fn system_taskkill_path() -> String {
    let p = expand_env_vars(r"%SystemRoot%\System32\taskkill.exe");
    if !p.contains('%') && Path::new(&p).is_file() {
        p
    } else {
        "taskkill.exe".to_string()
    }
}

fn system_explorer_path() -> String {
    let p = expand_env_vars(r"%SystemRoot%\explorer.exe");
    if !p.contains('%') && Path::new(&p).is_file() {
        p
    } else {
        "explorer.exe".to_string()
    }
}

fn shell_tray_present() -> bool {
    let cls = to_wide("Shell_TrayWnd");
    let hwnd = unsafe { FindWindowW(cls.as_ptr(), core::ptr::null()) };
    !hwnd.is_null()
}

fn wait_until_shell_gone(timeout: Duration) {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if !shell_tray_present() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn wait_for_shell_tray(timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if shell_tray_present() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(120));
    }
    shell_tray_present()
}

fn capture_shell_primary_token() -> Option<HandleGuard> {
    let shell_hwnd = unsafe {
        let hwnd = GetShellWindow();
        if !hwnd.is_null() {
            hwnd
        } else {
            let tray_cls = to_wide("Shell_TrayWnd");
            FindWindowW(tray_cls.as_ptr(), core::ptr::null())
        }
    };
    if shell_hwnd.is_null() {
        return None;
    }

    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(shell_hwnd, &mut pid);
    }
    if pid == 0 {
        return None;
    }

    let proc_handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if proc_handle.is_null() {
        return None;
    }
    let _proc_guard = HandleGuard(proc_handle);

    let mut token_handle: HANDLE = core::ptr::null_mut();
    let opened = unsafe {
        OpenProcessToken(
            proc_handle,
            TOKEN_DUPLICATE | TOKEN_QUERY,
            &mut token_handle,
        )
    };
    if opened == 0 || token_handle.is_null() {
        return None;
    }
    let _token_guard = HandleGuard(token_handle);

    let mut primary_token: HANDLE = core::ptr::null_mut();
    let desired = TOKEN_ASSIGN_PRIMARY
        | TOKEN_DUPLICATE
        | TOKEN_QUERY
        | TOKEN_ADJUST_DEFAULT
        | TOKEN_ADJUST_SESSIONID;
    let dup_ok = unsafe {
        DuplicateTokenEx(
            token_handle,
            desired,
            core::ptr::null(),
            SecurityImpersonation,
            TokenPrimary,
            &mut primary_token,
        )
    };
    if dup_ok == 0 || primary_token.is_null() {
        return None;
    }
    Some(HandleGuard(primary_token))
}

fn spawn_explorer_with_token(token: HANDLE, explorer_path: &str) -> bool {
    let app_w = to_wide(explorer_path);
    let mut si: STARTUPINFOW = unsafe { core::mem::zeroed() };
    si.cb = core::mem::size_of::<STARTUPINFOW>() as u32;
    let mut pi: PROCESS_INFORMATION = unsafe { core::mem::zeroed() };
    let ok = unsafe {
        CreateProcessWithTokenW(
            token,
            0,
            app_w.as_ptr(),
            core::ptr::null_mut(),
            0,
            core::ptr::null(),
            core::ptr::null(),
            &si,
            &mut pi,
        )
    };
    if ok == 0 {
        return false;
    }
    if !pi.hThread.is_null() {
        unsafe {
            CloseHandle(pi.hThread);
        }
    }
    if !pi.hProcess.is_null() {
        unsafe {
            CloseHandle(pi.hProcess);
        }
    }
    true
}

fn spawn_explorer_unelevated(shell_token: Option<&HandleGuard>) -> Result<(), String> {
    let explorer = system_explorer_path();
    if let Some(guard) = shell_token {
        if spawn_explorer_with_token(guard.0, &explorer) {
            return Ok(());
        }
    }
    Command::new(explorer)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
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

pub fn run_elevated_and_wait(exe_path: &str, params: &str, owner_hwnd: isize) -> ElevationOutcome {
    let verb_w = to_wide("runas");
    let file_w = to_wide(exe_path);
    let params_w = to_wide(params);

    let hr = unsafe {
        CoInitializeEx(
            core::ptr::null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        )
    };
    let com_initialized = hr == 0 || hr == 1;

    let mut sei: SHELLEXECUTEINFOW = unsafe { core::mem::zeroed() };
    sei.cbSize = core::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    sei.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
    sei.hwnd = owner_hwnd as *mut c_void as HWND;
    sei.lpVerb = verb_w.as_ptr();
    sei.lpFile = file_w.as_ptr();
    sei.lpParameters = params_w.as_ptr();
    sei.nShow = SW_HIDE;

    let ok = unsafe { ShellExecuteExW(&mut sei) };
    let last_err = if ok == 0 { unsafe { GetLastError() } } else { 0 };

    if com_initialized {
        unsafe {
            CoUninitialize();
        }
    }

    if ok == 0 {
        if last_err == ERROR_CANCELLED {
            return ElevationOutcome::Cancelled;
        }
        return ElevationOutcome::Failed(format!("ShellExecuteExW failed with error {last_err}"));
    }

    if sei.hProcess.is_null() {
        return ElevationOutcome::Failed("ShellExecuteExW returned no process handle".to_string());
    }

    let _proc_guard = HandleGuard(sei.hProcess);
    unsafe {
        WaitForSingleObject(sei.hProcess, INFINITE);
    }

    let mut exit_code = 0u32;
    unsafe {
        GetExitCodeProcess(sei.hProcess, &mut exit_code);
    }

    ElevationOutcome::Success(exit_code)
}

pub fn reveal_in_explorer(path: &str) {
    let sanitized = path.replace('"', "");
    let arg = format!("/select,\"{sanitized}\"");
    let _ = Command::new(system_explorer_path()).raw_arg(arg).spawn();
}

pub fn open_folder(path: &str) {
    let _ = Command::new(system_explorer_path()).arg(path).spawn();
}

pub fn restart_explorer() -> Result<(), String> {
    let shell_token = if is_elevated() {
        capture_shell_primary_token()
    } else {
        None
    };

    let status = Command::new(system_taskkill_path())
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

    wait_until_shell_gone(Duration::from_millis(600));
    if wait_for_shell_tray(Duration::from_millis(1200)) {
        return Ok(());
    }

    spawn_explorer_unelevated(shell_token.as_ref())
}

pub fn delete_shell_cache_file(path: &Path) -> Result<bool, String> {
    if !path.exists() {
        return Ok(false);
    }

    match std::fs::remove_file(path) {
        Ok(()) => return Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(_) => {}
    }

    let shell_token = if is_elevated() {
        capture_shell_primary_token()
    } else {
        None
    };

    let _ = Command::new(system_taskkill_path())
        .args(["/F", "/IM", "explorer.exe"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();

    wait_until_shell_gone(Duration::from_millis(600));

    let mut remove_res: Result<(), String> = Err("Failed to delete cache file".to_string());
    for _ in 0..10 {
        match std::fs::remove_file(path) {
            Ok(()) => {
                remove_res = Ok(());
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                remove_res = Ok(());
                break;
            }
            Err(e) => {
                remove_res = Err(format!("Failed to delete cache file: {e}"));
                std::thread::sleep(Duration::from_millis(200));
            }
        }
    }

    if !wait_for_shell_tray(Duration::from_millis(1200)) {
        let _ = spawn_explorer_unelevated(shell_token.as_ref());
    }

    remove_res.map(|()| true)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilePickerKind {
    Executable,
    Icon,
}

fn build_filter_wide(pairs: &[(&str, &str)]) -> Vec<u16> {
    let mut wide = Vec::new();
    for (label, pattern) in pairs {
        wide.extend(label.encode_utf16());
        wide.push(0);
        wide.extend(pattern.encode_utf16());
        wide.push(0);
    }
    wide.push(0);
    wide
}

fn resolve_initial_dir(initial_path: Option<&str>) -> Option<String> {
    let mut raw = initial_path?.trim();
    if let Some(rest) = raw.strip_prefix('@') {
        raw = rest.trim();
    }
    if raw.starts_with('"') && raw.ends_with('"') && raw.len() >= 2 {
        raw = &raw[1..raw.len() - 1];
    }
    let expanded = expand_env_vars(raw);
    let mut candidate = expanded.trim();
    if let Some((left, right)) = candidate.rsplit_once(',') {
        if right.trim().parse::<i32>().is_ok() {
            candidate = left.trim().trim_matches('"');
        }
    }
    candidate = candidate.trim_matches('"');
    if candidate.is_empty() {
        return None;
    }

    let path = Path::new(candidate);
    if path.is_dir() {
        return Some(candidate.to_string());
    }
    let parent = path.parent()?;
    if parent.is_dir() {
        Some(parent.to_string_lossy().into_owned())
    } else {
        None
    }
}

pub fn pick_file_dialog(
    kind: FilePickerKind,
    lang: &str,
    initial_path: Option<&str>,
    owner_hwnd: isize,
) -> Option<String> {
    let is_ru = lang.eq_ignore_ascii_case("ru");
    let (title, filter_pairs): (&str, &[(&str, &str)]) = match (kind, is_ru) {
        (FilePickerKind::Executable, true) => (
            "Выберите программу или скрипт",
            &[
                (
                    "Программы и скрипты (*.exe;*.bat;*.cmd;*.com;*.msc)",
                    "*.exe;*.bat;*.cmd;*.com;*.msc",
                ),
                ("Все файлы (*.*)", "*.*"),
            ],
        ),
        (FilePickerKind::Executable, false) => (
            "Select program or script",
            &[
                (
                    "Programs & scripts (*.exe;*.bat;*.cmd;*.com;*.msc)",
                    "*.exe;*.bat;*.cmd;*.com;*.msc",
                ),
                ("All files (*.*)", "*.*"),
            ],
        ),
        (FilePickerKind::Icon, true) => (
            "Выберите значок",
            &[
                (
                    "Значки и библиотеки (*.ico;*.exe;*.dll;*.cpl)",
                    "*.ico;*.exe;*.dll;*.cpl",
                ),
                ("Файлы значков (*.ico)", "*.ico"),
            ],
        ),
        (FilePickerKind::Icon, false) => (
            "Select icon",
            &[
                (
                    "Icons & libraries (*.ico;*.exe;*.dll;*.cpl)",
                    "*.ico;*.exe;*.dll;*.cpl",
                ),
                ("Icon files (*.ico)", "*.ico"),
            ],
        ),
    };

    let filter_wide = build_filter_wide(filter_pairs);
    let title_wide = to_wide(title);
    let initial_dir_wide = resolve_initial_dir(initial_path).map(|d| to_wide(&d));
    let mut file_buf = vec![0u16; 4096];

    let hr = unsafe {
        CoInitializeEx(
            core::ptr::null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        )
    };
    let com_initialized = hr == 0 || hr == 1;

    let mut ofn: OPENFILENAMEW = unsafe { core::mem::zeroed() };
    ofn.lStructSize = core::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner_hwnd as *mut c_void as HWND;
    ofn.lpstrFilter = filter_wide.as_ptr();
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrInitialDir = initial_dir_wide
        .as_ref()
        .map_or(core::ptr::null(), |v| v.as_ptr());
    ofn.lpstrTitle = title_wide.as_ptr();
    ofn.Flags = OFN_EXPLORER
        | OFN_FILEMUSTEXIST
        | OFN_PATHMUSTEXIST
        | OFN_NOCHANGEDIR
        | OFN_DONTADDTORECENT
        | OFN_HIDEREADONLY;

    let ok = unsafe { GetOpenFileNameW(&mut ofn) };

    if com_initialized {
        unsafe {
            CoUninitialize();
        }
    }

    if ok == 0 {
        return None;
    }

    let end = file_buf
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(file_buf.len());
    let path = String::from_utf16_lossy(&file_buf[..end]);
    if path.is_empty() {
        None
    } else {
        Some(path)
    }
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

    #[test]
    fn builds_double_nul_terminated_filter() {
        let wide = build_filter_wide(&[("Icons (*.ico)", "*.ico"), ("All (*.*)", "*.*")]);
        assert!(wide.len() >= 4);
        assert_eq!(wide[wide.len() - 1], 0);
        assert_eq!(wide[wide.len() - 2], 0);
        let parts: Vec<String> = wide[..wide.len() - 2]
            .split(|&c| c == 0)
            .map(String::from_utf16_lossy)
            .collect();
        assert_eq!(parts, vec!["Icons (*.ico)", "*.ico", "All (*.*)", "*.*"]);
    }

    #[test]
    fn resolves_initial_dir_from_icon_location_and_env() {
        let resolved = resolve_initial_dir(Some(r"%SystemRoot%\System32\shell32.dll,-4"))
            .expect("expected resolved System32 directory");
        assert!(
            resolved.to_ascii_lowercase().ends_with(r"\system32"),
            "got {resolved}"
        );
        assert!(resolve_initial_dir(Some(r"C:\NonExistent_ShellTuneJ_Dir\tool.exe")).is_none());
    }

    #[test]
    fn resolves_system_binaries() {
        assert!(Path::new(&system_explorer_path()).is_file());
        assert!(Path::new(&system_taskkill_path()).is_file());
    }
}