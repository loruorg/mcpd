/** What a project sets up for evaluation, and the scoring it asks for by hand. */

import { request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import type {
  CreateEvaluationRuleRequest,
  CreateScorerDefinitionRequest,
  EvaluationRule,
  ScoreRunRequest,
  ScoreRunResult,
  ScorerDefinition,
  ThreadScoreRequest,
} from '@/generated/types'

const enc = encodeURIComponent

export const evaluations = {
  definitions: (project: string, o?: ClientOptions) =>
    request<ScorerDefinition[]>(`/v1/api/scorer-definitions?project=${enc(project)}`, o),
  saveDefinition: (project: string, body: CreateScorerDefinitionRequest, o?: ClientOptions) =>
    request<ScorerDefinition>(`/v1/api/scorer-definitions?project=${enc(project)}`, o, body),
  rules: (project: string, o?: ClientOptions) =>
    request<EvaluationRule[]>(`/v1/api/evaluation-rules?project=${enc(project)}`, o),
  saveRule: (project: string, body: CreateEvaluationRuleRequest, o?: ClientOptions) =>
    request<EvaluationRule>(`/v1/api/evaluation-rules?project=${enc(project)}`, o, body),
  scoreRuns: (body: ScoreRunRequest, o?: ClientOptions) => request<ScoreRunResult>('/v1/api/score', o, body),
  scoreThread: (project: string, thread: string, body: ThreadScoreRequest, o?: ClientOptions) =>
    request<ScoreRunResult>(`/v1/api/threads/${enc(thread)}/score?project=${enc(project)}`, o, body),
}
