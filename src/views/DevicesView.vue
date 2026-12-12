<script setup lang="ts">
import { ref } from 'vue'
import { useWallpaperStore } from '@/stores/wallpaper'

const store = useWallpaperStore()

const manualHost = ref('')
const manualPort = ref(47831)
const manualPin = ref('')

const pairingPeerId = ref<string | null>(null)
const peerPinInput = ref('')

async function handlePairManual() {
  if (!manualHost.value.trim() || !manualPin.value.trim()) {
    store.showToast('Enter host IP and 6-digit pairing PIN.', 'error')
    return
  }
  await store.pair(manualHost.value, manualPort.value, manualPin.value)
  manualPin.value = ''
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
    <header
      class="mb-5 flex flex-wrap items-center justify-between gap-3 border-b border-border-subtle pb-4"
    >
      <div class="flex min-w-0 items-center gap-2.5">
        <img
          src="/logo.svg"
          alt="MFrame Logo"
          class="h-7 w-7 shrink-0 rounded-lg border border-border-subtle bg-white sm:h-8 sm:w-8"
        />
        <div class="min-w-0">
          <h1 class="truncate text-xl font-semibold tracking-tight text-text-primary sm:text-2xl">
            Devices
          </h1>
          <p class="truncate text-[11px] font-medium uppercase tracking-[0.1em] text-text-muted">
            MFrame LAN · Port {{ store.snapshot?.port ?? 47831 }}
          </p>
        </div>
      </div>

      <button
        type="button"
        class="shrink-0 cursor-pointer rounded-full bg-accent px-4 py-2 text-xs font-semibold text-accent-ink transition-opacity hover:opacity-90"
        @click="store.triggerSync()"
      >
        Sync Now
      </button>
    </header>

    <div class="grid grid-cols-1 gap-4 lg:grid-cols-2 lg:items-start lg:gap-5">
      <!-- One-Time Pairing PIN -->
      <section class="rounded-[24px] border border-border-subtle bg-surface p-5">
        <div class="flex flex-wrap items-center justify-between gap-4">
          <div>
            <p class="text-[10px] font-semibold uppercase tracking-[0.14em] text-text-muted">
              One-Time Pairing PIN
            </p>
            <p
              class="mt-1 font-mono text-2xl font-semibold tracking-[0.22em] text-text-primary sm:text-3xl"
            >
              {{ store.snapshot?.pairingPin ?? '000000' }}
            </p>
          </div>
          <button
            type="button"
            class="cursor-pointer rounded-full border border-border-strong bg-surface-elevated px-4 py-2 text-xs font-semibold text-text-primary transition-colors hover:border-accent hover:bg-canvas-deep"
            @click="store.rotatePin()"
          >
            New PIN
          </button>
        </div>

        <p class="mt-3 text-xs text-text-secondary">
          Enter this PIN on another device on the same Wi-Fi to trust and sync wallpapers
          automatically.
        </p>

        <!-- Manual IP fallback -->
        <div class="mt-5 border-t border-border-subtle pt-4">
          <p class="mb-2 text-[11px] font-semibold uppercase tracking-[0.1em] text-text-muted">
            Manual Pair by IP
          </p>
          <div class="grid grid-cols-1 gap-2 sm:grid-cols-[1fr_84px_104px_auto]">
            <input
              v-model="manualHost"
              type="text"
              placeholder="192.168.1.24"
              class="rounded-xl border border-border-subtle bg-surface-elevated px-3 py-2 font-mono text-xs text-text-primary placeholder:text-text-muted focus:border-accent focus:outline-none"
            />
            <input
              v-model.number="manualPort"
              type="number"
              class="rounded-xl border border-border-subtle bg-surface-elevated px-3 py-2 font-mono text-xs text-text-primary focus:border-accent focus:outline-none"
            />
            <input
              v-model="manualPin"
              type="text"
              maxlength="6"
              placeholder="PIN"
              class="rounded-xl border border-border-subtle bg-surface-elevated px-3 py-2 font-mono text-xs text-text-primary placeholder:text-text-muted focus:border-accent focus:outline-none"
            />
            <button
              type="button"
              class="cursor-pointer rounded-xl bg-accent px-4 py-2 text-xs font-semibold text-accent-ink transition-opacity hover:opacity-90"
              @click="handlePairManual"
            >
              Pair
            </button>
          </div>
        </div>
      </section>

      <!-- Discovered & Paired LAN Devices -->
      <section class="rounded-[24px] border border-border-subtle bg-surface p-5">
        <div class="mb-3 flex items-center justify-between">
          <h2 class="text-base font-semibold text-text-primary">LAN Devices</h2>
          <span class="text-[11px] font-medium uppercase tracking-wider text-text-muted">
            {{ store.pairedCount }} paired · {{ store.onlineCount }} online
          </span>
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
      </section>
    </div>
  </main>
</template>