<p align="center">
  <img src="./public/logo.svg" alt="MFrame Logo" width="72" />
</p>

<h1 align="center">MFrame</h1>

<p align="center">
  <strong>Local peer-to-peer wallpaper changer & sync app for Windows and Android.</strong>
</p>

<p align="center">
  <img src="./public/screenshot.png" alt="MFrame Screenshot" width="100%" />
</p>

---

## Stack

- **Shell:** Tauri `2.12` (Rust 2024 edition)
- **Frontend:** Vue `3.5` (Composition API), Tailwind CSS `4.3`, TypeScript `7.0`, Pinia `4.1`, Vue Router `5.4`
- **Tooling:** Vite+ (`vite-plus@1.5.0`) — dev, build, lint (`vp lint`), format (`vp fmt`), test (`vp test`)
- **Networking:** `mdns-sd` (`_mframe._tcp.local.`) + embedded `axum` peer server (`:47831`) with 6-digit one-time pairing PIN

## Pages

1. **Collections (`/`)** — Flat editorial wallpaper grid (light & system-default dark mode) loaded from configurable JSON registries (`public/registries/curated.json` by default; `public/registries/celebs.json` is opt-in only).
2. **Preview & Apply (`/wallpaper/:id`)** — Edge-to-edge preview with Back, Info, and Apply controls (`All Monitors` / `Primary Monitor` on Windows; `Home` / `Lock` / `Both` on Android) plus peer sync toggle.
3. **Devices & Sync (`/devices`)** — Device name, GitHub registry URL, pairing PIN, discovered/paired LAN devices, manual IP pairing fallback, and last-write-wins auto-apply toggle.

## Commands

```bash
bun install
bun run dev            # Browser preview (Vite+)
bun run lint           # Vite+ oxlint
bun run format         # Vite+ oxfmt
bun run build          # Production frontend build
bun run tauri:dev      # Desktop dev (Windows)
bun run tauri:build    # Desktop build
```