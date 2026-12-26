---
title: 병렬 실행
description: 현재 CLI 구문, 태스크 파일, 인라인 모드, 워크스페이스 격리, 모델과 벤더 해석, 모니터링, 세션 ID, 복구 패턴을 사용해 OMA 디스패치 역할을 병렬로 실행하는 방법을 설명합니다.
---

# 병렬 실행

oh-my-agent는 여러 전문 에이전트를 병렬로 실행합니다. 예를 들어 백엔드, 프론트엔드, 모바일 에이전트가 애플리케이션의 서로 다른 부분을 맡는 동안, 오케스트레이터는 영속적인 실행 상태와 실행 기록으로 이들을 조율합니다.

---

## oma agent spawn: 단일 에이전트 스폰 {#agentspawn-single-agent-spawning}

### 기본 구문

```bash
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

### 파라미터

| 파라미터 | 필수 | 설명 |
|-----------|----------|-------------|
| `agent-id` | 예 | 표준 디스패치 역할: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` |
| `prompt` | 예 | 태스크 설명 (따옴표로 감싼 문자열 또는 프롬프트 파일 경로) |
| `session-id` | 예 | 같은 기능을 작업하는 에이전트를 그룹화합니다. 형식: `YYYYMMDD-HHmmss` 또는 고유 문자열. |
| `options` | 아니오 | 아래 옵션 표 참조 |

### 옵션

| 플래그 | 단축 | 설명 |
|------|-------|-------------|
| `--workspace <path>` | `-w` | 에이전트의 작업 디렉토리. 에이전트는 이 디렉토리 내의 파일만 수정합니다. |
| `--vendor <vendor>` | | 이 스폰의 CLI 벤더를 오버라이드합니다(`antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`). |
| `--resumed-from <run-id>` | | 재시도를 앞선 근거 기반 실행에 연결합니다. |
| `--fallback-vendors <vendors>` | | 기본 벤더를 실행할 수 없을 때 사용할 쉼표로 구분한 벤더 폴백 순서입니다. |
| `--task-id <id>` | | 세션 계획의 태스크 ID에 스폰을 연결합니다. |
| `--isolation <mode>` | | `worktree`는 임시 OMA 워크트리 디렉토리 아래에 새 git 워크트리를 만듭니다. 에이전트의 변경은 커밋되지 않은 채로 워크트리에 남으므로, 검토한 뒤 커밋하고 머지하거나 폐기할 수 있습니다. |
| `--read-only` | | 리뷰어용 옵션입니다. 에이전트가 파일을 수정하지 않으며 응답이 보고서로 저장됩니다. |
| `--edit-only` | | 파일 편집만 허용합니다. 에이전트는 명령을 실행하지 않으므로 부모 프로세스가 검사를 실행합니다. 이런 모드가 없는 벤더는 실행을 거부합니다. |
| `--model-id <id>` | | 대상 CLI가 기대하는 표기의 모델로 실행합니다. 이 스폰에서는 effort와 프로바이더 경로를 포함해 설정된 플랜을 대체합니다. |

`--read-only`, `--edit-only`, 그리고 둘 다 지정하지 않는 경우가 스폰의 세 가지 권한 수준입니다. 둘 다 없으면 벤더의 자동 승인 플래그로 실행됩니다.

| 벤더 | `--edit-only`가 전달하는 인자 | 효과 |
|------|-------------------------------|------|
| Claude Code | `--disallowedTools Bash --permission-mode acceptEdits` | 편집은 적용되고 셸은 사용할 수 없습니다 |
| Grok | `--permission-mode acceptEdits --allow Edit --allow Write` | 편집은 적용되고 셸은 거부됩니다 |
| Antigravity | `--mode accept-edits` | 편집은 적용되고 셸은 거부됩니다 |
| Qwen Code | `--approval-mode auto-edit` | 편집은 적용되고 셸은 사용할 수 없습니다. 신뢰하지 않는 폴더에서는 Qwen이 모드를 초기화합니다 |
| Kiro | `--trust-tools=fs_read,fs_write` | 편집은 적용되고 셸은 거부됩니다 |
| Codex | `--sandbox workspace-write` | Codex에는 도구 단위 규칙이 없어 셸이 샌드박스 안에서 실행되며 쓰기는 워크스페이스로 제한되고 네트워크는 꺼집니다 |
| pi | `--exclude-tools bash,powershell` | 셸 도구가 제거됩니다 |
| Cursor, OpenCode, Kilo, Kimi | (없음) | `vendors.<id>.edit_only_flag`로 제한을 지정하지 않으면 거부됩니다 |

위 6개 행은 2026-11-16에 설치된 CLI로 확인했습니다(Claude Code 2.1.325, Grok 1.0.77, agy 1.5.9, Qwen Code 0.27.1, kiro-cli 3.2.1, Codex 0.167.1). Cursor는 `--sandbox enabled` 유무와 관계없이 `--force` 없이 셸 도구가 실행되었기 때문에 거부됩니다. 각 벤더의 사용자 수준 허용 규칙은 이 플래그들 위에도 그대로 적용됩니다.

### 예제

```bash
# Spawn a backend agent with default vendor
oma agent spawn backend "Implement JWT authentication API with refresh tokens" session-01

# Spawn with workspace isolation
oma agent spawn backend "Auth API + DB migration" session-01 -w ./apps/api

# Override the CLI vendor for this specific spawn
oma agent spawn frontend "Build login form" session-01 --vendor claude -w ./apps/web

# Retry a run while preserving its evidence chain
oma agent spawn backend "Fix the payment gateway issue" session-01 --resumed-from run-123

# Use a prompt file instead of inline text
oma agent spawn backend ./prompts/auth-api.md session-01 -w ./apps/api

# Run inside an isolated git worktree (hypothesis spawn pattern)
oma agent spawn backend "Try a Drizzle-based rewrite" session-01 --isolation worktree

# Hand a task to a named vendor and model, with edits approved and nothing else
oma agent spawn docs ./prompts/translate-intro.md session-01 --vendor grok --model-id grok-4.7 --edit-only
```

---

## 백그라운드 프로세스를 통한 병렬 스폰

여러 에이전트를 동시에 실행하려면 셸 백그라운드 프로세스를 사용합니다:

```bash
# Spawn 3 agents in parallel
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api &
oma agent spawn frontend "Build login form" session-01 -w ./apps/web &
oma agent spawn mobile "Auth screens with biometrics" session-01 -w ./apps/mobile &
wait  # Block until all agents complete
```

`&`는 각 에이전트를 백그라운드에서 실행합니다. `wait`는 모든 백그라운드 프로세스가 완료될 때까지 블록합니다.

### 워크스페이스 인식 패턴 {#workspace-aware-pattern}

에이전트를 병렬로 실행할 때 파일 충돌을 방지하기 위해 항상 별도의 워크스페이스를 할당하세요:

```bash
# Full-stack parallel execution
oma agent spawn backend "JWT auth + DB migration" session-02 -w ./apps/api &
oma agent spawn frontend "Login + token refresh + dashboard" session-02 -w ./apps/web &
oma agent spawn mobile "Auth screens + offline token storage" session-02 -w ./apps/mobile &
wait

# After implementation, run QA (sequential; depends on implementation)
oma agent spawn qa "Review all implementations for security and accessibility" session-02 --read-only
```

---

## oma agent batch: 작업 목록 항목당 하나의 세션 {#agentbatch-worklist}

번역할 파일이나 마이그레이션할 모듈처럼 형태가 같은 항목이 많을 때 배치를 사용합니다. 각 항목의 완료 여부는 에이전트의 말이 아니라 검사 명령이 결정합니다.

```bash
oma agent batch <agent-id> <prompt-template> --items <file> --check "<command>" [options]
```

- `--items`는 한 줄에 항목 하나씩 적힌 파일입니다(`-`는 표준 입력을 읽습니다). 빈 줄과 `#` 주석은 건너뛰고 중복은 제거됩니다.
- `--check`는 항목이 완료되면 0으로 종료하는 명령입니다. 모든 인자의 `{item}`이 해당 항목으로 치환되며 셸 없이 실행됩니다.
- `<prompt-template>`은 `{item}`을 포함한 파일입니다. 각 세션은 치환된 템플릿, 검사 명령, 현재 검사 출력을 받습니다.

배치는 먼저 모든 항목에 검사를 실행해 이미 통과한 항목은 건너뜁니다. 남은 항목마다 시도 1회당 에이전트 세션 하나를 실행하고, 세션이 끝나면 부모 프로세스가 검사를 다시 실행합니다. 에이전트가 정상 종료해도 완료로 치지 않으며 오직 검사 결과만 인정됩니다. 같은 명령을 다시 실행하면 검사가 남은 항목을 가려내므로 배치를 이어서 진행할 수 있습니다.

| 플래그 | 설명 |
|--------|------|
| `--vendor <vendor>` | 모든 항목에 사용할 CLI 벤더 |
| `--fallback-vendors <vendors>` | 현재 벤더가 계속 실패할 때 순서대로 전환할 벤더 |
| `--model-id <id>` | 기본 벤더용 모델입니다. 폴백 벤더는 자체 설정을 사용합니다 |
| `--edit-only` | 파일 편집만 허용합니다 |
| `--concurrency <count>` | 동시에 실행할 세션 수(기본값 3) |
| `--max-attempts <count>` | 실패로 보고하기 전 항목당 최대 세션 수(기본값 2) |
| `--dry-run` | 검사를 실행하고 어떤 항목이 디스패치될지 보고합니다 |
| `--session-id <id>`, `--workspace <path>`, `--timeout-seconds`, `--deadline` | `oma agent spawn`과 같은 의미입니다 |

벤더 실패는 0이나 3이 아닌 종료 코드로 끝난 스폰을 뜻하며, 벤더 CLI 자체가 실패했음(할당량 소진, 인증 오류, 크래시)을 의미합니다. 이는 시도 횟수를 차감하지 않습니다. 벤더 실패가 두 번 연속 발생하면 배치는 다음 폴백 벤더로 넘어가고, 남은 벤더가 없으면 멈춘 뒤 나머지 항목을 `not-run`으로 보고해 소진된 벤더에 남은 목록을 계속 보내지 않습니다.

```bash
# Fix lint errors one file per session; rerun the same command to resume
oma agent batch frontend ./prompts/fix-lint.md \
  --items ./files-with-lint-errors.txt \
  --check "bunx biome check {item}" \
  --vendor antigravity --fallback-vendors grok,claude --edit-only
```

보고서는 `.agents/results/batch-<timestamp>/report.json`에 저장되며 항목마다 `already-passing`, `fixed`, `failed`, `not-run` 중 하나가 기록됩니다. `failed`나 `not-run` 항목이 하나라도 있으면 종료 코드 1로 끝납니다.

---

## 멀티 CLI 설정

oh-my-agent은 `.agents/oma-config.yaml`의 `model_preset`을 보고 각 에이전트를 알맞은 CLI로 라우팅합니다. 쓰는 벤더에 맞는 빌트인 프리셋을 고르고, 필요하면 에이전트별로 따로 오버라이드하면 됩니다.

### 설정 예시

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed   # mixed: Claude for coordination, Codex for implementation/explore

# Override specific agents on top of the preset
agents:
  frontend: { model: anthropic/claude-sonnet-5-6 }
  backend:  { model: openai/gpt-6.1-terra, effort: high }
```

빌트인 프리셋은 `auto`, `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro`, `mixed`입니다. 자세한 내용은 [에이전트별 모델](../guide/per-agent-models.md)을 참고하세요.

### 벤더 해석

`oma agent spawn`이 어떤 CLI를 쓸지 결정하는 순서입니다:

| 우선순위 | 소스 | 예시 |
|----------|--------|---------|
| 1 (최고) | `--vendor` 플래그 | `oma agent spawn backend "task" session-01 --vendor claude` |
| 2 | `oma-config.yaml`의 `agents:` 오버라이드 | `agents: { backend: { model: openai/gpt-6.1-terra } }` |
| 3 | 활성 `model_preset`의 에이전트 기본값 | 에이전트 역할로 프리셋 조회 |

`--vendor` 플래그가 항상 우선합니다. 플래그가 없으면 `agents:` 오버라이드, 프리셋 기본값, 설정된 폴백 CLI 순서로 확인합니다. `model_preset: auto`이면 현재 런타임의 네이티브 설정이 모델을 제공합니다.

---

## Orca 안에서 {#inside-orca}

[Orca](https://github.com/stablyai/orca) 안에서는 실행의 내용(역할, 계획, 리뷰와 judge 규칙, 실행 기록)은 oma가 맡고, 워커 실행은 Orca가 맡습니다. 환경에 `ORCA_CLI_COMMAND` 또는 `ORCA_TERMINAL_HANDLE`이 있으면 Orca 세션입니다. 두 변수는 Orca가 실행하는 모든 에이전트에 설정합니다. 이 경로를 선택하는 oma 설정 키는 없습니다.

| 항목 | Orca 밖 | Orca 안 |
|---|---|---|
| 디스패치 | 벤더가 일치하면 네이티브 서브에이전트, 아니면 `oma agent spawn` | 모든 에이전트가 Orca 워커: `orca orchestration worker-start --agent <vendor>`. 설정이 모델을 고정한 경우 `--model`과 `--effort`를 붙입니다. Orca에 설치된 어떤 벤더로도 역할을 실행할 수 있습니다 |
| 태스크 상태 | `task-board-*.md`, `progress-*.md` 파일 | `orca orchestration task-create --deps`로 만든 Orca Task |
| 대기 | 완료 알림, 또는 `oma agent status`와 진행 파일 폴링 | 코디네이터가 턴을 끝내고, 워커가 `worker_done`을 보내거나 질문하면 Orca가 깨웁니다. 폴링 없음 |
| 이른 종료 | Stop 훅이 지속 워크플로우를 다시 작업으로 돌려보냅니다 | Stop 훅은 나서지 않습니다. 워커를 볼 수 없기 때문입니다. 코디네이터가 너무 일찍 멈추면 계속하라고 말하세요 |
| 증거 | `oma agent begin`/`verify`/`finish` 실행 기록 | 동일. 각 워커가 직접 실행하며, 실행 기록에 워커의 벤더가 남습니다 |
| 읽기 전용 리뷰어 | `oma agent spawn --read-only` | 지시문으로만: 워커의 스펙에 "do not edit files"라고 적습니다 |
| 비용과 시간 상한 | `session.quota_cap`, `session.execution` | 적용되지 않음. 둘 다 `oma agent spawn` 실행만 셉니다 |
| 스케줄 | `oma schedule` | `orca automations`. `oma schedule`은 그쪽을 가리키는 안내를 출력합니다 |

Orca 안에서도 `oma agent spawn`에 남는 것이 두 가지 있습니다. `oma agent batch` 워크리스트와 `model_preset: free`의 에이전트입니다. FreeLLMAPI 라우팅은 spawn 경로에만 있기 때문입니다.

에이전트는 워커 절차를 실행 시점에 `orca skills get orchestration`에서 읽으므로 설치된 Orca 버전을 따릅니다. 규칙 자체는 `.agents/skills/_shared/core/dispatch.md`에 있습니다.

---

## 벤더별 스폰 방식

스폰 메커니즘은 IDE/CLI에 따라 다릅니다:

| 벤더 | 에이전트 스폰 방법 | 결과 처리 |
|--------|----------------------|-----------------|
| **Claude Code** | 같은 벤더 태스크는 `.claude/agents/{name}.md`와 함께 `Agent` 도구를 쓰고, 다른 벤더 태스크는 `oma agent spawn`으로 폴백합니다. | 에이전트마다 알림 |
| **Codex CLI** | 같은 벤더 태스크는 `.codex/agents/{name}.toml`의 네이티브 커스텀 에이전트를 쓰고, 다른 벤더 태스크는 `oma agent spawn`으로 폴백합니다. | JSON 출력 |
| **Antigravity CLI/IDE** | `agy` 런타임을 통해 `oma agent spawn`을 사용하며 커스텀 네이티브 서브에이전트가 필요하지 않습니다. | 파일로 보존되는 실행 기록과 결과 파일 폴링 |
| **Cursor** | 가능한 경우 생성된 Cursor 통합을 사용하고, 아니면 `oma agent spawn`을 사용합니다. | 결과 파일 폴링 |
| **OpenCode / pi** | 선택된 경우 인프로세스 확장 브리지를 사용하고, 벤더 간 작업에는 `oma agent spawn`을 사용합니다. | 결과 파일 폴링 |
| **CLI 폴백** | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | 근거 기반 결과 폴링 |

Claude Code 내에서 실행 시 워크플로우는 `Agent` 도구를 직접 사용합니다:

```text
Agent(subagent_type="backend-engineer", prompt="...", run_in_background=true)
Agent(subagent_type="frontend-engineer", prompt="...", run_in_background=true)
```

같은 메시지에서 여러 Agent 도구를 호출하면 진정한 병렬로 실행됩니다(순차적 대기 없음).

벤더가 달라도 같은 디스패치 규칙이 적용됩니다:

1. `.agents/oma-config.yaml`에서 `target_vendor_for_agent`를 해석합니다
2. 현재 런타임 벤더와 일치하면 그 벤더의 네이티브 에이전트 파일을 씁니다
3. 일치하지 않으면 해당 에이전트에 한해 `oma agent spawn`을 씁니다

---

## 에이전트 모니터링

### 개별 에이전트 상태 확인

```bash
oma agent status <session-id> <agent-id>
```

`{agent-id}:{status}`를 출력합니다. 예: `backend:running`.

---

## 세션 ID 전략

세션 ID는 같은 기능을 작업하는 에이전트를 그룹화합니다. 모범 사례:

- **기능당 하나의 세션:** "사용자 인증"을 작업하는 에이전트가 모두 `session-auth-01`을 공유
- **형식:** 설명적 ID 사용: `session-auth-01`, `session-payment-v2`, `20260324-143000`
- **자동 생성:** `/work`는 훅의 `sid`를 쓰고, 훅이 없으면 `YYYYMMDD-HHmmss` 형식의 ID를 씁니다
- **반복에 재사용:** 수정과 함께 에이전트를 재스폰할 때 같은 세션 ID 사용

세션 ID가 결정하는 것:
- 에이전트가 읽고 쓰는 실행 범위 메모리 파일 (`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`, `result-{agentId}-{taskId}-{runId}-{sessionId}.md`)
- 최종 보고서에서 결과가 그룹화되는 방법

---

## 병렬 실행 팁

### 해야 할 것

1. **먼저 API 컨트랙트를 확정하세요.** 프론트엔드와 백엔드 에이전트가 엔드포인트, 요청/응답 스키마, 에러 형식에 합의하도록 구현 에이전트 스폰 전에 `/plan`을 실행하세요.

2. **기능당 하나의 세션 ID를 사용하세요.** 에이전트 출력이 그룹화됩니다.

3. **별도의 워크스페이스를 할당하세요.** 에이전트를 격리하기 위해 항상 `-w`를 사용하세요:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **적극적으로 모니터링하세요.** 문제를 일찍 포착하기 위해 `oma agent status`를 확인하세요. 실패한 에이전트는 빨리 잡지 않으면 턴을 낭비합니다.

5. **구현 후 QA를 실행하세요.** 모든 구현 에이전트 완료 후 QA 에이전트를 순차적으로 스폰하세요:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01 --read-only
   ```

6. **재스폰으로 반복하세요.** 에이전트 출력에 수정이 필요하면 원래 태스크에 수정 컨텍스트를 추가하여 재스폰하세요. 새 세션을 시작하지 마세요.

7. **불확실하면 `/oma-mode`로 시작하세요.** 목표에 맞는 경로를 고릅니다. PM이 주도하고 전체 결과에 QA를 한 번 실행하는 흐름을 원하면 `/work`를 선택하세요.

### 하지 말아야 할 것

1. **두 에이전트가 같은 파일을 고치게 하지 마세요.** 서로의 작업을 덮어씁니다. 에이전트마다 맡을 파일을 나누거나 worktree를 따로 주세요. 한 번만 스폰할 때는 `--isolation worktree`, 계획의 태스크에는 [`oma run worktrees`와 `oma run merge`](../cli-interfaces/commands.md#run-worktrees)를 씁니다.

2. **에이전트를 동시에 3개보다 많이 띄우지 마세요.** 동시 에이전트 수가 많다고 항상 더 빠른 결과를 얻는 것은 아닙니다. 각 에이전트는 메모리와 CPU 리소스가 필요합니다. 기본값 3은 대부분의 시스템에 맞게 조정되어 있습니다.

3. **계획 단계를 건너뛰지 마세요.** 계획 없이 에이전트를 스폰하면 구현이 서로 어긋납니다. 예를 들어 프론트엔드는 하나의 API 형태를 기반으로 구축하고 백엔드는 다른 형태를 구축합니다.

4. **실패한 에이전트를 무시하지 마세요.** 실패한 에이전트의 작업은 불완전합니다. 구조화된 클레임이나 실행 범위 결과 파일에서 실패 이유를 확인하고, 프롬프트를 수정하여 재스폰하세요.

5. **관련 작업에 세션 ID를 혼합하지 마세요.** 백엔드와 프론트엔드 에이전트가 같은 기능을 작업한다면 오케스트레이터가 조율할 수 있도록 세션 ID를 공유해야 합니다.

---

## 전체 예제

사용자 인증 기능 구축을 위한 전체 병렬 실행 워크플로우:

```bash
# Step 1: Plan the feature
# (In your AI IDE, run /plan or describe the feature)
# This creates .agents/results/plan-{sessionId}.json with task breakdown

# Step 2: Spawn implementation agents in parallel
oma agent spawn backend "Implement JWT auth API with registration, login, refresh, and logout endpoints. Use Argon2id for password hashing. Follow the API contract in .agents/results/api-contracts/" session-auth-01 -w ./apps/api &
oma agent spawn frontend "Build login and registration forms with email validation, password strength indicator, and error handling. Use the API contract for endpoint integration." session-auth-01 -w ./apps/web &
oma agent spawn mobile "Create auth screens (login, register, forgot password) with biometric login support and secure token storage." session-auth-01 -w ./apps/mobile &

# Step 3: Wait for all implementation agents
# (monitor them from a second terminal; see the block below)
wait

# Step 4: Run QA review
oma agent spawn qa "Review all auth implementations across backend, frontend, and mobile for OWASP Top 10 compliance, accessibility, and cross-domain consistency." session-auth-01 --read-only

# Step 5: If QA finds issues, re-spawn specific agents with fixes
oma agent spawn backend "Fix: QA found missing rate limiting on login endpoint and SQL injection risk in user search. Apply fixes per QA report." session-auth-01 -w ./apps/api

# Step 6: Re-run QA to verify fixes
oma agent spawn qa "Re-review backend auth after fixes." session-auth-01 --read-only
```

---

## 관련 문서

- [에이전트 결과 및 재개](../guide/agent-results-and-resume.md): 실행 기록, 클레임, `oma agent resume`
- [멀티 에이전트 프로젝트 가이드](../guide/multi-agent-project.md)
- [에이전트별 모델](../guide/per-agent-models.md)
- [/work 워크플로우](./workflows.md#work)
- [CLI 명령어 레퍼런스](../cli-interfaces/commands.md)
