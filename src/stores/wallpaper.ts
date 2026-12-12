import { ref, computed } from 'vue'
import { defineStore } from 'pinia'
import { useTimeoutFn } from '@vueuse/core'
import type { AppSnapshot, RegistryStatus, WallpaperItem } from '@/types/app'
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
  const { start: startToastTimer, stop: stopToastTimer } = useTimeoutFn(
    () => {
      toastMessage.value = null
    },
    3400,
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
    snapshot.value = await native.getAppSnapshot()
    await loadRegistries()

    await native.onSnapshotUpdated((next) => {
      snapshot.value = next
    })
    await native.onWallpaperSynced((state) => {
      showToast(`Synced "${state.item.title}" from ${state.sourceDeviceName}`)
    })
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
      showToast(message, 'ok')
    } catch (error) {
      const message = error instanceof Error ? error.message : 'Failed to apply wallpaper.'
      showToast(message, 'error')
    } finally {
      applying.value = false
    }
  }

  async function saveSettings(payload: {
    deviceName: string
    registryUrls: string[]
    autoApply: boolean
    defaultRemoteTarget: string
  }) {
    try {
      const cleaned = payload.registryUrls.map((u) => u.trim()).filter((u) => u.length > 0)
      const prevUrls = JSON.stringify(registryUrls.value)
      snapshot.value = await native.updateSettings({
        ...payload,
        registryUrls: cleaned,
      })
      showToast('Settings saved')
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

  async function rotatePin() {
    snapshot.value = await native.regeneratePairingPin()
    showToast('Generated new pairing PIN')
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
    rotatePin,
    triggerSync,
    showToast,
  }
})