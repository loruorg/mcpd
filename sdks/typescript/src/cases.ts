/**
 * The dataset case a target is answering, and the tools it may call there
 * (SDK contract 5.2).
 */

import type { DatasetItem, ToolMock } from './generated.js'
import { McpdError } from './transport.js'

/** What `mcpd.currentCase()` returns inside an experiment's target. */
export interface CurrentCase {
  /** The case, as the daemon stores it. */
  item: DatasetItem
  /** Which turn is being answered, from 1, for a case with `turns`. */
  turn?: number
  /** The thread every turn of the case runs on, for a case with `turns`. */
  threadId?: string
}

/** The attribute a tool call answered from a case's `toolMocks` carries. */
export const TOOL_MOCKED_ATTRIBUTE = 'mcpd.tool_mocked'

/** Raised by `callTool` for a tool the case declares no mock for. */
export class UndeclaredToolError extends McpdError {
  constructor(tool: string, item: DatasetItem) {
    const declared = [...new Set((item.toolMocks ?? []).map((m) => m.tool))]
    super(
      `case ${item.itemId} has no mock for this call to the tool "${tool}", and a case with toolMocks runs no real tool` +
        (declared.length > 0 ? `. It declares: ${declared.join(', ')}` : '') +
        '. Add a mock for it, or remove toolMocks from the case',
    )
    this.name = 'UndeclaredToolError'
  }
}

/**
 * The mock that answers a call: one with exactly these arguments before one
 * that takes any.
 */
export function mockFor(item: DatasetItem, tool: string, input: unknown): ToolMock | undefined {
  const mocks = (item.toolMocks ?? []).filter((m) => m.tool === tool)
  const has = (m: ToolMock) => m.input !== undefined && m.input !== null
  return mocks.find((m) => has(m) && sameJson(m.input, input)) ?? mocks.find((m) => !has(m))
}

/** Whether two values are the same JSON, whatever order their keys are in. */
export function sameJson(a: unknown, b: unknown): boolean {
  return canonical(a) === canonical(b)
}

function canonical(value: unknown): string {
  return (
    JSON.stringify(value, (_key, v: unknown) =>
      v !== null && typeof v === 'object' && !Array.isArray(v)
        ? Object.fromEntries(Object.entries(v).sort(([x], [y]) => (x < y ? -1 : x > y ? 1 : 0)))
        : v,
    ) ?? 'null'
  )
}
