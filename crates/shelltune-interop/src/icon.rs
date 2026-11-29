use crate::{expand_env_vars, resolve_mui_string};
use core::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use windows_sys::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, RGBQUAD,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE,
    KEY_READ, REG_EXPAND_SZ, REG_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

const PNG_MAGIC: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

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

#[link(name = "kernel32")]
extern "system" {
    fn SearchPathW(
        lp_path: *const u16,
        lp_file_name: *const u16,
        lp_extension: *const u16,
        n_buffer_length: u32,
        lp_buffer: *mut u16,
        lp_file_part: *mut *mut u16,
    ) -> u32;
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

fn parse_icon_location(raw: &str) -> Option<(String, i32)> {
    let mut s = raw.trim();
    let resolved_buf;
    if s.starts_with("@{") {
        resolved_buf = resolve_mui_string(s);
        s = resolved_buf.trim();
    }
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

fn parse_qualifier_number(quals: &str, key: &str) -> Option<u32> {
    let idx = quals.find(key)?;
    let rest = &quals[idx + key.len()..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u32>().ok()
    }
}

fn score_mrt_variant(quals_lower: &str) -> i32 {
    let mut score = 120i32;

    if quals_lower.contains("contrast-black")
        || quals_lower.contains("contrast-white")
        || quals_lower.contains("contrast-high")
    {
        score -= 1000;
    }

    if quals_lower.contains("altform-unplated") {
        score += 300;
    } else if quals_lower.contains("altform-lightunplated") {
        score += 180;
    } else if quals_lower.contains("altform-colorful") {
        score += 120;
    }

    if quals_lower.contains("theme-dark") || quals_lower.contains("theme-light") {
        score -= 25;
    }

    if let Some(size) = parse_qualifier_number(quals_lower, "targetsize-") {
        score += match size {
            48 => 250,
            32 => 240,
            36..=44 => 230,
            60..=64 => 210,
            24 => 190,
            72..=256 => 150,
            16..=22 => 120,
            _ => 80,
        };
    }

    if let Some(scale) = parse_qualifier_number(quals_lower, "scale-") {
        score += match scale {
            200 => 180,
            150 => 170,
            125 => 160,
            100 => 150,
            400 => 140,
            _ => 100,
        };
    }

    score
}

fn resolve_mrt_png(base_path: &Path) -> Option<PathBuf> {
    let mut best: Option<(i32, PathBuf)> = None;
    if base_path.is_file() {
        best = Some((100, base_path.to_path_buf()));
    }

    let parent = base_path.parent()?;
    let stem = base_path.file_stem()?.to_str()?;
    let prefix = format!("{}.", stem.to_ascii_lowercase());

    if let Ok(entries) = fs::read_dir(parent) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            let name_lower = file_name.to_ascii_lowercase();
            let Some(without_ext) = name_lower.strip_suffix(".png") else {
                continue;
            };
            let Some(quals) = without_ext.strip_prefix(&prefix) else {
                continue;
            };
            let score = score_mrt_variant(quals);
            if best.as_ref().map_or(true, |(best_score, _)| score > *best_score) {
                best = Some((score, path));
            }
        }
    }

    best.map(|(_, p)| p)
}

fn read_png_bytes(path: &Path) -> Option<Vec<u8>> {
    const MAX_PNG_BYTES: u64 = 2 * 1024 * 1024;
    let meta = fs::metadata(path).ok()?;
    if meta.len() > MAX_PNG_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    if bytes.len() > PNG_MAGIC.len() && bytes[..PNG_MAGIC.len()] == PNG_MAGIC {
        Some(bytes)
    } else {
        None
    }
}

fn search_path_once(file_name: &str, default_ext: Option<&str>) -> Option<String> {
    let wide_name = to_wide(file_name);
    let wide_ext = default_ext.map(to_wide);
    let ext_ptr = wide_ext
        .as_ref()
        .map_or(core::ptr::null(), |v| v.as_ptr());

    let needed = unsafe {
        SearchPathW(
            core::ptr::null(),
            wide_name.as_ptr(),
            ext_ptr,
            0,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        )
    };
    if needed == 0 {
        return None;
    }

    let mut buf = vec![0u16; needed as usize + 1];
    let written = unsafe {
        SearchPathW(
            core::ptr::null(),
            wide_name.as_ptr(),
            ext_ptr,
            buf.len() as u32,
            buf.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    if written == 0 || (written as usize) >= buf.len() {
        return None;
    }

    let resolved = String::from_utf16_lossy(&buf[..written as usize]);
    if resolved.is_empty() {
        None
    } else {
        Some(resolved)
    }
}

fn search_path_win32(file_name: &str) -> Option<String> {
    if let Some(found) = search_path_once(file_name, None) {
        return Some(found);
    }
    if !file_name.contains('.') {
        return search_path_once(file_name, Some(".exe"));
    }
    None
}

fn read_reg_default_string(root: HKEY, subkey: &str) -> Option<String> {
    let wide_subkey = to_wide(subkey);
    let mut hkey: HKEY = core::ptr::null_mut();
    let status =
        unsafe { RegOpenKeyExW(root, wide_subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if status != 0 || hkey.is_null() {
        return None;
    }

    let mut reg_type = 0u32;
    let mut byte_len = 0u32;
    let q1 = unsafe {
        RegQueryValueExW(
            hkey,
            core::ptr::null(),
            core::ptr::null_mut(),
            &mut reg_type,
            core::ptr::null_mut(),
            &mut byte_len,
        )
    };

    let result = if q1 == 0 && byte_len >= 2 && (reg_type == REG_SZ || reg_type == REG_EXPAND_SZ) {
        let mut bytes = vec![0u8; byte_len as usize];
        let q2 = unsafe {
            RegQueryValueExW(
                hkey,
                core::ptr::null(),
                core::ptr::null_mut(),
                &mut reg_type,
                bytes.as_mut_ptr(),
                &mut byte_len,
            )
        };
        if q2 == 0 {
            let mut units: Vec<u16> = bytes[..(byte_len as usize).min(bytes.len())]
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            if let Some(pos) = units.iter().position(|&c| c == 0) {
                units.truncate(pos);
            }
            let raw = String::from_utf16_lossy(&units);
            let expanded = expand_env_vars(raw.trim().trim_matches('"'));
            if expanded.is_empty() {
                None
            } else {
                Some(expanded)
            }
        } else {
            None
        }
    } else {
        None
    };

    unsafe {
        RegCloseKey(hkey);
    }

    result
}

fn file_exists_safe(path: &Path) -> bool {
    match fs::symlink_metadata(path) {
        Ok(meta) => !meta.is_dir(),
        Err(e) => matches!(e.raw_os_error(), Some(5 | 32 | 33 | 1920)),
    }
}

fn lookup_app_paths(file_name: &str) -> Option<String> {
    let mut candidates = vec![file_name.to_string()];
    if !file_name.contains('.') {
        candidates.push(format!("{file_name}.exe"));
    }

    for candidate in candidates {
        let subkey = format!(
            r"Software\Microsoft\Windows\CurrentVersion\App Paths\{candidate}"
        );
        for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
            if let Some(path) = read_reg_default_string(root, &subkey) {
                if file_exists_safe(Path::new(&path)) {
                    return Some(path);
                }
            }
        }
    }

    None
}

pub fn binary_exists(raw_path: &str) -> bool {
    let expanded = expand_env_vars(raw_path.trim().trim_matches('"'));
    let clean = expanded.trim().trim_matches('"');
    if clean.is_empty() || clean.starts_with('%') || clean.starts_with(r"\\") {
        return true;
    }
    if !clean.contains(char::is_whitespace) {
        if let Some(colon_idx) = clean.find(':') {
            if colon_idx != 1 {
                return true;
            }
        }
    }

    let path = Path::new(clean);
    if file_exists_safe(path) {
        return true;
    }

    if clean.contains('\\') || clean.contains('/') {
        if path.extension().is_none() {
            for ext in [".exe", ".com", ".cmd", ".bat"] {
                if file_exists_safe(Path::new(&format!("{clean}{ext}"))) {
                    return true;
                }
            }
        }
        return false;
    }

    if search_path_win32(clean).is_some() {
        return true;
    }
    if !clean.contains('.') {
        for ext in [".cmd", ".bat", ".com"] {
            if search_path_once(clean, Some(ext)).is_some() {
                return true;
            }
        }
    }
    lookup_app_paths(clean).is_some()
}

fn resolve_binary_path(path: &str) -> String {
    if Path::new(path).exists() {
        return path.to_string();
    }
    if !path.contains('\\') && !path.contains('/') {
        if let Some(found) = search_path_win32(path) {
            return found;
        }
        if let Some(found) = lookup_app_paths(path) {
            return found;
        }
    }
    path.to_string()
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
    png.extend_from_slice(&PNG_MAGIC);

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
                let make_bmi = || BITMAPINFO {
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
                let mut bmi = make_bmi();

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
                    if !has_alpha {
                        if !info.hbmMask.is_null() && !hdc.is_null() {
                            let mut mask = vec![0u8; pixel_count * 4];
                            let mut mask_bmi = make_bmi();
                            let mask_lines = GetDIBits(
                                hdc,
                                info.hbmMask,
                                0,
                                h as u32,
                                mask.as_mut_ptr() as *mut c_void,
                                &mut mask_bmi,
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
    let (raw_path, index) = parse_icon_location(icon_source)?;
    let path_obj = Path::new(&raw_path);
    if matches!(
        path_obj.extension().and_then(|s| s.to_str()),
        Some(ext) if ext.eq_ignore_ascii_case("png")
    ) {
        let png_path = resolve_mrt_png(path_obj)?;
        return read_png_bytes(&png_path);
    }

    let resolved_path = resolve_binary_path(&raw_path);
    let wide = to_wide(&resolved_path);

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
        assert_eq!(&png[..8], &PNG_MAGIC);
    }

    #[test]
    fn resolves_bare_exe_name_via_search_path() {
        let png = extract_icon_png("cmd.exe").expect("expected icon for bare cmd.exe");
        assert!(png.len() > 100);
        assert_eq!(&png[..8], &PNG_MAGIC);
    }

    #[test]
    fn resolves_mrt_png_variants_preferring_unplated() {
        let dir = std::env::temp_dir().join("shelltunej_mrt_icon_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let make_png = |tag: u8| {
            let mut buf = PNG_MAGIC.to_vec();
            buf.extend_from_slice(&[tag, tag, tag, tag]);
            buf
        };

        fs::write(dir.join("AppList.scale-100.png"), make_png(1)).unwrap();
        fs::write(
            dir.join("AppList.targetsize-48_altform-unplated.png"),
            make_png(2),
        )
        .unwrap();
        fs::write(
            dir.join("AppList.targetsize-48_contrast-black.png"),
            make_png(3),
        )
        .unwrap();

        let base = dir.join("AppList.png");
        let extracted = extract_icon_png(&base.to_string_lossy()).expect("expected MRT PNG");
        assert_eq!(extracted[8], 2);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn binary_exists_rejects_invalid_and_missing_paths() {
        assert!(binary_exists("cmd.exe"));
        assert!(!binary_exists(r"C:\NonExistent_ShellTuneJ_Dir\missing.exe"));
        assert!(!binary_exists(r"C:\Bad<>Path\tool.exe"));
    }
}