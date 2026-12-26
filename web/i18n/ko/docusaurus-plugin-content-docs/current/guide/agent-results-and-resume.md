---
title: "가이드: 에이전트 결과 및 재개"
sidebar_label: 결과 확인과 재개
description: 검증 가능한 클레임으로 에이전트 작업을 기록하고, 자동 재검사와 전달 파일 복원, 미완료 세션 재개 방법을 안내합니다.
---

# 에이전트 결과 및 재개

OMA는 에이전트 결과를 단순한 프로세스 종료 코드가 아니라 증거 기록으로 취급합니다. 실행 기록에는 작업 및 세션 ID, 작업 트리 해시, 검사 검증 기록(`receipt`), 변경된 파일, 미해결 항목(`unresolved`), 메모(`notes`), 전달 파일 해시가 남습니다.

네이티브 에이전트를 직접 실행할 때는 이 생명주기를 따르세요. 워크플로우와 `oma agent spawn`은 같은 기록을 자동으로 만들고, 상위 프로세스가 마지막 단계를 처리합니다. 용어 정의는 용어집의 [실행 기록과 클레임](../getting-started/glossary.md#run-record-and-claim), [재검사](../getting-started/glossary.md#recheck), [계획](../getting-started/glossary.md#plan)을 참고하세요.

## 작업이 수락되지 않았을 때

먼저 `oma agent resume SESSION_ID --dry-run`을 실행하세요. 아무것도 실행하거나 바꾸지 않고 세션의 모든 작업에 대한 이유를 보여 줍니다. 그 이유에 따라 다음 행동이 달라집니다.

1. **누락되거나 오래된 검사**: OMA가 직접 처리합니다. 검사가 실행되지 않았거나, 검사 뒤 파일이 바뀌었거나, 의존 작업에 새 결과가 있으면 `finish`, `spawn`, `resume`이 고정된 검사를 먼저 실행합니다. 모두 통과하면 에이전트를 다시 시작하지 않고 클레임이 유지됩니다. 나중에 에이전트 없이 이 검사만 실행하려면 `oma agent resume SESSION_ID --no-agents`를 실행하세요.
2. **작업이 아직 끝나지 않음**: 현재 파일에서 검사가 실패했거나, `unresolved`에 미해결 항목이 있거나, 필수 결정이 빠졌거나, 에이전트가 오류로 끝난 경우입니다. 그전에는 검사를 다시 실행하지 않습니다. 에이전트가 다시 작업하거나, 미해결 항목에 대해 사람이 결정해야 합니다. 계획에 `retry_policy: "safe"`가 있으면 `oma agent resume SESSION_ID`가 에이전트를 다시 시작하고, 그렇지 않으면 새 실행을 직접 시작하세요. 계획이 바뀌었다면 새 세션이 필요합니다.
3. **클레임 이후 전달 파일이 바뀐 경우(`blocked`)**: 사람이 결정합니다. `oma agent restore`로 클레임 당시 파일을 되돌리거나, 새 실행으로 새 내용을 다시 클레임하세요.

## 생명주기 한눈에 보기

| 단계 | 명령 | 기록되는 것 | 보관할 것 |
| --- | --- | --- | --- |
| 1. 계약 | `.agents/results/plan-SESSION_ID.json` 편집 | 작업의 `acceptance_criteria`와 `required_checks` | 세션 ID, 작업 ID |
| 2. 시작 | `oma agent begin AGENT TASK SESSION_ID --workspace .` | 상태가 `running`인 실행 기록 | `runId`, `claimPath` |
| 3. 컨텍스트(선택) | `oma agent context AGENT --difficulty Medium` | 없음 | 프롬프트 컨텍스트 |
| 4. 검증 | `oma agent verify RUN_ID --required` | 검사마다 검증 기록 하나(표준 출력은 JSON만, 검사 출력은 표준 오류) | 종료 코드 |
| 5. 클레임 | `claimPath`에 JSON 작성 | 클레임 파일 | 없음 |
| 6. 종료 | `oma agent finish RUN_ID CLAIM_PATH` | 누락되거나 오래된 검사를 실행한 뒤 최종 상태 기록 | `status` |
| 7. 복구 | `oma agent resume SESSION_ID --dry-run`, `--no-agents`, 또는 옵션 없이 실행 | 복구 체크포인트와 세션 잠금 | 작업별 상태 |

`oma agent spawn`은 2단계와 6단계를 대신 수행합니다. 상위 프로세스가 실행을 시작하고, 자식이 끝나면 재검사를 포함해 실행을 마무리합니다.

```mermaid
flowchart TD
  plan["Task contract in plan-SESSION_ID.json"] --> begin["oma agent begin, or spawn"]
  begin --> running(["running"])
  running -->|"oma agent verify"| running
  running --> claim["Claim written at claimPath"]
  claim --> finish["oma agent finish, or the spawning parent"]
  finish -->|"unresolved items, missing decisions, invalid claim"| partial(["partial"])
  finish -->|"claim reports blocked"| blocked(["blocked"])
  finish -->|"non-zero exit, failed check on current files, changed contract"| failed(["failed"])
  finish -->|"claim completed, all checks passed and nothing changed"| completed(["completed"])
  finish -->|"claim completed, check missing or files changed"| recheck["OMA runs missing or outdated checks"]
  recheck -->|"all pass"| completed
  recheck -->|"a check fails"| failed
```

클레임은 직접 `partial`, `blocked`, `failed`를 보고할 수 있습니다. `finish`는 클레임을 절대 상향하지 않으며, 종료 코드가 0이 아니면 어떤 실행이든 `failed`가 됩니다. `--no-recheck`를 주면 OMA가 재검사를 건너뛰므로, 누락된 검사는 `partial`, 오래된 검증 기록은 `failed`가 됩니다.

## 네이티브 실행 시작 {#start-a-native-run}

먼저 `.agents/results/plan-SESSION_ID.json`에 작업과 `acceptance_criteria`, `required_checks`를 정의합니다.

```json
{
  "tasks": [
    {
      "id": "docs",
      "agent": "docs",
      "task": "Review README.md and write a short report",
      "workspace": ".",
      "inputs": ["README.md"],
      "acceptance_criteria": [
        { "id": "diff-clean", "description": "The current Git diff has no whitespace errors" }
      ],
      "required_checks": [
        { "id": "whitespace", "criteria": ["diff-clean"], "command": ["git", "diff", "--check"], "cwd": "." }
      ],
      "retry_policy": "manual"
    }
  ]
}
```

작업, 기준, 검사를 프로젝트의 실제 완료 조건으로 바꾸세요. 선택 필드인 `inputs`는 해시 대상을 프로젝트 상대 파일이나 폴더로 좁힙니다. 선언한 폴더 안에서 Git이 무시하는 파일(`__pycache__` 등)은 세지 않지만, 폴더 안의 모든 파일이 Git에서 무시된다면 예외입니다. 검사가 무시되는 파일이나 폴더에 의존한다면 그 경로를 직접 선언하세요.

프로젝트 루트에서 실행을 시작합니다.

```bash
oma agent begin docs docs demo-1 --workspace .
```

명령은 생성된 UUID인 `runId`와 `claimPath`를 담은 JSON을 출력합니다.

```json
{
  "schemaVersion": 1,
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "sequence": 1,
  "taskId": "docs",
  "sessionId": "demo-1",
  "status": "running",
  "claimPath": "…/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json",
  …
}
```

`begin`은 `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` 아래에 실행 기록을 만들고 작업 계약의 스냅샷을 저장합니다.

## 컨텍스트 불러오기 및 작업 실행

편집하기 전에 그래프가 고른 참조를 불러옵니다.

```bash
oma agent context docs --difficulty Medium
```

난이도는 `Simple`, `Medium`, `Complex` 중 하나입니다. 그래프 기반 컨텍스트가 없으면 작업 정의를 고치거나 프로젝트에 문서화된 네이티브 검색 경로를 계속 사용하세요. 검증 기록을 만들어내지 마세요.

`begin`에 기록된 워크스페이스에서 작업을 수행합니다. 실행이 진행되는 동안 세션 계획은 고정하세요. 완료 기준이나 필수 검사가 바뀌면 새 세션 ID로 계획을 갱신한 뒤 새 실행을 시작합니다.

## 검증 기록

완료 계약에 고정된 모든 검사를 실행합니다.

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify`는 표준 출력에 검증 기록 배열 JSON만 출력하고, 검사 자체의 출력은 표준 오류로 보냅니다. 따라서 `oma agent verify RUN_ID --required | jq`처럼 바로 파이프할 수 있습니다.

```json
[
  {
    "command": ["git", "diff", "--check"],
    "cwd": "…/proj",
    "checkId": "whitespace",
    "exitCode": 0,
    "before": "ce140e65…",
    "after": "ce140e65…",
    "tree": {
      "before": "3a3f0841…",
      "after": "3a3f0841…"
    },
    "alone": true
  }
]
```

작업 계약에 포함된 검사라면 단일 명령 형태로도 기록할 수 있습니다.

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check
```

`--affected PATH...`는 그래프에 해당 경로의 완전한 테스트 선택 정보가 있을 때만 사용하세요. 한 실행 안의 검사는 순서대로 실행됩니다. 0이 아닌 종료 코드가 나오거나 검사 도중 워크스페이스가 바뀌면 그 검증 기록은 무효가 됩니다.

## 클레임 작성 및 종료

이후 작업이 의존하는 아키텍처, API, 마이그레이션 결정을 내리는 작업이라면 디스패치 전에 `required_decisions`를 선언하세요.

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

기존 결정을 따르는 작업에는 이 필드를 생략합니다. 에이전트에 제안되는 주제는 `oma state decisions list --agent db-engineer --json`으로 확인할 수 있습니다.

클레임 파일을 작성합니다.

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status`는 `completed`, `partial`, `blocked`, `failed` 중 하나입니다.
- `unresolved`에는 충족하지 못한 기준이나 본인 작업의 의문처럼 아직 끝나지 않은 항목을 적습니다. 항목이 하나라도 있으면 클레임이 막히므로 `partial`로 보고하세요.
- `notes`에는 `main`에 원래 있던 실패나 본인이 고치지 않은 변경처럼 사람이 알아 두면 좋은 내용을 적습니다. 메모는 클레임을 막지 않으며 `finish`, `resume`, `spawn`이 출력합니다.
- 제한된 샌드박스 등에서 필수 검사를 직접 실행하지 못했다면 `status`를 `completed`로 두고 그 이유를 `notes`에 적으세요. `finish`가 그 검사를 대신 실행합니다.
- `artifacts`에는 워크스페이스 안의 일반 파일 경로를 프로젝트 루트 기준으로 적습니다. `finish`는 10 MB 이하의 전달 파일 사본을 실행 기록 옆에 보관합니다.
- `verificationSkipped`는 실행할 검사가 없는 검토에만 쓰며, 실패한 검사를 덮어쓰지 못합니다.

실질적인 결정은 선택 필드인 `decisions` 배열에 넣으세요.

```json
"decisions": [
  {
    "subject": "db.migration-strategy",
    "decision": "Use an expand-and-contract migration; retain the old column for one release.",
    "rationale": "Both deployed app versions must work during the rollout; rollback switches reads to the retained column.",
    "alternatives": ["Replace the column during a maintenance window"],
    "evidence": ["docs/account-migration.md"]
  }
]
```

필수 결정이 빠지면 검사가 통과해도 결과는 `partial`로 남습니다. 다른 작업이나 다른 시도에서 내린 결정은 인정되지 않습니다.

클레임을 작성한 뒤 네이티브 실행을 종료합니다.

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

`begin`이 출력한 `claimPath`를 써도 되고, 실행 중에 새로 작성한 다른 파일 이름을 써도 됩니다. 다만 `finish`는 다음 두 파일을 거부하고 실행을 열린 상태로 둡니다.

- 실행이 시작되기 전에 작성된 파일
- 다른 실행의 `claimPath`

`finish`는 클레임을 먼저 기록한 뒤 누락되었거나 오래된 고정 검사를 실행합니다. 시간 제한 때문에 `finish`가 중단되어도 클레임은 기록에 남으며, 다음 `oma agent resume`이 그 지점부터 이어갑니다. OMA가 검사를 실행하는 동안 `oma agent status`는 `running`을 표시합니다.

`finish`가 누락된 검사를 직접 실행하면 표준 출력에 `checksRun`, `changed`, `notes`, 그리고 `"recheck": true`가 표시된 검증 기록이 담긴 실행 기록을 출력합니다.

```json
{
  "runId": "42b5fa40-9d97-42f7-b63a-545de559b407",
  "status": "completed",
  "checks": [
    {
      "checkId": "whitespace",
      "exitCode": 0,
      "recheck": true,
      …
    }
  ],
  "notes": ["Could not run git diff in this sandbox"],
  "recheck": {
    "at": "2026-12-26T18:09:59.900Z",
    "because": "whitespace has not run",
    "changed": []
  },
  "checksRun": 1,
  "changed": []
}
```

`oma agent spawn`이 시작한 관리 실행은 상위 프로세스가 마무리하므로 `finish`로 종료할 수 없습니다.

## 스폰 및 네이티브 동작

`oma agent spawn`은 실행을 만들고 실행 식별자와 클레임 작성 지시를 자식 프롬프트에 주입합니다. 자식이 종료되면 상위 프로세스가 종료 코드를 수집하고, 누락되었거나 오래된 고정 검사를 실행한 뒤 결과를 확정합니다. 읽기 전용 자식은 마지막 메시지를 `OMA_RESULT_JSON: {...}` 한 줄로 끝내며, 상위 프로세스가 이 줄을 저장하고 나머지 메시지를 `.agents/results/`에 보고서로 남깁니다.

`.agents/results/`의 보고서와 `.agents/state/memories/`의 메모는 사람이 진행 상황을 파악하는 데 씁니다. 재사용과 재개 판단의 기준은 `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/`의 실행 기록입니다. 직접 시작한 Codex 세션에서 에이전트가 `.agents/`에 파일을 쓰려면 [Codex 권한](./codex-permissions.md)을 참고하세요.

## 세션 복구 확인 및 재개

먼저 아무것도 실행하지 않고 OMA의 판단을 확인합니다.

```bash
oma agent resume demo-1 --dry-run
```

각 작업은 `reused`, `ready`, `running`, `blocked` 중 하나로 분류됩니다. `ready` 작업에서는 `due`가 `recheck`를 기다리는지 `agent`를 기다리는지 알려 줍니다.

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "ready",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "A recheck is due, because src/app.js changed after whitespace ran",
      "due": "recheck",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

```mermaid
flowchart TD
  task["Plan task and its latest run"] --> live{"Latest run still running, with a live or unknown process?"}
  live -->|yes| running(["running"])
  live -->|no| current{"Completed claim, current contract, nothing unresolved?"}
  current -->|no| safe{"retry_policy safe, replayable prompt and agent, attempts left?"}
  current -->|yes| delivered{"Delivered file changed since the claim?"}
  delivered -->|yes| blocked(["blocked"])
  delivered -->|no| stale{"Pinned check missing, or something changed since it ran?"}
  stale -->|yes| recheck["ready (due: recheck)"]
  recheck -->|"resume runs checks: all pass"| reused(["reused"])
  recheck -->|"resume runs checks: one fails"| safe
  stale -->|no| passed{"Did every pinned check pass?"}
  passed -->|yes| reused
  passed -->|no| safe
  safe -->|yes| ready(["ready (due: agent)"])
  safe -->|no| blocked
```

`resume`의 핵심 규칙은 다음과 같습니다.

- **재검사에는 `retry_policy: "safe"`가 필요 없으며 시도 횟수도 쓰지 않습니다.** 여러 작업이 공유하는 검사는 같은 파일 상태에서 한 번만 실행됩니다.
- **재검사가 실행되는 조건:** 고정 검사가 아직 실행되지 않았거나, 선언한 입력이 바뀌었거나, 작업 트리의 다른 파일이 바뀌었거나, 상위 작업에 새 에이전트 결과가 생겼을 때입니다. 자체 재검사를 통과한 상위 작업은 최신 상태로 인정됩니다.
- **마지막 재검사 단계:** 마지막 에이전트가 끝난 뒤 파일이 바뀐 작업에 대해 재검사를 한 번 더 실행하고, 검사를 실행하지 않은 채 파일 상태를 다시 확인합니다. 그때도 실패하거나 파일이 계속 바뀌는 작업만 `blocked`가 됩니다.
- **자동 에이전트 재실행**에는 `retry_policy: "safe"`, 재실행 가능한 프롬프트와 에이전트, 남은 시도 횟수(`--max-attempts` 기본값은 첫 시도를 포함해 `3`)가 필요합니다. 기본 정책은 `manual`입니다.

### 에이전트 없이 재검사만 실행하기 (`--no-agents`)

밤사이 작업이 아침에도 여전히 유효한지 확인하려면 다음 명령을 실행하세요.

```bash
oma agent resume demo-1 --no-agents
```

`--no-agents`는 세션 제한 시간이 지난 뒤에도 에이전트를 시작하지 않고 필요한 재검사를 모두 실행해 각 작업의 상태를 결정합니다.

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "completed",
      "checksRun": 1,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "Accepted after a recheck, because src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 1,
  "ok": true
}
```

`ready`(`due: "agent"`) 작업까지 의존 순서대로 실행하려면 `--no-agents` 없이 실행합니다.

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

OMA는 `.agents/state/agent-resume/`에 체크포인트를 남기고 세션 잠금을 잡아 두 조정자가 같은 세션을 동시에 재개하지 못하게 합니다. `resume`은 중단된 모델 대화를 이어가는 것이 아니라 새 시도를 시작합니다. 중단된 네이티브 실행은 재개 전에 `partial` 또는 `failed`로 표시하세요.

### 자동 재검사 건너뛰기 (`--no-recheck`)

재검사는 에이전트 샌드박스 안이 아니라 `finish`, `resume`, `spawn`을 실행하는 주체의 권한으로, 에이전트가 작성한 코드 위에서 실행됩니다. 여러 번 실행해도 안전한 검사만 고정하세요.

OMA가 검사를 자동으로 실행하지 않게 하려면 `finish`, `resume`, `spawn`에 `--no-recheck`를 전달합니다.

```bash
oma agent resume demo-1 --dry-run --no-recheck
```

`--no-recheck`를 주면 선언한 `inputs`만으로 유효성을 판단하고, `inputs` 밖에서 바뀌어 아무도 검사하지 않은 파일 이름을 이유에 적습니다.

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "reused",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "reason": "Acceptance evidence and declared inputs remain current. Nobody has checked this: src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 0,
  "ok": true
}
```

## 변경된 전달 파일 복원하기

검사는 통과했고 검사가 다루는 파일도 바뀌지 않았지만, 전달 파일(`artifacts`)이 클레임 당시와 다르면 `resume`은 작업을 `blocked`로 표시하고 `WORKFLOW_EVIDENCE_FAILURE` 이유에 파일 이름과 두 SHA-256 해시를 함께 출력합니다.

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "blocked",
      "reason": "WORKFLOW_EVIDENCE_FAILURE: the checks of run 492b44a0-… passed and nothing that they cover has changed, but a delivered file is not what was claimed: .agents/results/report.md (SHA-256 at the claim 8bab9808…, now 25b8cd14…). …",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

먼저 아무 파일도 쓰지 않고 변경 내용을 확인합니다.

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run`은 표준 출력에 JSON을, 표준 오류에 Git 형식 diff를 출력합니다.

```json
{
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "files": [
    {
      "name": ".agents/results/report.md",
      "claimed": "8bab9808…",
      "found": "25b8cd14…",
      "asClaimed": false
    }
  ]
}
```

그다음 두 가지 방법 중 하나를 고릅니다.

1. **클레임 당시 내용이 맞다면:** `finish` 때 보관한 사본으로 파일을 바이트 단위로 되돌립니다.
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # 특정 파일만 되돌릴 때:
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   OMA는 덮어쓰기 전 파일 사본을 보관하고 그 경로를 `replaced`에 출력합니다. 복원 뒤에는 클레임이 다시 유효해집니다(`reused`). 공유 체인지로그처럼 다른 실행이 그 뒤에 같은 파일을 클레임했다면, 파일 이름을 직접 지정하지 않는 한 `restore`는 그 파일을 건드리지 않고 종료 코드 `1`로 끝납니다.
2. **새 내용이 맞다면:** 제품 코드와 계획은 그대로 두고, 새 실행(`begin` 또는 `spawn` 후 `verify --required`)에서 그 파일을 `artifacts`에 담아 다시 클레임하세요. 이 방법은 작업당 한 번만 쓸 수 있으며, 증거만 보수하는 두 번째 실행은 OMA가 거부합니다.

## 복구 예시

| 상황 | 조치 | 예상 결과 |
| --- | --- | --- |
| 필수 검사가 실행되지 않았거나 입력이 바뀜 | `oma agent finish` 또는 `oma agent resume SESSION_ID --no-agents`를 실행합니다. | OMA가 누락되거나 오래된 검사를 실행합니다. 통과하면 에이전트를 시작하지 않고 클레임이 유지됩니다. |
| 필수 검사가 실패함 | 작업을 고치고 `oma agent verify RUN_ID --required`를 다시 실행한 뒤 새 클레임으로 `finish`합니다. | 작업 트리가 일치하면 새 검증 기록이 실패 결과를 대체합니다. |
| 클레임 뒤 전달 파일이 바뀜 | `oma agent restore RUN_ID --dry-run`으로 확인한 뒤 `oma agent restore RUN_ID`로 되돌리거나 새 실행으로 새 내용을 클레임합니다. | 복원하면 클레임이 다시 `reused`가 되고, 새 실행이 새 내용을 클레임합니다. |
| 클레임을 쓰기 전에 프로세스가 종료됨 | 실행을 `partial` 또는 `failed`로 표시한 뒤 `oma agent resume SESSION_ID --dry-run`을 실행합니다. | `safe` 작업은 `ready`(`due: "agent"`), `manual` 작업은 `blocked`가 됩니다. |
| 의존 작업에 새 에이전트 결과가 생김 | `oma agent resume SESSION_ID --no-agents`(또는 옵션 없이)를 실행합니다. | 의존하는 작업을 먼저 재검사하고, 검사가 실패할 때만 에이전트를 시작합니다. |
| 계획의 계약이 바뀜 | 계획이 안정된 뒤 새 세션과 새 실행을 시작합니다. | 새 실행이 새 계약 스냅샷을 남기며 이전 증거는 재사용하지 않습니다. |
| 작업에 결정이 필요함 | `blocked`로 기록하거나 열린 항목을 `unresolved`에 적습니다. | 사람이 결정하거나 에이전트가 해결할 때까지 `resume`이 작업을 막아 둡니다. |

## 다음 단계

- `begin`, `verify`, `finish`, `restore`, `resume`의 오류 메시지: [문제 해결](./troubleshooting.md#find-your-error)
- 구문 분석 오류, 벤더 도구 누락, 스케줄, 오래된 평가 데이터: [문제 해결](./troubleshooting.md)
- 작업 계약이 담긴 계획 정의하기: [멀티 에이전트 프로젝트](./multi-agent-project.md)
