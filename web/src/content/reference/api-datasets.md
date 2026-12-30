---
title: "Datasets"
description: "The datasets endpoints of the mcpd HTTP API."
order: 11
generated: true
---

<!-- GENERATED FILE. DO NOT EDIT.  Produced from spec/mcpd.spec.json by tools/codegen. Edit the spec and run `make gen`. `make check` fails if this file drifts. -->


## List datasets

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/datasets</code></div>

Every dataset in the project, with its case count.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project to read. |

**Response:** `Dataset`

**Authentication:** an API key with `read` scope.

---

## Create a dataset

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/datasets</code></div>

A dataset is a named set of cases to run a version of an agent against. Only `name` is needed: without `dataset_id` mcpd assigns one, and it fills in `item_count`, `created_at` and the key's own project.

**Request body:** `Dataset`

**Response:** `Dataset`

**Authentication:** an API key with `write` scope.

---

## Change a dataset

<div class="endpoint"><span class="method method--patch">PATCH</span><code>/v1/api/datasets/{dataset_id}</code></div>

Renames a dataset, or sets the JSON Schemas its cases must satisfy. A schema is checked against the cases already stored, and refused when one of them does not satisfy it.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | Which dataset. |

**Request body:** `UpdateDatasetRequest`

**Response:** `Dataset`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No dataset with that id. |

**Authentication:** an API key with `write` scope.

---

## Delete a dataset

<div class="endpoint"><span class="method method--delete">DELETE</span><code>/v1/api/datasets/{dataset_id}</code></div>

Deletes the dataset, its cases, their history and every frozen version. Experiments that ran against it keep their runs and scores, and no longer show an expected answer. Recorded in the audit log.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | Which dataset. |

**Response:** `DeleteResult`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No dataset with that id. |

**Authentication:** an API key with `write` scope.

---

## List the cases in a dataset

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/datasets/{dataset_id}/items</code></div>

The cases themselves, each with its input, its expected answer when it has one, and the run it was captured from.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | Which dataset. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `limit` | `u32` | `500` | Page size. |
| `version` | `u32` | · | Read a frozen version's cases instead of the current ones. |

**Response:** `DatasetItem`

**Authentication:** an API key with `read` scope.

---

## Add cases to a dataset

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/datasets/{dataset_id}/items</code></div>

Adds cases written by hand or exported from somewhere else. Leave each `item_id` empty and mcpd assigns one.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | Which dataset. |

**Request body:** `DatasetItem`

**Response:** `ItemsAdded`

**Authentication:** an API key with `write` scope.

---

## Change one case

<div class="endpoint"><span class="method method--patch">PATCH</span><code>/v1/api/datasets/{dataset_id}/items/{item_id}</code></div>

Changes the fields the body names and keeps the rest. A field set to `null` is removed. The change is added to the case's history.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | Which dataset. |
| `item_id` | `string` | Which case. |

**Request body:** `UpdateDatasetItemRequest`

**Response:** `DatasetItem`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No such dataset, or no such case in it. |

**Authentication:** an API key with `write` scope.

---

## Delete one case

<div class="endpoint"><span class="method method--delete">DELETE</span><code>/v1/api/datasets/{dataset_id}/items/{item_id}</code></div>

Deletes the case from the dataset. Its history and the frozen versions that hold it stay, so an experiment that ran against it still reads the same. With `purge` the history goes too and the case is emptied in every frozen version. Recorded in the audit log.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | Which dataset. |
| `item_id` | `string` | Which case. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `purge` | `bool` | · | Also delete the case's history and empty it in every frozen version. |

**Response:** `DeleteResult`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No such dataset, or no such case in it. |

**Authentication:** an API key with `write` scope.

---

## Read a case's history

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/datasets/{dataset_id}/items/{item_id}/history</code></div>

Every change to one case, newest first, with the case as it stood after each. Recorded in the audit log.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | Which dataset. |
| `item_id` | `string` | Which case. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `limit` | `u32` | · | How many, 1 to 500. Default 100. |

**Response:** `DatasetItemChange`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No dataset with that id. |

**Authentication:** an API key with `read` scope.

---

## Import a CSV or JSONL file

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/datasets/{dataset_id}/import</code></div>

Turns each row of a file into a case. A value that is a JSON object or array is read as one; any other CSV value stays text. A file with a row that cannot be stored stores nothing and lists the rows in `errors`. Send `dry_run` first to see what a mapping makes. At most 5,000 rows.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | Which dataset. |

**Request body:** `ImportDatasetRequest`

**Response:** `ImportDatasetResult`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No dataset with that id. |

**Authentication:** an API key with `write` scope.

---

## Capture production runs as cases

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/datasets/{dataset_id}/capture</code></div>

Turns runs that already happened into permanent cases. This is what datasets are for: the run that went wrong in production on Tuesday becomes a regression test that every later version has to pass, and it keeps its trace id, so the case always points back at the run it came from.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | The dataset to add to. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project the runs are in. |

**Request body:** `CaptureRequest`

**Response:** `CaptureResult`

**Authentication:** an API key with `write` scope.

---

## Freeze a dataset version

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/datasets/{dataset_id}/versions</code></div>

Copies the dataset's current cases into a new numbered version. A version never changes, so an experiment run against it today and one run next month read the same cases.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | Which dataset. |

**Request body:** `CreateDatasetVersionRequest`

**Response:** `DatasetVersion`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No dataset with that id. |

**Authentication:** an API key with `write` scope.

---

## List a dataset's versions

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/datasets/{dataset_id}/versions</code></div>

Every frozen version of the dataset, newest first.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | Which dataset. |

**Response:** `DatasetVersion`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No dataset with that id. |

**Authentication:** an API key with `read` scope.

---

## Compare two versions

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/datasets/{dataset_id}/versions/diff</code></div>

The cases added, removed and changed between two frozen versions, or between one version and the cases as they are now. Recorded in the audit log.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `dataset_id` | `string` | Which dataset. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `from` | `u32` | **required** | The version to compare from. |
| `to` | `u32` | · | The version to compare to. Absent compares with the cases as they are now. |

**Response:** `DatasetDiff`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No such dataset or version. |

**Authentication:** an API key with `read` scope.

---

## List experiments

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/experiments</code></div>

Every recorded run of a dataset against a version of an agent.

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project to read. |

**Response:** `Experiment`

**Authentication:** an API key with `read` scope.

---

## Record an experiment

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/experiments</code></div>

Registers a run of a dataset so its scores can be compared against another version later. Scores recorded with this experiment's id are what `compare` reads.

**Request body:** `Experiment`

**Response:** `Experiment`

**Authentication:** an API key with `write` scope.

---

## Run a dataset through a workflow

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/experiments/run</code></div>

Starts one durable run of the definition per case and answers at once with the experiment, `running`. Your workers serve the runs. A run that fails is a failed case, and the others go on. When every case has ended the daemon scores the answers, decides the verdict and marks the experiment `succeeded`. All of it survives a restart of the daemon or of a worker. The key needs the `execute` scope as well, because this starts runs. A case with `turns` runs one after another on one thread id, and `tool_mocks` are not applied, because the tools are in your worker.

**Request body:** `RunExperimentRequest`

**Response:** `Experiment`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No such dataset, version or definition. |
| `503` | · | This daemon does not serve runs. |

**Authentication:** an API key with `write` scope.

---

## Change an experiment

<div class="endpoint"><span class="method method--patch">PATCH</span><code>/v1/api/experiments/{experiment_id}</code></div>

Renames an experiment, changes what it is compared with or has to reach, or cancels it.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `experiment_id` | `string` | Which experiment. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project it is in. Required only when the key reaches several. |

**Request body:** `UpdateExperimentRequest`

**Response:** `Experiment`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No such experiment. |

**Authentication:** an API key with `write` scope.

---

## Delete an experiment

<div class="endpoint"><span class="method method--delete">DELETE</span><code>/v1/api/experiments/{experiment_id}</code></div>

Deletes the experiment's record. Its runs and their scores stay in the project. An experiment the daemon is running is cancelled first. Recorded in the audit log.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `experiment_id` | `string` | Which experiment. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project it is in. Required only when the key reaches several. |

**Response:** `DeleteResult`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No such experiment. |

**Authentication:** an API key with `write` scope.

---

## Score an experiment's runs

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/experiments/{experiment_id}/score</code></div>

Runs scorers over every run recorded under the experiment and stores the scores with source `experiment`. A run that names its dataset case in the `mcpd.dataset_item_id` attribute is scored against that case's expected answer, so `exact_match`, `similarity` and the judged rubrics that read `expected` compare each answer with its own case. This is the step an SDK's experiment runner calls after the target has answered every case. When the runs do not all fit in one request, the answer has a `next_cursor`; send it back to go on. The verdict is decided after the last of them, for an experiment with pass marks.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `experiment_id` | `string` | The experiment. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Request body:** `ExperimentScoreRequest`

**Response:** `ScoreRunResult`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No experiment with that id in the project. |

**Authentication:** an API key with `write` scope.

---

## Read an experiment case by case

<div class="endpoint"><span class="method method--get">GET</span><code>/v1/api/experiments/{experiment_id}/results</code></div>

Every run recorded under the experiment with its case, its answer and its scores, and a summary per scorer.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `experiment_id` | `string` | The experiment. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project. A selector: refused with 403 on a mismatch with the key's grant, filled in for a single-project key, and a 400 when a multi-project key names none. |

**Response:** `ExperimentResults`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No experiment with that id in the project. |

**Authentication:** an API key with `read` scope.

---

## Decide an experiment's verdict

<div class="endpoint"><span class="method method--post">POST</span><code>/v1/api/experiments/{experiment_id}/verdict</code></div>

Holds the scores the experiment has to pass marks and stores the result. A gate holds when every score is perfect and no run is missing one. A threshold holds when the mean is inside its limits. No baseline is involved. `mcpd eval --experiment` and each SDK's `assert_passed` call this.

**Path parameters**

| Name | Type | Description |
| --- | --- | --- |
| `experiment_id` | `string` | Which experiment. |

**Query parameters**

| Name | Type | Default | Description |
| --- | --- | --- | --- |
| `project` | `string` | · | Which project it is in. Required only when the key reaches several. |

**Request body:** `ExperimentVerdictRequest`

**Response:** `ExperimentVerdict`

**Other responses**

| Status | Body | When |
| --- | --- | --- |
| `404` | · | No such experiment. |

**Authentication:** an API key with `write` scope.

---
