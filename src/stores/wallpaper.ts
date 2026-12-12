import { ref, computed } from 'vue'
import { defineStore } from 'pinia'
import { useIntervalFn, useTimeoutFn } from '@vueuse/core'
import type {
  ActiveWallpaperState,
  AppSnapshot,
  RegistryStatus,
  WallpaperItem,
  WallpaperProgress,
} from '@/types/app'
import * as native from '@/services/native'

export const DEFAULT_REGISTRY_URL = '/registries/curated.json'

export const useWallpaperStore = defineStore('wallpaper', () => {
  const snapshot = ref<AppSnapshot | null>(null)
  const items = ref<WallpaperItem[]>([])
  const registryStatuses = ref<RegistryStatus[]>([])
  const loadingRegistry = ref(false)
  const registryError = ref<string | null>(null)
  const applying = ref(false)
  const toastMessage = ref<string | null>(null)
  const toastType = ref<'ok' | 'error'>('ok')
  const syncToast = ref<ActiveWallpaperState | null>(null)
  const pinToast = ref<{ pin: string; ttl: number } | null>(null)
  const progressToast = ref<WallpaperProgress | null>(null)
  const { start: startProgressClearTimer, stop: stopProgressClearTimer } = useTimeoutFn(
    () => {
      progressToast.value = null
    },
    1100,
    { immediate: false },
  )
  const { start: startToastTimer, stop: stopToastTimer } = useTimeoutFn(
    () => {
      toastMessage.value = null
    },
    3400,
    { immediate: false },
  )
  const { start: startSyncToastTimer, stop: stopSyncToastTimer } = useTimeoutFn(
    () => {
      syncToast.value = null
    },
    4200,
    { immediate: false },
  )
  const { pause: pausePinCountdown, resume: resumePinCountdown } = useIntervalFn(
    () => {
      if (!pinToast.value) {
        pausePinCountdown()
        return
      }
      if (pinToast.value.ttl <= 1) {
        pinToast.value = null
        pausePinCountdown()
      } else {
        pinToast.value = { ...pinToast.value, ttl: pinToast.value.ttl - 1 }
      }
    },
    1000,
    { immediate: false },
  )

  const activeWallpaper = computed(() => snapshot.value?.activeWallpaper ?? null)
  const platform = computed(() => snapshot.value?.platform ?? 'windows')
  const registryUrls = computed(
    () => snapshot.value?.settings.registryUrls ?? [DEFAULT_REGISTRY_URL],
  )
  const pairedCount = computed(() => snapshot.value?.peers.filter((p) => p.paired).length ?? 0)
  const onlineCount = computed(() => snapshot.value?.peers.filter((p) => p.online).length ?? 0)

  function showToast(message: string, type: 'ok' | 'error' = 'ok') {
    toastMessage.value = message
    toastType.value = type
    stopToastTimer()
    startToastTimer()
  }

  let listenersReady = false
  let lastNotifiedSyncTs = 0

  function showSyncToast(state: ActiveWallpaperState) {
    if (state.timestamp <= lastNotifiedSyncTs) return
    lastNotifiedSyncTs = state.timestamp
    syncToast.value = state
    stopSyncToastTimer()
    startSyncToastTimer()
  }

  function dismissSyncToast() {
    stopSyncToastTimer()
    syncToast.value = null
  }

  function showPinToast(pin: string, ttl: number) {
    pinToast.value = { pin, ttl: Math.max(1, ttl) }
    pausePinCountdown()
    resumePinCountdown()
  }

  function dismissPinToast() {
    pausePinCountdown()
    pinToast.value = null
  }

  function updateProgressToast(progress: WallpaperProgress) {
    progressToast.value = progress
    stopProgressClearTimer()
    if (progress.progress >= 100) {
      startProgressClearTimer()
    }
  }

  function findById(id: string): WallpaperItem | undefined {
    return items.value.find((entry) => entry.id === id)
  }

  async function loadRegistries(urlsOverride?: string[]) {
    loadingRegistry.value = true
    registryError.value = null

    const targetUrls = (urlsOverride ?? registryUrls.value)
      .map((u) => u.trim())
      .filter((u) => u.length > 0)

    const merged: WallpaperItem[] = []
    const seen = new Set<string>()
    const statuses: RegistryStatus[] = []
    let firstError: string | null = null

    for (const url of targetUrls) {
      try {
        const reg = await native.fetchRegistry(url)
        let addedCount = 0
        for (const item of reg.items) {
          const dedupeKey = `${item.id}::${item.url}`
          if (!seen.has(dedupeKey)) {
            seen.add(dedupeKey)
            merged.push(item)
            addedCount++
          }
        }
        statuses.push({
          url,
          name: reg.name || url,
          count: addedCount,
          error: null,
        })
      } catch (error) {
        const message = error instanceof Error ? error.message : 'Unable to load registry.'
        statuses.push({
          url,
          name: url,
          count: 0,
          error: message,
        })
        if (!firstError) firstError = `${url}: ${message}`
      }
    }

    items.value = merged
    registryStatuses.value = statuses
    registryError.value = firstError
    if (firstError) {
      showToast(firstError, 'error')
    }

    loadingRegistry.value = false
  }

  async function init() {
    if (!listenersReady) {
      listenersReady = true
      await native.onSnapshotUpdated((next) => {
        const prevTs = snapshot.value?.activeWallpaper?.timestamp ?? 0
        snapshot.value = next
        const incoming = next.activeWallpaper
        if (
          incoming &&
          incoming.sourceDeviceId !== next.settings.deviceId &&
          incoming.timestamp > prevTs
        ) {
          showSyncToast(incoming)
        }
      })
      await native.onWallpaperSynced((state) => {
        showSyncToast(state)
      })
      await native.onWallpaperProgress((progress) => {
        updateProgressToast(progress)
      })
    }

    snapshot.value = await native.getAppSnapshot()
    if (snapshot.value?.activeWallpaper) {
      lastNotifiedSyncTs = Math.max(lastNotifiedSyncTs, snapshot.value.activeWallpaper.timestamp)
    }
    await loadRegistries()
  }

  async function applyItem(item: WallpaperItem, target: string, syncToPeers: boolean) {
    applying.value = true
    try {
      const message = await native.applyWallpaper(item, target, syncToPeers)
      snapshot.value = await native.getAppSnapshot()
      if (!native.isTauriRuntime() && snapshot.value) {
        snapshot.value.activeWallpaper = {
          item,
          timestamp: Date.now(),
          sourceDeviceId: snapshot.value.settings.deviceId,
          sourceDeviceName: snapshot.value.settings.deviceName,
          target,
        }
      }
      if (!progressToast.value) {
        showToast(message, 'ok')
      }
    } catch (error) {
      progressToast.value = null
      const message = error instanceof Error ? error.message : 'Failed to apply wallpaper.'
      showToast(message, 'error')
    } finally {
      applying.value = false
    }
  }

  async function saveSettings(
    payload: {
      deviceName: string
      registryUrls: string[]
      autoApply: boolean
      defaultRemoteTarget: string
    },
    options?: { silent?: boolean },
  ) {
    try {
      const cleaned = payload.registryUrls.map((u) => u.trim()).filter((u) => u.length > 0)
      const prevUrls = JSON.stringify(registryUrls.value)
      snapshot.value = await native.updateSettings({
        ...payload,
        registryUrls: cleaned,
      })
      if (!options?.silent) {
        showToast('Settings saved')
      }
      if (JSON.stringify(cleaned) !== prevUrls) {
        await loadRegistries(cleaned)
      }
    } catch (error) {
      showToast(error instanceof Error ? error.message : 'Failed to save settings', 'error')
    }
  }

  async function pair(host: string, port: number, pin: string) {
    try {
      snapshot.value = await native.pairDevice(host, port, pin)
      showToast('Device paired successfully')
    } catch (error) {
      showToast(error instanceof Error ? error.message : 'Pairing failed', 'error')
    }
  }

  async function unpair(deviceId: string) {
    try {
      snapshot.value = await native.unpairDevice(deviceId)
      showToast('Device removed')
    } catch (error) {
      showToast(error instanceof Error ? error.message : 'Failed to unpair device', 'error')
    }
  }

  async function revealPin() {
    const snap = await native.getAppSnapshot()
    snapshot.value = snap
    showPinToast(snap.pairingPin, snap.pairingPinTtl || 30)
  }

  async function rotatePin() {
    const snap = await native.regeneratePairingPin()
    snapshot.value = snap
    showPinToast(snap.pairingPin, snap.pairingPinTtl || 30)
  }

  async function triggerSync() {
    snapshot.value = await native.syncNow()
    showToast('Checked paired devices for updates')
  }

  return {
    snapshot,
    items,
    registryUrls,
    registryStatuses,
    loadingRegistry,
    registryError,
    applying,
    toastMessage,
    toastType,
    syncToast,
    pinToast,
    progressToast,
    activeWallpaper,
    platform,
    pairedCount,
    onlineCount,
    findById,
    loadRegistries,
    init,
    applyItem,
    saveSettings,
    pair,
    unpair,
    revealPin,
    rotatePin,
    triggerSync,
    showToast,
    showSyncToast,
    dismissSyncToast,
    showPinToast,
    dismissPinToast,
  }
})