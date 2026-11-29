use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PNG_MAGIC: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

fn sd_round_rect(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let hx = w * 0.5 - r;
    let hy = h * 0.5 - r;
    let dx = (px - cx).abs() - hx;
    let dy = (py - cy).abs() - hy;
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - r
}

fn sd_circle(px: f32, py: f32, cx: f32, cy: f32, r: f32) -> f32 {
    (px - cx).hypot(py - cy) - r
}

fn blend_premul(dst: &mut [f32; 4], r: f32, g: f32, b: f32, a: f32) {
    let inv = 1.0 - a;
    dst[0] = r * a + dst[0] * inv;
    dst[1] = g * a + dst[1] * inv;
    dst[2] = b * a + dst[2] * inv;
    dst[3] = a + dst[3] * inv;
}

fn sample_icon(u: f32, v: f32) -> [f32; 4] {
    let mut c = [0.0f32; 4];

    if sd_round_rect(u, v, 6.0, 6.0, 88.0, 88.0, 22.0) <= 0.0 {
        let t = ((v - 6.0) / 88.0).clamp(0.0, 1.0);
        let r = (33.0 * (1.0 - t) + 0.0 * t) / 255.0;
        let g = (150.0 * (1.0 - t) + 102.0 * t) / 255.0;
        let b = (255.0 * (1.0 - t) + 230.0 * t) / 255.0;
        blend_premul(&mut c, r, g, b, 1.0);
    }

    if sd_round_rect(u, v, 20.0, 24.0, 60.0, 12.0, 6.0) <= 0.0 {
        blend_premul(&mut c, 1.0, 1.0, 1.0, 0.96);
    }
    if sd_round_rect(u, v, 20.0, 44.0, 44.0, 11.0, 5.5) <= 0.0 {
        blend_premul(&mut c, 1.0, 1.0, 1.0, 0.78);
    }
    if sd_round_rect(u, v, 20.0, 64.0, 26.0, 11.0, 5.5) <= 0.0 {
        blend_premul(&mut c, 1.0, 1.0, 1.0, 0.62);
    }

    if sd_round_rect(u, v, 46.5, 54.5, 41.0, 27.0, 13.5) <= 0.0 {
        blend_premul(&mut c, 0.0, 104.0 / 255.0, 230.0 / 255.0, 1.0);
    }
    if sd_round_rect(u, v, 48.5, 56.5, 37.0, 23.0, 11.5) <= 0.0 {
        blend_premul(&mut c, 52.0 / 255.0, 199.0 / 255.0, 89.0 / 255.0, 1.0);
    }
    if sd_circle(u, v, 74.0, 68.0, 8.0) <= 0.0 {
        blend_premul(&mut c, 1.0, 1.0, 1.0, 1.0);
    }

    c
}

fn render_icon_rgba(size: u32) -> Vec<u8> {
    const SS: u32 = 4;
    let inv_samples = 1.0 / (SS * SS) as f32;
    let scale = 100.0 / size as f32;
    let mut out = vec![0u8; (size * size * 4) as usize];

    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..SS {
                let v = (y as f32 + (sy as f32 + 0.5) / SS as f32) * scale;
                for sx in 0..SS {
                    let u = (x as f32 + (sx as f32 + 0.5) / SS as f32) * scale;
                    let s = sample_icon(u, v);
                    acc[0] += s[0];
                    acc[1] += s[1];
                    acc[2] += s[2];
                    acc[3] += s[3];
                }
            }
            let a = (acc[3] * inv_samples).clamp(0.0, 1.0);
            let idx = ((y * size + x) * 4) as usize;
            if a > 1e-6 {
                out[idx] = ((acc[0] * inv_samples / a).clamp(0.0, 1.0) * 255.0).round() as u8;
                out[idx + 1] = ((acc[1] * inv_samples / a).clamp(0.0, 1.0) * 255.0).round() as u8;
                out[idx + 2] = ((acc[2] * inv_samples / a).clamp(0.0, 1.0) * 255.0).round() as u8;
                out[idx + 3] = (a * 255.0).round() as u8;
            }
        }
    }

    out
}

fn encode_ico_dib(size: u32, rgba: &[u8]) -> Vec<u8> {
    let s = size as usize;
    let and_stride = ((s + 31) / 32) * 4;
    let xor_size = s * s * 4;
    let and_size = and_stride * s;
    let mut buf = Vec::with_capacity(40 + xor_size + and_size);

    buf.extend_from_slice(&40u32.to_le_bytes());
    buf.extend_from_slice(&(size as i32).to_le_bytes());
    buf.extend_from_slice(&((size * 2) as i32).to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&32u16.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&((xor_size + and_size) as u32).to_le_bytes());
    buf.extend_from_slice(&0i32.to_le_bytes());
    buf.extend_from_slice(&0i32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());

    for y in (0..s).rev() {
        for x in 0..s {
            let i = (y * s + x) * 4;
            buf.push(rgba[i + 2]);
            buf.push(rgba[i + 1]);
            buf.push(rgba[i]);
            buf.push(rgba[i + 3]);
        }
    }

    let mut row = vec![0u8; and_stride];
    for y in (0..s).rev() {
        row.fill(0);
        for x in 0..s {
            let a = rgba[(y * s + x) * 4 + 3];
            if a == 0 {
                row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        buf.extend_from_slice(&row);
    }

    buf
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

fn build_ico(frames: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let header_len = 6 + frames.len() * 16;
    let total_data: usize = frames.iter().map(|(_, d)| d.len()).sum();
    let mut ico = Vec::with_capacity(header_len + total_data);

    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&(frames.len() as u16).to_le_bytes());

    let mut offset = header_len as u32;
    for (size, data) in frames {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        ico.push(dim);
        ico.push(dim);
        ico.push(0);
        ico.push(0);
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&(data.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }

    for (_, data) in frames {
        ico.extend_from_slice(data);
    }

    ico
}

fn parse_sdk_ver(name: &str) -> Option<(u32, u32, u32, u32)> {
    let mut parts = name.split('.').map(|s| s.parse::<u32>().ok());
    Some((parts.next()??, parts.next()??, parts.next()??, parts.next()??))
}

fn find_rc_exe() -> Option<PathBuf> {
    if Command::new("rc.exe").arg("/?").output().is_ok() {
        return Some(PathBuf::from("rc.exe"));
    }

    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86") => "x86",
        Ok("aarch64") => "arm64",
        _ => "x64",
    };

    let mut kit_bins = Vec::new();
    if let Ok(sdk_dir) = env::var("WindowsSdkDir") {
        kit_bins.push(PathBuf::from(sdk_dir).join("bin"));
    }
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Ok(pf) = env::var(var) {
            kit_bins.push(PathBuf::from(pf).join("Windows Kits").join("10").join("bin"));
        }
    }

    let mut best: Option<((u32, u32, u32, u32), PathBuf)> = None;
    for bin_dir in kit_bins {
        let Ok(entries) = fs::read_dir(&bin_dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            if let Some(ver) = parse_sdk_ver(&name) {
                let candidate = entry.path().join(arch).join("rc.exe");
                if candidate.is_file() && best.as_ref().map_or(true, |(b, _)| ver > *b) {
                    best = Some((ver, candidate));
                }
            }
        }
        if best.is_none() {
            let direct = bin_dir.join(arch).join("rc.exe");
            if direct.is_file() {
                return Some(direct);
            }
        }
    }

    best.map(|(_, p)| p)
}

fn rc_escape_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let rgba_48 = render_icon_rgba(48);
    fs::write(out_dir.join("icon_48.rgba"), &rgba_48).expect("failed to write icon_48.rgba");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut frames = Vec::new();
    for size in [16u32, 24, 32, 48, 64] {
        let rgba = if size == 48 {
            rgba_48.clone()
        } else {
            render_icon_rgba(size)
        };
        frames.push((size, encode_ico_dib(size, &rgba)));
    }
    let rgba_256 = render_icon_rgba(256);
    frames.push((256, encode_rgba_png(256, 256, &rgba_256)));

    let ico_path = out_dir.join("shelltunej.ico");
    fs::write(&ico_path, build_ico(&frames)).expect("failed to write shelltunej.ico");

    let manifest_path = out_dir.join("shelltunej.manifest");
    let manifest_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="ShellTuneJ" version="1.0.0.0" processorArchitecture="*" />
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*" />
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false" />
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}" />
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </windowsSettings>
  </application>
</assembly>
"#;
    fs::write(&manifest_path, manifest_xml).expect("failed to write shelltunej.manifest");

    let major = env::var("CARGO_PKG_VERSION_MAJOR").unwrap_or_else(|_| "0".to_string());
    let minor = env::var("CARGO_PKG_VERSION_MINOR").unwrap_or_else(|_| "1".to_string());
    let patch = env::var("CARGO_PKG_VERSION_PATCH").unwrap_or_else(|_| "0".to_string());
    let ver_str = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.1.0".to_string());

    let rc_content = format!(
        "#pragma code_page(65001)\r\n\
1 ICON \"{}\"\r\n\
1 24 \"{}\"\r\n\
\r\n\
1 VERSIONINFO\r\n\
FILEVERSION {major},{minor},{patch},0\r\n\
PRODUCTVERSION {major},{minor},{patch},0\r\n\
FILEFLAGSMASK 0x3fL\r\n\
FILEFLAGS 0x0L\r\n\
FILEOS 0x40004L\r\n\
FILETYPE 0x1L\r\n\
FILESUBTYPE 0x0L\r\n\
BEGIN\r\n\
    BLOCK \"StringFileInfo\"\r\n\
    BEGIN\r\n\
        BLOCK \"040904B0\"\r\n\
        BEGIN\r\n\
            VALUE \"FileDescription\", \"ShellTuneJ - Explorer Context Menu & Navigation Manager\\0\"\r\n\
            VALUE \"FileVersion\", \"{ver_str}\\0\"\r\n\
            VALUE \"InternalName\", \"ShellTuneJ\\0\"\r\n\
            VALUE \"LegalCopyright\", \"MIT License\\0\"\r\n\
            VALUE \"OriginalFilename\", \"ShellTuneJ.exe\\0\"\r\n\
            VALUE \"ProductName\", \"ShellTuneJ\\0\"\r\n\
            VALUE \"ProductVersion\", \"{ver_str}\\0\"\r\n\
        END\r\n\
    END\r\n\
    BLOCK \"VarFileInfo\"\r\n\
    BEGIN\r\n\
        VALUE \"Translation\", 0x0409, 1200\r\n\
    END\r\n\
END\r\n",
        rc_escape_path(&ico_path),
        rc_escape_path(&manifest_path),
    );

    let rc_path = out_dir.join("shelltunej.rc");
    let res_path = out_dir.join("shelltunej.res");
    fs::write(&rc_path, rc_content).expect("failed to write shelltunej.rc");

    let rc_exe = find_rc_exe().expect("Windows SDK rc.exe not found");
    let output = Command::new(&rc_exe)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_path)
        .arg(&rc_path)
        .output()
        .expect("failed to invoke rc.exe");

    if !output.status.success() {
        panic!(
            "rc.exe failed ({}):\n{}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    println!("cargo:rustc-link-arg-bin=ShellTuneJ={}", res_path.display());
}