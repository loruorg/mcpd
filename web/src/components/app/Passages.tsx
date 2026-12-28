/** Retrieved passages with their scores, in the order they came back. */

import { useState } from 'react'
import type { Passage } from '@/lib/passages'

const SHOWN = 5

export function Passages({ passages }: { passages: Passage[] }) {
  const [all, setAll] = useState(false)
  // Scores of one retrieval share a scale, and not always 0 to 1, so the bar is
  // against the best of them.
  const best = Math.max(...passages.map((p) => p.score ?? 0), 0)
  const shown = all ? passages : passages.slice(0, SHOWN)
  return (
    <div>
      <ol className="space-y-3">
        {shown.map((p, i) => (
          <li key={i} className="grid grid-cols-[3.5rem_minmax(0,1fr)] gap-x-3">
            <div>
              {p.score !== undefined && (
                <>
                  <span className="data text-[0.8125rem] text-ink">{+p.score.toFixed(3)}</span>
                  <span className="mt-1 block h-1 bg-well">
                    <span
                      className="block h-1"
                      style={{ width: `${best > 0 ? (Math.max(0, p.score) / best) * 100 : 0}%`, background: 'var(--chart-3)' }}
                    />
                  </span>
                </>
              )}
            </div>
            <div className="min-w-0">
              {p.source && <p className="data truncate text-[0.75rem] text-ink-3">{p.source}</p>}
              <p className="line-clamp-4 text-[0.8125rem] leading-relaxed break-words whitespace-pre-wrap text-ink-2" title={p.text.slice(0, 2000)}>
                {p.text}
              </p>
            </div>
          </li>
        ))}
      </ol>
      {passages.length > SHOWN && (
        <button type="button" className="link mt-3 text-[0.8125rem]" onClick={() => setAll(!all)}>
          {all ? 'Show fewer' : `Show all ${passages.length}`}
        </button>
      )}
    </div>
  )
}
