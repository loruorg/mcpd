/**
 * A server-sent event stream read with `fetch`.
 *
 * `EventSource` cannot send an `Authorization` header, so on a daemon with
 * keys it is refused, and it hands a named event only to a listener for that
 * name. This reads the same frames with the credential every other call sends.
 */

import { authorization } from './api'

export interface Frame {
  id?: string
  event?: string
  data: string
}

/** Split what has arrived into whole frames and the unfinished rest. */
export function takeFrames(buffer: string): { frames: Frame[]; rest: string } {
  const blocks = buffer.replace(/\r\n/g, '\n').split('\n\n')
  const rest = blocks.pop() ?? ''
  const frames: Frame[] = []
  for (const block of blocks) {
    const frame: Frame = { data: '' }
    const data: string[] = []
    for (const line of block.split('\n')) {
      const at = line.indexOf(':')
      // A line that starts with a colon is the keep-alive.
      if (at <= 0) continue
      const value = line.slice(at + 1).replace(/^ /, '')
      const name = line.slice(0, at)
      if (name === 'data') data.push(value)
      else if (name === 'id') frame.id = value
      else if (name === 'event') frame.event = value
    }
    if (data.length === 0) continue
    frame.data = data.join('\n')
    frames.push(frame)
  }
  return { frames, rest }
}

/** Read one stream to its end, handing over each frame as it arrives. */
export async function readStream(
  url: string,
  endpoint: string,
  signal: AbortSignal,
  onFrame: (f: Frame) => void,
): Promise<void> {
  const res = await fetch(url, {
    headers: { accept: 'text/event-stream', ...authorization(endpoint) },
    signal,
    mode: 'cors',
  })
  if (!res.ok || !res.body) throw new Error(`the stream answered ${res.status}`)
  const reader = res.body.pipeThrough(new TextDecoderStream()).getReader()
  let buffer = ''
  for (;;) {
    const { done, value } = await reader.read()
    if (done) return
    const taken = takeFrames(buffer + value)
    buffer = taken.rest
    taken.frames.forEach(onFrame)
  }
}
