use crate::expand_env_vars;
use core::ffi::c_void;
use windows_sys::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, RGBQUAD,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

#[link(name = "user32")]
extern "system" {
    fn PrivateExtractIconsW(
        sz_file_name: *const u16,
        n_icon_index: i32,
        cx_icon: i32,
        cy_icon: i32,
        phicon: *mut HICON,
        piconid: *mut u32,
        n_icons: u32,
        flags: u32,
    ) -> u32;
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

fn parse_icon_location(raw: &str) -> Option<(String, i32)> {
    let mut s = raw.trim();
    if let Some(rest) = s.strip_prefix('@') {
        s = rest.trim();
    }
    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        s = &s[1..s.len() - 1];
    }
    let expanded = expand_env_vars(s);
    let trimmed = expanded.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some((left, right)) = trimmed.rsplit_once(',') {
        if let Ok(index) = right.trim().parse::<i32>() {
            let path = left.trim().trim_matches('"').to_string();
            if !path.is_empty() {
                return Some((path, index));
            }
        }
    }

    let path = trimmed.trim_matches('"').to_string();
    if path.is_empty() {
        None
    } else {
        Some((path, 0))
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= byte as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + b as u32) % MOD;
        s2 = (s2 + s1) % MOD;
    }
    (s2 << 16) | s1
}

fn push_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc_buf = Vec::with_capacity(4 + data.len());
    crc_buf.extend_from_slice(chunk_type);
    crc_buf.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_buf).to_be_bytes());
}

fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let row_bytes = (width as usize) * 4;
    let mut raw = Vec::with_capacity((row_bytes + 1) * (height as usize));
    for y in 0..(height as usize) {
        raw.push(0);
        let start = y * row_bytes;
        raw.extend_from_slice(&rgba[start..start + row_bytes]);
    }

    let mut zlib = Vec::with_capacity(raw.len() + 32);
    zlib.push(0x78);
    zlib.push(0x01);
    let mut offset = 0usize;
    while offset < raw.len() {
        let end = (offset + 65535).min(raw.len());
        let block = &raw[offset..end];
        let len = block.len() as u16;
        zlib.push(if end == raw.len() { 0x01 } else { 0x00 });
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(block);
        offset = end;
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut png = Vec::with_capacity(zlib.len() + 64);
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8;
    ihdr[9] = 6;
    push_chunk(&mut png, b"IHDR", &ihdr);
    push_chunk(&mut png, b"IDAT", &zlib);
    push_chunk(&mut png, b"IEND", &[]);
    png
}

fn hicon_to_png(hicon: HICON) -> Option<Vec<u8>> {
    let mut info = ICONINFO {
        fIcon: 0,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: core::ptr::null_mut(),
        hbmColor: core::ptr::null_mut(),
    };
    if unsafe { GetIconInfo(hicon, &mut info) } == 0 {
        return None;
    }

    let result = if !info.hbmColor.is_null() {
        unsafe {
            let mut bm: BITMAP = core::mem::zeroed();
            let got = GetObjectW(
                info.hbmColor as _,
                core::mem::size_of::<BITMAP>() as i32,
                &mut bm as *mut _ as *mut c_void,
            );
            if got > 0 && bm.bmWidth > 0 && bm.bmHeight > 0 && bm.bmWidth <= 256 && bm.bmHeight <= 256 {
                let w = bm.bmWidth;
                let h = bm.bmHeight;
                let mut bmi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: core::mem::size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: w,
                        biHeight: -h,
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB,
                        biSizeImage: 0,
                        biXPelsPerMeter: 0,
                        biYPelsPerMeter: 0,
                        biClrUsed: 0,
                        biClrImportant: 0,
                    },
                    bmiColors: [RGBQUAD {
                        rgbBlue: 0,
                        rgbGreen: 0,
                        rgbRed: 0,
                        rgbReserved: 0,
                    }],
                };

                let pixel_count = (w * h) as usize;
                let mut bgra = vec![0u8; pixel_count * 4];
                let hdc = GetDC(core::ptr::null_mut());
                let lines = if !hdc.is_null() {
                    GetDIBits(
                        hdc,
                        info.hbmColor,
                        0,
                        h as u32,
                        bgra.as_mut_ptr() as *mut c_void,
                        &mut bmi,
                        DIB_RGB_COLORS,
                    )
                } else {
                    0
                };

                if lines > 0 {
                    let has_alpha = bgra.chunks_exact(4).any(|px| px[3] != 0);
                    if !has_alpha && !info.hbmMask.is_null() && !hdc.is_null() {
                        let mut mask = vec![0u8; pixel_count * 4];
                        let mask_lines = GetDIBits(
                            hdc,
                            info.hbmMask,
                            0,
                            h as u32,
                            mask.as_mut_ptr() as *mut c_void,
                            &mut bmi,
                            DIB_RGB_COLORS,
                        );
                        if mask_lines > 0 {
                            for (px, m) in bgra.chunks_exact_mut(4).zip(mask.chunks_exact(4)) {
                                px[3] = if m[0] == 0 { 255 } else { 0 };
                            }
                        } else {
                            for px in bgra.chunks_exact_mut(4) {
                                px[3] = 255;
                            }
                        }
                    }

                    if !hdc.is_null() {
                        ReleaseDC(core::ptr::null_mut(), hdc);
                    }

                    for px in bgra.chunks_exact_mut(4) {
                        px.swap(0, 2);
                    }
                    Some(encode_rgba_png(w as u32, h as u32, &bgra))
                } else {
                    if !hdc.is_null() {
                        ReleaseDC(core::ptr::null_mut(), hdc);
                    }
                    None
                }
            } else {
                None
            }
        }
    } else {
        None
    };

    unsafe {
        if !info.hbmColor.is_null() {
            DeleteObject(info.hbmColor as _);
        }
        if !info.hbmMask.is_null() {
            DeleteObject(info.hbmMask as _);
        }
    }

    result
}

pub fn extract_icon_png(icon_source: &str) -> Option<Vec<u8>> {
    let (path, index) = parse_icon_location(icon_source)?;
    let wide = to_wide(&path);

    let mut hicon: HICON = core::ptr::null_mut();
    let mut icon_id = 0u32;
    let count = unsafe {
        PrivateExtractIconsW(
            wide.as_ptr(),
            index,
            32,
            32,
            &mut hicon,
            &mut icon_id,
            1,
            0,
        )
    };

    if count == 0 || count == u32::MAX || hicon.is_null() {
        return None;
    }

    let png = hicon_to_png(hicon);
    unsafe {
        DestroyIcon(hicon);
    }
    png
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_shell32_folder_icon_as_valid_png() {
        let png = extract_icon_png(r"%SystemRoot%\System32\shell32.dll,-4")
            .expect("expected valid PNG icon from shell32.dll");
        println!("Extracted PNG bytes: {}", png.len());
        assert!(png.len() > 100);
        assert_eq!(&png[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }
}