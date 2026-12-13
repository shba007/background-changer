<script setup lang="ts">
import { onMounted } from 'vue'
import { RouterView, useRoute, useRouter } from 'vue-router'
import { useClipboard } from '@vueuse/core'
import BottomDock from '@/components/BottomDock.vue'
import WindowTitlebar from '@/components/WindowTitlebar.vue'
import { useWallpaperStore } from '@/stores/wallpaper'
import { initThemeMode } from '@/composables/useThemeMode'
import { useAppUpdater } from '@/composables/useAppUpdater'

const route = useRoute()
const router = useRouter()
const store = useWallpaperStore()
const updater = useAppUpdater({ checkOnStartup: true })
const { copy, isSupported: clipboardSupported } = useClipboard({ legacy: true })

initThemeMode()

onMounted(() => {
  void store.init()
})

function openSyncedWallpaper() {
  const synced = store.syncToast
  if (!synced) return
  store.dismissSyncToast()
  if (store.findById(synced.item.id)) {
    void router.push({ name: 'preview', params: { id: synced.item.id } })
  }
}

async function copyPinToast() {
  const active = store.pinToast
  if (!active) return
  if (clipboardSupported.value) {
    await copy(active.pin)
  }
  store.dismissPinToast()
  store.showToast(`Copied pairing code`)
}

function formatPin(pin: string) {
  return pin.length === 6 ? `${pin.slice(0, 3)} ${pin.slice(3)}` : pin
}
</script>

<template>
  <div class="min-h-screen bg-canvas text-text-primary transition-colors">
    <WindowTitlebar />
    <RouterView v-slot="{ Component, route: currentRoute }">
      <Transition name="page" mode="out-in">
        <component :is="Component" :key="currentRoute.fullPath" />
      </Transition>
    </RouterView>
    <Transition
      enter-active-class="transition duration-250 ease-[cubic-bezier(0.22,1,0.36,1)]"
      enter-from-class="translate-y-4 opacity-0"
      enter-to-class="translate-y-0 opacity-100"
      leave-active-class="transition duration-180 ease-in"
      leave-from-class="translate-y-0 opacity-100"
      leave-to-class="translate-y-4 opacity-0"
    >
      <BottomDock v-if="route.name !== 'preview'" />
    </Transition>

    <!-- Dynamic Island background progress toast (hidden on Preview; shown inline in Apply button) -->
    <Transition
      enter-active-class="transition duration-300 ease-[cubic-bezier(0.22,1,0.36,1)]"
      enter-from-class="scale-75 -translate-y-4 opacity-0"
      enter-to-class="scale-100 translate-y-0 opacity-100"
      leave-active-class="transition duration-200 ease-in"
      leave-from-class="scale-100 translate-y-0 opacity-100"
      leave-to-class="scale-75 -translate-y-4 opacity-0"
    >
      <div
        v-if="store.progressToast && route.name !== 'preview'"
        role="status"
        class="fixed left-1/2 z-50 flex w-fit max-w-[min(22rem,calc(100vw-2rem))] -translate-x-1/2 items-center gap-3 rounded-full border border-white/12 bg-[#0d0d0f] py-1.5 pr-4 pl-1.5 text-white shadow-[0_10px_30px_rgba(0,0,0,0.4)]"
        :style="{ top: 'calc(env(safe-area-inset-top, 0px) + var(--mf-titlebar-h) + 0.65rem)' }"
      >
        <div class="relative flex h-9 w-9 shrink-0 items-center justify-center">
          <svg class="h-9 w-9 -rotate-90" viewBox="0 0 36 36" aria-hidden="true">
            <circle
              cx="18"
              cy="18"
              r="14.5"
              fill="none"
              stroke="rgba(255,255,255,0.16)"
              stroke-width="3"
            />
            <circle
              cx="18"
              cy="18"
              r="14.5"
              fill="none"
              stroke="#3b82f6"
              stroke-width="3"
              stroke-linecap="round"
              :stroke-dasharray="91.1"
              :stroke-dashoffset="
                91.1 * (1 - Math.min(100, Math.max(0, store.progressToast.progress)) / 100)
              "
              class="transition-[stroke-dashoffset] duration-300 ease-out"
            />
          </svg>
          <span class="absolute font-mono text-[9px] font-semibold text-white">
            {{ store.progressToast.progress }}
          </span>
        </div>

        <div class="min-w-0">
          <p class="truncate font-display text-xs font-semibold leading-tight text-white">
            {{ store.progressToast.title }}
          </p>
          <p class="mt-0.5 truncate text-[10px] font-medium text-white/60">
            {{ store.progressToast.stage }}
          </p>
        </div>
      </div>
    </Transition>

    <!-- Dynamic Island auto-update ready toast -->
    <Transition
      enter-active-class="transition duration-300 ease-[cubic-bezier(0.22,1,0.36,1)]"
      enter-from-class="scale-75 -translate-y-4 opacity-0"
      enter-to-class="scale-100 translate-y-0 opacity-100"
      leave-active-class="transition duration-200 ease-in"
      leave-from-class="scale-100 translate-y-0 opacity-100"
      leave-to-class="scale-75 -translate-y-4 opacity-0"
    >
      <div
        v-if="
          updater.showToast.value &&
          updater.isReadyToInstall.value &&
          !(store.progressToast && route.name !== 'preview') &&
          !store.syncToast &&
          !store.pinToast
        "
        role="status"
        class="fixed left-1/2 z-50 flex w-fit max-w-[min(22rem,calc(100vw-2rem))] -translate-x-1/2 items-center gap-3 rounded-full border border-white/12 bg-[#0d0d0f] py-1.5 pr-1.5 pl-4 text-white shadow-[0_10px_30px_rgba(0,0,0,0.4)]"
        :style="{ top: 'calc(env(safe-area-inset-top, 0px) + var(--mf-titlebar-h) + 0.65rem)' }"
      >
        <div class="min-w-0">
          <p class="truncate font-display text-xs font-semibold leading-tight text-white">
            Update ready
          </p>
          <p class="mt-0.5 truncate text-[10px] font-medium text-white/60">
            v{{ updater.version.value }} downloaded
          </p>
        </div>

        <button
          type="button"
          class="shrink-0 cursor-pointer rounded-full px-2 py-1 text-[11px] font-medium text-white/60 transition-colors hover:text-white"
          @click="updater.dismissToast()"
        >
          Later
        </button>

        <button
          type="button"
          :disabled="updater.isApplying.value"
          class="shrink-0 cursor-pointer rounded-full bg-brand-blue px-3.5 py-1.5 text-xs font-semibold text-white transition-opacity hover:opacity-90 disabled:opacity-60"
          @click="updater.applyUpdate()"
        >
          {{ updater.isApplying.value ? 'Applying...' : 'Apply' }}
        </button>
      </div>
    </Transition>

    <!-- Dynamic Island toast when wallpaper updates from another device -->
    <Transition
      enter-active-class="transition duration-300 ease-[cubic-bezier(0.22,1,0.36,1)]"
      enter-from-class="scale-75 -translate-y-4 opacity-0"
      enter-to-class="scale-100 translate-y-0 opacity-100"
      leave-active-class="transition duration-200 ease-in"
      leave-from-class="scale-100 translate-y-0 opacity-100"
      leave-to-class="scale-75 -translate-y-4 opacity-0"
    >
      <button
        v-if="store.syncToast && !store.progressToast"
        type="button"
        role="status"
        class="fixed left-1/2 z-50 flex w-fit max-w-[min(22rem,calc(100vw-2rem))] -translate-x-1/2 cursor-pointer items-center gap-2.5 rounded-full border border-white/12 bg-[#0d0d0f] py-1.5 pr-2 pl-1.5 text-left text-white shadow-[0_10px_30px_rgba(0,0,0,0.38)] transition-transform active:scale-95"
        :style="{ top: 'calc(env(safe-area-inset-top, 0px) + var(--mf-titlebar-h) + 0.65rem)' }"
        @click="openSyncedWallpaper"
      >
        <img
          :src="store.syncToast.item.url"
          :alt="store.syncToast.item.title"
          class="h-8 w-8 shrink-0 rounded-full border border-white/15 object-cover"
        />
        <div class="min-w-0 flex-1 pr-1">
          <p class="truncate font-display text-xs font-semibold leading-tight text-white">
            {{ store.syncToast.item.title }}
          </p>
          <p
            class="mt-0.5 truncate text-[10px] font-medium uppercase tracking-[0.07em] text-white/60"
          >
            {{ store.syncToast.sourceDeviceName }} · {{ store.syncToast.item.resolution }}
          </p>
        </div>
        <span
          class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-brand-blue text-white"
          aria-hidden="true"
        >
          <svg
            xmlns="http://www.w3.org/2000/svg"
            class="h-3.5 w-3.5"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" />
            <path d="M3 3v5h5" />
            <path d="M3 12a9 9 0 0 0 9 9 9.75 9.75 0 0 0 6.74-2.74L21 16" />
            <path d="M16 16h5v5" />
          </svg>
        </span>
      </button>
    </Transition>

    <!-- Dynamic Island TOTP Pairing Code toast -->
    <Transition
      enter-active-class="transition duration-300 ease-[cubic-bezier(0.22,1,0.36,1)]"
      enter-from-class="scale-75 -translate-y-4 opacity-0"
      enter-to-class="scale-100 translate-y-0 opacity-100"
      leave-active-class="transition duration-200 ease-in"
      leave-from-class="scale-100 translate-y-0 opacity-100"
      leave-to-class="scale-75 -translate-y-4 opacity-0"
    >
      <button
        v-if="store.pinToast && !store.syncToast && !store.progressToast"
        type="button"
        role="status"
        class="fixed left-1/2 z-50 flex w-fit max-w-[min(22rem,calc(100vw-2rem))] -translate-x-1/2 cursor-pointer items-center gap-3 rounded-full border border-white/12 bg-[#0d0d0f] py-1.5 pr-2 pl-4 text-left text-white shadow-[0_10px_30px_rgba(0,0,0,0.38)] transition-transform active:scale-95"
        :style="{ top: 'calc(env(safe-area-inset-top, 0px) + var(--mf-titlebar-h) + 0.65rem)' }"
        @click="copyPinToast"
      >
        <div class="min-w-0">
          <p class="font-mono text-sm font-semibold leading-tight tracking-[0.18em] text-white">
            {{ formatPin(store.pinToast.pin) }}
          </p>
          <p class="mt-0.5 text-[10px] font-medium uppercase tracking-[0.08em] text-white/60">
            TOTP · {{ store.pinToast.ttl }}s left · Tap to copy
          </p>
        </div>
        <span
          class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-brand-blue text-white"
          aria-hidden="true"
        >
          <svg
            xmlns="http://www.w3.org/2000/svg"
            class="h-3.5 w-3.5"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2.2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <rect width="18" height="11" x="3" y="11" rx="2" ry="2" />
            <path d="M7 11V7a5 5 0 0 1 10 0v4" />
          </svg>
        </span>
      </button>
    </Transition>

    <!-- Dynamic Island status / error toast -->
    <Transition
      enter-active-class="transition duration-250 ease-[cubic-bezier(0.22,1,0.36,1)]"
      enter-from-class="scale-75 -translate-y-4 opacity-0"
      enter-to-class="scale-100 translate-y-0 opacity-100"
      leave-active-class="transition duration-150 ease-in"
      leave-from-class="scale-100 translate-y-0 opacity-100"
      leave-to-class="scale-75 -translate-y-4 opacity-0"
    >
      <div
        v-if="store.toastMessage && !store.syncToast && !store.pinToast && !store.progressToast"
        role="status"
        class="fixed left-1/2 z-50 max-w-[min(22rem,calc(100vw-2rem))] -translate-x-1/2 break-words rounded-full border px-4 py-2 text-center text-xs font-medium leading-snug shadow-[0_10px_28px_rgba(0,0,0,0.32)]"
        :style="{ top: 'calc(env(safe-area-inset-top, 0px) + var(--mf-titlebar-h) + 0.65rem)' }"
        :class="
          store.toastType === 'error'
            ? 'border-danger/60 bg-[#0d0d0f] text-danger'
            : 'border-white/12 bg-[#0d0d0f] text-white'
        "
      >
        {{ store.toastMessage }}
      </div>
    </Transition>
  </div>
</template>