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
| `agent-id` | 예 | 표준 디스패치 역할: `orchestrator`, `architecture`, `qa`, `pm`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` |
| `prompt` | 예 | 태스크 설명 (따옴표로 감싼 문자열 또는 프롬프트 파일 경로) |
| `session-id` | 예 | 같은 기능을 작업하는 에이전트를 그룹화합니다. 형식: `session-YYYYMMDD-HHMMSS` 또는 고유 문자열. |
| `options` | 아니오 | 아래 옵션 표 참조 |

### 옵션

| 플래그 | 단축 | 설명 |
|------|-------|-------------|
| `--workspace <path>` | `-w` | 에이전트의 작업 디렉토리. 에이전트는 이 디렉토리 내의 파일만 수정합니다. |
| `--vendor <vendor>` | | 이 스폰의 CLI 벤더를 오버라이드합니다(`antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`). |
| `--resumed-from <run-id>` | | 재시도를 앞선 근거 기반 실행에 연결합니다. |
| `--fallback-vendors <vendors>` | | 기본 벤더를 실행할 수 없을 때 사용할 쉼표로 구분한 벤더 폴백 순서입니다. |
| `--task-id <id>` | | 세션 계획의 태스크 ID에 스폰을 연결합니다. |
| `--isolation <mode>` | | `worktree`는 임시 OMA 워크트리 디렉토리 아래에 새 git 워크트리를 만듭니다. 검토와 머지/폐기를 위해 워크트리를 유지합니다. |
| `--read-only` | | 스폰된 에이전트를 비파괴 도구만 사용하도록 제한합니다. |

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
oma agent spawn qa "Review all implementations for security and accessibility" session-02
```

---

## oma agent parallel: 인라인 병렬 모드 {#agentparallel-inline-parallel-mode}

백그라운드 프로세스 관리를 자동으로 처리하는 더 깔끔한 구문:

### 구문

```bash
oma agent parallel --inline "<agent1>:<prompt1>" "<agent2>:<prompt2>" [options]
```

### 예제

```bash
# Basic parallel execution
oma agent parallel --inline \
  "backend:Implement auth API" \
  "frontend:Build login form" \
  "mobile:Auth screens"

# With no-wait (fire and forget)
oma agent parallel --inline "backend:Auth API" "frontend:Login form" --no-wait

# All agents share the same session automatically
oma agent parallel --inline \
  "backend:JWT auth with refresh tokens" \
  "frontend:Login form with email validation" \
  "db:User schema with soft delete and audit trail" \
  --session-id session-auth-01
```

`--inline` 플래그는 각 `agent:task` 인자를 파싱합니다. 특정 워크스페이스가 필요한 태스크에는 세 번째 콜론 구분 경로(`agent:task:workspace`)를 추가하세요. `--inline` 없이 `{tasks: [{id?, agent, task, workspace?}]}` 형태의 YAML 태스크 파일을 전달할 수 있습니다. `--session-id`는 결과를 기존 세션과 YAML 파일의 태스크 ID에 연결합니다.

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
  frontend: { model: anthropic/claude-sonnet-5-5 }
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
| 실시간 보기 | `oma dashboard` | Orca의 워커 목록 |
| 증거 | `oma agent begin`/`verify`/`finish` 실행 기록 | 동일. 각 워커가 직접 실행하며, 실행 기록에 워커의 벤더가 남습니다 |
| 읽기 전용 리뷰어 | `oma agent spawn --read-only` | 지시문으로만: 워커의 스펙에 "do not edit files"라고 적습니다 |
| 비용과 시간 상한 | `session.quota_cap`, `session.execution` | 적용되지 않음. 둘 다 `oma agent spawn` 실행만 셉니다 |
| 스케줄 | `oma schedule` | `orca automations`. `oma schedule`은 그쪽을 가리키는 안내를 출력합니다 |

Orca 안에서도 `oma agent spawn`에 남는 것이 두 가지 있습니다. `oma agent batch` 워크리스트와 `model_preset: free`의 에이전트입니다. FreeLLMAPI 라우팅은 spawn 경로에만 있기 때문입니다.

에이전트는 워커 절차를 실행 시점에 `orca skills get orchestration`에서 읽으므로 설치된 Orca 버전을 따릅니다. 규칙 자체는 `.agents/skills/_shared/core/vendor-detection.md`(Dispatch Rule)에 있습니다.

---

## 벤더별 스폰 방식

스폰 메커니즘은 IDE/CLI에 따라 다릅니다:

| 벤더 | 에이전트 스폰 방법 | 결과 처리 |
|--------|----------------------|-----------------|
| **Claude Code** | 같은 벤더 태스크는 `.claude/agents/{name}.md`와 함께 `Agent` 도구를 쓰고, 다른 벤더 태스크는 `oma agent spawn`으로 폴백합니다. | 동기 반환 |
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

### 터미널 대시보드

```bash
oma dashboard terminal
```

실시간 테이블 표시:
- 세션 ID 및 전체 상태
- 에이전트별 상태 (실행 중, 완료, 실패)
- 턴 수
- 진행 파일의 최근 활동
- 경과 시간

대시보드는 `.agents/state/memories/`를 감시하여 실시간으로 업데이트합니다. 에이전트가 진행 상황을 기록할 때마다 새로 고칩니다.

### 웹 대시보드

```bash
oma dashboard web
# Serves the dashboard at http://127.0.0.1:9847
```

기능:
- WebSocket을 통한 실시간 업데이트
- 연결 끊김 시 자동 재연결
- 색상 코딩된 에이전트 상태 표시기
- 진행 파일과 결과 파일에서 활동 로그 스트리밍
- 세션 히스토리

### 권장 터미널 레이아웃

최적의 가시성을 위해 3개 터미널을 사용합니다:

| 터미널 | 실행 | 용도 |
|----------|-----|---------|
| 1 | `oma dashboard terminal` | 실시간 모니터링 |
| 2 | `oma agent spawn …` 또는 `oma agent parallel …` | 에이전트 스폰 명령어 |
| 3 | 테스트, 빌드 로그, git | 검증과 git 작업 |

### 개별 에이전트 상태 확인

```bash
oma agent status <session-id> <agent-id>
```

특정 에이전트의 현재 상태를 반환합니다. 실행 중 / 완료 / 실패 상태와 함께 턴 수와 마지막 활동을 보여줍니다.

---

## 세션 ID 전략

세션 ID는 같은 기능을 작업하는 에이전트를 그룹화합니다. 모범 사례:

- **기능당 하나의 세션:** "사용자 인증"을 작업하는 에이전트가 모두 `session-auth-01`을 공유
- **형식:** 설명적 ID 사용: `session-auth-01`, `session-payment-v2`, `session-20260324-143000`
- **자동 생성:** 오케스트레이터가 `session-YYYYMMDD-HHMMSS` 형식으로 ID 생성
- **반복에 재사용:** 수정과 함께 에이전트를 재스폰할 때 같은 세션 ID 사용

세션 ID가 결정하는 것:
- 에이전트가 읽고 쓰는 실행 범위 메모리 파일 (`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`, `result-{agentId}-{taskId}-{runId}-{sessionId}.md`)
- 대시보드가 모니터링하는 대상
- 최종 보고서에서 결과가 그룹화되는 방법

---

## 병렬 실행 팁

### 해야 할 것

1. **먼저 API 컨트랙트를 확정하세요.** 프론트엔드와 백엔드 에이전트가 엔드포인트, 요청/응답 스키마, 에러 형식에 합의하도록 구현 에이전트 스폰 전에 `/plan`을 실행하세요.

2. **기능당 하나의 세션 ID를 사용하세요.** 에이전트 출력이 그룹화되고 대시보드 모니터링이 일관되게 유지됩니다.

3. **별도의 워크스페이스를 할당하세요.** 에이전트를 격리하기 위해 항상 `-w`를 사용하세요:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **적극적으로 모니터링하세요.** 문제를 일찍 포착하기 위해 대시보드 터미널을 열어두세요. 실패한 에이전트는 빨리 잡지 않으면 턴을 낭비합니다.

5. **구현 후 QA를 실행하세요.** 모든 구현 에이전트 완료 후 QA 에이전트를 순차적으로 스폰하세요:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01
   ```

6. **재스폰으로 반복하세요.** 에이전트 출력에 수정이 필요하면 원래 태스크에 수정 컨텍스트를 추가하여 재스폰하세요. 새 세션을 시작하지 마세요.

7. **불확실하면 `/oma-mode`로 시작하세요.** 목표에 맞는 경로를 고릅니다. PM이 주도하고 전체 결과에 QA를 한 번 실행하는 흐름을 원하면 `/work`를 선택하세요.

### 하지 말아야 할 것

1. **같은 워크스페이스에 에이전트를 스폰하지 마세요.** 같은 디렉토리에 쓰는 두 에이전트는 머지 충돌을 만들고 서로의 작업을 덮어씁니다.

2. **MAX_PARALLEL(기본 3)을 초과하지 마세요.** 동시 에이전트 수가 많다고 항상 더 빠른 결과를 얻는 것은 아닙니다. 각 에이전트는 메모리와 CPU 리소스가 필요합니다. 기본값 3은 대부분의 시스템에 맞게 조정되어 있습니다.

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
oma agent spawn qa "Review all auth implementations across backend, frontend, and mobile for OWASP Top 10 compliance, accessibility, and cross-domain consistency." session-auth-01

# Step 5: If QA finds issues, re-spawn specific agents with fixes
oma agent spawn backend "Fix: QA found missing rate limiting on login endpoint and SQL injection risk in user search. Apply fixes per QA report." session-auth-01 -w ./apps/api

# Step 6: Re-run QA to verify fixes
oma agent spawn qa "Re-review backend auth after fixes." session-auth-01
```

에이전트가 작업하는 동안 대시보드는 두 번째 터미널에서 실행하세요. Ctrl+C를 누를 때까지 계속 실행되므로 스폰 명령어와 같은 셸에 붙여 넣지 마세요:

```bash
oma dashboard terminal
```

---

## 관련 문서

- [에이전트 결과 및 재개](../guide/agent-results-and-resume.md): 실행 기록, 클레임, `oma agent resume`
- [대시보드 모니터링](../guide/dashboard-monitoring.md)
- [멀티 에이전트 프로젝트 가이드](../guide/multi-agent-project.md)
- [에이전트별 모델](../guide/per-agent-models.md)
- [/work 워크플로우](./workflows.md#work)
- [CLI 명령어 레퍼런스](../cli-interfaces/commands.md)
