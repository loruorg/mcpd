/**
 * The address of a page the daemon answered with, checked before the browser
 * goes there. `?daemon=` can name any server, so the answer is not trusted:
 * only http and https are pages.
 */
export function webAddress(answered: string): string {
  const url = URL.canParse(answered) ? new URL(answered) : null
  if (url?.protocol !== 'https:' && url?.protocol !== 'http:') {
    throw new Error('The daemon answered with an address that is not a web page. Check the daemon this page is connected to.')
  }
  return url.href
}
