use core::ffi::c_void;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::Graphics::Gdi::{
    RedrawWindow, RDW_ALLCHILDREN, RDW_INVALIDATE, RDW_UPDATENOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongW, SetWindowLongW, SetWindowPos, GWL_STYLE, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_MAXIMIZEBOX, WS_MINIMIZEBOX,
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

#[derive(Debug, Clone, Copy)]
pub struct WindowsInfo {
    pub major: u32,
    pub minor: u32,
    pub build: u32,
    pub is_win11: bool,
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