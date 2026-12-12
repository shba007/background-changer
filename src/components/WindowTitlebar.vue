<script setup lang="ts">
import { computed, onMounted, ref, watchEffect } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { onKeyStroke } from '@vueuse/core'
import { isTauriRuntime } from '@/services/native'
import { useWallpaperStore } from '@/stores/wallpaper'

const store = useWallpaperStore()
const isFullscreen = ref(false)

const isDesktopTauri = computed(
  () =>
    isTauriRuntime() &&
    (store.platform === 'windows' || store.platform === 'macos' || store.platform === 'linux'),
)

const isVisible = computed(() => isDesktopTauri.value && !isFullscreen.value)

watchEffect(() => {
  if (typeof document === 'undefined') return
  document.documentElement.classList.toggle('has-titlebar', isVisible.value)
})

async function syncFullscreenState() {
  if (!isDesktopTauri.value) return
  try {
    isFullscreen.value = await getCurrentWindow().isFullscreen()
  } catch {
    isFullscreen.value = false
  }
}

async function toggleFullscreen() {
  if (!isDesktopTauri.value) return
  const next = !isFullscreen.value
  await getCurrentWindow().setFullscreen(next)
  isFullscreen.value = next
}

async function closeWindow() {
  if (!isDesktopTauri.value) return
  await getCurrentWindow().close()
}

onKeyStroke('Escape', () => {
  if (isFullscreen.value) {
    void toggleFullscreen()
  }
})

onKeyStroke('F11', (event) => {
  if (!isDesktopTauri.value) return
  event.preventDefault()
  void toggleFullscreen()
})

onMounted(() => {
  void syncFullscreenState()
})
</script>

<template>
  <div
    v-if="isVisible"
    data-tauri-drag-region
    class="fixed inset-x-0 top-0 z-40 flex h-9 select-none items-center justify-between border-b border-border-subtle bg-canvas px-3"
    @dblclick="toggleFullscreen"
  >
    <img
      src="/logo.svg"
      alt="MFrame"
      class="pointer-events-none h-4.5 w-4.5 shrink-0 rounded-[5px] border border-border-subtle bg-white"
    />

    <div class="flex items-center gap-1.5">
      <button
        type="button"
        aria-label="Enter fullscreen"
        title="Fullscreen (F11 / Esc to exit)"
        class="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full border border-border-subtle bg-surface text-text-primary transition-colors hover:border-accent hover:bg-canvas-deep"
        @click.stop="toggleFullscreen"
      >
        <svg
          xmlns="http://www.w3.org/2000/svg"
          class="h-3 w-3"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M15 3h6v6" />
          <path d="M9 21H3v-6" />
          <path d="m21 3-7 7" />
          <path d="m3 21 7-7" />
        </svg>
      </button>

      <button
        type="button"
        aria-label="Close window"
        title="Close"
        class="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full border border-border-subtle bg-surface text-text-primary transition-colors hover:border-danger hover:bg-danger hover:text-white"
        @click.stop="closeWindow"
      >
        <svg
          xmlns="http://www.w3.org/2000/svg"
          class="h-3 w-3"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2.2"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M18 6 6 18" />
          <path d="m6 6 12 12" />
        </svg>
      </button>
    </div>
  </div>
</template>