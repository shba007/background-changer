<script setup lang="ts">
import { computed } from 'vue'
import { useThemeMode } from '@/composables/useThemeMode'

defineProps<{
  overlay?: boolean
}>()

const { mode, cycleMode } = useThemeMode()

const label = computed(() =>
  mode.value === 'system'
    ? 'Theme: System (click for Light)'
    : mode.value === 'light'
      ? 'Theme: Light (click for Dark)'
      : 'Theme: Dark (click for System)',
)
</script>

<template>
  <button
    type="button"
    :title="label"
    :aria-label="label"
    class="flex h-9 w-9 shrink-0 cursor-pointer items-center justify-center rounded-full border transition-colors"
    :class="
      overlay
        ? 'border-white/20 bg-black/75 text-white hover:bg-black'
        : 'border-border-subtle bg-surface text-text-primary hover:border-border-strong hover:bg-surface-elevated'
    "
    @click="cycleMode"
  >
    <!-- System (Monitor icon) -->
    <svg
      v-if="mode === 'system'"
      xmlns="http://www.w3.org/2000/svg"
      class="h-4 w-4"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <rect x="2" y="3" width="20" height="14" rx="2" />
      <path d="M8 21h8" />
      <path d="M12 17v4" />
    </svg>

    <!-- Light (Sun icon) -->
    <svg
      v-else-if="mode === 'light'"
      xmlns="http://www.w3.org/2000/svg"
      class="h-4 w-4"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2v2" />
      <path d="M12 20v2" />
      <path d="m4.93 4.93 1.41 1.41" />
      <path d="m17.66 17.66 1.41 1.41" />
      <path d="M2 12h2" />
      <path d="M20 12h2" />
      <path d="m6.34 17.66-1.41 1.41" />
      <path d="m19.07 4.93-1.41 1.41" />
    </svg>

    <!-- Dark (Moon icon) -->
    <svg
      v-else
      xmlns="http://www.w3.org/2000/svg"
      class="h-4 w-4"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z" />
    </svg>
  </button>
</template>