/** One dataset: its cases, and every way to change them. */

import { useCallback, useEffect, useState } from 'react'
import type { Dataset, DatasetItem, DatasetItemChange } from '@/generated/types'
import { Empty, Section, when } from '../screen-kit'
import { datasets, preview } from './api'
import { CaseForm } from './CaseForm'
import { DatasetForm } from './DatasetForm'
import { Remove, useAction } from './form'
import { ImportForm } from './ImportForm'
import { fields, Versions } from './Versions'

type Tool = 'add' | 'import' | 'versions' | 'settings'

const TOOLS: [Tool, string][] = [
  ['add', 'add a case'],
  ['import', 'import a file'],
  ['versions', 'versions'],
  ['settings', 'name and schemas'],
]

/** How many cases the table draws at once. */
const PAGE = 100

export function DatasetPanel({
  endpoint,
  dataset,
  onChanged,
  onDeleted,
  onOpenTrace,
}: {
  endpoint: string
  dataset: Dataset
  onChanged: () => void
  onDeleted: () => void
  onOpenTrace: (id: string) => void
}) {
  const id = dataset.dataset_id
  const [items, setItems] = useState<DatasetItem[] | null>(null)
  const [tool, setTool] = useState<Tool | null>(null)
  const [open, setOpen] = useState<string | null>(null)
  const [shown, setShown] = useState(PAGE)
  const [changes, setChanges] = useState(0)
  const { run, failure } = useAction()

  const load = useCallback(
    () => run(async () => setItems(await datasets.items(id, null, { endpoint }))),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [id, endpoint],
  )
  useEffect(load, [load])
  const changed = () => {
    load()
    setChanges((n) => n + 1)
    onChanged()
  }

  const remove = () =>
    run(async () => {
      await datasets.remove(id, { endpoint })
      onDeleted()
    })

  return (
    <Section
      title={`Cases in ${dataset.name}`}
      aside={
        <span className="flex flex-wrap items-baseline gap-4 text-[0.8125rem]">
          {TOOLS.map(([t, label]) => (
            <button
              key={t}
              type="button"
              className="link"
              aria-expanded={tool === t}
              onClick={() => setTool(tool === t ? null : t)}
            >
              {label}
            </button>
          ))}
          <Remove
            label="delete dataset"
            confirm={`Delete ${dataset.name}, its ${dataset.item_count} cases and every version?`}
            onConfirm={remove}
          />
        </span>
      }
    >
      {tool && (
        <div className="mb-4">
          {tool === 'add' && <CaseForm endpoint={endpoint} datasetId={id} onSaved={changed} />}
          {tool === 'import' && <ImportForm endpoint={endpoint} datasetId={id} onImported={changed} />}
          {tool === 'versions' && <Versions endpoint={endpoint} datasetId={id} changed={changes} />}
          {tool === 'settings' && (
            <DatasetForm
              endpoint={endpoint}
              project={dataset.correlation.project}
              dataset={dataset}
              onSaved={() => {
                setTool(null)
                onChanged()
              }}
            />
          )}
        </div>
      )}
      {failure}
      {items === null ? (
        !failure && <Empty>Reading…</Empty>
      ) : items.length === 0 ? (
        <Empty>This dataset holds no case yet. Add one, import a file, or capture runs from the run list.</Empty>
      ) : (
        <>
          <div className="panel overflow-x-auto">
            <table className="w-full text-left text-[0.8125rem]">
              <thead className="legend text-ink-3">
                <tr>
                  <th className="px-3 py-2">Input</th>
                  <th className="px-3 py-2">Expected</th>
                  <th className="px-3 py-2">From run</th>
                  <th className="px-3 py-2">
                    <span className="sr-only">Actions</span>
                  </th>
                </tr>
              </thead>
              <tbody>
                {items.slice(0, shown).map((it) => (
                  <Case
                    key={it.item_id}
                    endpoint={endpoint}
                    item={it}
                    open={open === it.item_id}
                    onToggle={() => setOpen(open === it.item_id ? null : it.item_id)}
                    onChanged={changed}
                    onOpenTrace={onOpenTrace}
                  />
                ))}
              </tbody>
            </table>
          </div>
          {items.length > shown && (
            <button type="button" className="link mt-3 text-[0.8125rem]" onClick={() => setShown((n) => n + PAGE)}>
              show more, {items.length - shown} left
            </button>
          )}
        </>
      )}
    </Section>
  )
}

function Case({
  endpoint,
  item,
  open,
  onToggle,
  onChanged,
  onOpenTrace,
}: {
  endpoint: string
  item: DatasetItem
  open: boolean
  onToggle: () => void
  onChanged: () => void
  onOpenTrace: (id: string) => void
}) {
  const { run, failure } = useAction()
  const remove = (purge: boolean) =>
    run(async () => {
      await datasets.removeItem(item.dataset_id, item.item_id, purge, { endpoint })
      onChanged()
    })
  const turns = item.turns?.length ?? 0
  return (
    <>
      <tr className="border-t border-scribe align-top">
        <td className="data max-w-[32rem] px-3 py-1.5 break-words">
          {turns > 0 ? `${turns} turns, from ${preview(item.turns![0].input)}` : preview(item.input)}
        </td>
        <td className="data max-w-[32rem] px-3 py-1.5 break-words text-ink-2">
          {item.expected == null ? 'open-ended' : preview(item.expected)}
        </td>
        <td className="px-3 py-1.5">
          {item.source_trace_id && (
            <button type="button" className="link" onClick={() => onOpenTrace(item.source_trace_id!)}>
              open
            </button>
          )}
        </td>
        <td className="px-3 py-1.5 text-right whitespace-nowrap">
          <button type="button" className="link" aria-expanded={open} onClick={onToggle}>
            {open ? 'close' : 'edit'}
          </button>
        </td>
      </tr>
      {open && (
        <tr>
          <td colSpan={4} className="px-3 pt-1 pb-4">
            <CaseForm endpoint={endpoint} datasetId={item.dataset_id} item={item} onSaved={onChanged} />
            <p className="mt-3 flex flex-wrap items-baseline gap-4 text-[0.8125rem]">
              <Remove
                label="delete case"
                confirm="Delete this case? Its history and frozen versions keep it."
                onConfirm={() => remove(false)}
              />
              <Remove
                label="delete it everywhere"
                confirm="Delete this case, its history and its content in every frozen version?"
                onConfirm={() => remove(true)}
              />
            </p>
            {failure}
            <History endpoint={endpoint} item={item} />
          </td>
        </tr>
      )}
    </>
  )
}

function History({ endpoint, item }: { endpoint: string; item: DatasetItem }) {
  const [changes, setChanges] = useState<DatasetItemChange[] | null>(null)
  const { run, failure } = useAction()
  useEffect(
    () => run(async () => setChanges(await datasets.history(item.dataset_id, item.item_id, { endpoint }))),
    // Read again when the case changes: that is when there is a new row.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [item, endpoint],
  )
  if (failure) return failure
  if (!changes?.length) return null
  return (
    <ol className="mt-4 space-y-1 text-[0.8125rem] text-ink-2">
      {changes.map((c, i) => {
        const before = changes[i + 1]?.item
        return (
          <li key={c.change_id}>
            <span className="data text-ink-3">{when(c.changed_at)}</span> {c.change}
            {c.change === 'updated' && before && ` ${fields(before, c.item)}`}
            {c.changed_by && <span className="data text-ink-3"> by {c.changed_by}</span>}
          </li>
        )
      })}
    </ol>
  )
}
