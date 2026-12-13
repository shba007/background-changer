<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useClipboard } from '@vueuse/core'
import { useWallpaperStore } from '@/stores/wallpaper'
import { extractPaletteFromImage } from '@/utils/extractPalette'

const props = defineProps<{
  id: string
}>()

const router = useRouter()
const store = useWallpaperStore()
const { copy, isSupported: clipboardSupported } = useClipboard({ legacy: true })

const showTargets = ref(false)
const syncToPeers = ref(true)
const extractedPalette = ref<string[]>([])
const realDimensions = ref<string | null>(null)
const imgRef = ref<HTMLImageElement | null>(null)

const item = computed(() => store.findById(props.id))

watch(
  () => props.id,
  () => {
    extractedPalette.value = []
    realDimensions.value = null
  },
)

const activeProgress = computed(() => {
  const prog = store.progressToast
  if (!prog || !item.value) return null
  return prog.title === item.value.title ? prog : null
})

const applyButtonLabel = computed(() => {
  if (activeProgress.value) {
    return `${activeProgress.value.stage} · ${activeProgress.value.progress}%`
  }
  return store.applying ? 'Applying...' : 'Set Wallpaper'
})

const displayPalette = computed<string[]>(() => {
  if (extractedPalette.value.length > 0) return extractedPalette.value
  return item.value?.palette ?? []
})

const displayTags = computed<string[]>(() => {
  const fromRegistry = item.value?.tags ?? []
  if (fromRegistry.length > 0) return fromRegistry
  return item.value ? [item.value.category, item.value.resolution] : []
})

const displayDimensions = computed(() => {
  if (realDimensions.value) return realDimensions.value
  return item.value?.dimensions ?? '—'
})

const isDesktop = computed(
  () => store.platform === 'windows' || store.platform === 'macos' || store.platform === 'linux',
)

const applyOptions = computed(() =>
  isDesktop.value
    ? [
        {
          id: 'all',
          label: 'All Monitors',
          description: 'Fill every connected desktop display',
        },
        {
          id: 'primary',
          label: 'Primary Monitor',
          description: 'Update only the main display',
        },
      ]
    : [
        {
          id: 'home',
          label: 'Home Screen',
          description: 'Apply to app launcher backdrop',
        },
        {
          id: 'lock',
          label: 'Lock Screen',
          description: 'Apply to device lock screen',
        },
        {
          id: 'both',
          label: 'Both Screens',
          description: 'Update home and lock screens together',
        },
      ],
)

function onImageLoad(event: Event) {
  const img = event.target as HTMLImageElement | null
  if (!img) return
  if (img.naturalWidth > 0 && img.naturalHeight > 0) {
    realDimensions.value = `${img.naturalWidth}×${img.naturalHeight}`
  }
  const palette = extractPaletteFromImage(img, 5)
  if (palette && palette.length > 0) {
    extractedPalette.value = palette
  }
}

async function copyHex(hex: string) {
  const upper = hex.toUpperCase()
  if (clipboardSupported.value) {
    await copy(hex)
    store.showToast(`Copied ${upper}`)
  } else {
    store.showToast(upper)
  }
}

function goBack() {
  router.push({ name: 'collections' })
}

function toggleTargets() {
  showTargets.value = !showTargets.value
}

async function handleApply(target: string) {
  if (!item.value) return
  showTargets.value = false
  await store.applyItem(item.value, target, syncToPeers.value)
}
</script>

<template>
  <main class="relative h-screen w-full overflow-hidden bg-canvas-deep">
    <template v-if="item">
      <!-- Full-bleed Image Stage on all screen sizes -->
      <div class="relative h-full w-full overflow-hidden bg-canvas-deep">
        <img
          ref="imgRef"
          :src="item.url"
          :alt="item.title"
          crossorigin="anonymous"
          class="h-full w-full object-cover"
          @load="onImageLoad"
        />

        <!-- Top overlay bar -->
        <header
          class="safe-pt pointer-events-none absolute inset-x-0 top-0 z-20 flex items-center justify-between px-4 sm:px-6"
        >
          <button
            type="button"
            aria-label="Back to collections"
            class="pointer-events-auto flex h-10 w-10 cursor-pointer items-center justify-center rounded-full border border-white/20 bg-black/75 text-white transition-colors hover:bg-black"
            @click="goBack"
          >
            <svg
              xmlns="http://www.w3.org/2000/svg"
              class="h-5 w-5"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
              stroke-linecap="round"
              stroke-linejoin="round"
            >
              <path d="m15 18-6-6 6-6" />
            </svg>
          </button>

          <span
            class="rounded-full border border-white/15 bg-black/75 px-4 py-1.5 text-[10px] font-semibold uppercase tracking-[0.16em] text-white"
          >
            Preview
          </span>

          <div class="w-10" aria-hidden="true" />
        </header>
      </div>

      <!-- Details & Apply Card (always floating centered at the bottom) -->
      <section
        class="safe-bottom-float absolute inset-x-3 z-20 mx-auto max-h-[82vh] max-w-md overflow-y-auto rounded-[28px] border border-border-subtle bg-surface p-5 sm:inset-x-6"
      >
        <div>
          <div class="flex items-baseline justify-between gap-3">
            <h2 class="truncate font-display text-xl font-semibold text-text-primary">
              {{ item.title }}
            </h2>
            <span class="shrink-0 font-mono text-sm font-medium text-text-primary">
              {{ item.resolution }}
            </span>
          </div>

          <p class="mt-1 text-[11px] font-medium uppercase tracking-[0.1em] text-text-muted">
            BY {{ item.author }} · {{ item.category }}
          </p>

          <!-- Real registry tags -->
          <div v-if="displayTags.length > 0" class="mt-3.5 flex flex-wrap gap-1.5">
            <span
              v-for="(tag, idx) in displayTags"
              :key="tag"
              class="rounded-full border border-brand-blue/50 px-3 py-1 text-[11px] font-medium text-text-primary"
              :class="idx === 0 ? 'bg-brand-blue-soft' : 'bg-surface'"
            >
              {{ tag }}
            </span>
          </div>

          <div class="my-4 h-px w-full bg-border-subtle" />

          <!-- Real extracted / registry color swatches (click to copy hex) + real dimensions -->
          <div class="flex items-center justify-between gap-3">
            <div v-if="displayPalette.length > 0" class="flex items-center gap-2">
              <button
                v-for="hex in displayPalette"
                :key="hex"
                type="button"
                :title="`Copy ${hex.toUpperCase()}`"
                :aria-label="`Copy color ${hex.toUpperCase()}`"
                class="h-7 w-7 cursor-pointer rounded-full border border-border-strong transition-transform hover:scale-110"
                :style="{ backgroundColor: hex }"
                @click="copyHex(hex)"
              />
            </div>
            <span v-else class="text-[11px] text-text-muted">Palette unavailable</span>

            <span class="font-mono text-xs font-medium text-text-secondary">
              {{ displayDimensions }}
            </span>
          </div>

          <!-- Per-apply target selector -->
          <div class="expand-panel" :data-open="showTargets">
            <div class="expand-inner">
              <div class="mt-4 space-y-2 border-t border-border-subtle pt-4">
                <p class="text-[11px] font-semibold uppercase tracking-[0.1em] text-text-muted">
                  Apply Target ({{ store.platform }})
                </p>

                <button
                  v-for="opt in applyOptions"
                  :key="opt.id"
                  type="button"
                  :disabled="store.applying"
                  class="flex w-full cursor-pointer items-center justify-between rounded-2xl border border-border-subtle bg-surface-elevated px-4 py-2.5 text-left transition-colors hover:border-accent hover:bg-canvas-deep disabled:opacity-50"
                  @click="handleApply(opt.id)"
                >
                  <div>
                    <p class="text-sm font-medium text-text-primary">{{ opt.label }}</p>
                    <p class="text-[11px] text-text-secondary">{{ opt.description }}</p>
                  </div>
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    class="h-4 w-4 text-text-secondary"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                  >
                    <path d="m9 18 6-6-6-6" />
                  </svg>
                </button>

                <label class="flex cursor-pointer items-center justify-between pt-1.5 text-xs">
                  <span class="text-text-secondary">
                    Sync to paired devices ({{ store.pairedCount }})
                  </span>
                  <input v-model="syncToPeers" type="checkbox" />
                </label>
              </div>
            </div>
          </div>
        </div>

        <!-- Bottom primary CTA row -->
        <div class="mt-5 flex items-center gap-2.5">
          <button
            type="button"
            :disabled="store.applying || Boolean(activeProgress)"
            class="relative h-12 flex-1 cursor-pointer overflow-hidden rounded-full bg-accent text-sm font-semibold text-accent-ink transition-opacity hover:opacity-90 disabled:opacity-95"
            @click="toggleTargets"
          >
            <span
              v-if="activeProgress"
              aria-hidden="true"
              class="absolute inset-y-0 left-0 bg-brand-blue transition-[width] duration-300 ease-out"
              :style="{ width: `${Math.min(100, Math.max(4, activeProgress.progress))}%` }"
            />
            <span class="relative z-10 px-3" :class="activeProgress ? 'text-white' : ''">
              {{ applyButtonLabel }}
            </span>
          </button>

          <button
            type="button"
            aria-label="Toggle apply options"
            class="flex h-12 w-12 shrink-0 cursor-pointer items-center justify-center rounded-full bg-accent text-accent-ink transition-opacity hover:opacity-90"
            @click="toggleTargets"
          >
            <svg
              xmlns="http://www.w3.org/2000/svg"
              class="h-4.5 w-4.5 transition-transform"
              :class="showTargets ? 'rotate-180' : ''"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
              stroke-linecap="round"
              stroke-linejoin="round"
            >
              <path d="M7 7l10 10" />
              <path d="M17 7v10H7" />
            </svg>
          </button>
        </div>
      </section>
    </template>

    <div
      v-else
      class="col-span-full flex min-h-screen flex-col items-center justify-center px-6 text-center"
    >
      <p class="font-display text-sm font-semibold text-text-primary">Wallpaper not found</p>
      <button
        type="button"
        class="mt-4 cursor-pointer rounded-full bg-accent px-5 py-2.5 text-xs font-semibold text-accent-ink"
        @click="goBack"
      >
        Back to Collections
      </button>
    </div>
  </main>
</template>