#!/usr/bin/env bash
# Finding runs and counting them with no SDK: one filter over runs and their
# steps, then the same filter under an aggregate.
set -euo pipefail

export MCPD_ENDPOINT="${MCPD_ENDPOINT:-http://localhost:4317}"

# #region filter
# Runs of paying customers that did not succeed, and called the refund tool.
WANTED='{ "and": [
  { "field": "metadata.tier", "op": "in", "value": ["gold", "platinum"] },
  { "not": { "field": "outcome", "op": "eq", "value": "succeeded" } },
  { "some_span": { "field": "entity_name", "op": "eq", "value": "refund_order" } }
] }'

curl -s -X POST "$MCPD_ENDPOINT/v1/api/traces/query" \
  -H 'content-type: application/json' \
  -H "authorization: Bearer ${MCPD_API_KEY:-}" \
  -d "{ \"project\": \"support\", \"from\": \"-7d\", \"sort\": \"cost\",
        \"limit\": 20, \"filter\": $WANTED }"
# #endregion filter

# #region analytics
# The same runs per release: how many, and how slow, beside the week before.
curl -s -X POST "$MCPD_ENDPOINT/v1/api/analytics/query" \
  -H 'content-type: application/json' \
  -H "authorization: Bearer ${MCPD_API_KEY:-}" \
  -d "{ \"project\": \"support\", \"from\": \"-7d\", \"source\": \"traces\",
        \"filter\": $WANTED, \"group_by\": [\"release\"], \"compare_previous\": true,
        \"measures\": [ { \"agg\": \"count\" },
                        { \"agg\": \"p95\", \"field\": \"duration_ms\", \"label\": \"p95\" } ] }"
# #endregion analytics
