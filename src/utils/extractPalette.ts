/**
 * Extracts up to `count` dominant, visually distinct hex colors from a loaded
 * HTMLImageElement using an offscreen 64x64 canvas. Returns `null` if CORS blocks reads.
 */
export function extractPaletteFromImage(img: HTMLImageElement, count = 5): string[] | null {
  try {
    const size = 64
    const canvas = document.createElement('canvas')
    canvas.width = size
    canvas.height = size
    const ctx = canvas.getContext('2d', { willReadFrequently: true })
    if (!ctx) return null

    ctx.drawImage(img, 0, 0, size, size)
    const { data } = ctx.getImageData(0, 0, size, size)

    // Quantize pixels into coarse 24-step RGB buckets to cluster dominant tones.
    const buckets = new Map<string, { r: number; g: number; b: number; count: number }>()
    for (let i = 0; i < data.length; i += 4) {
      const a = data[i + 3] ?? 255
      if (a < 180) continue
      const r = data[i] ?? 0
      const g = data[i + 1] ?? 0
      const b = data[i + 2] ?? 0
      const qr = Math.round(r / 24) * 24
      const qg = Math.round(g / 24) * 24
      const qb = Math.round(b / 24) * 24
      const key = `${qr},${qg},${qb}`
      const existing = buckets.get(key)
      if (existing) {
        existing.r += r
        existing.g += g
        existing.b += b
        existing.count++
      } else {
        buckets.set(key, { r, g, b, count: 1 })
      }
    }

    const sorted = Array.from(buckets.values())
      .map((entry) => ({
        r: Math.round(entry.r / entry.count),
        g: Math.round(entry.g / entry.count),
        b: Math.round(entry.b / entry.count),
        count: entry.count,
      }))
      .sort((a, b) => b.count - a.count)

    const picked: Array<{ r: number; g: number; b: number }> = []
    const minDist = 42

    for (const candidate of sorted) {
      const farEnough = picked.every((p) => {
        const dr = p.r - candidate.r
        const dg = p.g - candidate.g
        const db = p.b - candidate.b
        return Math.sqrt(dr * dr + dg * dg + db * db) >= minDist
      })
      if (farEnough) {
        picked.push(candidate)
        if (picked.length === count) break
      }
    }

    // Fill any remaining slots if the photo is very monochromatic.
    if (picked.length < count) {
      for (const candidate of sorted) {
        if (!picked.includes(candidate)) {
          picked.push(candidate)
          if (picked.length === count) break
        }
      }
    }

    if (picked.length === 0) return null

    // Sort dark-to-light for a balanced editorial swatch row.
    picked.sort((a, b) => {
      const lumA = 0.2126 * a.r + 0.7152 * a.g + 0.0722 * a.b
      const lumB = 0.2126 * b.r + 0.7152 * b.g + 0.0722 * b.b
      return lumA - lumB
    })

    return picked.map(
      ({ r, g, b }) =>
        `#${[r, g, b].map((c) => Math.max(0, Math.min(255, c)).toString(16).padStart(2, '0')).join('')}`,
    )
  } catch {
    return null
  }
}