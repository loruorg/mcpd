/** The calls the experiment screens make. */

import { request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import type {
  Definition,
  Experiment,
  ExperimentResults,
  ExperimentVerdict,
  PassMarks,
  RunExperimentRequest,
  UpdateExperimentRequest,
} from '@/generated/types'

const enc = encodeURIComponent
const at = (project: string, id: string, rest = '') =>
  `/v1/api/experiments/${enc(id)}${rest}?project=${enc(project)}`

export const experiments = {
  results: (project: string, id: string, o: ClientOptions) =>
    request<ExperimentResults>(at(project, id, '/results'), o),
  decide: (project: string, id: string, marks: PassMarks, o: ClientOptions) =>
    request<ExperimentVerdict>(at(project, id, '/verdict'), o, { pass_marks: marks }),
  update: (project: string, id: string, change: UpdateExperimentRequest, o: ClientOptions) =>
    request<Experiment>(at(project, id), o, change, 'PATCH'),
  remove: (project: string, id: string, o: ClientOptions) =>
    request<{ deleted: number }>(at(project, id), o, undefined, 'DELETE'),
  run: (body: Partial<RunExperimentRequest>, o: ClientOptions) =>
    request<Experiment>('/v1/api/experiments/run', o, body),
  definitions: (project: string, o: ClientOptions) =>
    request<Definition[]>(`/v1/api/definitions?project=${enc(project)}`, o),
}
