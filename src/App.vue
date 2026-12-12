<script setup lang="ts">
import { onMounted } from 'vue'
import { RouterView, useRoute } from 'vue-router'
import BottomDock from '@/components/BottomDock.vue'
import { useWallpaperStore } from '@/stores/wallpaper'
import { initThemeMode } from '@/composables/useThemeMode'

const route = useRoute()
const store = useWallpaperStore()

initThemeMode()

onMounted(() => {
  void store.init()
})
</script>

<template>
  <div class="min-h-screen bg-canvas text-text-primary transition-colors">
    <RouterView />
    <BottomDock v-if="route.name !== 'preview'" />

    <div
      v-if="store.toastMessage"
      role="status"
      class="safe-top-toast fixed inset-x-4 z-50 mx-auto max-w-sm break-words rounded-2xl border px-4 py-2.5 text-center text-xs font-medium leading-snug"
      :class="
        store.toastType === 'error'
          ? 'border-danger bg-surface text-danger'
          : 'border-accent bg-accent text-accent-ink'
      "
    >
      {{ store.toastMessage }}
    </div>
  </div>
</template>