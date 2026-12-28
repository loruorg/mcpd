/** The labelled fields and buttons the dataset and experiment forms share. */

import { useState } from 'react'
import type { ReactNode } from 'react'
import { Failure, message } from '../screen-kit'

export function Field({ label, hint, children }: { label: string; hint?: string; children: ReactNode }) {
  return (
    <label className="block min-w-0 text-[0.8125rem] text-ink-2">
      {label}
      <span className="mt-1 block">{children}</span>
      {hint && <span className="mt-1 block text-[0.75rem] text-ink-3">{hint}</span>}
    </label>
  )
}

export function Area({
  label,
  hint,
  value,
  onChange,
  placeholder,
  tall,
}: {
  label: string
  hint?: string
  value: string
  onChange: (v: string) => void
  placeholder?: string
  tall?: boolean
}) {
  return (
    <Field label={label} hint={hint}>
      <textarea
        className={`field data block w-full ${tall ? 'min-h-28' : 'min-h-16'}`}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        spellCheck={false}
      />
    </Field>
  )
}

export function Action({
  children,
  onClick,
  disabled,
}: {
  children: ReactNode
  onClick: () => void
  disabled?: boolean
}) {
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={onClick}
      className="legend panel-raised px-3 py-2 text-ink transition-colors hover:bg-panel-3 disabled:text-ink-3"
    >
      {children}
    </button>
  )
}

/** A deletion that asks once, in place. */
export function Remove({ label, confirm, onConfirm }: { label: string; confirm: string; onConfirm: () => void }) {
  const [asking, setAsking] = useState(false)
  if (!asking) {
    return (
      <button type="button" className="link text-ink-3" onClick={() => setAsking(true)}>
        {label}
      </button>
    )
  }
  return (
    <span className="inline-flex flex-wrap items-baseline gap-x-3 text-ink-2" role="group" aria-label={confirm}>
      {confirm}
      <button
        type="button"
        className="link text-oxide"
        onClick={() => {
          setAsking(false)
          onConfirm()
        }}
      >
        {label}
      </button>
      <button type="button" className="link" onClick={() => setAsking(false)}>
        keep it
      </button>
    </span>
  )
}

/** One request at a time, and what the daemon said when it refused. */
export function useAction() {
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const run = (act: () => Promise<unknown>) => {
    setBusy(true)
    setError(null)
    Promise.resolve()
      .then(act)
      .catch((e) => setError(message(e)))
      .finally(() => setBusy(false))
  }
  return { busy, run, failure: error && <Failure title="Request refused" error={error} /> }
}
