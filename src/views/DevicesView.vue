<script setup lang="ts">
import { ref } from 'vue'
import { useWallpaperStore } from '@/stores/wallpaper'

const store = useWallpaperStore()

const manualHost = ref('')
const manualPort = ref(47831)
const manualPin = ref('')
const showManualPair = ref(false)

const pairingPeerId = ref<string | null>(null)
const peerPinInput = ref('')

async function handlePairManual() {
  if (!manualHost.value.trim() || !manualPin.value.trim()) {
    store.showToast('Enter host IP and 6-digit pairing PIN.', 'error')
    return
  }
  await store.pair(manualHost.value, manualPort.value, manualPin.value)
  manualPin.value = ''
  showManualPair.value = false
}

function toggleManualPair() {
  showManualPair.value = !showManualPair.value
  if (showManualPair.value) {
    pairingPeerId.value = null
  }
}

async function handlePairDiscovered(host: string, port: number) {
  if (!peerPinInput.value.trim()) {
    store.showToast('Enter the 6-digit PIN shown on that device.', 'error')
    return
  }
  await store.pair(host, port, peerPinInput.value)
  pairingPeerId.value = null
  peerPinInput.value = ''
}
</script>

<template>
  <main class="safe-pt safe-pb mx-auto min-h-screen w-full max-w-5xl px-4 sm:px-6 lg:px-8">
    <div class="grid grid-cols-1 gap-4 lg:grid-cols-2 lg:items-start lg:gap-5">
      <!-- One-Time TOTP Pairing -->
      <section class="rounded-[24px] border border-border-subtle bg-surface p-5">
        <div class="flex flex-wrap items-start justify-between gap-4">
          <div class="min-w-0">
            <p class="text-[10px] font-semibold uppercase tracking-[0.14em] text-text-muted">
              One-Time Pairing Code
            </p>
            <h2 class="mt-1 text-base font-semibold text-text-primary">TOTP Verification</h2>
          </div>
          <span
            class="shrink-0 rounded-full border border-brand-blue/40 bg-brand-blue-soft px-2.5 py-1 text-[10px] font-semibold uppercase tracking-[0.1em] text-brand-blue"
          >
            30s
          </span>
        </div>

        <p class="mt-2.5 text-xs text-text-secondary">
          Your 6-digit pairing code rotates automatically every 30 seconds and appears only in the
          top notification pill when requested.
        </p>

        <div class="mt-4 flex flex-wrap items-center gap-2">
          <button
            type="button"
            class="cursor-pointer rounded-full bg-accent px-5 py-2.5 text-xs font-semibold text-accent-ink transition-opacity hover:opacity-90"
            @click="store.revealPin()"
          >
            Show Code
          </button>
          <button
            type="button"
            class="cursor-pointer rounded-full border border-border-strong bg-surface-elevated px-4 py-2.5 text-xs font-semibold text-text-primary transition-colors hover:border-accent hover:bg-canvas-deep"
            @click="store.rotatePin()"
          >
            New Secret
          </button>
        </div>
      </section>

      <!-- Discovered & Paired LAN Devices -->
      <section class="rounded-[24px] border border-border-subtle bg-surface p-5">
        <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 class="text-base font-semibold text-text-primary">LAN Devices</h2>
            <p class="text-[11px] font-medium uppercase tracking-wider text-text-muted">
              Port {{ store.snapshot?.port ?? 47831 }} · {{ store.pairedCount }} paired ·
              {{ store.onlineCount }} online
            </p>
          </div>
          <button
            type="button"
            class="shrink-0 cursor-pointer rounded-full bg-accent px-4 py-2 text-xs font-semibold text-accent-ink transition-opacity hover:opacity-90"
            @click="store.triggerSync()"
          >
            Sync Now
          </button>
        </div>

        <div
          v-if="!store.snapshot?.peers.length"
          class="rounded-2xl border border-border-subtle bg-surface-elevated px-4 py-10 text-center text-xs text-text-secondary"
        >
          No other devices discovered on this network yet.
        </div>

        <div v-else class="space-y-2.5">
          <div
            v-for="peer in store.snapshot.peers"
            :key="peer.deviceId"
            class="rounded-2xl border border-border-subtle bg-surface-elevated p-3.5"
          >
            <div class="flex items-center justify-between gap-3">
              <div class="min-w-0">
                <div class="flex items-center gap-2">
                  <span
                    class="h-2 w-2 shrink-0 rounded-full"
                    :class="peer.online ? 'bg-success' : 'bg-text-muted'"
                  />
                  <p class="truncate text-sm font-semibold text-text-primary">{{ peer.name }}</p>
                  <span
                    class="shrink-0 rounded-full border border-border-subtle bg-surface px-2 py-0.5 text-[10px] font-medium uppercase text-text-secondary"
                  >
                    {{ peer.platform }}
                  </span>
                </div>
                <p class="mt-0.5 font-mono text-[11px] text-text-muted">
                  {{ peer.host }}:{{ peer.port }}
                </p>
              </div>

              <button
                v-if="peer.paired"
                type="button"
                class="shrink-0 cursor-pointer rounded-full border border-danger/40 bg-surface px-3.5 py-1.5 text-xs font-medium text-danger transition-colors hover:bg-danger/10"
                @click="store.unpair(peer.deviceId)"
              >
                Unpair
              </button>
              <button
                v-else
                type="button"
                class="shrink-0 cursor-pointer rounded-full bg-accent px-4 py-1.5 text-xs font-semibold text-accent-ink transition-opacity hover:opacity-90"
                @click="pairingPeerId = pairingPeerId === peer.deviceId ? null : peer.deviceId"
              >
                Pair
              </button>
            </div>

            <div
              v-if="!peer.paired && pairingPeerId === peer.deviceId"
              class="mt-3 flex items-center gap-2 border-t border-border-subtle pt-3"
            >
              <input
                v-model="peerPinInput"
                type="text"
                maxlength="6"
                placeholder="6-digit PIN"
                class="w-full rounded-xl border border-border-subtle bg-surface px-3 py-2 font-mono text-xs text-text-primary placeholder:text-text-muted focus:border-accent focus:outline-none"
              />
              <button
                type="button"
                class="shrink-0 cursor-pointer rounded-xl bg-accent px-4 py-2 text-xs font-semibold text-accent-ink"
                @click="handlePairDiscovered(peer.host, peer.port)"
              >
                Connect
              </button>
            </div>
          </div>
        </div>

        <!-- "Other" row to reveal manual IP pairing -->
        <div class="mt-2.5 rounded-2xl border border-border-subtle bg-surface-elevated p-3.5">
          <button
            type="button"
            class="flex w-full cursor-pointer items-center justify-between gap-3 text-left"
            :aria-expanded="showManualPair"
            @click="toggleManualPair"
          >
            <div class="min-w-0">
              <p class="text-sm font-semibold text-text-primary">Other</p>
              <p class="mt-0.5 text-[11px] text-text-secondary">
                Pair manually using a device IP address and PIN
              </p>
            </div>
            <span
              class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full border border-border-strong bg-surface text-text-primary transition-transform"
              :class="showManualPair ? 'rotate-180' : ''"
              aria-hidden="true"
            >
              <svg
                xmlns="http://www.w3.org/2000/svg"
                class="h-3.5 w-3.5"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
              >
                <path d="m6 9 6 6 6-6" />
              </svg>
            </span>
          </button>

          <div class="expand-panel" :data-open="showManualPair">
            <div class="expand-inner">
              <div class="mt-3 space-y-2 border-t border-border-subtle pt-3">
                <div class="grid grid-cols-[minmax(0,1fr)_5.5rem] gap-2">
                  <input
                    v-model="manualHost"
                    type="text"
                    placeholder="192.168.1.24"
                    class="min-w-0 w-full rounded-xl border border-border-subtle bg-surface px-3 py-2 font-mono text-xs text-text-primary placeholder:text-text-muted focus:border-accent focus:outline-none"
                  />
                  <input
                    v-model.number="manualPort"
                    type="number"
                    class="min-w-0 w-full rounded-xl border border-border-subtle bg-surface px-3 py-2 font-mono text-xs text-text-primary focus:border-accent focus:outline-none"
                  />
                </div>
                <div class="flex items-center gap-2">
                  <input
                    v-model="manualPin"
                    type="text"
                    maxlength="6"
                    placeholder="6-digit PIN"
                    class="min-w-0 flex-1 rounded-xl border border-border-subtle bg-surface px-3 py-2 font-mono text-xs text-text-primary placeholder:text-text-muted focus:border-accent focus:outline-none"
                  />
                  <button
                    type="button"
                    class="shrink-0 cursor-pointer rounded-full bg-accent px-5 py-2 text-xs font-semibold text-accent-ink transition-opacity hover:opacity-90"
                    @click="handlePairManual"
                  >
                    Pair
                  </button>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>
    </div>
  </main>
</template>