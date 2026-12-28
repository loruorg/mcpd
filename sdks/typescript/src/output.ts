/**
 * What a body says while it runs, sent beside it.
 *
 * `push` returns at once. What was pushed goes to the daemon in order, a batch
 * at a time, and what cannot be sent is tried again until the step ends. The
 * body never hears about any of it: this is for whoever is watching, and the
 * step's output is what the run goes on with.
 */

import type { AppendDeltas, DeltaAck } from './generated.js'
import { McpdError } from './transport.js'

/** How long the first item of a batch waits for others. */
const GATHER_MS = 100
/** How long a batch that could not be sent waits. */
const AGAIN_MS = 1_000
/** How long the end of a step waits for the last of it to be sent. */
const FLUSH_MS = 5_000
/** The most items one call takes. */
const BATCH = 500
/** The most items kept while the daemon cannot be reached. */
const HELD = 10_000
/** Text is joined to the text before it up to this many characters. */
const JOINED = 8_192

export class OutputSender {
  readonly #send: (deltas: AppendDeltas) => Promise<DeltaAck>
  #held: unknown[] = []
  /** Whether text may join the newest item. Not once it was sent: the daemon may have it. */
  #open = false
  #index = 0
  #closed = false
  #stopped = false
  #timer: ReturnType<typeof setTimeout> | undefined
  #sending: Promise<void> | undefined

  constructor(send: (deltas: AppendDeltas) => Promise<DeltaAck>) {
    this.#send = send
  }

  /** Throws when `item` cannot be written as JSON. */
  push(value: unknown): void {
    // As it is now: the body may change what it handed over.
    const item: unknown = typeof value === 'string' ? value : JSON.parse(JSON.stringify(value) ?? 'null')
    if (this.#closed) return
    const last = this.#open ? this.#held.at(-1) : undefined
    if (typeof item === 'string' && typeof last === 'string' && last.length + item.length <= JOINED) {
      this.#held[this.#held.length - 1] = last + item
    } else if (this.#held.length < HELD) {
      this.#held.push(item)
      this.#open = true
    }
    this.#schedule(GATHER_MS)
  }

  /** Send what is left, once, and take nothing more. */
  async finish(): Promise<void> {
    this.#closed = true
    clearTimeout(this.#timer)
    if (this.#held.length > 0 || this.#sending !== undefined) {
      let late: ReturnType<typeof setTimeout> | undefined
      await Promise.race([
        (async () => {
          await this.#sending
          await this.#drain()
        })(),
        new Promise<void>((resolve) => {
          late = setTimeout(resolve, FLUSH_MS)
        }),
      ])
      clearTimeout(late)
    }
    this.stop()
  }

  /** Take nothing more and send nothing more. */
  stop(): void {
    this.#closed = true
    this.#stopped = true
    this.#held = []
    clearTimeout(this.#timer)
  }

  #schedule(ms: number): void {
    if (this.#timer !== undefined || this.#sending !== undefined || this.#closed) return
    this.#timer = setTimeout(() => {
      this.#timer = undefined
      this.#sending = this.#drain().finally(() => {
        this.#sending = undefined
        if (this.#held.length > 0) this.#schedule(AGAIN_MS)
      })
    }, ms)
  }

  async #drain(): Promise<void> {
    while (this.#held.length > 0 && !this.#stopped) {
      const items = this.#held.splice(0, BATCH)
      try {
        const ack = await this.#send({ index: this.#index, items })
        this.#index += items.length
        if (ack.full) this.stop()
      } catch (error) {
        // An answer that will not change: the lease is lost, or this daemon
        // does not take the call.
        if (!(error instanceof McpdError && error.retryable)) this.stop()
        if (!this.#stopped) {
          this.#held = [...items, ...this.#held]
          this.#open = false
        }
        return
      }
    }
  }
}
