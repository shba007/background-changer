<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, RouterLink } from 'vue-router'
import { useWallpaperStore } from '@/stores/wallpaper'

const route = useRoute()
const store = useWallpaperStore()

const tabs = [
  { name: 'collections', to: '/', label: 'All' },
  { name: 'devices', to: '/devices', label: 'Devices' },
  { name: 'settings', to: '/settings', label: 'Settings' },
] as const

const activeIndex = computed(() => {
  const idx = tabs.findIndex((t) => t.name === route.name)
  return idx >= 0 ? idx : 0
})
</script>

<template>
  <nav
    aria-label="Primary navigation"
    class="safe-bottom-float fixed inset-x-3 z-30 mx-auto max-w-[23rem] rounded-full border border-border-subtle bg-surface p-1.5 shadow-[0_8px_24px_rgba(0,0,0,0.08)] dark:shadow-[0_10px_28px_rgba(0,0,0,0.36)]"
  >
    <div class="relative grid grid-cols-3 items-center">
      <!-- Smooth sliding active pill indicator -->
      <span
        aria-hidden="true"
        class="pointer-events-none absolute inset-y-0 left-0 w-1/3 rounded-full bg-[#111111] transition-transform duration-300 ease-[cubic-bezier(0.22,1,0.36,1)] dark:bg-[#09090b]"
        :style="{ transform: `translateX(${activeIndex * 100}%)` }"
      />

      <RouterLink
        v-for="tab in tabs"
        :key="tab.name"
        :to="tab.to"
        class="relative z-10 flex h-12 min-w-0 items-center justify-center gap-1.5 whitespace-nowrap rounded-full px-2 text-[12px] font-medium transition-colors duration-200 sm:gap-2 sm:px-3 sm:text-[13px]"
        :class="
          route.name === tab.name ? 'text-white' : 'text-text-secondary hover:text-text-primary'
        "
      >
        <span
          class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full transition-colors duration-250"
          :class="route.name === tab.name ? 'bg-brand-blue text-white' : 'text-current'"
        >
          <!-- All / Collections -->
          <svg
            v-if="tab.name === 'collections'"
            xmlns="http://www.w3.org/2000/svg"
            class="h-4.5 w-4.5"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <rect x="3" y="3" width="7" height="7" rx="1.5" />
            <rect x="14" y="3" width="7" height="7" rx="1.5" />
            <rect x="14" y="14" width="7" height="7" rx="1.5" />
            <rect x="3" y="14" width="7" height="7" rx="1.5" />
          </svg>

          <!-- Devices -->
          <svg
            v-else-if="tab.name === 'devices'"
            xmlns="http://www.w3.org/2000/svg"
            class="h-4.5 w-4.5"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <rect x="2" y="3" width="14" height="10" rx="2" />
            <path d="M6 17h6" />
            <path d="M9 13v4" />
            <rect x="16" y="9" width="6" height="12" rx="1.5" />
          </svg>

          <!-- Settings -->
          <svg
            v-else
            xmlns="http://www.w3.org/2000/svg"
            class="h-4.5 w-4.5"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <circle cx="12" cy="12" r="3" />
            <path
              d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z"
            />
          </svg>
        </span>

        <span class="truncate">{{ tab.label }}</span>

        <span
          v-if="tab.name === 'devices' && store.onlineCount > 0"
          class="absolute right-2 top-2 h-2 w-2 rounded-full bg-success"
          aria-hidden="true"
        />
      </RouterLink>
    </div>
  </nav>
</template>