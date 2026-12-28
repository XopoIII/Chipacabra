//! Live platform launcher icon assets synchronized with the selected mascot
//! color.
//!
//! Windows Start Menu and Desktop shortcuts point at a generated multi-size
//! `.ico` so they follow the app icon color and theme setting. Linux launchers
//! reuse the installed hicolor PNGs when they are writable. macOS updates the
//! Dock icon directly in `dock_icon`.

use chipacabra_core::brand::IconColor;
#[cfg(any(windows, target_os = "linux"))]
use chipacabra_core::brand::{BadgeLayout, render_badge_rgba};
#[cfg(windows)]
use chipacabra_core::brand::RenderMode;

/// PNG sizes embedded in the generated Windows shortcut `.ico`.
#[cfg(windows)]
const ICO_SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];

/// Updates platform launcher and shortcut icons for `color` and surface theme.
pub(crate) fn apply(color: IconColor, dark_surface: bool) {
    #[cfg(windows)]
    apply_windows(color, dark_surface);
    #[cfg(target_os = "linux")]
    apply_linux(color, dark_surface);
    #[cfg(not(any(windows, target_os = "linux")))]
    let _ = (color, dark_surface);
}

/// Encodes RGBA pixels as an 8-bit PNG.
#[cfg(any(windows, target_os = "linux"))]
fn encode_png(rgba: &[u8], size: u32) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, size, size);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(rgba).ok()?;
    }
    Some(out)
}

/// Updates the generated Windows shortcut icon and points `.lnk` files at it.
#[cfg(windows)]
fn apply_windows(color: IconColor, dark_surface: bool) {
    let paths = shortcut_paths();
    if !paths.iter().any(|path| path.is_file()) {
        return;
    }
    let mode = color.resolve_badge(dark_surface);
    let icon_path = shortcut_icon_path(color, dark_surface);
    let ico = build_ico(mode);
    if std::fs::read(&icon_path).ok().as_deref() != Some(ico.as_slice()) {
        if let Some(parent) = icon_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if std::fs::write(&icon_path, &ico).is_err() {
            return;
        }
    }
    update_shortcut_icons(&icon_path, &paths);
}

/// Path of the generated multi-size ICO for `color` on `dark_surface`.
#[cfg(windows)]
fn shortcut_icon_path(color: IconColor, dark_surface: bool) -> std::path::PathBuf {
    let suffix = if color.is_monochrome() {
        if dark_surface { "dark" } else { "light" }
    } else {
        "color"
    };
    let file = format!("shortcut-{}-{suffix}.ico", color.as_str());
    chipacabra_core::cache::cache_dir()
        .join("icons")
        .join(file)
}

/// Existing Chipacabra shortcuts in Start Menu and Desktop locations.
#[cfg(windows)]
fn shortcut_paths() -> Vec<std::path::PathBuf> {
    use std::path::PathBuf;

    let mut paths = Vec::new();
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let appdata = PathBuf::from(appdata);
        paths.push(
            appdata.join("Microsoft/Windows/Start Menu/Programs/Chipacabra.lnk"),
        );
        paths.push(
            appdata.join(
                "Microsoft/Internet Explorer/Quick Launch/User Pinned/TaskBar/Chipacabra.lnk",
            ),
        );
    }
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        paths.push(PathBuf::from(profile).join("Desktop/Chipacabra.lnk"));
    }
    if let Some(public) = std::env::var_os("PUBLIC") {
        paths.push(PathBuf::from(public).join("Desktop/Chipacabra.lnk"));
    }
    paths
}

/// Builds a Windows ICO container with PNG-compressed mascot frames.
#[cfg(windows)]
fn build_ico(mode: RenderMode) -> Vec<u8> {
    let frames: Vec<(u32, Vec<u8>)> = ICO_SIZES
        .iter()
        .filter_map(|&size| {
            let rgba = render_badge_rgba(size, BadgeLayout::Standard, mode);
            encode_png(&rgba, size).map(|png| (size, png))
        })
        .collect();
    let count = u16::try_from(frames.len()).unwrap_or(0);
    let mut ico = Vec::new();
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&count.to_le_bytes());
    let mut offset = 6usize + 16usize * frames.len();
    for (size, png) in &frames {
        let dimension = if *size >= 256 {
            0
        } else {
            u8::try_from(*size).unwrap_or(0)
        };
        ico.extend_from_slice(&[dimension, dimension, 0, 0]);
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&u32::try_from(png.len()).unwrap_or(u32::MAX).to_le_bytes());
        ico.extend_from_slice(&u32::try_from(offset).unwrap_or(u32::MAX).to_le_bytes());
        offset = offset.saturating_add(png.len());
    }
    for (_, png) in frames {
        ico.extend_from_slice(&png);
    }
    ico
}

/// Points existing Start Menu and Desktop shortcuts at `icon_path`.
#[cfg(windows)]
fn update_shortcut_icons(icon_path: &std::path::Path, paths: &[std::path::PathBuf]) {
    use std::os::windows::process::CommandExt as _;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let icon_file = icon_path.display().to_string().replace('\'', "''");
    let icon = format!("{icon_file},0");
    let targets = paths
        .iter()
        .map(|path| format!("'{}'", path.display().to_string().replace('\'', "''")))
        .collect::<Vec<_>>()
        .join(",");
    let script = format!(
        "$ErrorActionPreference='SilentlyContinue'; $sh=New-Object -ComObject WScript.Shell; \
         $icon='{icon}'; $iconFile='{icon_file}'; $targets=@({targets}); \
         foreach ($p in $targets) {{ \
           if (Test-Path -LiteralPath $p -PathType Leaf) {{ \
             $s=$sh.CreateShortcut($p); \
             $s.IconLocation=$icon; $s.Save(); \
           }} \
         }} \
         $uninstall='HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chipacabra'; \
         if (Test-Path -LiteralPath $uninstall) {{ \
           Set-ItemProperty -LiteralPath $uninstall -Name DisplayIcon -Value ('\"' + $icon + '\"'); \
         }} \
         Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; \
         public static class ChipacabraShellNotify {{ \
           [DllImport(\"shell32.dll\", CharSet = CharSet.Unicode)] \
           public static extern void SHChangeNotify(int eventId, uint flags, IntPtr item1, IntPtr item2); \
           [DllImport(\"shell32.dll\", CharSet = CharSet.Unicode, EntryPoint = \"SHChangeNotify\")] \
           public static extern void SHChangeNotifyPath(int eventId, uint flags, string item1, string item2); \
           public static void Update(string shortcut) {{ SHChangeNotifyPath(0x00002000, 0x00001005, shortcut, null); }} \
           public static void Image(string icon) {{ SHChangeNotifyPath(0x00008000, 0x00001005, icon, null); }} \
           public static void Assoc() {{ SHChangeNotify(0x08000000, 0x0000, IntPtr.Zero, IntPtr.Zero); }} \
         }}'; \
         foreach ($p in $targets) {{ if (Test-Path -LiteralPath $p -PathType Leaf) {{ [ChipacabraShellNotify]::Update($p) }} }}; \
         [ChipacabraShellNotify]::Image($iconFile); \
         [ChipacabraShellNotify]::Assoc(); \
         Start-Process -FilePath \"$env:SystemRoot\\System32\\ie4uinit.exe\" -ArgumentList '-show' -WindowStyle Hidden -ErrorAction SilentlyContinue"
    );
    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

/// Overwrites installed Linux hicolor launcher icons with the chosen mascot color.
#[cfg(target_os = "linux")]
fn apply_linux(color: IconColor, dark_surface: bool) {
    use std::path::PathBuf;

    let data_home = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
        });
    let Some(data_home) = data_home else {
        return;
    };
    let mode = color.resolve_badge(dark_surface);
    for (directory, size) in [("128x128", 128_u32), ("256x256", 256_u32)] {
        let path = data_home
            .join("icons/hicolor")
            .join(directory)
            .join("apps/chipacabra.png");
        if !path.is_file() {
            continue;
        }
        let rgba = render_badge_rgba(size, BadgeLayout::Standard, mode);
        if let Some(bytes) = encode_png(&rgba, size) {
            let _ = std::fs::write(&path, bytes);
        }
    }
    let _ = std::process::Command::new("gtk-update-icon-cache")
        .args(["-f", "-t"])
        .arg(data_home.join("icons/hicolor"))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

#[cfg(all(test, windows))]
mod tests {
    use super::build_ico;
    use chipacabra_core::brand::{BadgeLayout, IconColor, render_badge_rgba};

    #[test]
    fn builds_multi_size_ico_with_png_frames() {
        let ico = build_ico(IconColor::Mint.resolve_badge(true));
        assert_eq!(&ico[0..2], &[0, 0]);
        assert_eq!(&ico[2..4], &[1, 0]);
        assert_eq!(u16::from_le_bytes([ico[4], ico[5]]), 6);
        let png_signature = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        assert_eq!(&ico[6 + 16 * 6..6 + 16 * 6 + 8], &png_signature);

        let rgba = render_badge_rgba(32, BadgeLayout::Standard, IconColor::Mint.resolve_badge(true));
        assert_eq!(rgba[3], 0);
    }
}
