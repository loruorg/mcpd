/** The images a payload carries, drawn above its text. */

import { useMemo, useState } from 'react'
import { imagesOf } from '@/lib/images'
import type { PayloadImage } from '@/lib/images'

export function Images({ payload }: { payload: unknown }) {
  const images = useMemo(() => imagesOf(payload), [payload])
  if (!images.length) return null
  return (
    <ul className="mt-2 flex flex-wrap gap-3">
      {images.map((image) => (
        <li key={image.src}>
          <Picture image={image} />
        </li>
      ))}
    </ul>
  )
}

function Picture({ image }: { image: PayloadImage }) {
  // An address in a prompt can belong to anyone, and loading it would report to
  // them that this run is being read. So it waits to be asked for.
  const [wanted, setWanted] = useState(image.kind === 'inline')
  const [broken, setBroken] = useState(false)
  if (!wanted && image.kind === 'remote') {
    return (
      <button type="button" className="link text-[0.8125rem]" title={image.src} onClick={() => setWanted(true)}>
        Load the image from {image.host}
      </button>
    )
  }
  if (broken) return <p className="text-[0.8125rem] text-ink-3">An image that could not be drawn.</p>
  return (
    <img
      src={image.src}
      alt="An image in this payload"
      referrerPolicy="no-referrer"
      onError={() => setBroken(true)}
      className="max-h-64 max-w-full rounded-[var(--radius-tile)]"
    />
  )
}
