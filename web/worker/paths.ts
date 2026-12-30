/** The address of a page's Markdown copy, for the build and for the Worker. */
export const copyPath = (route: string): string => (route === '/' ? '/index.md' : `${route}.md`)

/** The page a copy's address names. */
export const pageOf = (copy: string): string => (copy === '/index.md' ? '/' : copy.replace(/\.md$/, ''))
