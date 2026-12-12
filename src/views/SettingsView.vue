<script setup lang="ts">
import { ref, watch } from 'vue'
import { useDebounceFn } from '@vueuse/core'
import ThemeToggle from '@/components/ThemeToggle.vue'
import { useWallpaperStore } from '@/stores/wallpaper'

const store = useWallpaperStore()

const deviceName = ref('')
const registryUrls = ref<string[]>(['/registries/curated.json'])
const newRegistryUrl = ref('')
const autoApply = ref(true)
const defaultRemoteTarget = ref('both')
const hydrated = ref(false)

watch(
  () => store.snapshot?.settings,
  (settings) => {
    if (!settings) return
    if (!hydrated.value) {
      deviceName.value = settings.deviceName
      registryUrls.value = [...settings.registryUrls]
      autoApply.value = settings.autoApply
      defaultRemoteTarget.value = settings.defaultRemoteTarget
      hydrated.value = true
      return
    }
    // Keep external snapshot changes in sync only when values differ.
    if (deviceName.value.trim() === '' && settings.deviceName) {
      deviceName.value = settings.deviceName
    }
  },
  { immediate: true },
)

async function persistSettings(silent = true) {
  if (!hydrated.value) return
  const current = store.snapshot?.settings
  const next = {
    deviceName: deviceName.value.trim() || current?.deviceName || 'Device',
    registryUrls: registryUrls.value.map((u) => u.trim()).filter((u) => u.length > 0),
    autoApply: autoApply.value,
    defaultRemoteTarget: defaultRemoteTarget.value,
  }
  if (
    current &&
    current.deviceName === next.deviceName &&
    current.autoApply === next.autoApply &&
    current.defaultRemoteTarget === next.defaultRemoteTarget &&
    JSON.stringify(current.registryUrls) === JSON.stringify(next.registryUrls)
  ) {
    return
  }
  await store.saveSettings(next, { silent })
}

const debouncedPersistName = useDebounceFn(() => {
  void persistSettings(true)
}, 400)

watch(deviceName, () => {
  if (!hydrated.value) return
  void debouncedPersistName()
})

watch([autoApply, defaultRemoteTarget], () => {
  if (!hydrated.value) return
  void persistSettings(true)
})

function statusForUrl(url: string) {
  return store.registryStatuses.find((entry) => entry.url === url)
}

async function addRegistryUrl() {
  const trimmed = newRegistryUrl.value.trim()
  if (!trimmed) {
    store.showToast('Enter a registry URL first.', 'error')
    return
  }
  if (registryUrls.value.includes(trimmed)) {
    store.showToast('Registry URL is already added.', 'error')
    return
  }
  registryUrls.value = [...registryUrls.value, trimmed]
  newRegistryUrl.value = ''
  await persistSettings(false)
}

async function removeRegistryUrl(url: string) {
  registryUrls.value = registryUrls.value.filter((entry) => entry !== url)
  await persistSettings(true)
}

async function handleReloadRegistries() {
  await store.loadRegistries(registryUrls.value)
}
</script>

<template>
  <main class="safe-pt safe-pb mx-auto min-h-screen w-full max-w-5xl px-4 sm:px-6 lg:px-8">
    <div class="grid grid-cols-1 gap-4 lg:grid-cols-2 lg:items-start lg:gap-5">
      <!-- General & Sync Preferences -->
      <section class="rounded-[24px] border border-border-subtle bg-surface p-5">
        <h2 class="mb-4 text-base font-semibold text-text-primary">Device Preferences</h2>

        <div class="space-y-4">
          <div
            class="flex items-center justify-between gap-3 rounded-2xl border border-border-subtle bg-surface-elevated px-4 py-3"
          >
            <div>
              <p class="text-sm font-medium text-text-primary">Appearance</p>
              <p class="text-xs text-text-secondary">Switch between system, light, and dark mode</p>
            </div>
            <ThemeToggle />
          </div>

          <div>
            <label
              class="mb-1.5 block text-[11px] font-semibold uppercase tracking-[0.1em] text-text-muted"
            >
              Device Name
            </label>
            <input
              v-model="deviceName"
              type="text"
              class="w-full rounded-xl border border-border-subtle bg-surface-elevated px-3.5 py-2.5 text-sm text-text-primary focus:border-accent focus:outline-none"
            />
          </div>

          <div
            class="flex items-center justify-between gap-3 rounded-2xl border border-border-subtle bg-surface-elevated px-4 py-3"
          >
            <div>
              <p class="text-sm font-medium text-text-primary">Auto-apply synced wallpapers</p>
              <p class="text-xs text-text-secondary">
                Last-write-wins timestamp when paired devices update
              </p>
            </div>
            <input v-model="autoApply" type="checkbox" class="shrink-0" />
          </div>

          <div>
            <label
              class="mb-1.5 block text-[11px] font-semibold uppercase tracking-[0.1em] text-text-muted"
            >
              Default target for incoming syncs
            </label>
            <select
              v-model="defaultRemoteTarget"
              class="w-full rounded-xl border border-border-subtle bg-surface-elevated px-3.5 py-2.5 text-sm text-text-primary focus:border-accent focus:outline-none"
            >
              <option value="both">All Monitors / Both Screens</option>
              <option value="primary">Primary Monitor (Desktop)</option>
              <option value="home">Home Screen (Android)</option>
              <option value="lock">Lock Screen (Android)</option>
            </select>
          </div>
        </div>
      </section>

      <!-- Multiple Wallpaper Registries -->
      <section class="rounded-[24px] border border-border-subtle bg-surface p-5">
        <div class="mb-4 flex items-center justify-between">
          <h2 class="text-base font-semibold text-text-primary">
            Registries ({{ registryUrls.length }})
          </h2>
          <button
            type="button"
            class="cursor-pointer text-xs font-semibold text-brand-blue hover:underline"
            @click="handleReloadRegistries"
          >
            Reload All
          </button>
        </div>

        <div class="space-y-3">
          <div
            v-if="registryUrls.length === 0"
            class="rounded-xl border border-border-subtle bg-surface-elevated px-3.5 py-6 text-center text-xs text-text-secondary"
          >
            No registries configured. Add a link below and save.
          </div>

          <div v-else class="space-y-2">
            <div
              v-for="url in registryUrls"
              :key="url"
              class="flex items-center justify-between gap-2 rounded-xl border border-border-subtle bg-surface-elevated px-3 py-2.5"
            >
              <div class="min-w-0">
                <p class="truncate font-mono text-xs text-text-primary">{{ url }}</p>
                <p v-if="statusForUrl(url)?.error" class="truncate text-[11px] text-danger">
                  {{ statusForUrl(url)?.error }}
                </p>
                <p v-else-if="statusForUrl(url)" class="text-[11px] text-text-muted">
                  {{ statusForUrl(url)?.name }} · {{ statusForUrl(url)?.count }} items
                </p>
              </div>

              <button
                type="button"
                aria-label="Remove registry"
                class="shrink-0 cursor-pointer rounded-full border border-border-subtle bg-surface px-2.5 py-1 text-[11px] font-medium text-danger transition-colors hover:bg-danger/10"
                @click="removeRegistryUrl(url)"
              >
                Remove
              </button>
            </div>
          </div>

          <!-- Add registry input -->
          <div class="flex flex-col gap-2 pt-1 sm:flex-row">
            <input
              v-model="newRegistryUrl"
              type="text"
              placeholder="/registries/celebs.json or https://raw.githubusercontent.com/..."
              class="w-full rounded-xl border border-border-subtle bg-surface-elevated px-3.5 py-2.5 font-mono text-xs text-text-primary placeholder:text-text-muted focus:border-accent focus:outline-none"
              @keyup.enter="addRegistryUrl"
            />
            <button
              type="button"
              class="shrink-0 cursor-pointer rounded-xl border border-border-strong bg-surface-elevated px-4 py-2.5 text-xs font-semibold text-text-primary transition-colors hover:border-accent hover:bg-canvas-deep"
              @click="addRegistryUrl"
            >
              Add
            </button>
          </div>

          <p class="text-[11px] text-text-muted">
            Only the default registry is loaded on startup. Additional registries (such as
            <code>/registries/celebs.json</code>) are saved and loaded automatically when you add
            their links.
          </p>
        </div>
      </section>
    </div>
  </main>
</template>