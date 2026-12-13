use std::path::{Path, PathBuf};

use image::codecs::png::{CompressionType, FilterType as PngFilterType, PngEncoder};
use image::imageops::FilterType;
use image::{ImageEncoder, ImageFormat};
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

/// Downloads an image from `url` (if not already cached) and prepares it at full
/// visual sharpness:
/// - Desktop: stores the original full-resolution JPEG/PNG bytes directly (zero
///   re-compression loss, instant) so Windows `DWPOS_FILL` renders natively at max sharpness.
/// - Mobile: smart-crops at QHD+ resolution with `Lanczos3` and stores fast lossless PNG.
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

    let safe_id: String = wallpaper_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let filename = if safe_id.is_empty() {
        "wallpaper".to_string()
    } else {
        safe_id
    };

    let is_mobile = cfg!(target_os = "android") || cfg!(target_os = "ios");

    // Fast path: reuse cached high-sharpness wallpaper immediately.
    let candidates: &[&str] = if is_mobile {
        &["-hq.png"]
    } else {
        &["-orig.png", "-orig.jpg", "-hq.png"]
    };
    for suffix in candidates {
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

    // Desktop fast path: preserve original full-resolution JPEG/PNG verbatim.
    if !is_mobile && let Ok(fmt) = image::guess_format(&bytes) {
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

    emit_progress(app, title, "Preparing crisp image...", 55);
    let out_path = cache_dir.join(format!("{filename}-hq.png"));
    let out_path_clone = out_path.clone();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let img = image::load_from_memory(&bytes)
            .map_err(|e| format!("Unsupported or corrupted image: {e}"))?;

        let final_img = if is_mobile {
            let (target_w, target_h) = target_dimensions();
            img.resize_to_fill(target_w, target_h, FilterType::Lanczos3)
                .into_rgb8()
        } else {
            // Keep full original resolution on desktop when converting (e.g. WebP -> PNG).
            img.into_rgb8()
        };

        // Fast lossless PNG: preserves every pixel with zero JPEG blurring or chroma loss.
        let file = std::fs::File::create(&out_path_clone)
            .map_err(|e| format!("Failed to create cached wallpaper: {e}"))?;
        let writer = std::io::BufWriter::new(file);
        let encoder =
            PngEncoder::new_with_quality(writer, CompressionType::Fast, PngFilterType::NoFilter);
        encoder
            .write_image(
                final_img.as_raw(),
                final_img.width(),
                final_img.height(),
                image::ExtendedColorType::Rgb8,
            )
            .map_err(|e| format!("Failed to encode wallpaper PNG: {e}"))?;
        Ok(())
    })
    .await
    .map_err(|e| format!("Image worker panicked: {e}"))??;

    emit_progress(app, title, "Ready to apply", 78);
    Ok(out_path)
}

fn target_dimensions() -> (u32, u32) {
    if cfg!(target_os = "android") || cfg!(target_os = "ios") {
        // High-DPI portrait target for modern mobile displays.
        (1440, 3120)
    } else {
        (3840, 2160)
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
    use jni::objects::{JObject, JValue};
    use jni::{jni_sig, jni_str, JavaVM};

    let path_str = path
        .to_str()
        .ok_or_else(|| "Wallpaper path is not valid UTF-8.".to_string())?;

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

        let j_path = env
            .new_string(path_str)
            .map_err(|e| JniMsg(format!("Failed to allocate JNI path string: {e}")))?;

        let bitmap = env
            .call_static_method(
                jni_str!("android/graphics/BitmapFactory"),
                jni_str!("decodeFile"),
                jni_sig!("(Ljava/lang/String;)Landroid/graphics/Bitmap;"),
                &[JValue::Object(&j_path)],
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

        // Always recycle bitmap to avoid leaking native graphics memory.
        let _ = env.call_method(&bitmap, jni_str!("recycle"), jni_sig!("()V"), &[]);
        // Leak wrapper so we don't drop the global Activity/Application context owned by ndk_context.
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
