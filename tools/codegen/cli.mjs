import { banner } from './lib.mjs'

const text = (s) => JSON.stringify(s).replace(/\\u([0-9a-f]{4})/g, '\\u{$1}')

/**
 * The endpoint table behind `mcpd api`.
 *
 * What the command needs and no more: where each argument goes, and the lines
 * `--list` prints. The full description of a type stays in the reference.
 */
export function emitCli(spec) {
  const args = (list) =>
    `&[${(list ?? [])
      .map((q) => {
        const required = !q.type.endsWith('?')
        return `Arg { name: ${text(q.name)}, kind: ${text(q.type.replace(/\?$/, ''))}, required: ${required}, about: ${text(q.doc)} }`
      })
      .join(', ')}]`
  const body = (ep) => {
    if (!ep.request) return 'None'
    const t = { ...spec.types, ...spec.entities }[ep.request.type.replace(/[\[\]?]/g, '')]
    return `Some(Body { kind: ${text(ep.request.type)}, fields: ${args(t?.fields)} })`
  }
  // One endpoint documents a query parameter beside its path ones.
  const inPath = (ep, p) => ep.path.includes(`{${p.name}}`)
  const rows = spec.endpoints.map(
    (ep) =>
      `    Endpoint { id: ${text(ep.id)}, tag: ${text(ep.tag)}, method: ${text(ep.method)}, path: ${text(ep.path)}, ` +
      `summary: ${text(ep.summary)}, auth: ${text(ep.auth)}, params: ${args(ep.params?.filter((p) => inPath(ep, p)))}, ` +
      `query: ${args([...(ep.params ?? []).filter((p) => !inPath(ep, p)), ...(ep.query ?? [])])}, body: ${body(ep)} },`,
  )
  return [
    banner('// '),
    '//! Every endpoint of the HTTP API, for `mcpd api`.',
    '',
    'use super::api_cli::{Arg, Body, Endpoint};',
    '',
    '#[rustfmt::skip]',
    'pub const ENDPOINTS: &[Endpoint] = &[',
    ...rows,
    '];',
    '',
  ].join('\n')
}
