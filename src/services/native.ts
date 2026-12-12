import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { defu } from 'defu'
import { ofetch } from 'ofetch'
import type {
  ActiveWallpaperState,
  AppSnapshot,
  WallpaperItem,
  WallpaperProgress,
  WallpaperRegistry,
} from '@/types/app'

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

const BROWSER_SETTINGS_KEY = 'mframe-browser-settings'

function loadBrowserSnapshot(): AppSnapshot {
  const fallback: AppSnapshot = {
    settings: {
      deviceId: 'browser-preview-device',
      deviceName: 'Browser Preview',
      registryUrls: ['/registries/curated.json'],
      autoApply: true,
      defaultRemoteTarget: 'both',
    },
    platform: 'windows',
    port: 47831,
    pairingPin: '000000',
    pairingPinTtl: 30,
    activeWallpaper: null,
    peers: [],
  }

  if (typeof window === 'undefined') return fallback
  try {
    const raw = window.localStorage.getItem(BROWSER_SETTINGS_KEY)
    if (!raw) return fallback
    const saved = JSON.parse(raw) as Partial<AppSnapshot['settings']>
    const mergedSettings = defu(saved, fallback.settings)
    return {
      ...fallback,
      settings: {
        ...mergedSettings,
        registryUrls:
          Array.isArray(saved.registryUrls) && saved.registryUrls.length > 0
            ? saved.registryUrls
            : fallback.settings.registryUrls,
      },
    }
  } catch {
    return fallback
  }
}

export async function getAppSnapshot(): Promise<AppSnapshot> {
  if (!isTauriRuntime()) return loadBrowserSnapshot()
  return invoke<AppSnapshot>('get_app_snapshot')
}

export async function fetchRegistry(url: string): Promise<WallpaperRegistry> {
  const trimmed = url.trim() || '/registries/curated.json'
  if (trimmed.startsWith('/') || !isTauriRuntime()) {
    const data = await ofetch<unknown>(trimmed)
    if (
      typeof data !== 'object' ||
      data === null ||
      !('items' in data) ||
      !Array.isArray((data as { items: unknown }).items)
    ) {
      throw new Error(`Registry "${trimmed}" not found or missing valid "items" array.`)
    }
    return data as WallpaperRegistry
  }
  return invoke<WallpaperRegistry>('fetch_registry', { url: trimmed })
}

export async function applyWallpaper(
  item: WallpaperItem,
  target: string,
  syncToPeers: boolean,
): Promise<string> {
  if (!isTauriRuntime()) {
    return `Preview mode: selected "${item.title}" (${target}${syncToPeers ? ', sync enabled' : ''}). Run via Tauri to apply natively.`
  }
  return invoke<string>('apply_wallpaper', { item, target, syncToPeers })
}

export async function pairDevice(host: string, port: number, pin: string): Promise<AppSnapshot> {
  if (!isTauriRuntime()) {
    throw new Error('LAN pairing requires the native Tauri desktop/mobile runtime.')
  }
  return invoke<AppSnapshot>('pair_device', { host, port, pin })
}

export async function unpairDevice(deviceId: string): Promise<AppSnapshot> {
  if (!isTauriRuntime()) return loadBrowserSnapshot()
  return invoke<AppSnapshot>('unpair_device', { deviceId })
}

export async function updateSettings(payload: {
  deviceName: string
  registryUrls: string[]
  autoApply: boolean
  defaultRemoteTarget: string
}): Promise<AppSnapshot> {
  if (!isTauriRuntime()) {
    const current = loadBrowserSnapshot()
    const nextSettings = {
      ...current.settings,
      ...payload,
    }
    if (typeof window !== 'undefined') {
      window.localStorage.setItem(BROWSER_SETTINGS_KEY, JSON.stringify(nextSettings))
    }
    return {
      ...current,
      settings: nextSettings,
    }
  }
  return invoke<AppSnapshot>('update_settings', payload)
}

export async function regeneratePairingPin(): Promise<AppSnapshot> {
  if (!isTauriRuntime()) {
    const pin = String(Math.floor(Math.random() * 1_000_000)).padStart(6, '0')
    const ttl = 30 - (Math.floor(Date.now() / 1000) % 30)
    return { ...loadBrowserSnapshot(), pairingPin: pin, pairingPinTtl: ttl }
  }
  return invoke<AppSnapshot>('regenerate_pairing_pin')
}

export async function syncNow(): Promise<AppSnapshot> {
  if (!isTauriRuntime()) return loadBrowserSnapshot()
  return invoke<AppSnapshot>('sync_now')
}

export async function onSnapshotUpdated(
  handler: (snapshot: AppSnapshot) => void,
): Promise<UnlistenFn | null> {
  if (!isTauriRuntime()) return null
  return listen<AppSnapshot>('app-snapshot-updated', (event) => handler(event.payload))
}

export async function onWallpaperSynced(
  handler: (state: ActiveWallpaperState) => void,
): Promise<UnlistenFn | null> {
  if (!isTauriRuntime()) return null
  return listen<ActiveWallpaperState>('wallpaper-synced', (event) => handler(event.payload))
}

export async function onWallpaperProgress(
  handler: (progress: WallpaperProgress) => void,
): Promise<UnlistenFn | null> {
  if (!isTauriRuntime()) return null
  return listen<WallpaperProgress>('wallpaper-progress', (event) => handler(event.payload))
}