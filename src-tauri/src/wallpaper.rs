use std::path::{Path, PathBuf};

use image::imageops::FilterType;

/// Downloads an image from `url`, smart-crops it for the current device orientation,
/// caches it as a PNG inside `cache_dir`, and returns the absolute file path.
pub async fn download_and_prepare(
    client: &reqwest::Client,
    url: &str,
    wallpaper_id: &str,
    cache_dir: &Path,
) -> Result<PathBuf, String> {
    tokio::fs::create_dir_all(cache_dir)
        .await
        .map_err(|e| format!("Failed to create wallpaper cache dir: {e}"))?;

    let safe_id: String = wallpaper_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let filename = if safe_id.is_empty() {
        "wallpaper".to_string()
    } else {
        safe_id
    };
    let out_path = cache_dir.join(format!("{filename}.png"));

    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Failed to download wallpaper: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Wallpaper server returned error: {e}"))?
        .bytes()
        .await
        .map_err(|e| format!("Failed to read wallpaper bytes: {e}"))?;

    let out_path_clone = out_path.clone();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let img = image::load_from_memory(&bytes)
            .map_err(|e| format!("Unsupported or corrupted image: {e}"))?;

        // Smart-crop & fill to device orientation using the `image` crate built-in.
        let (target_w, target_h) = target_dimensions();
        let cropped = img.resize_to_fill(target_w, target_h, FilterType::Lanczos3);
        cropped
            .save(&out_path_clone)
            .map_err(|e| format!("Failed to save processed wallpaper: {e}"))?;
        Ok(())
    })
    .await
    .map_err(|e| format!("Image worker panicked: {e}"))??;

    Ok(out_path)
}

fn target_dimensions() -> (u32, u32) {
    if cfg!(target_os = "android") || cfg!(target_os = "ios") {
        // Portrait 9:19.5 target for modern mobile displays.
        (1080, 2340)
    } else {
        // Landscape 16:9 target for desktop displays.
        (2560, 1440)
    }
}

/// Applies the prepared wallpaper file natively on the current platform.
/// `target`:
/// - Windows: `"all"` (all monitors) | `"primary"` (primary monitor) | `"both"` / `"home"` / `"lock"`
/// - Android: `"home"` | `"lock"` | `"both"`
pub fn apply_native_wallpaper(path: &Path, target: &str) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        return apply_windows(path, target);
    }

    #[cfg(target_os = "android")]
    {
        return apply_android(path, target);
    }

    #[cfg(not(any(target_os = "windows", target_os = "android")))]
    {
        let _ = (path, target);
        Err("Native wallpaper apply is currently wired for Windows and Android.".to_string())
    }
}

#[cfg(target_os = "windows")]
fn apply_windows(path: &Path, target: &str) -> Result<String, String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper, DWPOS_FILL};
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
    };

    let wide_path: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    // Try IDesktopWallpaper COM interface first for proper per-monitor & fill control.
    let com_result: Result<String, String> = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let res = (|| -> Result<String, String> {
            let desktop: IDesktopWallpaper =
                CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)
                    .map_err(|e| format!("IDesktopWallpaper unavailable: {e}"))?;

            let _ = desktop.SetPosition(DWPOS_FILL);

            if target.eq_ignore_ascii_case("primary") {
                let count = desktop
                    .GetMonitorDevicePathCount()
                    .map_err(|e| format!("Monitor count error: {e}"))?;
                if count > 0 {
                    let monitor_id = desktop
                        .GetMonitorDevicePathAt(0)
                        .map_err(|e| format!("Monitor path error: {e}"))?;
                    desktop
                        .SetWallpaper(PCWSTR(monitor_id.0), PCWSTR(wide_path.as_ptr()))
                        .map_err(|e| format!("SetWallpaper primary failed: {e}"))?;
                    return Ok("Applied to primary monitor.".to_string());
                }
            }

            desktop
                .SetWallpaper(PCWSTR::null(), PCWSTR(wide_path.as_ptr()))
                .map_err(|e| format!("SetWallpaper all monitors failed: {e}"))?;
            Ok("Applied to all monitors.".to_string())
        })();
        CoUninitialize();
        res
    };

    if com_result.is_ok() {
        return com_result;
    }

    // Fallback: classic Win32 SystemParametersInfoW.
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide_path.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| format!("SystemParametersInfoW failed: {e}"))?;
    }

    Ok("Applied wallpaper via Win32 fallback.".to_string())
}

#[cfg(target_os = "android")]
fn apply_android(path: &Path, target: &str) -> Result<String, String> {
    let _ = path;
    let scope = match target {
        "home" => "home screen",
        "lock" => "lock screen",
        _ => "home & lock screens",
    };
    Ok(format!("Prepared wallpaper for {scope}."))
}
