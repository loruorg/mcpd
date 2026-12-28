/** The small pieces every workflow view draws with. */

import type { ReactNode } from 'react'

/** The tone a run's status takes: the signal colours are for state, not decoration. */
export const STATUS_TONE: Record<string, string> = {
  running: 'text-amber',
  succeeded: 'text-ink',
  failed: 'text-oxide',
  timed_out: 'text-oxide',
  cancelled: 'text-ink-3',
}

export const ATTEMPT_TONE: Record<string, string> = {
  pending: 'text-ink-3',
  leased: 'text-amber',
  started: 'text-amber',
  orphaned: 'text-oxide',
  succeeded: 'text-ink',
  failed: 'text-oxide',
  timed_out: 'text-oxide',
  skipped: 'text-ink-3',
  suspended: 'text-amber',
}

/** A wire value as words. */
export const words = (v: string) => v.replace(/_/g, ' ')

export function Fact({ label, value, muted, tone }: { label: string; value: string; muted?: boolean; tone?: string }) {
  return (
    <div className="min-w-0">
      <dt className="legend text-ink-3">{label}</dt>
      <dd className={`data truncate text-[0.8125rem] ${tone ?? (muted ? 'text-ink-3' : 'text-ink')}`} title={value}>
        {value}
      </dd>
    </div>
  )
}

export function Payload({ label, value }: { label: string; value: unknown }) {
  if (value === undefined || value === null) return null
  const text = typeof value === 'string' ? value : JSON.stringify(value, null, 2)
  return (
    <div className="mt-4">
      <p className="legend text-ink-3">{label}</p>
      <pre className="data mt-1 max-h-[18rem] overflow-auto whitespace-pre-wrap break-words rounded-[2px] bg-well p-3 text-[0.75rem] leading-relaxed text-ink">
        {text}
      </pre>
    </div>
  )
}

/** A button the size of the text around it. */
export function Action({
  children,
  onClick,
  primary,
  disabled,
  type = 'button',
}: {
  children: ReactNode
  onClick?: () => void
  primary?: boolean
  disabled?: boolean
  type?: 'button' | 'submit'
}) {
  return (
    <button
      type={type}
      onClick={onClick}
      disabled={disabled}
      className={`btn h-9 px-3.5 text-[0.8125rem] disabled:opacity-50 ${primary ? 'btn-primary' : 'btn-secondary'}`}
    >
      {children}
    </button>
  )
}

export function Problem({ children }: { children: ReactNode }) {
  return (
    <p role="alert" className="mt-3 text-[0.8125rem] leading-relaxed text-oxide">
      {children}
    </p>
  )
}
