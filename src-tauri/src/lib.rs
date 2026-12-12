mod models;
mod p2p;
mod wallpaper;

use std::sync::Arc;

use tauri::{Manager, State};
use tokio::sync::RwLock;

use models::{
    current_platform, now_ms, ActiveWallpaperState, AppSnapshot, PairRequest, PairResponse,
    PairedPeerRecord, WallpaperItem, WallpaperProgress, WallpaperRegistry,
};
use tauri::Emitter;
use p2p::{
    generate_totp_secret, load_persisted, spawn_p2p_services, AppRuntime, RuntimeInner,
    DEFAULT_PORT,
};

#[tauri::command]
async fn get_app_snapshot(rt: State<'_, AppRuntime>) -> Result<AppSnapshot, String> {
    Ok(rt.snapshot().await)
}

#[tauri::command]
async fn fetch_registry(rt: State<'_, AppRuntime>, url: String) -> Result<WallpaperRegistry, String> {
    let registry = rt
        .http_client
        .get(&url)
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await
        .map_err(|e| format!("Failed to fetch registry: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Registry endpoint returned error: {e}"))?
        .json::<WallpaperRegistry>()
        .await
        .map_err(|e| format!("Invalid registry JSON schema: {e}"))?;

    Ok(registry)
}

#[tauri::command]
async fn apply_wallpaper(
    rt: State<'_, AppRuntime>,
    item: WallpaperItem,
    target: String,
    sync_to_peers: bool,
) -> Result<String, String> {
    let (device_id, device_name, has_peers) = {
        let g = rt.inner.read().await;
        (
            g.settings.device_id.clone(),
            g.settings.device_name.clone(),
            !g.paired_peers.is_empty(),
        )
    };

    let now = now_ms();
    // When syncing to paired peers, coordinate a shared moment so all screens flip together.
    let apply_at_ms = if sync_to_peers && has_peers {
        Some(now + 1800)
    } else {
        None
    };

    let active = ActiveWallpaperState {
        item: item.clone(),
        timestamp: now,
        apply_at_ms,
        source_device_id: device_id,
        source_device_name: device_name,
        target: target.clone(),
    };

    {
        let mut guard = rt.inner.write().await;
        guard.active_wallpaper = Some(active.clone());
    }

    // Start syncing to paired peers immediately in parallel with local download & apply.
    if sync_to_peers {
        let rt_broadcast = rt.inner().clone();
        let active_broadcast = active.clone();
        tauri::async_runtime::spawn(async move {
            rt_broadcast.broadcast_wallpaper(active_broadcast).await;
        });
    }

    // Persist state and notify UI without waiting for image download/apply.
    let rt_persist = rt.inner().clone();
    tauri::async_runtime::spawn(async move {
        rt_persist.persist().await;
        rt_persist.emit_snapshot().await;
    });

    let title = item.title.clone();
    let prepared = wallpaper::download_and_prepare(
        &rt.http_client,
        &item.url,
        &item.id,
        &rt.cache_dir,
        Some(&rt.app_handle),
        &title,
    )
    .await?;

    if let Some(target_ms) = apply_at_ms {
        let remaining = target_ms - now_ms();
        if remaining > 0 {
            let _ = rt.app_handle.emit(
                "wallpaper-progress",
                WallpaperProgress {
                    title: title.clone(),
                    stage: "Ready · syncing moment...".to_string(),
                    progress: 82,
                },
            );
            tokio::time::sleep(std::time::Duration::from_millis(remaining as u64)).await;
        }
    }

    let _ = rt.app_handle.emit(
        "wallpaper-progress",
        WallpaperProgress {
            title: title.clone(),
            stage: "Applying wallpaper...".to_string(),
            progress: 88,
        },
    );
    let target_clone = target.clone();
    let status_msg =
        tokio::task::spawn_blocking(move || wallpaper::apply_native_wallpaper(&prepared, &target_clone))
            .await
            .map_err(|e| format!("Wallpaper worker panicked: {e}"))??;
    let _ = rt.app_handle.emit(
        "wallpaper-progress",
        WallpaperProgress {
            title,
            stage: if sync_to_peers {
                "Applied & synced".to_string()
            } else {
                "Wallpaper updated".to_string()
            },
            progress: 100,
        },
    );

    Ok(status_msg)
}

#[tauri::command]
async fn pair_device(
    rt: State<'_, AppRuntime>,
    host: String,
    port: u16,
    pin: String,
) -> Result<AppSnapshot, String> {
    let (device_id, device_name, my_port) = {
        let g = rt.inner.read().await;
        (
            g.settings.device_id.clone(),
            g.settings.device_name.clone(),
            rt.port,
        )
    };

    let req = PairRequest {
        pin: pin.trim().to_string(),
        device_id,
        name: device_name,
        platform: current_platform().to_string(),
        port: my_port,
    };

    let url = format!("http://{}:{}/pair", host.trim(), port);
    let resp = rt
        .http_client
        .post(&url)
        .timeout(std::time::Duration::from_secs(6))
        .json(&req)
        .send()
        .await
        .map_err(|e| format!("Could not reach peer at {host}:{port}: {e}"))?
        .json::<PairResponse>()
        .await
        .map_err(|e| format!("Invalid pairing response: {e}"))?;

    if !resp.ok {
        return Err(resp.message);
    }

    let token = resp
        .token
        .ok_or_else(|| "Peer accepted pairing without returning a token.".to_string())?;

    {
        let mut guard = rt.inner.write().await;
        guard.paired_peers.retain(|p| p.device_id != resp.device_id);
        guard.paired_peers.push(PairedPeerRecord {
            device_id: resp.device_id,
            name: resp.name,
            platform: resp.platform,
            host: host.trim().to_string(),
            port,
            token,
            paired_at_ms: now_ms(),
        });
    }
    rt.persist().await;
    rt.reconcile_with_peers().await;

    Ok(rt.snapshot().await)
}

#[tauri::command]
async fn unpair_device(rt: State<'_, AppRuntime>, device_id: String) -> Result<AppSnapshot, String> {
    {
        let mut guard = rt.inner.write().await;
        guard.paired_peers.retain(|p| p.device_id != device_id);
    }
    rt.persist().await;
    rt.emit_snapshot().await;
    Ok(rt.snapshot().await)
}

#[tauri::command]
async fn update_settings(
    rt: State<'_, AppRuntime>,
    device_name: String,
    registry_urls: Vec<String>,
    auto_apply: bool,
    default_remote_target: String,
) -> Result<AppSnapshot, String> {
    let cleaned_urls: Vec<String> = registry_urls
        .into_iter()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .collect();

    {
        let mut guard = rt.inner.write().await;
        guard.settings.device_name = device_name.trim().to_string();
        guard.settings.registry_urls = cleaned_urls;
        guard.settings.auto_apply = auto_apply;
        guard.settings.default_remote_target = default_remote_target;
    }
    rt.persist().await;
    rt.emit_snapshot().await;
    Ok(rt.snapshot().await)
}

#[tauri::command]
async fn regenerate_pairing_pin(rt: State<'_, AppRuntime>) -> Result<AppSnapshot, String> {
    {
        let mut guard = rt.inner.write().await;
        guard.totp_secret = generate_totp_secret();
    }
    rt.emit_snapshot().await;
    Ok(rt.snapshot().await)
}

#[tauri::command]
async fn sync_now(rt: State<'_, AppRuntime>) -> Result<AppSnapshot, String> {
    rt.reconcile_with_peers().await;
    Ok(rt.snapshot().await)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg_attr(mobile, allow(unused_mut))]
    let mut builder = tauri::Builder::default();

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    }

    builder
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let app_data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("mframe"));
            let cache_dir = app
                .path()
                .app_cache_dir()
                .unwrap_or_else(|_| app_data_dir.join("cache"))
                .join("wallpapers");
            let state_file = app_data_dir.join("state.json");
            let persisted = load_persisted(&state_file);

            let http_client = reqwest::Client::builder()
                .user_agent("MFrame")
                .build()
                .unwrap_or_default();

            let runtime = AppRuntime {
                inner: Arc::new(RwLock::new(RuntimeInner {
                    settings: persisted.settings,
                    paired_peers: persisted.paired_peers,
                    discovered: std::collections::HashMap::new(),
                    active_wallpaper: persisted.active_wallpaper,
                    totp_secret: generate_totp_secret(),
                })),
                http_client,
                state_file,
                cache_dir,
                app_handle: app.handle().clone(),
                port: DEFAULT_PORT,
            };

            spawn_p2p_services(runtime.clone());
            app.manage(runtime);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_app_snapshot,
            fetch_registry,
            apply_wallpaper,
            pair_device,
            unpair_device,
            update_settings,
            regenerate_pairing_pin,
            sync_now,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
