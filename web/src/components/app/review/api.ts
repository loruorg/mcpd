/** The review queue, and the questions a project asks its reviewers. */

import { request } from '@/lib/api'
import type { ClientOptions } from '@/lib/api'
import type {
  AnnotationFields,
  ReviewItem,
  ReviewQueueResponse,
  UpdateAnnotationFieldsRequest,
  UpdateReviewItemRequest,
} from '@/generated/types'

const enc = encodeURIComponent

export const review = {
  queue: (project: string, filter: { status?: string; assignee?: string }, o?: ClientOptions) => {
    const p = new URLSearchParams({ project })
    if (filter.status) p.set('status', filter.status)
    if (filter.assignee) p.set('assignee', filter.assignee)
    return request<ReviewQueueResponse>(`/v1/api/review-queue?${p}`, o)
  },
  update: (project: string, id: string, body: UpdateReviewItemRequest, o?: ClientOptions) =>
    request<ReviewItem>(`/v1/api/review-queue/${enc(id)}?project=${enc(project)}`, o, body, 'PATCH'),
  fields: (project: string, o?: ClientOptions) =>
    request<AnnotationFields>(`/v1/api/annotation-fields?project=${enc(project)}`, o),
  saveFields: (project: string, body: UpdateAnnotationFieldsRequest, o?: ClientOptions) =>
    request<AnnotationFields>(`/v1/api/annotation-fields?project=${enc(project)}`, o, body, 'PUT'),
}
