/**
 * Model prices for the public pages, from the daemon's own price book, so the
 * site and the product cannot name two prices for one model.
 */
import book from '../../../crates/mcpd-core/prices/builtin.json'
import type { Rates } from './price-math'

export const PRICES_AS_OF = book.as_of
export const PRICES_SOURCE = 'https://models.dev'

const MAKERS: [string, RegExp][] = [
  ['OpenAI', /^(gpt-|o\d)/],
  ['Anthropic', /^claude-/],
  ['Google', /^gemini-/],
  ['xAI', /^grok-/],
  ['DeepSeek', /^deepseek-/],
  ['Mistral', /^(mistral|open-mi|pixtral)/],
  ['Alibaba', /^(qwen|qwq|qvq)/],
  ['Moonshot AI', /^kimi-/],
  ['Z.ai', /^glm-/],
  ['MiniMax', /^minimax-/],
  ['Perplexity', /^sonar/],
]

/* Aliases, dated copies, previews and models that do not bill by text tokens.
   A table with each of them would hold most models three times. */
const LEFT_OUT =
  /embed|tts|image|live|audio|realtime|asr|translate|transcribe|healthcare|latest|preview|-mt-|character|omni|-ocr|vl-|-\d{4}$|\d{4}-\d{2}-\d{2}|-\d{8}$|-\d{4}-|-\d{2}-\d{4}$|daybreak|instruct|exp$|legal|\/|customtools/

export interface Model extends Rates {
  id: string
  maker: string
  context?: number
}

type Entry = Rates & { context_window?: number }

export const MODELS: Model[] = MAKERS.flatMap(([maker, re]) =>
  Object.entries(book.models as unknown as Record<string, Entry>)
    .filter(([id, r]) => re.test(id) && !LEFT_OUT.test(id) && r.output > 0 && r.input > 0)
    .map(([id, r]) => ({
      id,
      maker,
      input: r.input,
      output: r.output,
      // The catalogue writes 0 where a model has no cached price.
      ...(r.cache_read ? { cache_read: r.cache_read } : {}),
      ...(r.tiers ? { tiers: r.tiers.map(({ above_input_tokens, input, output, cache_read }) => ({ above_input_tokens, input, output, cache_read })) } : {}),
      ...(r.context_window ? { context: r.context_window } : {}),
    }))
    .sort((a, b) => Number(/^o\d/.test(a.id)) - Number(/^o\d/.test(b.id)) || b.id.localeCompare(a.id, 'en', { numeric: true })),
)

export const MAKER_NAMES = MAKERS.map(([m]) => m).filter((m) => MODELS.some((x) => x.maker === m))

export function median(values: number[]): number {
  const v = [...values].sort((a, b) => a - b)
  const mid = v.length >> 1
  return v.length % 2 ? v[mid]! : (v[mid - 1]! + v[mid]!) / 2
}
