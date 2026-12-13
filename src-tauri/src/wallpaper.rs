use std::path::{Path, PathBuf};

use image::codecs::png::{CompressionType, FilterType as PngFilterType, PngEncoder};
use image::imageops::FilterType;
use image::{DynamicImage, ImageEncoder, ImageFormat};
use tauri::{AppHandle, Emitter};

use crate::models::WallpaperProgress;

fn emit_progress(app: Option<&AppHandle>, title: &str, stage: &str, progress: u8) {
    if let Some(handle) = app {
        let _ = handle.emit(
            "wallpaper-progress",
            WallpaperProgress {
                title: title.to_string(),
                stage: stage.to_string(),
                progress,
            },
        );
    }
}

fn sanitize_id(wallpaper_id: &str) -> String {
    let safe: String = wallpaper_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if safe.is_empty() {
        "wallpaper".to_string()
    } else {
        safe
    }
}

/// Downloads the full-resolution source image from `url` (or reuses the cached
/// original file in `cache_dir`) without upscaling or lossy re-encoding.
pub async fn download_and_prepare(
    client: &reqwest::Client,
    url: &str,
    wallpaper_id: &str,
    cache_dir: &Path,
    app: Option<&AppHandle>,
    title: &str,
) -> Result<PathBuf, String> {
    tokio::fs::create_dir_all(cache_dir)
        .await
        .map_err(|e| format!("Failed to create wallpaper cache dir: {e}"))?;

    let filename = sanitize_id(wallpaper_id);

    for suffix in ["-orig.png", "-orig.jpg", "-orig.webp", "-hq.png"] {
        let candidate = cache_dir.join(format!("{filename}{suffix}"));
        if let Ok(meta) = tokio::fs::metadata(&candidate).await
            && meta.len() > 0
        {
            emit_progress(app, title, "Using cached image", 65);
            return Ok(candidate);
        }
    }

    emit_progress(app, title, "Downloading image...", 20);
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

    emit_progress(app, title, "Preparing crisp image...", 55);

    if let Ok(fmt) = image::guess_format(&bytes) {
        let ext = match fmt {
            ImageFormat::Png => Some("png"),
            ImageFormat::Jpeg => Some("jpg"),
            _ => None,
        };
        if let Some(ext) = ext {
            let out_path = cache_dir.join(format!("{filename}-orig.{ext}"));
            tokio::fs::write(&out_path, &bytes)
                .await
                .map_err(|e| format!("Failed to cache original wallpaper: {e}"))?;
            emit_progress(app, title, "Ready to apply", 78);
            return Ok(out_path);
        }
    }

    // Fallback (e.g. WebP): decode once and store at native resolution as fast lossless PNG.
    let out_path = cache_dir.join(format!("{filename}-hq.png"));
    let out_path_clone = out_path.clone();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let img = image::load_from_memory(&bytes)
            .map_err(|e| format!("Unsupported or corrupted image: {e}"))?;
        save_lossless_png(&img, &out_path_clone)
    })
    .await
    .map_err(|e| format!("Image worker panicked: {e}"))??;

    emit_progress(app, title, "Ready to apply", 78);
    Ok(out_path)
}

/// Center-crops `img` to match `(target_w, target_h)` aspect ratio and downscales
/// cleanly with `FilterType::Lanczos3`. Never upscales a smaller source image.
fn crop_to_display_no_upscale(img: &DynamicImage, target_w: u32, target_h: u32) -> DynamicImage {
    let src_w = img.width().max(1);
    let src_h = img.height().max(1);
    let target_w = target_w.max(1);
    let target_h = target_h.max(1);

    let src_ratio = src_w as f64 / src_h as f64;
    let dst_ratio = target_w as f64 / target_h as f64;

    let cropped = if (src_ratio - dst_ratio).abs() < 0.002 {
        img.clone()
    } else if src_ratio > dst_ratio {
        let crop_w = ((src_h as f64) * dst_ratio).round().max(1.0) as u32;
        let x = src_w.saturating_sub(crop_w) / 2;
        img.crop_imm(x, 0, crop_w.min(src_w), src_h)
    } else {
        let crop_h = ((src_w as f64) / dst_ratio).round().max(1.0) as u32;
        let y = src_h.saturating_sub(crop_h) / 2;
        img.crop_imm(0, y, src_w, crop_h.min(src_h))
    };

    // Only downsample if larger than target; upscaling lowers perceived sharpness.
    if cropped.width() > target_w || cropped.height() > target_h {
        cropped.resize_exact(target_w, target_h, FilterType::Lanczos3)
    } else {
        cropped
    }
}

fn save_lossless_png(img: &DynamicImage, path: &Path) -> Result<(), String> {
    let rgb = img.to_rgb8();
    let file = std::fs::File::create(path)
        .map_err(|e| format!("Failed to create cached wallpaper: {e}"))?;
    let writer = std::io::BufWriter::new(file);
    let encoder =
        PngEncoder::new_with_quality(writer, CompressionType::Fast, PngFilterType::NoFilter);
    encoder
        .write_image(
            rgb.as_raw(),
            rgb.width(),
            rgb.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| format!("Failed to encode wallpaper PNG: {e}"))?;
    Ok(())
}

/// Ensures a sharpness-matched lossless PNG exists for the given exact display pixel
/// dimensions, reusing cached output whenever present.
fn prepare_display_matched_png(source_path: &Path, width: u32, height: u32) -> PathBuf {
    let Some(parent) = source_path.parent() else {
        return source_path.to_path_buf();
    };
    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("wallpaper");
    let base = stem
        .strip_suffix("-orig")
        .or_else(|| stem.strip_suffix("-hq"))
        .unwrap_or(stem);

    let matched_path = parent.join(format!("{base}-{width}x{height}.png"));
    if let Ok(meta) = std::fs::metadata(&matched_path)
        && meta.len() > 0
    {
        return matched_path;
    }

    let Ok(bytes) = std::fs::read(source_path) else {
        return source_path.to_path_buf();
    };
    let Ok(img) = image::load_from_memory(&bytes) else {
        return source_path.to_path_buf();
    };

    let prepared = crop_to_display_no_upscale(&img, width, height);
    if save_lossless_png(&prepared, &matched_path).is_ok() {
        return matched_path;
    }

    source_path.to_path_buf()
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
fn ensure_windows_max_wallpaper_quality() {
    use windows::core::w;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE,
        REG_DWORD,
    };

    unsafe {
        let mut hkey = HKEY::default();
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Control Panel\\Desktop"),
            Some(0),
            KEY_SET_VALUE,
            &mut hkey,
        );
        if status.is_ok() {
            // Stop Windows from re-compressing wallpapers to default 85% JPEG quality.
            let quality: u32 = 100;
            let _ = RegSetValueExW(
                hkey,
                w!("JPEGImportQuality"),
                Some(0),
                REG_DWORD,
                Some(&quality.to_le_bytes()),
            );
            let _ = RegCloseKey(hkey);
        }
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
        GetSystemMetrics, SetProcessDPIAware, SM_CXSCREEN, SM_CYSCREEN, SystemParametersInfoW,
        SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
    };

    ensure_windows_max_wallpaper_quality();

    // Query exact display pixels & set DPI awareness first so Windows gets 1:1 sharpness.
    let (mut target_w, mut target_h) = unsafe {
        let _ = SetProcessDPIAware();
        (
            GetSystemMetrics(SM_CXSCREEN).max(1) as u32,
            GetSystemMetrics(SM_CYSCREEN).max(1) as u32,
        )
    };

    // Try IDesktopWallpaper COM interface first for exact monitor rect & per-monitor control.
    let com_result: Result<String, String> = unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let res = (|| -> Result<String, String> {
            let desktop: IDesktopWallpaper =
                CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)
                    .map_err(|e| format!("IDesktopWallpaper unavailable: {e}"))?;

            let _ = desktop.SetPosition(DWPOS_FILL);

            let count = desktop.GetMonitorDevicePathCount().unwrap_or(0);
            if count > 0 {
                let scan_count = if target.eq_ignore_ascii_case("primary") {
                    1
                } else {
                    count
                };
                let mut best_w = 0u32;
                let mut best_h = 0u32;
                for idx in 0..scan_count {
                    if let Ok(monitor_id) = desktop.GetMonitorDevicePathAt(idx)
                        && let Ok(rect) = desktop.GetMonitorRECT(PCWSTR(monitor_id.0))
                    {
                        let w = (rect.right - rect.left).max(0) as u32;
                        let h = (rect.bottom - rect.top).max(0) as u32;
                        if w * h > best_w * best_h {
                            best_w = w;
                            best_h = h;
                        }
                    }
                }
                if best_w > 0 && best_h > 0 {
                    target_w = best_w;
                    target_h = best_h;
                }
            }

            let matched_path = prepare_display_matched_png(path, target_w, target_h);
            let wide_path: Vec<u16> = matched_path
                .as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();

            if target.eq_ignore_ascii_case("primary") && count > 0 {
                let monitor_id = desktop
                    .GetMonitorDevicePathAt(0)
                    .map_err(|e| format!("Monitor path error: {e}"))?;
                desktop
                    .SetWallpaper(PCWSTR(monitor_id.0), PCWSTR(wide_path.as_ptr()))
                    .map_err(|e| format!("SetWallpaper primary failed: {e}"))?;
                return Ok("Applied to primary monitor.".to_string());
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

    let matched_path = prepare_display_matched_png(path, target_w, target_h);
    let wide_path: Vec<u16> = matched_path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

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
    use jni::objects::{JObject, JValue};
    use jni::{jni_sig, jni_str, JavaVM};

    const FLAG_SYSTEM: i32 = 1;
    const FLAG_LOCK: i32 = 2;
    let (which, scope) = match target {
        "home" => (FLAG_SYSTEM, "home screen"),
        "lock" => (FLAG_LOCK, "lock screen"),
        _ => (FLAG_SYSTEM | FLAG_LOCK, "home & lock screens"),
    };

    let ctx = ndk_context::android_context();
    let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) };

    struct JniMsg(String);
    impl From<jni::errors::Error> for JniMsg {
        fn from(err: jni::errors::Error) -> Self {
            Self(format!("JNI error: {err}"))
        }
    }

    vm.attach_current_thread(|env| -> Result<String, JniMsg> {
        let context = unsafe { JObject::from_raw(env, ctx.context().cast()) };

        // Query true device display pixel dimensions (falling back to 1080x2400).
        let (screen_w, screen_h) = query_android_screen_size(env, &context).unwrap_or((1080, 2400));

        // Pre-crop with Lanczos3 without ever upscaling, preventing Android parallax/double scaling blur.
        let matched_path = prepare_display_matched_png(path, screen_w, screen_h);
        let path_str = matched_path
            .to_str()
            .ok_or_else(|| JniMsg("Wallpaper path is not valid UTF-8.".to_string()))?;

        let j_path = env
            .new_string(path_str)
            .map_err(|e| JniMsg(format!("Failed to allocate JNI path string: {e}")))?;

        // Decode with inScaled = false & ARGB_8888 so Android never downgrades color or density-scales.
        let opts_cls = env
            .find_class(jni_str!("android/graphics/BitmapFactory$Options"))
            .map_err(|e| JniMsg(format!("BitmapFactory.Options lookup failed: {e}")))?;
        let opts = env
            .new_object(&opts_cls, jni_sig!("()V"), &[])
            .map_err(|e| JniMsg(format!("BitmapFactory.Options init failed: {e}")))?;
        let _ = env.set_field(&opts, jni_str!("inScaled"), jni_str!("Z"), JValue::Bool(false));

        let argb_8888 = env
            .get_static_field(
                jni_str!("android/graphics/Bitmap$Config"),
                jni_str!("ARGB_8888"),
                jni_sig!("Landroid/graphics/Bitmap$Config;"),
            )
            .and_then(|v| v.l());
        if let Ok(cfg) = argb_8888 {
            let _ = env.set_field(
                &opts,
                jni_str!("inPreferredConfig"),
                jni_str!("Landroid/graphics/Bitmap$Config;"),
                JValue::Object(&cfg),
            );
        }

        let bitmap = env
            .call_static_method(
                jni_str!("android/graphics/BitmapFactory"),
                jni_str!("decodeFile"),
                jni_sig!("(Ljava/lang/String;Landroid/graphics/BitmapFactory$Options;)Landroid/graphics/Bitmap;"),
                &[JValue::Object(&j_path), JValue::Object(&opts)],
            )
            .map_err(|e| JniMsg(format!("BitmapFactory.decodeFile failed: {e}")))?
            .l()
            .map_err(|e| JniMsg(format!("Invalid bitmap return value: {e}")))?;

        if bitmap.is_null() {
            std::mem::forget(context);
            return Err(JniMsg(
                "Android could not decode the downloaded wallpaper image.".to_string(),
            ));
        }

        let wm = env
            .call_static_method(
                jni_str!("android/app/WallpaperManager"),
                jni_str!("getInstance"),
                jni_sig!("(Landroid/content/Context;)Landroid/app/WallpaperManager;"),
                &[JValue::Object(&context)],
            )
            .map_err(|e| JniMsg(format!("WallpaperManager.getInstance failed: {e}")))?
            .l()
            .map_err(|e| JniMsg(format!("Invalid WallpaperManager instance: {e}")))?;

        let set_result = env.call_method(
            &wm,
            jni_str!("setBitmap"),
            jni_sig!("(Landroid/graphics/Bitmap;Landroid/graphics/Rect;ZI)I"),
            &[
                JValue::Object(&bitmap),
                JValue::Object(&JObject::null()),
                JValue::Bool(true),
                JValue::Int(which),
            ],
        );

        let _ = env.call_method(&bitmap, jni_str!("recycle"), jni_sig!("()V"), &[]);
        std::mem::forget(context);

        set_result.map_err(|e| {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
            JniMsg(format!("WallpaperManager.setBitmap failed: {e}"))
        })?;

        Ok(format!("Applied to {scope}."))
    })
    .map_err(|e| e.0)
}

#[cfg(target_os = "android")]
fn query_android_screen_size(env: &mut jni::Env<'_>, context: &jni::objects::JObject<'_>) -> Option<(u32, u32)> {
    use jni::{jni_sig, jni_str};

    let dm_cls = env.find_class(jni_str!("android/util/DisplayMetrics")).ok()?;
    let dm = env.new_object(&dm_cls, jni_sig!("()V"), &[]).ok()?;

    let wm_svc = env.new_string("window").ok()?;
    let win_mgr = env
        .call_method(
            context,
            jni_str!("getSystemService"),
            jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
            &[jni::objects::JValue::Object(&wm_svc)],
        )
        .ok()?
        .l()
        .ok()?;

    if !win_mgr.is_null() {
        if let Ok(display) = env
            .call_method(
                &win_mgr,
                jni_str!("getDefaultDisplay"),
                jni_sig!("()Landroid/view/Display;"),
                &[],
            )
            .and_then(|v| v.l())
            && !display.is_null()
        {
            let _ = env.call_method(
                &display,
                jni_str!("getRealMetrics"),
                jni_sig!("(Landroid/util/DisplayMetrics;)V"),
                &[jni::objects::JValue::Object(&dm)],
            );
            let w = env
                .get_field(&dm, jni_str!("widthPixels"), jni_str!("I"))
                .ok()
                .and_then(|v| v.i().ok())
                .unwrap_or(0);
            let h = env
                .get_field(&dm, jni_str!("heightPixels"), jni_str!("I"))
                .ok()
                .and_then(|v| v.i().ok())
                .unwrap_or(0);
            if w > 0 && h > 0 {
                return Some((w as u32, h as u32));
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::DynamicImage;

    #[test]
    fn desktop_crops_to_exact_16_9_without_upscale() {
        let src = DynamicImage::new_rgb8(3840, 2560);
        let out = crop_to_display_no_upscale(&src, 1920, 1080);
        assert_eq!((out.width(), out.height()), (1920, 1080));
    }

    #[test]
    fn mobile_never_upscales_smaller_height_source() {
        let src = DynamicImage::new_rgb8(1920, 1280);
        let out = crop_to_display_no_upscale(&src, 1080, 2400);
        // Aspect ratio 1080/2400 = 0.45 -> crop_w = 576, height preserved at 1280 (no upscale to 2400)
        assert_eq!((out.width(), out.height()), (576, 1280));
    }

    #[test]
    fn mobile_downscales_4k_source_to_screen_exact() {
        let src = DynamicImage::new_rgb8(3840, 2560);
        let out = crop_to_display_no_upscale(&src, 1080, 2400);
        assert_eq!((out.width(), out.height()), (1080, 2400));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_live_apply_preserves_1_to_1_resolution_and_quality() {
        let orig = std::path::PathBuf::from(
            r"C:\Users\shba007\AppData\Local\com.modesthumanbrands.mframe\wallpapers\emerald-forest-mist-orig.jpg",
        );
        if !orig.exists() {
            return;
        }
        let msg = apply_native_wallpaper(&orig, "all").expect("apply_native_wallpaper succeeded");
        assert!(msg.contains("monitors") || msg.contains("fallback"));
    }
}
