import { ref, onMounted } from 'vue'
import { useLocalStorage } from '@vueuse/core'
import { check, type Update } from '@tauri-apps/plugin-updater'
import { relaunch } from '@tauri-apps/plugin-process'
import { isTauriRuntime } from '@/services/native'
import { useWallpaperStore } from '@/stores/wallpaper'

const PENDING_UPDATE_KEY = 'mframe-pending-update-version'

export interface UseAppUpdaterOptions {
  checkOnStartup?: boolean
}

export function useAppUpdater(options: UseAppUpdaterOptions = { checkOnStartup: true }) {
  const store = useWallpaperStore()
  const pendingVersion = useLocalStorage<string | null>(PENDING_UPDATE_KEY, null)

  const isChecking = ref(false)
  const isDownloading = ref(false)
  const isReadyToInstall = ref(false)
  const isApplying = ref(false)
  const showToast = ref(false)
  const progress = ref(0)
  const error = ref<string | null>(null)
  const pendingUpdate = ref<Update | null>(null)
  const version = ref<string | null>(null)

  const isDesktopNative = () =>
    isTauriRuntime() &&
    (store.platform === 'windows' || store.platform === 'macos' || store.platform === 'linux')

  const applyUpdate = async () => {
    if (!pendingUpdate.value || isApplying.value) return
    isApplying.value = true
    error.value = null

    try {
      await pendingUpdate.value.install()
      pendingVersion.value = null
      await relaunch()
    } catch (err) {
      error.value = err instanceof Error ? err.message : String(err)
      isApplying.value = false
    }
  }

  const dismissToast = () => {
    // Keep pendingVersion stored so the next startup applies it automatically.
    showToast.value = false
  }

  const checkAndAutoDownload = async () => {
    if (!isDesktopNative() || isChecking.value || isDownloading.value) return
    isChecking.value = true
    error.value = null

    try {
      const update = await check()

      if (!update?.available) {
        pendingUpdate.value = null
        pendingVersion.value = null
        isReadyToInstall.value = false
        showToast.value = false
        return
      }

      pendingUpdate.value = update
      version.value = update.version

      // If the user ignored this update on a previous session, apply it before continuing.
      if (pendingVersion.value === update.version) {
        isApplying.value = true
        await update.downloadAndInstall()
        pendingVersion.value = null
        await relaunch()
        return
      }

      // Otherwise silently download in the background, then prompt with Apply button.
      isDownloading.value = true
      progress.value = 0

      let downloaded = 0
      let contentLength = 0

      await update.download((event) => {
        switch (event.event) {
          case 'Started':
            contentLength = event.data.contentLength ?? 0
            break
          case 'Progress':
            downloaded += event.data.chunkLength
            if (contentLength > 0) {
              progress.value = Math.round((downloaded / contentLength) * 100)
            }
            break
          case 'Finished':
            progress.value = 100
            break
        }
      })

      pendingVersion.value = update.version
      isReadyToInstall.value = true
      showToast.value = true
    } catch (err) {
      error.value = err instanceof Error ? err.message : String(err)
    } finally {
      isChecking.value = false
      isDownloading.value = false
    }
  }

  if (options.checkOnStartup) {
    onMounted(() => {
      void checkAndAutoDownload()
    })
  }

  return {
    isChecking,
    isDownloading,
    isReadyToInstall,
    isApplying,
    showToast,
    progress,
    error,
    version,
    checkAndAutoDownload,
    applyUpdate,
    dismissToast,
  }
}