use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use tauri::{AppHandle, Emitter};
use tokio::sync::RwLock;
use totp_rs::{Algorithm, Secret, TOTP};

use crate::models::{
    current_platform, now_ms, ActiveWallpaperState, AppSettings, AppSnapshot, DiscoveredPeer,
    PairRequest, PairResponse, PairedPeerRecord, PersistedState, StateResponse, SyncRequest,
    WallpaperProgress,
};
use crate::wallpaper;

pub const DEFAULT_PORT: u16 = 47831;
pub const SERVICE_TYPE: &str = "_mframe._tcp.local.";
pub const DEFAULT_REGISTRY_URL: &str = "/registries/curated.json";

#[derive(Clone)]
pub struct AppRuntime {
    pub inner: Arc<RwLock<RuntimeInner>>,
    pub http_client: reqwest::Client,
    pub state_file: PathBuf,
    pub cache_dir: PathBuf,
    pub app_handle: AppHandle,
    pub port: u16,
}

pub struct RuntimeInner {
    pub settings: AppSettings,
    pub paired_peers: Vec<PairedPeerRecord>,
    pub discovered: HashMap<String, DiscoveredPeer>,
    pub active_wallpaper: Option<ActiveWallpaperState>,
    pub totp_secret: Vec<u8>,
}

const TOTP_STEP_SECS: u64 = 30;

pub fn generate_totp_secret() -> Vec<u8> {
    Secret::generate_secret()
        .to_bytes()
        .unwrap_or_else(|_| uuid::Uuid::new_v4().as_bytes().to_vec())
}

fn build_totp(secret: &[u8]) -> TOTP {
    TOTP::new_unchecked(Algorithm::SHA1, 6, 1, TOTP_STEP_SECS, secret.to_vec())
}

pub fn current_totp_pin(secret: &[u8]) -> String {
    build_totp(secret)
        .generate_current()
        .unwrap_or_else(|_| "000000".to_string())
}

pub fn current_totp_ttl(secret: &[u8]) -> u64 {
    build_totp(secret).ttl().unwrap_or(TOTP_STEP_SECS)
}

pub fn verify_totp_pin(secret: &[u8], pin: &str) -> bool {
    let trimmed = pin.trim();
    if trimmed.len() != 6 || !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    build_totp(secret).check_current(trimmed).unwrap_or(false)
}

fn default_device_name() -> String {
    let host = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| format!("{} Device", current_platform()));
    host
}

pub fn load_persisted(state_file: &PathBuf) -> PersistedState {
    if let Ok(raw) = std::fs::read_to_string(state_file)
        && let Ok(parsed) = serde_json::from_str::<PersistedState>(&raw)
    {
        return parsed;
    }

    PersistedState {
        settings: AppSettings {
            device_id: uuid::Uuid::new_v4().to_string(),
            device_name: default_device_name(),
            registry_urls: vec![DEFAULT_REGISTRY_URL.to_string()],
            auto_apply: true,
            default_remote_target: "both".to_string(),
        },
        paired_peers: Vec::new(),
        active_wallpaper: None,
    }
}

impl AppRuntime {
    pub async fn persist(&self) {
        let payload = {
            let guard = self.inner.read().await;
            PersistedState {
                settings: guard.settings.clone(),
                paired_peers: guard.paired_peers.clone(),
                active_wallpaper: guard.active_wallpaper.clone(),
            }
        };
        if let Some(parent) = self.state_file.parent() {
            let _ = tokio::fs::create_dir_all(parent).await;
        }
        if let Ok(json) = serde_json::to_string_pretty(&payload) {
            let _ = tokio::fs::write(&self.state_file, json).await;
        }
    }

    pub async fn snapshot(&self) -> AppSnapshot {
        let guard = self.inner.read().await;
        let mut peer_map: HashMap<String, DiscoveredPeer> = HashMap::new();

        for p in &guard.paired_peers {
            peer_map.insert(
                p.device_id.clone(),
                DiscoveredPeer {
                    device_id: p.device_id.clone(),
                    name: p.name.clone(),
                    platform: p.platform.clone(),
                    host: p.host.clone(),
                    port: p.port,
                    paired: true,
                    online: false,
                    last_seen_ms: p.paired_at_ms,
                },
            );
        }

        for (id, d) in &guard.discovered {
            let is_paired = guard.paired_peers.iter().any(|p| &p.device_id == id);
            peer_map.insert(
                id.clone(),
                DiscoveredPeer {
                    paired: is_paired,
                    ..d.clone()
                },
            );
        }

        let mut peers: Vec<DiscoveredPeer> = peer_map.into_values().collect();
        peers.sort_by(|a, b| b.paired.cmp(&a.paired).then_with(|| b.online.cmp(&a.online)));

        AppSnapshot {
            settings: guard.settings.clone(),
            platform: current_platform().to_string(),
            port: self.port,
            pairing_pin: current_totp_pin(&guard.totp_secret),
            pairing_pin_ttl: current_totp_ttl(&guard.totp_secret),
            active_wallpaper: guard.active_wallpaper.clone(),
            peers,
        }
    }

    pub async fn emit_snapshot(&self) {
        let snap = self.snapshot().await;
        let _ = self.app_handle.emit("app-snapshot-updated", snap);
    }

    pub async fn broadcast_wallpaper(&self, state: ActiveWallpaperState) {
        let peers = { self.inner.read().await.paired_peers.clone() };

        // Fan out to all paired devices concurrently instead of sequentially.
        let mut tasks = Vec::with_capacity(peers.len());
        for peer in peers {
            let client = self.http_client.clone();
            let req_state = state.clone();
            tasks.push(tauri::async_runtime::spawn(async move {
                let url = format!("http://{}:{}/sync", peer.host, peer.port);
                let req = SyncRequest {
                    token: peer.token,
                    state: req_state,
                };
                let _ = client
                    .post(url)
                    .timeout(std::time::Duration::from_secs(4))
                    .json(&req)
                    .send()
                    .await;
            }));
        }

        for task in tasks {
            let _ = task.await;
        }
    }

    pub async fn reconcile_with_peers(&self) {
        let (peers, current_ts, auto_apply, default_target) = {
            let guard = self.inner.read().await;
            (
                guard.paired_peers.clone(),
                guard
                    .active_wallpaper
                    .as_ref()
                    .map(|w| w.timestamp)
                    .unwrap_or(0),
                guard.settings.auto_apply,
                guard.settings.default_remote_target.clone(),
            )
        };

        let mut newest: Option<ActiveWallpaperState> = None;

        for peer in peers {
            let url = format!("http://{}:{}/state", peer.host, peer.port);
            if let Ok(resp) = self
                .http_client
                .get(url)
                .timeout(std::time::Duration::from_secs(3))
                .header("x-peer-token", &peer.token)
                .send()
                .await
                && let Ok(parsed) = resp.json::<StateResponse>().await
                && parsed.ok
                && let Some(remote_state) = parsed.active_wallpaper
            {
                let base_ts = newest.as_ref().map(|w| w.timestamp).unwrap_or(current_ts);
                if remote_state.timestamp > base_ts {
                    newest = Some(remote_state);
                }
            }
        }

        if let Some(winner) = newest {
            {
                let mut guard = self.inner.write().await;
                guard.active_wallpaper = Some(winner.clone());
            }
            self.persist().await;
            let _ = self.app_handle.emit("wallpaper-synced", winner.clone());
            if auto_apply
                && let Ok(path) = wallpaper::download_and_prepare(
                    &self.http_client,
                    &winner.item.url,
                    &winner.item.id,
                    &self.cache_dir,
                    Some(&self.app_handle),
                    &winner.item.title,
                )
                .await
            {
                if let Some(target_ms) = winner.apply_at_ms {
                    let remaining = target_ms - now_ms();
                    if remaining > 0 {
                        let _ = self.app_handle.emit(
                            "wallpaper-progress",
                            WallpaperProgress {
                                title: winner.item.title.clone(),
                                stage: "Ready · syncing moment...".to_string(),
                                progress: 82,
                            },
                        );
                        tokio::time::sleep(std::time::Duration::from_millis(remaining as u64))
                            .await;
                    }
                }
                let _ = self.app_handle.emit(
                    "wallpaper-progress",
                    WallpaperProgress {
                        title: winner.item.title.clone(),
                        stage: "Applying synced wallpaper...".to_string(),
                        progress: 88,
                    },
                );
                let _ = wallpaper::apply_native_wallpaper(&path, &default_target);
                let _ = self.app_handle.emit(
                    "wallpaper-progress",
                    WallpaperProgress {
                        title: winner.item.title.clone(),
                        stage: "Synced wallpaper applied".to_string(),
                        progress: 100,
                    },
                );
            }
            self.emit_snapshot().await;
        }
    }
}

pub fn spawn_p2p_services(runtime: AppRuntime) {
    // 1. Start embedded Axum peer server
    let server_rt = runtime.clone();
    tauri::async_runtime::spawn(async move {
        let app = Router::new()
            .route("/health", get(handle_health))
            .route("/state", get(handle_state))
            .route("/pair", post(handle_pair))
            .route("/sync", post(handle_sync))
            .with_state(server_rt.clone());

        let addr = SocketAddr::from(([0, 0, 0, 0], server_rt.port));
        match tokio::net::TcpListener::bind(addr).await {
            Ok(listener) => {
                log::info!("P2P sync server listening on {addr}");
                let _ = axum::serve(
                    listener,
                    app.into_make_service_with_connect_info::<SocketAddr>(),
                )
                .await;
            }
            Err(e) => {
                log::error!("Failed to bind P2P server on {addr}: {e}");
            }
        }
    });

    // 2. Start mDNS advertiser & browser
    let mdns_rt = runtime.clone();
    std::thread::spawn(move || {
        let Ok(daemon) = ServiceDaemon::new() else {
            log::warn!("mDNS daemon could not start");
            return;
        };

        let (device_id, device_name) = tauri::async_runtime::block_on(async {
            let g = mdns_rt.inner.read().await;
            (g.settings.device_id.clone(), g.settings.device_name.clone())
        });

        let instance_name = format!("mframe-{}", &device_id[..8.min(device_id.len())]);
        let host_name = format!("{instance_name}.local.");
        let properties = [
            ("device_id", device_id.as_str()),
            ("name", device_name.as_str()),
            ("platform", current_platform()),
        ];

        if let Ok(info) = ServiceInfo::new(
            SERVICE_TYPE,
            &instance_name,
            &host_name,
            "",
            mdns_rt.port,
            &properties[..],
        ) {
            let _ = daemon.register(info.enable_addr_auto());
        }

        let Ok(receiver) = daemon.browse(SERVICE_TYPE) else {
            return;
        };

        while let Ok(event) = receiver.recv() {
            match event {
                ServiceEvent::ServiceResolved(info) => {
                    let remote_id = info
                        .get_property_val_str("device_id")
                        .unwrap_or_default()
                        .to_string();
                    if remote_id.is_empty() || remote_id == device_id {
                        continue;
                    }
                    let remote_name = info
                        .get_property_val_str("name")
                        .unwrap_or("Unknown Device")
                        .to_string();
                    let remote_platform = info
                        .get_property_val_str("platform")
                        .unwrap_or("unknown")
                        .to_string();
                    let Some(ip) = info.get_addresses_v4().into_iter().next() else {
                        continue;
                    };
                    let host = ip.to_string();
                    let port = info.get_port();

                    let rt_clone = mdns_rt.clone();
                    let rid = remote_id.clone();
                    let rhost = host.clone();
                    tauri::async_runtime::spawn(async move {
                        let should_reconcile = {
                            let mut guard = rt_clone.inner.write().await;
                            let is_paired = guard.paired_peers.iter().any(|p| p.device_id == rid);
                            if let Some(existing) =
                                guard.paired_peers.iter_mut().find(|p| p.device_id == rid)
                            {
                                existing.host = rhost.clone();
                                existing.port = port;
                                existing.name = remote_name.clone();
                            }
                            guard.discovered.insert(
                                rid.clone(),
                                DiscoveredPeer {
                                    device_id: rid,
                                    name: remote_name,
                                    platform: remote_platform,
                                    host: rhost,
                                    port,
                                    paired: is_paired,
                                    online: true,
                                    last_seen_ms: now_ms(),
                                },
                            );
                            is_paired
                        };
                        rt_clone.emit_snapshot().await;
                        if should_reconcile {
                            rt_clone.reconcile_with_peers().await;
                        }
                    });
                }
                ServiceEvent::ServiceRemoved(_, full_name) => {
                    let rt_clone = mdns_rt.clone();
                    tauri::async_runtime::spawn(async move {
                        let mut changed = false;
                        {
                            let mut guard = rt_clone.inner.write().await;
                            for peer in guard.discovered.values_mut() {
                                if full_name.contains(&peer.device_id[..8.min(peer.device_id.len())])
                                {
                                    peer.online = false;
                                    changed = true;
                                }
                            }
                        }
                        if changed {
                            rt_clone.emit_snapshot().await;
                        }
                    });
                }
                _ => {}
            }
        }
    });

    // 3. Initial reconnect sync check
    let sync_rt = runtime;
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        sync_rt.reconcile_with_peers().await;
    });
}

async fn handle_health() -> &'static str {
    "ok"
}

async fn handle_state(
    State(rt): State<AppRuntime>,
    headers: axum::http::HeaderMap,
) -> (StatusCode, Json<StateResponse>) {
    let token = headers
        .get("x-peer-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let guard = rt.inner.read().await;
    let authorized = guard.paired_peers.iter().any(|p| p.token == token);
    if !authorized {
        return (
            StatusCode::UNAUTHORIZED,
            Json(StateResponse {
                ok: false,
                active_wallpaper: None,
            }),
        );
    }
    (
        StatusCode::OK,
        Json(StateResponse {
            ok: true,
            active_wallpaper: guard.active_wallpaper.clone(),
        }),
    )
}

async fn handle_pair(
    State(rt): State<AppRuntime>,
    axum::extract::ConnectInfo(addr): axum::extract::ConnectInfo<SocketAddr>,
    Json(req): Json<PairRequest>,
) -> (StatusCode, Json<PairResponse>) {
    let (my_id, my_name, totp_secret) = {
        let g = rt.inner.read().await;
        (
            g.settings.device_id.clone(),
            g.settings.device_name.clone(),
            g.totp_secret.clone(),
        )
    };

    if !verify_totp_pin(&totp_secret, &req.pin) {
        return (
            StatusCode::FORBIDDEN,
            Json(PairResponse {
                ok: false,
                message: "Invalid or expired pairing code.".to_string(),
                token: None,
                device_id: my_id,
                name: my_name,
                platform: current_platform().to_string(),
            }),
        );
    }

    let token = uuid::Uuid::new_v4().to_string();
    {
        let mut guard = rt.inner.write().await;
        guard.paired_peers.retain(|p| p.device_id != req.device_id);
        guard.paired_peers.push(PairedPeerRecord {
            device_id: req.device_id.clone(),
            name: req.name.clone(),
            platform: req.platform.clone(),
            host: addr.ip().to_string(),
            port: req.port,
            token: token.clone(),
            paired_at_ms: now_ms(),
        });
        guard.totp_secret = generate_totp_secret();
    }
    rt.persist().await;
    rt.emit_snapshot().await;

    (
        StatusCode::OK,
        Json(PairResponse {
            ok: true,
            message: "Paired successfully.".to_string(),
            token: Some(token),
            device_id: my_id,
            name: my_name,
            platform: current_platform().to_string(),
        }),
    )
}

async fn handle_sync(
    State(rt): State<AppRuntime>,
    Json(req): Json<SyncRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    let (authorized, is_newer, auto_apply, default_target) = {
        let mut guard = rt.inner.write().await;
        let ok = guard.paired_peers.iter().any(|p| p.token == req.token);
        if !ok {
            (false, false, false, "both".to_string())
        } else {
            let current_ts = guard
                .active_wallpaper
                .as_ref()
                .map(|w| w.timestamp)
                .unwrap_or(0);
            let newer = req.state.timestamp > current_ts;
            if newer {
                guard.active_wallpaper = Some(req.state.clone());
            }
            (
                true,
                newer,
                guard.settings.auto_apply,
                guard.settings.default_remote_target.clone(),
            )
        }
    };

    if !authorized {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "ok": false, "error": "Unauthorized peer token" })),
        );
    }

    if is_newer {
        rt.persist().await;
        let _ = rt.app_handle.emit("wallpaper-synced", req.state.clone());
        if auto_apply {
            let http_client = rt.http_client.clone();
            let cache_dir = rt.cache_dir.clone();
            let app_handle = rt.app_handle.clone();
            let state = req.state;
            tauri::async_runtime::spawn(async move {
                if let Ok(path) = wallpaper::download_and_prepare(
                    &http_client,
                    &state.item.url,
                    &state.item.id,
                    &cache_dir,
                    Some(&app_handle),
                    &state.item.title,
                )
                .await
                {
                    if let Some(target_ms) = state.apply_at_ms {
                        let remaining = target_ms - now_ms();
                        if remaining > 0 {
                            let _ = app_handle.emit(
                                "wallpaper-progress",
                                WallpaperProgress {
                                    title: state.item.title.clone(),
                                    stage: "Ready · syncing moment...".to_string(),
                                    progress: 82,
                                },
                            );
                            tokio::time::sleep(std::time::Duration::from_millis(remaining as u64))
                                .await;
                        }
                    }
                    let _ = app_handle.emit(
                        "wallpaper-progress",
                        WallpaperProgress {
                            title: state.item.title.clone(),
                            stage: "Applying synced wallpaper...".to_string(),
                            progress: 88,
                        },
                    );
                    let _ = wallpaper::apply_native_wallpaper(&path, &default_target);
                    let _ = app_handle.emit(
                        "wallpaper-progress",
                        WallpaperProgress {
                            title: state.item.title.clone(),
                            stage: "Synced wallpaper applied".to_string(),
                            progress: 100,
                        },
                    );
                }
            });
        }
        rt.emit_snapshot().await;
    }

    (
        StatusCode::OK,
        Json(serde_json::json!({ "ok": true, "applied": is_newer })),
    )
}
