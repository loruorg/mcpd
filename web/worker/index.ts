/**
 * The Worker in front of the static build of mcpd.sh. The files in dist/ answer
 * every request. This adds what a file cannot do: the Markdown copy for a
 * client that asks for one, a 404 that names the closest pages, and the count
 * of agent reads. `run_worker_first` in wrangler.jsonc names what passes here.
 */
import { countAgent } from './agents.ts'
import { type Assets, forReader } from './readers.ts'

export interface Env {
  ASSETS: Assets
  /** A secret. Signs the counts for Micaforge. Without it, nothing is counted. */
  MICAFORGE_INGEST_KEY?: string
}

export default {
  async fetch(request: Request, env: Env, context: { waitUntil(work: Promise<unknown>): void }): Promise<Response> {
    const startedAt = Date.now()
    const response = await forReader(request, await env.ASSETS.fetch(request), env.ASSETS)
    countAgent(request, response, startedAt, env.MICAFORGE_INGEST_KEY, (work) => context.waitUntil(work))
    return response
  },
}
