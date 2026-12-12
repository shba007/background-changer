import { computed, watchEffect } from 'vue'
import { useColorMode, useCycleList, usePreferredDark } from '@vueuse/core'

export type ThemeMode = 'system' | 'light' | 'dark'

const STORAGE_KEY = 'mframe-theme-mode'

const colorMode = useColorMode<'light' | 'dark'>({
  selector: 'html',
  attribute: 'class',
  initialValue: 'auto',
  storageKey: STORAGE_KEY,
  modes: {
    light: '',
    dark: 'dark',
  },
})

const prefersDark = usePreferredDark()

const mode = computed<ThemeMode>({
  get: () => (colorMode.store.value === 'auto' ? 'system' : colorMode.store.value),
  set: (next) => {
    colorMode.store.value = next === 'system' ? 'auto' : next
  },
})

const isDark = computed(
  () => mode.value === 'dark' || (mode.value === 'system' && prefersDark.value),
)

let metaSyncInitialized = false

export function initThemeMode() {
  if (metaSyncInitialized || typeof document === 'undefined') return
  metaSyncInitialized = true

  watchEffect(() => {
    const meta = document.querySelector('meta[name="theme-color"]')
    if (meta) {
      meta.setAttribute('content', isDark.value ? '#0f0f10' : '#f3f3f1')
    }
  })
}

export function useThemeMode() {
  initThemeMode()

  const { next: nextMode } = useCycleList<ThemeMode>(['system', 'light', 'dark'], {
    initialValue: mode,
  })

  function setMode(next: ThemeMode) {
    mode.value = next
  }

  function cycleMode() {
    mode.value = nextMode()
  }

  return {
    mode,
    isDark,
    setMode,
    cycleMode,
  }
}