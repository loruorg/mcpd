/** A dataset's frozen versions: freeze one, and see what changed between two. */

import { useEffect, useState } from 'react'
import type { DatasetDiff, DatasetItem, DatasetVersion } from '@/generated/types'
import { when } from '../screen-kit'
import { datasets, preview } from './api'
import { Action, Field, useAction } from './form'

export function Versions({ endpoint, datasetId, changed }: { endpoint: string; datasetId: string; changed: number }) {
  const [versions, setVersions] = useState<DatasetVersion[] | null>(null)
  const [note, setNote] = useState('')
  const [from, setFrom] = useState<number | null>(null)
  const [to, setTo] = useState<number | null>(null)
  const [diff, setDiff] = useState<DatasetDiff | null>(null)
  const { busy, run, failure } = useAction()

  const load = async () => {
    const v = await datasets.versions(datasetId, { endpoint })
    setVersions(v)
    setFrom((f) => f ?? v[0]?.version ?? null)
  }
  // eslint-disable-next-line react-hooks/exhaustive-deps
  useEffect(() => run(load), [datasetId, endpoint])
  useEffect(() => {
    if (from === null) return
    run(async () => setDiff(await datasets.diff(datasetId, from, to, { endpoint })))
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [datasetId, endpoint, from, to, changed])

  const freeze = () =>
    run(async () => {
      await datasets.freeze(datasetId, note.trim(), { endpoint })
      setNote('')
      await load()
    })

  return (
    <div className="panel p-4 text-[0.8125rem]">
      <p className="text-ink-2">
        {versions?.length
          ? `Latest is version ${versions[0].version}, ${versions[0].item_count} cases, frozen ${when(versions[0].created_at)}.`
          : 'No version yet. An experiment freezes one when it starts, so its cases stay as they were.'}
      </p>
      <div className="mt-3 flex flex-wrap items-end gap-3">
        <Field label="Note">
          <input className="field w-64" value={note} onChange={(e) => setNote(e.target.value)} placeholder="What changed" />
        </Field>
        <Action disabled={busy} onClick={freeze}>
          Freeze a version
        </Action>
      </div>
      {versions && versions.length > 0 && (
        <>
          <div className="mt-5 flex flex-wrap items-center gap-2">
            Changes from
            <select
              className="field"
              aria-label="From version"
              value={from ?? ''}
              onChange={(e) => setFrom(Number(e.target.value))}
            >
              {versions.map((v) => (
                <option key={v.version} value={v.version}>
                  version {v.version}
                  {v.note ? `, ${v.note}` : ''}
                </option>
              ))}
            </select>
            to
            <select
              className="field"
              aria-label="To version"
              value={to ?? ''}
              onChange={(e) => setTo(e.target.value ? Number(e.target.value) : null)}
            >
              <option value="">the cases now</option>
              {versions.map((v) => (
                <option key={v.version} value={v.version}>
                  version {v.version}
                </option>
              ))}
            </select>
          </div>
          {diff && <Diff diff={diff} />}
        </>
      )}
      {failure}
    </div>
  )
}

function Diff({ diff }: { diff: DatasetDiff }) {
  if (!diff.added.length && !diff.removed.length && !diff.changed.length) {
    return <p className="mt-3 text-ink-3">The same {diff.unchanged} cases on both sides.</p>
  }
  return (
    <div className="mt-3">
      <p className="text-ink-2">
        {diff.added.length} added, {diff.removed.length} removed, {diff.changed.length} changed, {diff.unchanged} the
        same.
      </p>
      <ul className="data mt-2 space-y-1 break-words">
        {diff.added.map((i) => (
          <li key={i.item_id} className="text-olive">
            added {line(i)}
          </li>
        ))}
        {diff.removed.map((i) => (
          <li key={i.item_id} className="text-oxide">
            removed {line(i)}
          </li>
        ))}
        {diff.changed.map((c) => (
          <li key={c.item_id} className="text-ink-2">
            changed {fields(c.before, c.after)}: {line(c.before)}
            <span className="block text-ink">now {line(c.after)}</span>
          </li>
        ))}
      </ul>
    </div>
  )
}

function line(i: DatasetItem): string {
  const answer = i.expected == null ? '' : `, expects ${preview(i.expected, 120)}`
  return `${preview(i.turns ?? i.input, 200)}${answer}`
}

/** Which fields differ, so a change the line above does not show is still named. */
export function fields(before: DatasetItem, after: DatasetItem): string {
  const names = {
    input: 'input',
    expected: 'expected answer',
    turns: 'turns',
    tool_mocks: 'tool mocks',
    scorers: 'scorers',
    metadata: 'metadata',
  } as const
  return (Object.keys(names) as (keyof typeof names)[])
    .filter((k) => JSON.stringify(before[k]) !== JSON.stringify(after[k]))
    .map((k) => names[k])
    .join(', ')
}
