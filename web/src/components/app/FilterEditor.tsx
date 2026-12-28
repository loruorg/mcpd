/**
 * The combined filter, edited as rules under all, any or none.
 *
 * It writes the document `POST /v1/api/traces/query` reads, so what it builds
 * works unchanged in a program, a monitor and a dashboard. The editor knows
 * which operators suit a field, so a filter it can build is one the daemon
 * takes, apart from the limit on what one filter may cost.
 */

import { useState } from 'react'
import * as Dialog from '@radix-ui/react-dialog'
import type { FilterOp, QuerySource } from '@/generated/types'
import { FIELDS, fieldOf, newGroup, newRule, numeric, OPERATORS, opLabel, takesList, toFilter, toGroup } from '@/lib/filter'
import type { FieldDef, Filter, Group, Rule } from '@/lib/filter'
import { CrossMark, useDiscovery, ValueField } from './list-ui'

interface Scope {
  endpoint: string
  project: string
}

const SMALL = 'field py-1 text-[0.8125rem]'
const QUIET = 'legend px-1 py-1 text-[0.5625rem] text-ink-3 transition-colors hover:text-ink'

function RemoveButton({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-label={label}
      title={label}
      className="grid h-6 w-6 shrink-0 place-items-center text-ink-3 transition-colors hover:text-oxide"
    >
      <CrossMark />
    </button>
  )
}

/** One value, or the several an `is one of` takes. */
function RuleValue({ rule, def, scope, onChange }: { rule: Rule; def: FieldDef; scope: Scope; onChange: (values: string[]) => void }) {
  const [typed, setTyped] = useState('')
  const found = useDiscovery(scope.endpoint, scope.project, def.facet, typed, Boolean(def.facet))
  const many = takesList(rule.op)

  if (rule.op === 'exists') return null
  if (!many && (def.options || def.kind === 'flag')) {
    const options = def.options ?? ['true', 'false']
    return (
      <select value={rule.values[0] ?? ''} onChange={(e) => onChange([e.target.value])} aria-label="Value" className={SMALL}>
        <option value="" disabled>
          choose
        </option>
        {options.map((o) => (
          <option key={o}>{o}</option>
        ))}
      </select>
    )
  }
  const discovery = def.options
    ? { values: def.options.filter((o) => !rule.values.includes(o)), state: 'ready' as const, note: null }
    : def.facet
      ? found
      : undefined
  return (
    <span className="well flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1 px-2.5 py-1">
      {many &&
        rule.values.map((v) => (
          <span key={v} className="flex items-center gap-1">
            <span className="data text-[0.8125rem] text-ink">{v}</span>
            <button
              type="button"
              onClick={() => onChange(rule.values.filter((x) => x !== v))}
              aria-label={`Remove ${v}`}
              className="grid h-4 w-4 place-items-center text-ink-3 transition-colors hover:text-oxide"
            >
              <CrossMark size={7} />
            </button>
          </span>
        ))}
      <ValueField
        // A list field empties itself after each value, a single one keeps it.
        value={many ? '' : (rule.values[0] ?? '')}
        clearAfter={many}
        onCommit={(v) => {
          const text = v.trim()
          if (!many) onChange([text])
          else if (text && !rule.values.includes(text)) onChange([...rule.values, text])
        }}
        onTyping={setTyped}
        label="Value"
        placeholder={many && rule.values.length ? 'and' : def.kind === 'time' ? '-24h' : numeric(def.kind, rule.op) ? '0' : 'value'}
        numeric={numeric(def.kind, rule.op)}
        discovery={discovery}
        width={many ? 'w-[7rem]' : 'w-[11rem]'}
      />
    </span>
  )
}

function RuleRow({
  rule,
  source,
  scope,
  onChange,
  onRemove,
}: {
  rule: Rule
  source: QuerySource
  scope: Scope
  onChange: (r: Rule) => void
  onRemove: () => void
}) {
  const def = fieldOf(source, rule.field)
  const ops = OPERATORS[def?.kind ?? 'text']
  return (
    <div className="flex flex-wrap items-center gap-2 py-1">
      <select
        value={rule.field}
        onChange={(e) => onChange({ ...newRule(source, e.target.value), id: rule.id })}
        aria-label="Field"
        className={SMALL}
      >
        {!def && <option>{rule.field}</option>}
        {FIELDS[source].map((f) => (
          <option key={f.name}>{f.name}</option>
        ))}
      </select>
      {def?.kind === 'json' && (
        <span className="well px-2.5 py-1">
          <ValueField
            value={rule.key}
            onCommit={(key) => onChange({ ...rule, key })}
            label={`${rule.field} key`}
            placeholder="key"
            width="w-[7rem]"
          />
        </span>
      )}
      <select
        value={rule.op}
        onChange={(e) => {
          const op = e.target.value as FilterOp
          onChange({ ...rule, op, values: takesList(op) ? rule.values : rule.values.slice(0, 1) })
        }}
        aria-label="Comparison"
        className={SMALL}
      >
        {ops.map((op) => (
          <option key={op} value={op}>
            {opLabel(op, def?.kind ?? 'text')}
          </option>
        ))}
      </select>
      {def && <RuleValue key={rule.field} rule={rule} def={def} scope={scope} onChange={(values) => onChange({ ...rule, values })} />}
      <RemoveButton label={`Remove the condition on ${rule.field}`} onClick={onRemove} />
    </div>
  )
}

/** What a group of another signal than its parent's asks about. */
const ABOUT: Partial<Record<QuerySource, string>> = {
  spans: 'One step of the run matches',
  traces: 'The run of the step matches',
}

export function GroupEditor({
  group,
  scope,
  parent,
  onChange,
  onRemove,
}: {
  group: Group
  scope: Scope
  /** The signal of the group this one is in, absent on the outermost. */
  parent?: QuerySource
  onChange: (g: Group) => void
  onRemove?: () => void
}) {
  const { source, items } = group
  const set = (next: Group['items']) => onChange({ ...group, items: next })
  const add = (item: Rule | Group) => set([...items, item])
  const replace = (item: Rule | Group) => set(items.map((i) => (i.id === item.id ? item : i)))
  const other: QuerySource | null = source === 'traces' ? 'spans' : source === 'spans' ? 'traces' : null

  return (
    <div className={parent ? 'pl-5' : ''}>
      <div className="flex flex-wrap items-center gap-2 py-1 text-[0.8125rem] text-ink-2">
        {parent && parent !== source ? ABOUT[source] : 'Match'}
        <select
          value={group.match}
          onChange={(e) => onChange({ ...group, match: e.target.value as Group['match'] })}
          aria-label="How the conditions combine"
          className={SMALL}
        >
          <option value="all">all of these</option>
          <option value="any">any of these</option>
          <option value="none">none of these</option>
        </select>
        {onRemove && <RemoveButton label="Remove this group" onClick={onRemove} />}
      </div>
      {items.map((item) =>
        item.type === 'rule' ? (
          <RuleRow
            key={item.id}
            rule={item}
            source={source}
            scope={scope}
            onChange={replace}
            onRemove={() => set(items.filter((i) => i.id !== item.id))}
          />
        ) : (
          <GroupEditor
            key={item.id}
            group={item}
            scope={scope}
            parent={source}
            onChange={replace}
            onRemove={() => set(items.filter((i) => i.id !== item.id))}
          />
        ),
      )}
      <div className="flex flex-wrap items-center gap-3 pb-2 pt-1">
        <button type="button" className={QUIET} onClick={() => add(newRule(source))}>
          + condition
        </button>
        <button type="button" className={QUIET} onClick={() => add(newGroup(source, [newRule(source)], 'any'))}>
          + group
        </button>
        {other && parent !== other && (
          <button type="button" className={QUIET} onClick={() => add(newGroup(other, [newRule(other, 'name')]))}>
            {other === 'spans' ? '+ a step where' : '+ the run where'}
          </button>
        )}
      </div>
    </div>
  )
}

/** The editor in a dialog, opened by `trigger`. Nothing is applied until it is asked for. */
export function FilterDialog({
  filter,
  source,
  scope,
  onApply,
  trigger,
}: {
  filter: Filter | null
  source: QuerySource
  scope: Scope
  onApply: (f: Filter | null) => void
  trigger: React.ReactNode
}) {
  const [open, setOpen] = useState(false)
  const [group, setGroup] = useState<Group>(() => newGroup(source))
  const [copied, setCopied] = useState(false)
  const made = toFilter(group)

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (next) {
          const g = toGroup(filter, source)
          setGroup(g.items.length ? g : { ...g, items: [newRule(source, 'name')] })
          setCopied(false)
        }
        setOpen(next)
      }}
    >
      <Dialog.Trigger asChild>{trigger}</Dialog.Trigger>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-50" style={{ background: 'var(--scrim)' }} />
        <Dialog.Content
          aria-describedby={undefined}
          className="panel-raised fixed left-1/2 top-1/2 z-50 grid max-h-[min(42rem,calc(100vh-3rem))] w-[min(48rem,calc(100vw-1.5rem))] -translate-x-1/2 -translate-y-1/2 grid-rows-[auto_minmax(0,1fr)_auto] overflow-hidden"
          style={{ background: 'var(--color-panel-2)', boxShadow: 'var(--shadow-float)' }}
        >
          <header className="flex items-center px-5 pb-1 pt-4">
            <Dialog.Title className="display text-[1.0625rem]">Advanced filter</Dialog.Title>
            <Dialog.Close
              aria-label="Close"
              className="ml-auto grid h-6 w-6 place-items-center text-ink-3 transition-colors hover:text-ink"
            >
              <CrossMark size={10} />
            </Dialog.Close>
          </header>
          <div className="overflow-y-auto px-5 py-2">
            <GroupEditor group={group} scope={scope} onChange={setGroup} />
          </div>
          <footer className="flex flex-wrap items-center gap-3 px-5 pb-4 pt-2">
            <button
              type="button"
              className="btn-primary px-4 py-2 text-[0.8125rem]"
              onClick={() => {
                onApply(made)
                setOpen(false)
              }}
            >
              Apply
            </button>
            <button
              type="button"
              className={QUIET}
              disabled={!made}
              title="The filter as the query endpoints and the SDKs take it"
              onClick={() => {
                void navigator.clipboard.writeText(JSON.stringify(made, null, 2)).then(() => setCopied(true))
              }}
            >
              {copied ? 'copied' : 'copy as json'}
            </button>
            <button type="button" className={`${QUIET} ml-auto`} onClick={() => setGroup(newGroup(source))}>
              clear
            </button>
          </footer>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
