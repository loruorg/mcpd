/**
 * Import a CSV or JSONL file.
 *
 * The daemon reads the file, not this page: a dry run answers with the
 * columns, the cases a mapping makes and the rows it cannot use, so what is
 * shown here is what an import stores.
 */

import { useEffect, useState } from 'react'
import type { ImportDatasetRequest, ImportDatasetResult, ImportFormat } from '@/generated/types'
import { datasets, preview } from './api'
import { Action, Field, useAction } from './form'

type Part = 'unused' | 'input' | 'expected' | 'item_id' | 'metadata'

const PARTS: [Part, string][] = [
  ['unused', 'by its name'],
  ['input', 'input'],
  ['expected', 'expected answer'],
  ['metadata', 'metadata'],
  ['item_id', 'case id'],
]

export function ImportForm({
  endpoint,
  datasetId,
  onImported,
}: {
  endpoint: string
  datasetId: string
  onImported: () => void
}) {
  const [file, setFile] = useState<{ name: string; format: ImportFormat; content: string } | null>(null)
  const [columns, setColumns] = useState<string[]>([])
  const [parts, setParts] = useState<Record<string, Part>>({})
  const [seen, setSeen] = useState<ImportDatasetResult | null>(null)
  const [done, setDone] = useState<string | null>(null)
  const { busy, run, failure } = useAction()

  const body = (dry_run: boolean): ImportDatasetRequest => {
    const of = (p: Part) => columns.filter((c) => parts[c] === p)
    return {
      format: file!.format,
      content: file!.content,
      mapping: { input: of('input'), expected: of('expected'), metadata: of('metadata'), item_id: of('item_id')[0] },
      dry_run,
    }
  }

  const choose = (f: File | undefined) => {
    if (!f) return
    setDone(null)
    setSeen(null)
    run(async () => {
      const content = await f.text()
      const format: ImportFormat = /\.(jsonl|ndjson)$/i.test(f.name) ? 'jsonl' : 'csv'
      setParts({})
      setColumns(format === 'csv' ? header(content) : keys(content))
      setFile({ name: f.name, format, content })
    })
  }

  useEffect(() => {
    if (!file) return
    setSeen(null)
    run(async () => {
      const r = await datasets.importFile(datasetId, body(true), { endpoint })
      setColumns(r.columns)
      setSeen(r)
    })
    // The preview follows the file and the mapping, and nothing else.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [file, parts])

  const store = () =>
    run(async () => {
      const r = await datasets.importFile(datasetId, body(false), { endpoint })
      setSeen(r)
      if (r.imported > 0) {
        setDone(`Imported ${r.imported} cases from ${file!.name}.`)
        setFile(null)
        onImported()
      }
    })

  return (
    <div className="panel p-4">
      <Field label="CSV or JSONL file" hint="A CSV needs a header row. At most 5,000 rows.">
        <input
          type="file"
          accept=".csv,.jsonl,.ndjson,text/csv"
          className="text-[0.8125rem]"
          onChange={(e) => choose(e.target.files?.[0])}
        />
      </Field>
      {file && columns.length > 0 && (
        <div className="mt-4 grid gap-x-4 gap-y-2 sm:grid-cols-2 lg:grid-cols-3">
          {columns.map((c) => (
            <label key={c} className="flex items-center justify-between gap-3 text-[0.8125rem]">
              <span className="data truncate">{c}</span>
              <select
                className="field"
                value={parts[c] ?? 'unused'}
                onChange={(e) => setParts((p) => ({ ...p, [c]: e.target.value as Part }))}
              >
                {PARTS.map(([v, label]) => (
                  <option key={v} value={v}>
                    {label}
                  </option>
                ))}
              </select>
            </label>
          ))}
        </div>
      )}
      {file && seen && (
        <div className="mt-4 text-[0.8125rem]">
          <p className="text-ink-2">
            {seen.rows} rows.{' '}
            {seen.errors.length === 0
              ? 'Every row makes a case. The first ones:'
              : 'Nothing is stored until every row can be. Fix these, or change the mapping:'}
          </p>
          <ul className="mt-2 space-y-1">
            {seen.errors.length > 0
              ? seen.errors.slice(0, 20).map((e) => (
                  <li key={e.line} className="text-oxide">
                    line {e.line}: {e.message}
                  </li>
                ))
              : seen.sample.map((s, i) => (
                  <li key={i} className="data break-words text-ink-2">
                    {preview(s.turns ?? s.input, 160)}
                    {s.expected != null && <span className="text-ink-3"> expects {preview(s.expected, 80)}</span>}
                  </li>
                ))}
          </ul>
          <div className="mt-3">
            <Action disabled={busy || seen.errors.length > 0} onClick={store}>
              {busy ? 'Importing…' : `Import ${seen.rows} cases`}
            </Action>
          </div>
        </div>
      )}
      {done && <p className="mt-3 text-[0.8125rem] text-ink-2">{done}</p>}
      {failure}
    </div>
  )
}

/** The columns to offer when the daemon cannot read the file without a mapping. */
function header(csv: string): string[] {
  const line = csv.replace(/^\uFEFF/, '').split(/\r?\n/, 1)[0] ?? ''
  const cells = line.match(/("([^"]|"")*"|[^,]*)(,|$)/g) ?? []
  const names = cells.map((c) => c.replace(/,$/, '').trim().replace(/^"|"$/g, '').replace(/""/g, '"').trim())
  return [...new Set(names.filter(Boolean))]
}

function keys(jsonl: string): string[] {
  try {
    const first: unknown = JSON.parse(jsonl.split(/\r?\n/).find((l) => l.trim()) ?? '')
    return first && typeof first === 'object' && !Array.isArray(first) ? Object.keys(first) : []
  } catch {
    return []
  }
}
