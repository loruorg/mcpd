/**
 * Counts the pages that crawlers and AI agents read. They run no script, so
 * the page's own counter never sees them. People are counted by the page.
 */
import { Micaforge, isAgent } from '@micaforge/sdk-server'

/** Public: every page carries it too (`src/layouts/Base.astro`). */
const SITE_ID = 59
const HOST = 'https://api.micaforge.com'

/** Counts the request of a known crawler or agent, with the status it got. */
export function countAgent(
  request: Request,
  response: Response,
  startedAt: number,
  ingestKey: string | undefined,
  waitUntil: (work: Promise<unknown>) => void,
): void {
  const userAgent = request.headers.get('user-agent') ?? ''
  if (!ingestKey || !isAgent(userAgent)) return
  const url = new URL(request.url)
  // One client for each request: the send must end inside the request that started it.
  const client = new Micaforge({ host: HOST, siteId: SITE_ID, ingestKey, retries: 0, flushOnExit: false, logger: null })
  client.agentHit({
    timestamp: startedAt,
    userAgent,
    method: request.method,
    hostname: url.hostname,
    // Without the query, which can hold what a person typed.
    pathname: url.pathname,
    status: response.status,
    durationMs: Date.now() - startedAt,
    contentType: response.headers.get('content-type') ?? undefined,
    ip: request.headers.get('cf-connecting-ip') ?? undefined,
  })
  waitUntil(client.flush())
}
