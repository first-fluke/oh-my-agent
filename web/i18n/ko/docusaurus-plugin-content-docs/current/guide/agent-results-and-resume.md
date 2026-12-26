---
title: "가이드: 에이전트 결과 및 재개"
sidebar_label: 결과 확인과 재개
description: 검증 가능한 클레임으로 에이전트 작업을 기록하고, 자동 재검사와 전달 파일 복원, 미완료 세션 재개 방법을 안내합니다.
---

# 에이전트 결과 및 재개

OMA는 에이전트 결과를 단순한 프로세스 종료 코드가 아니라 증거 기록으로 취급합니다. 실행 기록에는 작업 및 세션 ID, 작업 트리 해시, 검사 검증 기록(`receipt`), 변경된 파일, 미해결 항목(`unresolved`), 메모(`notes`), 전달 파일 해시가 남습니다.

네이티브 에이전트를 직접 실행할 때는 이 생명주기를 따르세요. 워크플로우와 `oma agent spawn`은 같은 기록을 자동으로 만들고, 상위 프로세스가 마지막 단계를 처리합니다. 용어 정의는 용어집의 [실행 기록과 클레임](../getting-started/glossary.md#run-record-and-claim), [재검사](../getting-started/glossary.md#recheck), [계획](../getting-started/glossary.md#plan)을 참고하세요.

## 작업이 수락되지 않았을 때 {#when-a-task-is-not-accepted}

먼저 `oma agent resume SESSION_ID --dry-run`을 실행하세요. 아무것도 실행하거나 바꾸지 않고 세션의 모든 작업에 대한 상태와 이유를 보여 줍니다. 그 결과를 보고 다음 단계를 고릅니다.

| 상태와 이유 | 의미 | 다음 단계 |
| --- | --- | --- |
| `ready`, `due: "recheck"` | 검사가 실행되지 않았거나, 검사 뒤 파일이나 의존 작업이 바뀌었거나, 에이전트 세션에서만 실패함 | `oma agent resume SESSION_ID --no-agents`를 실행하세요. OMA가 검사를 실행하며 모두 통과하면 클레임이 유지됩니다 |
| `ready`, `TASK goes first, because its last run has left FILE changed` | 아직 끝나지 않은 다른 작업이 이 작업의 전달 파일을 바꿔 놓음 | `oma agent resume SESSION_ID`를 실행하세요. 그 작업의 에이전트를 먼저 시작합니다. 새 클레임이 그 파일을 담으면 이 작업도 다시 유효해집니다 |
| `ready`, `due: "agent"` | 작업이 끝나지 않음: 검사 실패, `unresolved` 항목, 또는 에이전트 오류 종료 | 직접 고치거나 `oma agent resume SESSION_ID`로 에이전트를 시작하세요 |
| `ready` 또는 `blocked`, `... If something else than the files is the reason, ...` | 검사가 실패한 뒤 바뀐 것이 없음. 작업이 잘못되었을 수도 있지만 샌드박스, 만료된 로그인, 꺼져 있던 서비스가 원인일 수도 있음 | 작업이 원인이 아니라면 그 원인을 해결하고 [검사를 다시 실행하세요](#run-a-failed-check-again---rerun-failed): `oma agent resume SESSION_ID --no-agents --rerun-failed` |
| `blocked`, `A current contract with retry_policy=safe is required ...` | 작업이 끝나지 않았지만 정책이 `manual`(기본값)이라 OMA가 에이전트를 시작할 수 없음. 이유의 나머지 부분이 원인을 알려 줌 | 직접 고치거나 새 실행을 시작하세요 |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | 검사는 통과했지만 전달 파일이 바뀌었고, 지금 내용을 담은 나중 클레임도 없음 | [파일 복원 또는 새 내용 클레임](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | 검사는 통과했지만 클레임에 필수 결정, 필드, 또는 전달 파일이 빠짐 | 수정한 클레임으로 새 실행을 한 번 시작하세요 |
| `blocked`, `A dependency is blocked, failed or still running` | 다른 작업이 끝나기를 기다리는 상태 | 그 작업부터 해결하세요 |
| `blocked`, `TASK has to be settled first, because ...` | 그 작업이 이 작업의 전달 파일을 바꿔 놓은 채 끝나지 않았고, OMA가 그 작업의 에이전트를 시작할 수 없음 | [그 작업부터 해결하세요](#files-that-several-tasks-write). 그 작업을 이어서 할 사람이 없을 때만 파일을 복원하세요 |
| `blocked`, `Attempt limit reached` | 계획의 시도 횟수를 모두 써서 새 실행을 시작할 수 없음 | 직접 고치세요 |
| `running`, 하지만 작업 중인 주체가 없음 | 네이티브 실행이 끝나지 않은 상태 | `partial` 또는 `failed` 클레임으로 실행을 마무리하세요 |

**직접 고칠 때**는 파일을 수정한 뒤 `oma agent resume SESSION_ID --no-agents`를 실행하세요. 파일이 바뀌었으므로 OMA가 검사를 다시 실행하며, 통과하면 기존 클레임이 유지됩니다. 새 클레임, 새 실행, 시도 횟수가 필요 없고 `retry_policy: "manual"`에서도 동작합니다.

**실패한 검사를 다시 실행**해야 하는 경우는 파일은 맞지만 네트워크가 없는 샌드박스나 꺼져 있던 서비스처럼 다른 원인이 있었을 때입니다. 원인을 해결한 뒤 `oma agent resume SESSION_ID --no-agents --rerun-failed`를 실행하세요. 이때도 새 클레임, 새 실행, 시도 횟수가 필요 없습니다.

**새 실행을 시작**해야 하는 경우는 두 방법 모두 도움이 되지 않을 때입니다. 끝난 실행의 클레임은 바뀌지 않으므로, 미해결 항목이 해결되었거나 단순 참고 사항이었을 때(이번에는 `notes`에 적으세요), 또는 필수 결정이 빠졌을 때는 새 실행이 필요합니다.

계획이 있는 세션만 재개할 수 있습니다. 계획이 없으면 `finish` 출력의 `unresolved`에서 이유를 확인하세요.

## 생명주기 한눈에 보기

| 단계 | 명령 | 기록되는 것 | 보관할 것 |
| --- | --- | --- | --- |
| 1. 계약 | `.agents/results/plan-SESSION_ID.json` 편집 | 작업의 `acceptance_criteria`와 `required_checks` | 세션 ID, 작업 ID |
| 2. 시작 | `oma agent begin AGENT TASK SESSION_ID --workspace .` | 상태가 `running`인 실행 기록 | `runId`, `claimPath` |
| 3. 컨텍스트(선택) | `oma agent context AGENT --difficulty Medium` | 없음 | 프롬프트 컨텍스트 |
| 4. 검증 | `oma agent verify RUN_ID --required` | 검사마다 검증 기록 하나(표준 출력은 JSON만, 검사 출력은 표준 오류) | 종료 코드 |
| 5. 클레임 | `claimPath`에 JSON 작성 | 클레임 파일 | 없음 |
| 6. 종료 | `oma agent finish RUN_ID CLAIM_PATH` | 클레임, OMA가 실행한 누락·오래된 검사, 최종 상태 | `status` |
| 7. 복구 | `oma agent resume SESSION_ID --dry-run`, `--no-agents`, 또는 옵션 없이 실행 | `--dry-run`에서는 없음. 그 외에는 진행 보고서와 결정 결과 | 작업별 상태 |

`oma agent spawn`은 2단계와 6단계를 대신 수행합니다. 상위 프로세스가 실행을 시작하고, 자식이 끝나면 재검사를 포함해 실행을 마무리합니다.

```mermaid
flowchart TD
  plan["Task contract in plan-SESSION_ID.json"] --> begin["oma agent begin, or spawn"]
  begin --> running(["running"])
  running -->|"oma agent verify"| running
  running --> claim["Claim written at claimPath"]
  claim --> finish["oma agent finish, or the spawning parent"]
  finish -->|"claim says partial, open points, missing decisions, invalid claim"| partial(["partial"])
  finish -->|"claim says blocked"| blocked(["blocked"])
  finish -->|"claim says failed, non-zero exit, failed check on current files, changed contract"| failed(["failed"])
  finish -->|"claim completed, all checks passed and nothing changed"| completed(["completed"])
  finish -->|"claim completed, check missing or files changed"| recheck["OMA runs missing or outdated checks"]
  recheck -->|"all pass"| completed
  recheck -->|"a check fails"| failed
```

클레임은 직접 `partial`, `blocked`, `failed`를 보고할 수 있습니다. `finish`는 클레임을 절대 상향하지 않으며, 종료 코드가 0이 아니면 어떤 실행이든 `failed`가 됩니다. `--no-recheck`를 주면 검증 기록이 하나도 없는 실행은 `partial`로 끝납니다. 검증 기록이 있는 실행은 고정 검사가 빠졌거나, 실패했거나, 입력 변경보다 오래되었을 때 `failed`로 끝납니다. 선언한 `inputs` 밖의 변경은 `Nobody has checked this` 메시지와 함께 `completed`로 남습니다.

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
        { "id": "diff-clean", "description": "README.md has no whitespace errors" }
      ],
      "required_checks": [
        { "id": "whitespace", "criteria": ["diff-clean"], "command": ["git", "diff", "--check", "--", "README.md"], "cwd": "." }
      ],
      "retry_policy": "manual"
    }
  ]
}
```

작업, 기준, 검사를 프로젝트의 실제 완료 조건으로 바꾸세요. 선택 필드인 `inputs`는 해시 대상을 프로젝트 상대 파일이나 폴더로 좁힙니다. 검사가 읽는 테스트, 설정, 의존성 파일까지 모두 적으세요. 확실하지 않으면 `inputs`를 생략하세요. 그러면 전체 작업 트리를 기준으로 삼습니다. 선언한 폴더 안에서 Git이 무시하는 파일(`__pycache__` 등)은 세지 않지만, 폴더 안의 모든 파일이 Git에서 무시된다면 예외입니다. 검사가 무시되는 파일이나 폴더에 의존한다면 그 경로를 직접 선언하세요.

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

`begin`은 `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` 아래에 실행 기록을 만들고 작업 계약의 스냅샷을 저장합니다. 같은 작업에 앞선 실행이 있었다면, 그 실행이 남긴 할 일을 표준 오류로 알려 줍니다.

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

`verify`는 표준 출력에 JSON만 출력합니다. `--required`와 `--affected`에서는 검증 기록 배열을, `-- <command>`에서는 검증 기록 하나를 출력합니다. 검사 자체의 출력은 표준 오류로 나가므로 `oma agent verify RUN_ID --required | jq`처럼 바로 파이프할 수 있습니다.

```json
[
  {
    "command": ["git", "diff", "--check", "--", "README.md"],
    "cwd": "…/proj",
    "checkId": "whitespace",
    "startedAt": "2026-12-26T18:38:39.054Z",
    "finishedAt": "2026-12-26T18:38:39.500Z",
    "exitCode": 0,
    "before": "ce140e65…",
    "after": "ce140e65…",
    "tree": {
      "before": "3a3f0841…",
      "after": "3a3f0841…"
    },
    "alone": true,
    "place": "claude"
  }
]
```

`place`는 어느 에이전트의 세션에서 검사를 실행했는지를 샌드박스 표시와 함께 나타냅니다. 예를 들면 `codex (CODEX_SANDBOX_NETWORK_DISABLED)`입니다. 자신의 터미널에서 직접 실행한 검사의 기록에는 `place`가 없습니다.

단일 명령 하나를 직접 기록할 수도 있습니다.

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

명령과 폴더가 고정 검사와 일치할 때만 완료 기준으로 인정됩니다. 다른 명령이라도 현재 파일에서 실패하면, 고정 검사가 모두 통과했더라도 OMA가 클레임을 거부합니다.

`--affected PATH...`는 그래프에 해당 경로의 완전한 테스트 선택 정보가 있을 때만 사용하세요. 한 실행 안의 검사는 순서대로 실행됩니다. 0이 아닌 종료 코드는 검사 실패입니다. 검사 도중이나 검사 뒤에 파일이 바뀌면 OMA는 클레임을 수락하기 전에 그 검사를 다시 실행합니다.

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
- `changedFiles`에는 바꾸거나 옮기거나 지운 파일을 모두 적습니다. OMA는 이 파일들의 해시를 기록해 두고, [여러 작업이 함께 쓰는 파일](#files-that-several-tasks-write)을 어느 실행이 맡고 있는지 나중에 판단합니다.
- `unresolved`에는 충족하지 못한 기준이나 본인 작업의 의문처럼 아직 끝나지 않은 항목을 적습니다. 항목이 하나라도 있으면 클레임이 막히므로 `partial`로 보고하세요.
- `notes`에는 `main`에 원래 있던 실패나 본인이 고치지 않은 변경처럼 사람이 알아 두면 좋은 내용을 적습니다. 메모는 클레임을 막지 않으며 `finish`, `resume`, `spawn`이 출력합니다.
- 필수 검사를 실행하지 못했거나, 작업하는 환경 때문에만(네트워크 없음, 도구 없음, 로그인 없음) 실패했다면 `status`를 `completed`로 두고 `notes`에 그 사실을 적으세요. OMA가 그 검사를 직접 실행합니다. `finish`도 같은 샌드박스 안에서 실행되면 검사가 거기서도 실패하므로 실행은 일단 `failed`로 끝납니다. 다음에 [다른 환경에서](#run-a-failed-check-again---rerun-failed) 판단할 때 그 검사를 한 번 더 실행합니다. 작업이 잘못되어 실패한 검사는 여기에 해당하지 않습니다.
- `artifacts`에는 프로젝트 루트 기준 경로로 일반 파일을 적습니다. `finish`는 10 MB 이하의 전달 파일 사본을 실행 기록 옆에 보관합니다.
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

`finish`는 클레임을 먼저 기록한 뒤 누락되었거나 오래된 고정 검사를 실행합니다. 시간 제한 때문에 `finish`가 중단되어도 클레임은 기록에 남으며, 다음 `oma agent resume`이 그 지점부터 이어갑니다. OMA가 검사를 실행하는 동안 `oma agent status`는 `running`을 표시합니다. 같은 폴더에서 다른 실행이 진행 중이면 `finish`는 `inputs` 밖의 변경을 다음 `resume`에 맡깁니다. 이 경우 실행이 `completed`로 끝나더라도 `resume`에서는 `ready`가 나올 수 있습니다.

`finish`는 OMA가 직접 실행한 검사 수인 `checksRun`과 클레임 검사 이후 바뀐 파일 목록인 `changed`를 담아 실행 기록을 출력합니다. 이렇게 실행한 검사의 검증 기록에는 `"recheck": true`가 붙습니다. 실행 기록의 `recheck`에는 OMA가 클레임을 수락한 시각, 무엇이 비어 있었는지, 어떤 파일이 바뀌었는지가 남습니다.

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
    "changed": [],
    "after": "ce140e65…"
  },
  "checksRun": 1,
  "changed": []
}
```

`finish`는 실행이 `completed`로 끝날 때만 종료 코드 `0`으로 종료합니다.

`oma agent spawn`이 시작한 관리 실행은 상위 프로세스가 마무리하므로 `finish`로 종료할 수 없습니다.

## 스폰 및 네이티브 동작

`oma agent spawn`은 실행을 만들고 실행 식별자와 클레임 작성 지시를 자식 프롬프트에 주입합니다. 자식이 종료되면 상위 프로세스가 종료 코드를 수집하고, 누락되었거나 오래된 고정 검사를 실행한 뒤 결과를 확정합니다. 읽기 전용 자식은 마지막 메시지를 `OMA_RESULT_JSON: {...}` 한 줄로 끝내며, 상위 프로세스가 이 줄을 저장하고 나머지 메시지를 `.agents/results/`에 보고서로 남깁니다. 스폰된 에이전트가 실패하면 출력 끝부분이 실행 기록 옆의 `RUN_ID.output.txt`에 남습니다.

`.agents/results/`의 보고서와 `.agents/state/memories/`의 메모는 사람이 진행 상황을 파악하는 데 씁니다. 재사용과 재개 판단의 기준은 `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/`의 실행 기록입니다. 직접 시작한 Codex 세션에서 에이전트가 `.agents/`에 파일을 쓰려면 [Codex 권한](./codex-permissions.md)을 참고하세요.

## 세션 복구 확인 및 재개

먼저 아무것도 실행하지 않고 OMA의 판단을 확인합니다.

```bash
oma agent resume demo-1 --dry-run
```

각 작업은 `reused`, `ready`, `running`, `blocked` 중 하나로 분류됩니다. 실제로 무언가를 실행한 뒤에는 `completed`(방금 수락됨)와 `failed`(새 에이전트도 유효한 증거를 내지 못함)도 반환합니다. `ready` 작업에서는 `due`가 `recheck`를 기다리는지 `agent`를 기다리는지 알려 줍니다.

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
  live -->|no| parent{"A dependency blocked, failed or running?"}
  parent -->|yes| blocked(["blocked"])
  parent -->|no| work{"Agent has run, ended without an error and left no open point, contract unchanged?"}
  work -->|no| safe{"retry_policy safe, replayable prompt and agent, attempts left?"}
  work -->|yes| claim{"Claim valid, says completed, and has the required decisions?"}
  claim -->|no| covered{"Every check passed, and nothing changed that they cover?"}
  covered -->|"yes: WORKFLOW_EVIDENCE_FAILURE"| blocked
  covered -->|no| safe
  claim -->|yes| stale{"Pinned check missing, failed only at another place, or a file or a dependency changed since it ran?"}
  stale -->|yes| recheck["ready (due: recheck)"]
  recheck -->|"resume runs checks: one fails"| safe
  recheck -->|"resume runs checks: all pass"| files{"Every delivered file as claimed, or named as it is now by a later accepted claim?"}
  stale -->|no| passed{"Did every check pass?"}
  passed -->|no| safe
  passed -->|yes| files
  files -->|no| unfinished{"Left like that by the last run of an unfinished task?"}
  unfinished -->|"no: WORKFLOW_EVIDENCE_FAILURE"| blocked
  unfinished -->|"yes, but a person has to settle that task"| blocked
  unfinished -->|"yes, and that task can go on"| waits(["ready (due: recheck): that task goes first"])
  files -->|yes| accepted(["completed after a recheck, otherwise reused"])
  safe -->|yes| ready(["ready (due: agent)"])
  safe -->|no| blocked
```

`resume`의 핵심 규칙은 다음과 같습니다.

- **재검사에는 `retry_policy: "safe"`가 필요 없으며 시도 횟수도 쓰지 않습니다.** 여러 작업이 공유하는 검사는 같은 파일 상태에서 한 번만 실행됩니다.
- **재검사가 실행되는 조건:** 고정 검사가 아직 실행되지 않았거나, 다른 환경에서만 실패했거나, 선언한 입력이 바뀌었거나, 작업 트리의 다른 파일이 바뀌었거나, 상위 작업에 새 에이전트 결과가 생겼을 때입니다. 자체 재검사를 통과한 상위 작업은 최신 상태로 인정됩니다. OMA가 직접 쓰는 파일이나 검사가 실행할 때마다 새로 쓰는 보고서 같은 파일은 변경으로 세지 않습니다.
- **마지막 재검사 단계:** 마지막 에이전트가 끝난 뒤 파일이 바뀐 작업에 대해 재검사를 한 번 더 실행하고, 검사를 실행하지 않은 채 파일 상태를 다시 확인합니다. 그때도 실패하거나, 파일이 계속 바뀌거나, 전달 파일이 바뀌었는데 이를 담은 나중 클레임이 없는 작업만 `blocked`가 됩니다.
- **여러 작업이 함께 쓰는 파일:** 체인지로그 같은 전달 파일은 나중에 수락된 클레임이 지금 내용 그대로 담고 있으면 바뀐 것으로 세지 않습니다. 끝나지 않은 작업이 그 파일을 바꿔 놓았다면 그 작업이 먼저 진행됩니다. [아래 설명](#files-that-several-tasks-write)을 참고하세요.
- **자동 에이전트 재실행**에는 `retry_policy: "safe"`, 재실행 가능한 프롬프트와 에이전트, 남은 시도 횟수가 필요합니다. 기본 정책은 `manual`입니다. 계획의 `max_attempts` 기본값은 첫 시도를 포함해 `3`이며, `--max-attempts`는 이를 낮출 수만 있고 높일 수는 없습니다.
- **종료 코드:** `resume`은 모든 작업이 수락될 때만 종료 코드 `0`으로 종료합니다. `--dry-run`은 항상 `0`으로 종료합니다.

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

OMA는 `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/`에 진행 보고서를 쓰고 세션 잠금을 잡아 두 조정자가 같은 세션을 동시에 재개하지 못하게 합니다. `resume`은 중단된 모델 대화를 이어가는 것이 아니라 새 시도를 시작합니다. 중단된 네이티브 실행은 재개 전에 `partial` 또는 `failed` 클레임으로 마무리하세요.

### 실패한 검사 다시 실행하기 (`--rerun-failed`) {#run-a-failed-check-again---rerun-failed}

파일은 맞는데도 검사가 실패할 수 있습니다. 에이전트의 샌드박스에 네트워크가 없거나, 도구가 없거나, 로그인이 만료되었거나, 서비스가 꺼져 있던 경우입니다. 이때는 파일을 고쳐도 도움이 되지 않습니다.

가장 흔한 경우는 OMA가 스스로 해결합니다. 에이전트 세션에서 실패한 검사는 다른 환경에서 판단할 때 한 번 더 실행됩니다. 자신의 터미널에서 `resume`을 실행할 때나, 스폰된 에이전트의 상위 프로세스가 실행을 마무리할 때가 그렇습니다.

```json
{
  "taskId": "docs",
  "status": "ready",
  "reason": "A recheck is due, because net failed with exit code 1 in the session of codex (CODEX_SANDBOX_NETWORK_DISABLED). OMA runs net once more here",
  "due": "recheck",
  …
}
```

같은 환경에서는 그 검사를 다시 실행하지 않습니다. 에이전트 밖에서 실패한 결과는 어디서나 최종이며, 이전 릴리스가 기록한 실패도 마찬가지입니다. 그래서 정말 잘못된 검사는 환경마다 많아야 한 번 실패하고, 통과한 검사는 어디서나 인정됩니다.

그 밖의 경우에는 원인을 해결한 뒤 검사를 다시 실행하도록 요청하세요.

```bash
oma agent resume demo-1 --no-agents --rerun-failed
```

그러면 OMA가 모든 클레임의 실패한 검사를 어디서 실패했든 다시 실행합니다. 통과하면 클레임이 유지되고, 누군가 다시 실행을 요청했다는 사실이 기록에 남습니다. 어떤 검사가 대상인지 먼저 보려면 `--dry-run`을 붙이세요. 이 옵션은 `--no-recheck`와 함께 쓸 수 없습니다.

환경의 이름은 명령의 환경 변수에서 나옵니다. 다음 변수는 샌드박스를 나타냅니다.

| 에이전트 | 변수 |
| --- | --- |
| Codex | `CODEX_SANDBOX`(macOS에서만), `CODEX_SANDBOX_NETWORK_DISABLED` |
| Claude Code | `SANDBOX_RUNTIME` |
| Cursor | `CURSOR_SANDBOX` |
| Qwen Code | `SANDBOX` |

이런 변수가 없으면 OMA는 샌드박스의 안과 밖을 같은 환경으로 봅니다. 그때는 `--rerun-failed`를 사용하세요. OMA가 환경을 이유로 클레임을 수락하는 일은 없습니다.

### 자동 재검사 건너뛰기 (`--no-recheck`)

재검사는 `finish`, `resume`, `spawn`을 실행하는 주체의 권한으로, 에이전트가 작성한 코드 위에서 실행됩니다. `oma agent spawn`의 상위 프로세스는 에이전트 샌드박스 밖에서 실행하고, 네이티브 에이전트가 `finish`를 직접 호출할 때는 그 샌드박스 안에서 실행합니다. 여러 번 실행해도 안전한 검사만 고정하세요.

OMA가 검사를 자동으로 실행하지 않게 하려면 `finish`, `resume`, `spawn`에 `--no-recheck`를 전달합니다.

```bash
oma agent resume demo-1 --no-agents --no-recheck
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

## 변경된 전달 파일 복원하기 {#restore-a-changed-delivered-file}

전달 파일(`artifacts`)이 클레임 당시와 다르면 OMA는 먼저 빠졌거나 변경보다 오래된 검사를 실행합니다. 검사가 하나라도 실패하면 작업이 끝나지 않은 것이므로 에이전트나 사람이 다시 작업해야 합니다. 모두 통과하면 `resume`은 작업을 `blocked`로 표시하고 `WORKFLOW_EVIDENCE_FAILURE` 이유에 파일 이름과 두 SHA-256 해시를 함께 출력합니다. 이런 작업에는 `retry_policy: "safe"`라도 에이전트를 시작하지 않으므로, 사람이 방금 고친 내용을 에이전트가 덮어쓰지 않습니다. 아직 실행할 검사가 남아 있으면 `--dry-run`은 `ready`(`due: "recheck"`)로 표시하고 이유에 그 파일도 함께 적습니다.

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "blocked",
      "reason": "WORKFLOW_EVIDENCE_FAILURE: the checks of run 492b44a0-… pass on the files as they are, but a delivered file is not what was claimed: .agents/results/report.md (SHA-256 at the claim 8bab9808…, now 25b8cd14…). …",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

먼저 아무 파일도 쓰지 않고 변경 내용을 확인합니다. 명령은 이유에 나와 있습니다.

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
   OMA는 덮어쓰기 전 파일 사본을 보관하고 그 경로를 `replaced`에 출력합니다. 복원 뒤에는 클레임이 다시 유효해집니다(`reused`). 수락된 다른 클레임에 현재 내용이 필요하다면, 파일 이름을 직접 지정하지 않는 한 `restore`는 그 파일을 건드리지 않고 종료 코드 `1`로 끝납니다. 10 MB가 넘는 파일, 이전 릴리스가 기록한 클레임, 또는 `oma memory gc`가 이미 삭제한 사본은 OMA가 갖고 있지 않으며, `restore`는 그 사실을 알리고 종료 코드 `1`로 끝납니다.
2. **새 내용이 맞다면:** 제품 코드와 계획은 그대로 두고, 새 실행(`begin` 또는 `spawn` 후 `verify --required`)에서 그 파일을 `artifacts`에, 파일이 없어졌다면 `changedFiles`에 담아 다시 클레임하세요. 이 실행은 그 파일을 다시 써도 됩니다. 검사가 다루는 다른 파일을 바꾸면 `failed`로 끝나고, 클레임에서 그 파일을 빠뜨리면 `partial`로 끝납니다. 이 실행은 시도 횟수에 포함되며, 작업의 클레임이 다시 수락되기 전까지 OMA는 같은 종류의 실행을 거부합니다.

### 여러 작업이 함께 쓰는 파일 {#files-that-several-tasks-write}

전달 파일이 바뀐 이유가 나중 작업인 경우가 많습니다. 예를 들어 세 작업이 차례로 `CHANGELOG.md`에 한 줄씩 추가하는 경우입니다. OMA가 수락한 나중 클레임이 `artifacts`나 `changedFiles`에 그 파일을 지금 내용 그대로 담고 있으면, 전달 파일이 바뀐 것으로 세지 않습니다. 나중 작업이 파일을 옮기거나 지운 경우도 마찬가지입니다. 앞선 작업은 수락된 상태로 남고, 이유에는 그 파일을 맡은 실행이 나옵니다.

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

사라진 줄은 판단에 영향을 주지 않습니다. 하지만 이유에 사라진 줄이 나오면 확인해 보세요. 나중 작업이 앞선 작업의 내용을 덮어썼을 수 있고, 검사가 이를 항상 알아채지는 못합니다.

이 클레임들이 모두 끝난 뒤 누군가 파일을 바꾸면 관련 작업이 모두 `blocked`가 되지만, 결정은 한 번이면 됩니다. 각 이유는 마지막으로 수락된 버전의 실행을 알려 줍니다. 그 버전을 복원하거나, 이 작업들 중 하나의 새 실행에서 새 내용을 클레임하세요.

마지막 작업이 끝나지 않은 경우도 있습니다. 에이전트가 `CHANGELOG.md`에 한 줄을 추가한 뒤 실행이 `partial`로 끝났거나 컴퓨터가 꺼진 경우입니다. 이때는 지금 내용을 맡은 클레임이 없고, 그 작업의 다음 클레임만 이를 맡을 수 있습니다. 그래서 `resume`은 앞선 작업들의 검사가 통과하는 한, 그 작업을 자신이 의존하는 작업보다도 먼저 진행합니다. 앞선 작업들은 `ready`(`due: "recheck"`) 상태로 기다리며, 이유에 먼저 진행할 작업이 나옵니다.

새 에이전트의 프롬프트에는 지난 실행이 바꿔 놓은 파일이 나오고, `oma agent begin`도 같은 내용을 표준 오류에 출력합니다. 에이전트가 클레임 당시 내용으로 되돌리지 않는다면 새 클레임에 그 파일을 담아야 합니다. 둘 다 하지 않으면 앞선 작업들은 `blocked`로 끝납니다. 끝나지 않은 작업이 `manual`인 경우처럼 OMA가 그 작업의 에이전트를 시작할 수 없을 때도 앞선 작업들은 `blocked`가 됩니다. 그 작업을 해결하면 다시 유효해집니다.

`.agents/results/`의 보고서는 그 실행에만 속하므로, 바뀌면 언제나 결정이 필요합니다.

## 복구 예시

| 상황 | 조치 | 예상 결과 |
| --- | --- | --- |
| 필수 검사가 실행되지 않았거나 입력이 바뀜 | `oma agent finish` 또는 `oma agent resume SESSION_ID --no-agents`를 실행합니다. | OMA가 누락되거나 오래된 검사를 실행합니다. 통과하면 에이전트를 시작하지 않고 클레임이 유지됩니다. |
| 필수 검사가 실패함 | `finish` 전이라면 파일을 고치고 `oma agent verify RUN_ID --required`를 다시 실행합니다. `finish` 뒤라면 파일을 고치고 `oma agent resume SESSION_ID --no-agents`를 실행합니다. | 파일이 바뀌었으므로 OMA가 검사를 다시 실행합니다. 통과하면 새 클레임이나 새 실행 없이 기존 클레임이 유지됩니다. |
| 샌드박스, 만료된 로그인, 꺼져 있던 서비스 때문에 검사가 실패함 | 원인을 해결한 뒤 `oma agent resume SESSION_ID --no-agents --rerun-failed`를 실행합니다. | OMA가 같은 파일에서 실패한 검사를 다시 실행합니다. 통과하면 새 클레임이나 새 실행 없이 기존 클레임이 유지됩니다. |
| 클레임 뒤 전달 파일이 바뀜 | 이유에 나온 `oma agent restore` 명령을 먼저 `--dry-run`으로 실행해 확인한 뒤 되돌리거나, 새 실행으로 새 내용을 클레임합니다. | 복원하면 클레임이 다시 `reused`가 되고, 새 실행이 새 내용을 클레임합니다. |
| 클레임을 쓰기 전에 프로세스가 종료됨 | 네이티브 실행은 `partial` 또는 `failed` 클레임으로 마무리합니다. 스폰된 실행은 별도 조치가 필요 없으며 `resume`이 프로세스 종료를 감지합니다. 그다음 `oma agent resume SESSION_ID --dry-run`을 실행합니다. | `safe` 작업은 `ready`(`due: "agent"`), `manual` 작업은 `blocked`가 됩니다. |
| 의존 작업에 새 에이전트 결과가 생김 | `oma agent resume SESSION_ID --no-agents`(또는 옵션 없이)를 실행합니다. | 의존하는 작업을 먼저 재검사하고, 검사가 실패할 때만 에이전트를 시작합니다. |
| 계획의 계약이 바뀜 | 계획이 안정된 뒤 새 세션과 새 실행을 시작합니다. | 새 실행이 새 계약 스냅샷을 남기며 이전 증거는 재사용하지 않습니다. |
| 작업에 결정이 필요함 | `blocked`로 기록하거나 열린 항목을 `unresolved`에 적습니다. | `manual` 작업은 `blocked`로 남습니다. `safe` 작업에서는 `oma agent resume`이 에이전트를 시작하므로 먼저 결정하거나 `--no-agents`를 사용하세요. |

## 다음 단계

- `begin`, `verify`, `finish`, `restore`, `resume`의 오류 메시지: [문제 해결](./troubleshooting.md#find-your-error)
- 구문 분석 오류, 벤더 도구 누락, 스케줄, 오래된 평가 데이터: [문제 해결](./troubleshooting.md)
- 작업 계약이 담긴 계획 정의하기: [멀티 에이전트 프로젝트](./multi-agent-project.md)
