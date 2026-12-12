<script setup lang="ts">
import { useRoute, RouterLink } from 'vue-router'
import { useWallpaperStore } from '@/stores/wallpaper'

const route = useRoute()
const store = useWallpaperStore()
</script>

<template>
  <nav
    aria-label="Primary navigation"
    class="safe-bottom-float fixed left-1/2 z-30 flex -translate-x-1/2 items-center gap-1.5 rounded-full border border-border-subtle bg-surface p-1.5"
  >
    <!-- All / Collections -->
    <RouterLink
      to="/"
      class="flex h-11 shrink-0 items-center rounded-full text-[13px] font-medium transition-colors"
      :class="
        route.name === 'collections'
          ? 'bg-accent pl-4 pr-0 text-accent-ink'
          : 'gap-2 bg-canvas-deep px-4 text-text-primary hover:bg-border-subtle'
      "
    >
      <template v-if="route.name === 'collections'">
        <span class="pr-3">All</span>
        <span
          class="flex h-11 w-11 items-center justify-center rounded-full bg-brand-blue text-white"
        >
          <svg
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
        </span>
      </template>
      <template v-else>
        <svg
          xmlns="http://www.w3.org/2000/svg"
          class="h-4 w-4 shrink-0"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="1.9"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <rect x="3" y="3" width="7" height="7" rx="1.5" />
          <rect x="14" y="3" width="7" height="7" rx="1.5" />
          <rect x="14" y="14" width="7" height="7" rx="1.5" />
          <rect x="3" y="14" width="7" height="7" rx="1.5" />
        </svg>
        <span>All</span>
      </template>
    </RouterLink>

    <!-- Devices -->
    <RouterLink
      to="/devices"
      class="relative flex h-11 shrink-0 items-center rounded-full text-[13px] font-medium transition-colors"
      :class="
        route.name === 'devices'
          ? 'bg-accent pl-4 pr-0 text-accent-ink'
          : 'gap-2 bg-canvas-deep px-4 text-text-primary hover:bg-border-subtle'
      "
    >
      <template v-if="route.name === 'devices'">
        <span class="pr-3">Devices</span>
        <span
          class="relative flex h-11 w-11 items-center justify-center rounded-full bg-brand-blue text-white"
        >
          <svg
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
          <span
            v-if="store.onlineCount > 0"
            class="absolute right-1.5 top-1.5 h-2 w-2 rounded-full bg-success ring-2 ring-brand-blue"
          />
        </span>
      </template>
      <template v-else>
        <svg
          xmlns="http://www.w3.org/2000/svg"
          class="h-4 w-4 shrink-0"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="1.9"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <rect x="2" y="3" width="14" height="10" rx="2" />
          <path d="M6 17h6" />
          <path d="M9 13v4" />
          <rect x="16" y="9" width="6" height="12" rx="1.5" />
        </svg>
        <span>Devices</span>
        <span v-if="store.onlineCount > 0" class="h-2 w-2 rounded-full bg-success" />
      </template>
    </RouterLink>

    <!-- Settings -->
    <RouterLink
      to="/settings"
      class="flex h-11 shrink-0 items-center rounded-full text-[13px] font-medium transition-colors"
      :class="
        route.name === 'settings'
          ? 'bg-accent pl-4 pr-0 text-accent-ink'
          : 'gap-2 bg-canvas-deep px-4 text-text-primary hover:bg-border-subtle'
      "
    >
      <template v-if="route.name === 'settings'">
        <span class="pr-3">Settings</span>
        <span
          class="flex h-11 w-11 items-center justify-center rounded-full bg-brand-blue text-white"
        >
          <svg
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
      </template>
      <template v-else>
        <svg
          xmlns="http://www.w3.org/2000/svg"
          class="h-4 w-4 shrink-0"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="1.9"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <circle cx="12" cy="12" r="3" />
          <path
            d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z"
          />
        </svg>
        <span>Settings</span>
      </template>
    </RouterLink>
  </nav>
</template>