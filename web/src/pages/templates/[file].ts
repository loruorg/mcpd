/** Each template as a file to download. */
import type { APIRoute } from 'astro'
import { TEMPLATES } from '@/lib/templates'

export const getStaticPaths = () => TEMPLATES.map((t) => ({ params: { file: t.file }, props: { code: t.code } }))

export const GET: APIRoute = ({ props }) =>
  new Response(props.code as string, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } })
