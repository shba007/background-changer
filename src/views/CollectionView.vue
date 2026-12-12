<script setup lang="ts">
import { RouterLink } from 'vue-router'
import { useWallpaperStore } from '@/stores/wallpaper'

const store = useWallpaperStore()
</script>

<template>
  <main class="safe-pt safe-pb mx-auto min-h-screen w-full max-w-7xl px-4 sm:px-6 lg:px-8">
    <header class="mb-5 flex items-center justify-between gap-3 border-b border-border-subtle pb-4">
      <div class="flex min-w-0 items-center gap-2.5">
        <img
          src="/logo.svg"
          alt="MFrame Logo"
          class="h-7 w-7 shrink-0 rounded-lg border border-border-subtle bg-white sm:h-8 sm:w-8"
        />
        <h1 class="truncate text-xl font-semibold tracking-tight text-text-primary sm:text-2xl">
          Wallpaper
        </h1>
      </div>

      <span
        class="shrink-0 rounded-full border border-border-subtle bg-surface px-3 py-1.5 text-[11px] font-medium uppercase tracking-widest text-text-secondary"
      >
        {{ store.items.length }} {{ store.items.length === 1 ? 'item' : 'items' }}
      </span>
    </header>

    <div
      v-if="store.loadingRegistry"
      class="grid grid-cols-1 gap-3 min-[400px]:grid-cols-2 sm:gap-4 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5"
    >
      <div
        v-for="idx in 9"
        :key="idx"
        class="animate-pulse rounded-[22px] border border-border-subtle bg-canvas-deep"
        :class="
          idx === 1
            ? 'aspect-[16/9] min-[400px]:col-span-2 lg:col-span-2 lg:row-span-2 lg:aspect-auto'
            : 'aspect-[4/5]'
        "
      />
    </div>

    <div
      v-else-if="store.items.length === 0"
      class="flex flex-col items-center justify-center rounded-[24px] border border-border-subtle bg-surface px-6 py-16 text-center"
    >
      <p class="font-display text-base font-semibold text-text-primary">No wallpapers loaded</p>
      <p class="mt-1 max-w-xs text-xs text-text-secondary">
        {{ store.registryError ?? 'Configure a GitHub registry JSON URL in Settings.' }}
      </p>
      <RouterLink
        to="/settings"
        class="mt-5 rounded-full bg-accent px-5 py-2.5 text-xs font-semibold text-accent-ink transition-opacity hover:opacity-90"
      >
        Open Settings
      </RouterLink>
    </div>

    <div
      v-else
      class="grid grid-cols-1 gap-3 min-[400px]:grid-cols-2 sm:gap-4 md:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5"
    >
      <RouterLink
        v-for="(item, idx) in store.items"
        :key="item.id"
        :to="{ name: 'preview', params: { id: item.id } }"
        class="group relative overflow-hidden rounded-[22px] border bg-canvas-deep transition-colors"
        :class="[
          idx === 0
            ? 'aspect-[16/9] min-[400px]:col-span-2 lg:col-span-2 lg:row-span-2 lg:aspect-auto'
            : 'aspect-[4/5]',
          store.activeWallpaper?.item.id === item.id
            ? 'border-brand-blue ring-2 ring-brand-blue/30'
            : 'border-border-subtle hover:border-border-strong',
        ]"
      >
        <img
          :src="item.url"
          :alt="item.title"
          loading="lazy"
          class="h-full w-full object-cover transition-transform duration-300 group-hover:scale-[1.03]"
        />

        <!-- Flat bottom legibility scrim (solid gradient, zero blur) -->
        <div
          class="pointer-events-none absolute inset-x-0 bottom-0 h-28 bg-gradient-to-t from-black/80 via-black/35 to-transparent"
        />

        <!-- Top-left editorial label -->
        <span
          class="absolute left-3 top-3 rounded-full bg-black/75 px-2.5 py-0.5 text-[10px] font-medium uppercase tracking-wider text-white"
        >
          {{ store.activeWallpaper?.item.id === item.id ? 'Active' : item.resolution }}
        </span>

        <!-- Top-right crisp white circular arrow -->
        <span
          class="absolute right-3 top-3 flex h-8 w-8 items-center justify-center rounded-full bg-white text-[#111111] transition-transform duration-200 group-hover:translate-x-0.5 group-hover:-translate-y-0.5"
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
            <path d="M7 17 17 7" />
            <path d="M7 7h10v10" />
          </svg>
        </span>

        <!-- Bottom caption -->
        <div class="absolute inset-x-3.5 bottom-3">
          <p
            class="truncate font-display font-semibold leading-tight text-white"
            :class="idx === 0 ? 'text-base sm:text-lg' : 'text-sm'"
          >
            {{ item.title }}
          </p>
          <p class="mt-0.5 truncate text-[11px] font-normal text-white/80">
            {{ item.category }}
          </p>
        </div>
      </RouterLink>
    </div>
  </main>
</template>