/** The pixel size of a WebP or PNG file under `public/`, read at build time so a page can reserve its space. */
import fs from 'node:fs'
import path from 'node:path'

export function imageSize(publicPath: string): { width: number; height: number } | undefined {
  const file = path.join(process.cwd(), 'public', decodeURI(publicPath))
  if (!publicPath.startsWith('/') || !fs.existsSync(file)) return undefined
  const b = fs.readFileSync(file)
  if (b.toString('latin1', 1, 4) === 'PNG') return { width: b.readUInt32BE(16), height: b.readUInt32BE(20) }
  if (b.toString('latin1', 8, 12) !== 'WEBP') return undefined
  switch (b.toString('latin1', 12, 16)) {
    case 'VP8 ':
      return { width: b.readUInt16LE(26) & 0x3fff, height: b.readUInt16LE(28) & 0x3fff }
    case 'VP8L': {
      const bits = b.readUInt32LE(21)
      return { width: (bits & 0x3fff) + 1, height: ((bits >> 14) & 0x3fff) + 1 }
    }
    case 'VP8X':
      return { width: b.readUIntLE(24, 3) + 1, height: b.readUIntLE(27, 3) + 1 }
    default:
      return undefined
  }
}
