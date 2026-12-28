/**
 * The images inside a payload.
 *
 * Providers write them in a handful of shapes: a content part with a URL, a
 * part with base64 bytes beside a media type, or a data URL in place of either.
 * This finds them all and gives back only what an `<img>` may safely be pointed
 * at: a data URL of a raster format, or an https address.
 */

export type PayloadImage =
  /** The bytes are in the payload, so drawing it asks nobody for anything. */
  | { kind: 'inline'; src: string }
  /** Somewhere else holds it, and fetching it tells that host who is reading. */
  | { kind: 'remote'; src: string; host: string }

/** Raster formats only: an SVG is a document, and one from a prompt is a stranger's. */
const RASTER = /^image\/(png|jpe?g|gif|webp|avif|bmp)$/i
const DATA_URL = /^data:(image\/[a-z0-9.+-]+);base64,([A-Za-z0-9+/_=\s-]+)$/i

/** How many are looked for, and how many nodes are visited to find them. */
const MOST = 24
const BUDGET = 20_000

type Bag = Record<string, unknown>

function fromText(value: string, mediaType?: string): PayloadImage | null {
  const v = value.trim()
  const data = v.startsWith('data:') ? DATA_URL.exec(v) : null
  if (data) return RASTER.test(data[1]) ? { kind: 'inline', src: v } : null
  if (v.startsWith('https://')) {
    try {
      return { kind: 'remote', src: v, host: new URL(v).host }
    } catch {
      return null
    }
  }
  if (mediaType && RASTER.test(mediaType) && /^[A-Za-z0-9+/_=\s-]{16,}$/.test(v)) {
    return { kind: 'inline', src: `data:${mediaType.toLowerCase()};base64,${v}` }
  }
  return null
}

const text = (v: unknown) => (typeof v === 'string' ? v : undefined)

/** The image one object is, by any of the shapes in use, or null. */
function imageOf(o: Bag): PayloadImage | null {
  const media = text(o.media_type) ?? text(o.mediaType) ?? text(o.mime_type) ?? text(o.mimeType)
  const type = text(o.type) ?? ''
  const says = /image/i.test(type) || RASTER.test(media ?? '')
  const url = o.image_url ?? o.imageUrl
  if (typeof url === 'string') return fromText(url)
  if (url && typeof url === 'object') return fromText(text((url as Bag).url) ?? '')
  if (!says) return null
  for (const key of ['image', 'data', 'url', 'bytes', 'base64']) {
    const v = text(o[key])
    if (v) return fromText(v, media ?? (key === 'url' ? undefined : 'image/png'))
  }
  return null
}

/** Every image in a payload, in the order they appear, without repeats. */
export function imagesOf(payload: unknown): PayloadImage[] {
  const found: PayloadImage[] = []
  const seen = new Set<string>()
  let left = BUDGET
  const add = (image: PayloadImage | null) => {
    if (image && !seen.has(image.src)) {
      seen.add(image.src)
      found.push(image)
    }
    return image !== null
  }
  const walk = (v: unknown, depth: number) => {
    if (found.length >= MOST || left-- <= 0 || depth > 12) return
    if (typeof v === 'string') {
      if (v.startsWith('data:image/')) add(fromText(v))
    } else if (Array.isArray(v)) {
      for (const item of v) walk(item, depth + 1)
    } else if (v && typeof v === 'object') {
      if (add(imageOf(v as Bag))) return
      for (const item of Object.values(v)) walk(item, depth + 1)
    }
  }
  walk(payload, 0)
  return found
}
