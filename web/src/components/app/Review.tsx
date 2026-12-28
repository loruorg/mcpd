/**
 * The review queue.
 *
 * Runs a person should look at, queued from the run panel or the API. The
 * queue opens on what is pending; each row opens its run, takes an assignee,
 * and is marked reviewed with what was found, or dismissed. A project that has
 * annotation fields asks for its answers beside the note. Every change is
 * kept by the daemon as a new version of the item.
 */

import { useEffect, useState } from 'react'
import type {
  AnnotationField,
  AnnotationFields,
  ReviewItem,
  ReviewQueueResponse,
  ReviewStatus,
  UpdateReviewItemRequest,
} from '@/generated/types'
import { Disconnected } from './Explorer'
import { useConnection } from './shell'
import { Empty, Failure, message, Section, Toolbar, when } from './screen-kit'
import type { ScreenProps } from './screen-kit'
import { AnswerFields, answersOf, draftOf } from './review/AnswerFields'
import { review } from './review/api'
import { FieldsEditor } from './review/FieldsEditor'

export default function Review({ endpoint, onEndpoint, project, onProject, onOpenTrace }: ScreenProps) {
  const { conn, projects, retry } = useConnection(endpoint, onEndpoint)
  const [status, setStatus] = useState<ReviewStatus | ''>('pending')
  const [assignee, setAssignee] = useState('')
  const [queue, setQueue] = useState<ReviewQueueResponse | null>(null)
  const [fields, setFields] = useState<AnnotationFields | null>(null)
  const [editing, setEditing] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [tick, setTick] = useState(0)

  useEffect(() => {
    if (conn.state !== 'connected') return
    const ac = new AbortController()
    setEditing(false)
    review
      .fields(project, { endpoint, signal: ac.signal })
      .then(setFields)
      .catch((e) => {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      })
    return () => ac.abort()
  }, [conn.state, endpoint, project])

  useEffect(() => {
    if (conn.state !== 'connected') return
    const ac = new AbortController()
    review
      .queue(project, { status, assignee: assignee.trim() }, { endpoint, signal: ac.signal })
      .then((q) => {
        setQueue(q)
        setError(null)
      })
      .catch((e) => {
        if ((e as Error).name !== 'AbortError') setError(message(e))
      })
    return () => ac.abort()
  }, [conn.state, endpoint, project, status, assignee, tick])

  if (conn.state !== 'connected') {
    return <Disconnected conn={conn} endpoint={endpoint} onEndpoint={onEndpoint} onRetry={retry} />
  }

  const update = (item: ReviewItem, body: UpdateReviewItemRequest) =>
    review
      .update(project, item.review_id, body, { endpoint })
      .then(() => {
        setError(null)
        setTick((t) => t + 1)
      })
      .catch((e) => setError(message(e)))

  return (
    <div className="min-h-[calc(100vh-11rem)]">
      <Toolbar
        health={conn.health}
        endpoint={endpoint}
        projects={projects}
        project={project}
        onProject={onProject}
        status={queue ? `${queue.pending} pending` : ''}
      >
        <select
          className="field"
          aria-label="Status"
          value={status}
          onChange={(e) => setStatus(e.target.value as ReviewStatus | '')}
        >
          <option value="pending">pending</option>
          <option value="reviewed">reviewed</option>
          <option value="dismissed">dismissed</option>
          <option value="">every status</option>
        </select>
        <input
          className="field w-36"
          aria-label="Assignee"
          placeholder="anyone"
          value={assignee}
          onChange={(e) => setAssignee(e.target.value)}
        />
      </Toolbar>
      <div className="mx-auto max-w-[86rem] px-4 py-6 sm:px-6">
        {error && <Failure title="Request refused" error={error} />}
        <Section
          title="Review queue"
          aside={
            fields && (
              <button
                type="button"
                className="link text-[0.8125rem]"
                aria-expanded={editing}
                onClick={() => setEditing((e) => !e)}
              >
                annotation fields{fields.fields.length > 0 && ` (${fields.fields.length})`}
              </button>
            )
          }
        >
          {editing && fields && (
            <div className="mb-6">
              <FieldsEditor
                key={`${project}-${fields.version}`}
                endpoint={endpoint}
                project={project}
                stored={fields}
                onSaved={(f) => {
                  setFields(f)
                  setEditing(false)
                }}
              />
            </div>
          )}
          {queue && queue.items.length === 0 ? (
            <Empty>
              Nothing here. Queue a run from its panel with &ldquo;queue for review&rdquo;, or with{' '}
              <code>POST /v1/api/review-queue</code>.
            </Empty>
          ) : (
            <div className="panel overflow-x-auto">
              <table className="w-full text-left text-[0.8125rem]">
                <thead className="legend text-ink-3">
                  <tr>
                    <th className="px-3 py-2">Queued</th>
                    <th className="px-3 py-2">Run</th>
                    <th className="px-3 py-2">Status</th>
                    <th className="px-3 py-2">Assignee</th>
                    <th className="px-3 py-2">Note</th>
                    <th className="px-3 py-2" />
                  </tr>
                </thead>
                <tbody>
                  {queue?.items.map((i) => (
                    <Row
                      key={i.review_id}
                      item={i}
                      fields={fields?.fields ?? []}
                      onOpenTrace={onOpenTrace}
                      onUpdate={(b) => update(i, b)}
                      onRefused={setError}
                    />
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </Section>
      </div>
    </div>
  )
}

function Row({
  item,
  fields,
  onOpenTrace,
  onUpdate,
  onRefused,
}: {
  item: ReviewItem
  fields: AnnotationField[]
  onOpenTrace: (id: string) => void
  onUpdate: (body: UpdateReviewItemRequest) => void
  onRefused: (why: string) => void
}) {
  const [note, setNote] = useState(item.note ?? '')
  const [who, setWho] = useState(item.assignee ?? '')
  const [answers, setAnswers] = useState(() => draftOf(item.annotations))
  const tone = item.status === 'pending' ? 'text-amber' : item.status === 'reviewed' ? 'text-olive' : 'text-ink-3'
  const save = (status?: ReviewStatus) => {
    try {
      const annotations = fields.length ? answersOf(fields, answers) : undefined
      onUpdate({ status, note, annotations })
    } catch (e) {
      onRefused(message(e))
    }
  }
  return (
    <>
      <tr className="border-t border-scribe align-middle">
        <td className="data px-3 py-1.5 whitespace-nowrap" title={`changed ${when(item.updated_at)}`}>
          {when(item.created_at)}
        </td>
        <td className="px-3 py-1.5">
          <button type="button" className="link data" onClick={() => onOpenTrace(item.trace_id)}>
            {item.trace_id.slice(0, 12)}
          </button>
        </td>
        <td className={`px-3 py-1.5 ${tone}`}>{item.status}</td>
        <td className="px-3 py-1.5">
          <input
            className="field w-28"
            aria-label="Assignee"
            value={who}
            onChange={(e) => setWho(e.target.value)}
            onBlur={() => who !== (item.assignee ?? '') && onUpdate({ assignee: who })}
          />
        </td>
        <td className="px-3 py-1.5">
          <input
            className="field w-full min-w-48"
            aria-label="Note"
            value={note}
            onChange={(e) => setNote(e.target.value)}
            placeholder="What you found"
          />
        </td>
        <td className="px-3 py-1.5 whitespace-nowrap">
          <button type="button" className="link" onClick={() => save('reviewed')}>
            reviewed
          </button>{' '}
          <button type="button" className="link text-ink-3" onClick={() => onUpdate({ status: 'dismissed', note })}>
            dismiss
          </button>
        </td>
      </tr>
      {fields.length > 0 && (
        <tr>
          <td />
          <td colSpan={5} className="px-3 pt-1 pb-4">
            <AnswerFields fields={fields} draft={answers} onChange={setAnswers} />
            <button type="button" className="link mt-3" onClick={() => save()}>
              save the answers
            </button>
          </td>
        </tr>
      )}
    </>
  )
}
