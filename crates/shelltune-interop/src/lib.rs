pub mod icon;
pub mod shell;

pub use icon::{binary_exists, extract_icon_png};
pub use shell::{
    delete_shell_cache_file, local_timestamp, notify_shell_assoc_changed, open_folder,
    pick_file_dialog, restart_explorer, reveal_in_explorer, run_elevated_and_wait,
    ElevationOutcome, FilePickerKind,
};

use core::ffi::c_void;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::Graphics::Gdi::{
    RedrawWindow, RDW_ALLCHILDREN, RDW_INVALIDATE, RDW_UPDATENOW,
};
use windows_sys::Win32::Security::{
    GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongW, RegisterWindowMessageW, SetWindowLongW, SetWindowPos, GWL_STYLE,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WM_NCDESTROY,
    WS_MAXIMIZEBOX, WS_MINIMIZEBOX,
};

#[repr(C)]
struct RtlOsVersionInfoW {
    dw_os_version_info_size: u32,
    dw_major_version: u32,
    dw_minor_version: u32,
    dw_build_number: u32,
    dw_platform_id: u32,
    sz_csd_version: [u16; 128],
}

#[link(name = "ntdll")]
extern "system" {
    fn RtlGetVersion(lp_version_information: *mut RtlOsVersionInfoW) -> i32;
}

#[link(name = "shlwapi")]
extern "system" {
    fn SHLoadIndirectString(
        psz_source: *const u16,
        psz_out_buf: *mut u16,
        cch_out_buf: u32,
        ppv_reserved: *mut *mut c_void,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn ExpandEnvironmentStringsW(lp_src: *const u16, lp_dst: *mut u16, n_size: u32) -> u32;
}

const TASKBAR_GUARD_SUBCLASS_ID: usize = 0x5354_4A01;

type SubclassProc = unsafe extern "system" fn(
    hwnd: HWND,
    umsg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    uid_subclass: usize,
    dw_ref_data: usize,
) -> LRESULT;

#[link(name = "comctl32")]
extern "system" {
    fn SetWindowSubclass(
        hwnd: HWND,
        pfn_subclass: SubclassProc,
        uid_subclass: usize,
        dw_ref_data: usize,
    ) -> i32;
    fn RemoveWindowSubclass(
        hwnd: HWND,
        pfn_subclass: SubclassProc,
        uid_subclass: usize,
    ) -> i32;
    fn DefSubclassProc(hwnd: HWND, umsg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
}

#[derive(Debug, Clone, Copy)]
pub struct WindowsInfo {
    pub major: u32,
    pub minor: u32,
    pub build: u32,
    pub is_win11: bool,
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

pub fn windows_version() -> WindowsInfo {
    let mut info = RtlOsVersionInfoW {
        dw_os_version_info_size: core::mem::size_of::<RtlOsVersionInfoW>() as u32,
        dw_major_version: 0,
        dw_minor_version: 0,
        dw_build_number: 0,
        dw_platform_id: 0,
        sz_csd_version: [0; 128],
    };
    let status = unsafe { RtlGetVersion(&mut info) };
    if status == 0 {
        WindowsInfo {
            major: info.dw_major_version,
            minor: info.dw_minor_version,
            build: info.dw_build_number,
            is_win11: info.dw_build_number >= 22000,
        }
    } else {
        WindowsInfo {
            major: 10,
            minor: 0,
            build: 0,
            is_win11: false,
        }
    }
}

pub fn system_language() -> &'static str {
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    if (lang_id & 0x03FF) == 0x19 {
        "ru"
    } else {
        "en"
    }
}

pub fn is_elevated() -> bool {
    let mut token: HANDLE = core::ptr::null_mut();
    let opened = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
    if opened == 0 || token.is_null() {
        return false;
    }

    let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let mut ret_len = 0u32;
    let ok = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut _ as *mut c_void,
            core::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
    };
    unsafe {
        CloseHandle(token);
    }
    ok != 0 && elevation.TokenIsElevated != 0
}

pub fn resolve_mui_string(source: &str) -> String {
    let trimmed = source.trim();
    if !trimmed.starts_with('@') {
        return trimmed.to_string();
    }

    let wide = to_wide(trimmed);
    let mut buf = [0u16; 512];
    let hr = unsafe {
        SHLoadIndirectString(
            wide.as_ptr(),
            buf.as_mut_ptr(),
            buf.len() as u32,
            core::ptr::null_mut(),
        )
    };
    if hr == 0 {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let resolved = String::from_utf16_lossy(&buf[..len]);
        if !resolved.is_empty() {
            return resolved;
        }
    }
    trimmed.to_string()
}

pub fn expand_env_vars(input: &str) -> String {
    if !input.contains('%') {
        return input.to_string();
    }
    let wide = to_wide(input);
    let needed = unsafe { ExpandEnvironmentStringsW(wide.as_ptr(), core::ptr::null_mut(), 0) };
    if needed == 0 {
        return input.to_string();
    }
    let mut buf = vec![0u16; needed as usize];
    let written = unsafe { ExpandEnvironmentStringsW(wide.as_ptr(), buf.as_mut_ptr(), needed) };
    if written == 0 || written > needed {
        return input.to_string();
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn enable_window_controls(hwnd_raw: isize) {
    let hwnd = hwnd_raw as *mut c_void as HWND;
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let updated = style | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;
        SetWindowLongW(hwnd, GWL_STYLE, updated as i32);
        SetWindowPos(
            hwnd,
            core::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

pub fn force_redraw(hwnd_raw: isize) {
    let hwnd = hwnd_raw as *mut c_void as HWND;
    unsafe {
        RedrawWindow(
            hwnd,
            core::ptr::null(),
            core::ptr::null_mut(),
            RDW_INVALIDATE | RDW_UPDATENOW | RDW_ALLCHILDREN,
        );
    }
}

fn taskbar_created_message_id() -> u32 {
    let name = to_wide("TaskbarCreated");
    unsafe { RegisterWindowMessageW(name.as_ptr()) }
}

unsafe extern "system" fn taskbar_guard_subclass_proc(
    hwnd: HWND,
    umsg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    uid_subclass: usize,
    dw_ref_data: usize,
) -> LRESULT {
    if dw_ref_data != 0 && umsg == dw_ref_data as u32 {
        return 0;
    }
    if umsg == WM_NCDESTROY {
        RemoveWindowSubclass(hwnd, taskbar_guard_subclass_proc, uid_subclass);
    }
    DefSubclassProc(hwnd, umsg, wparam, lparam)
}

pub fn install_taskbar_restart_guard(hwnd_raw: isize) -> bool {
    if hwnd_raw == 0 {
        return false;
    }
    let msg_id = taskbar_created_message_id();
    if msg_id == 0 {
        return false;
    }
    let hwnd = hwnd_raw as *mut c_void as HWND;
    unsafe {
        SetWindowSubclass(
            hwnd,
            taskbar_guard_subclass_proc,
            TASKBAR_GUARD_SUBCLASS_ID,
            msg_id as usize,
        ) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_taskbar_created_message_and_rejects_null_hwnd() {
        let id1 = taskbar_created_message_id();
        let id2 = taskbar_created_message_id();
        assert!((0xC000..=0xFFFF).contains(&id1), "unexpected msg id: {id1:#x}");
        assert_eq!(id1, id2);
        assert!(!install_taskbar_restart_guard(0));
    }

    #[test]
    fn resolves_shell32_mui_string() {
        let resolved = resolve_mui_string("@%SystemRoot%\\system32\\shell32.dll,-8964");
        println!("MUI resolved: {resolved}");
        assert!(!resolved.is_empty());
        assert!(!resolved.starts_with('@'));
    }

    #[test]
    fn expands_system_root() {
        let expanded = expand_env_vars("%SystemRoot%\\explorer.exe");
        println!("Expanded path: {expanded}");
        assert!(!expanded.contains('%'));
        assert!(expanded.to_ascii_lowercase().ends_with("explorer.exe"));
    }

    #[test]
    fn reads_elevation_flag() {
        println!("Is elevated: {}", is_elevated());
    }
}