---
title: 프로젝트 구조
description: oh-my-agent 설치의 독자를 위한 구조 지도입니다. .agents/의 SSOT, 대표 스킬 리소스, 워크플로우, 체크인된 에이전트 정의, 런타임 상태, 벤더 통합 계층, 소스 리포지토리 구조를 다룹니다.
---

# 프로젝트 구조

oh-my-agent을 설치하면 프로젝트에 두 가지 핵심 디렉토리 트리가 추가됩니다: `.agents/`(`.agents/state/memories/` 조율 저장소를 포함하는 단일 진실 원천)와 런타임 통합 계층(예: `.claude/`, `.cursor/`, `.codex/`)입니다.

---

## 대표 디렉토리 트리

아래 트리는 공용 리소스와 대표적인 도메인 스킬을 자세히 보여줍니다. 생략된 스킬도 동일한 `SKILL.md`와 선택적인 `resources/`, `stack/` 또는 스킬별 디렉토리 패턴을 따릅니다. 생성 파일이나 선택 파일이 없을 때는 실제 `.agents/` 트리를 기준으로 판단하세요.

```text
your-project/
├── .agents/                          ← Single Source of Truth (SSOT)
│   ├── oma-config.yaml           ← Language, model_preset, providers, agent overrides
│   │
│   ├── skills/
│   │   ├── _shared/                  ← Resources used by ALL agents
│   │   │   ├── README.md
│   │   │   ├── core/
│   │   │   │   ├── execution-policy.md
│   │   │   │   ├── code-intelligence.md
│   │   │   │   ├── skill-routing.md
│   │   │   │   ├── context-loading.md
│   │   │   │   ├── clarification-protocol.md
│   │   │   │   ├── dispatch.md
│   │   │   │   ├── runtime-errors.md
│   │   │   │   ├── test-approach.md
│   │   │   │   ├── anti-ai-prose.md
│   │   │   │   ├── git-signals.md
│   │   │   │   └── api-contracts/
│   │   │   │       ├── README.md
│   │   │   │       └── template.md
│   │   │   ├── runtime/
│   │   │   │   ├── memory-protocol.md
│   │   │   │   ├── result-contract.md
│   │   │   │   └── event-spec.md
│   │   │   └── conditional/
│   │   │       ├── experiments.md
│   │   │       └── diagram-engine.md
│   │   │
│   │   ├── oma-frontend/
│   │   │   ├── SKILL.md
│   │   │   └── resources/              ← execution, stack, Angular, snippets, checks
│   │   │
│   │   ├── oma-backend/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, ORM, checklist, recovery
│   │   │   └── stack/                  ← chosen backend variant (python, node, or rust) or /stack-set output
│   │   │
│   │   ├── oma-mobile/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, tech stack index, checks
│   │   │   ├── variants/               ← platform references (Flutter, React Native, Swift, Kotlin): stack.yaml, tech-stack.md, snippets.md
│   │   │   └── stack/                  ← created by /stack-set from the detected project
│   │   │
│   │   ├── oma-db/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── document-templates.md
│   │   │       ├── anti-patterns.md
│   │   │       ├── vector-db.md
│   │   │       ├── migration-playbook.md
│   │   │       ├── query-tuning.md
│   │   │       ├── iso-controls.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-design/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── external-design-skills.md
│   │   │       ├── product-interface-review.md
│   │   │       ├── redesign-protocol.md
│   │   │       ├── design-md-spec.md
│   │   │       ├── design-tokens.md
│   │   │       ├── data-grid.md
│   │   │       ├── asset-strategy.md
│   │   │       ├── getdesign-fetcher.md
│   │   │       ├── stitch-integration.md
│   │   │       ├── checklist.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-pm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── examples.md
│   │   │       ├── iso-planning.md
│   │   │       ├── task-template.json
│   │   │       ├── tracker-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-qa/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── iso-quality.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       ├── test-smell-audit.md
│   │   │       └── test-smell-audit.py
│   │   │
│   │   ├── oma-debug/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── bug-report-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-tf-infra/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── multi-cloud-examples.md
│   │   │       ├── cost-optimization.md
│   │   │       ├── policy-testing-examples.md
│   │   │       ├── iso-42001-infra.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-dev-workflow/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── mise-basics.md
│   │   │       ├── validation-pipeline.md
│   │   │       ├── example-task-wiring.md
│   │   │       ├── release-coordination.md
│   │   │       ├── tooling-profiles.md
│   │   │       ├── affected-checks.py
│   │   │       └── troubleshooting.md
│   │   │
│   │   ├── oma-translation/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── translation-rubric.md
│   │   │       ├── anti-ai-patterns.md
│   │   │       ├── style-skills.md
│   │   │       └── lang/
│   │   │           ├── _template.md
│   │   │           ├── en.md
│   │   │           ├── ja.md
│   │   │           ├── ko.md
│   │   │           └── zh.md
│   │   │
│   │   ├── oma-orchestration/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/
│   │   │   │   └── subagent-prompt-template.md
│   │   │   └── config/
│   │   │       └── cli-config.yaml
│   │   │
│   │   ├── oma-brainstorm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       └── triz-lite.md
│   │   │
│   │   ├── oma-scm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── conventional-commits.md
│   │   │       ├── merge-risk.md
│   │   │       ├── merge-invariants.md
│   │   │       └── ...
│   │   │
│   │   └── work/                      ← One such folder for each workflow
│   │   ├── work/                      ← Workflow folder (`metadata.oma-kind: workflow`)
│   │   │   └── SKILL.md
│   │   ├── oma-mode/                  ← Persistent: autonomous mode with a judge
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   ├── ultrawork/                 ← Persistent: 5-phase quality workflow
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   └── plan/ / brainstorm/ / architecture/ / deepinit/ / review/ / ...
│   │
│   ├── workflows/                    ← Optional: user-created custom workflows (`*.md`)
│   │
│   ├── agents/                        ← Checked-in subagent definitions
│   │   ├── architecture-reviewer.md / backend-engineer.md
│   │   ├── db-engineer.md / debug-investigator.md / design-reviewer.md / docs-curator.md
│   │   ├── engineer.md / frontend-engineer.md / judge.md / mobile-engineer.md / pm-planner.md
│   │   ├── qa-reviewer.md / refactor-engineer.md
│   │   ├── research-explorer.md / tf-infra-engineer.md
│   │   └── variants/                  ← per-vendor generation settings (destination, model, tools)
│   │
│   ├── results/                       ← Plans, claims, reports, and generated artifacts
│   ├── state/                         ← Active workflow state files
│   │   ├── work-state-{sessionId}.json    ← (exists only while the workflow is active)
│   │   ├── ultrawork-state-{sessionId}.json
│   │   └── memories/                  ← Coordination memory store (canonical path)
│   │       ├── task-board-{sessionId}.md          ← Task assignments and status
│   │       ├── progress-{agentId}-{taskId}-{runId}-{sessionId}.md ← Run-scoped progress updates
│   │       ├── session-metrics.md         ← Session evidence and experiment results
│   │       ├── experiment-ledger-{sessionId}.md ← Experiment tracking (conditional)
│   │       ├── lessons-{sessionId}.md     ← Lessons from actual experiments (conditional)
│   │       ├── session-work-{sessionId}.md ← Work workflow session state
│   │       ├── session-ultrawork-{sessionId}.md ← Ultrawork workflow session state
│   │       ├── session-oma-mode-{sessionId}.md ← oma-mode session state
│   │       ├── session-cost-{sessionId}.md ← Per-session spawn cost telemetry
│   │       └── archive/
│   │           └── metrics-{date}.md      ← Archived session metrics
│   └── mcp.json                       ← MCP server configuration
│
├── .claude/                           ← IDE Integration Layer
│   ├── settings.json                  ← Hooks registration and permissions
│   ├── hooks/                         ← Only the variant's runtime-required files (see below)
│   │   └── oma-hook.sh                ← Generated wrapper: resolves oma binary, exec oma hook "$@"
│   ├── skills/                        ← Symlinks → .agents/skills/
│   │   ├── oma-frontend -> ../../.agents/skills/oma-frontend
│   │   ├── oma-backend -> ../../.agents/skills/oma-backend
│   │   └── ...
│   └── agents/                        ← Subagent definitions for Claude Code
│       ├── backend-engineer.md
│       ├── frontend-engineer.md
│       └── ...
│
└── .serena/                           ← Older projects only: the former coordination store, still read
```

---

## .agents/: 진실의 원천 {#agents-the-source-of-truth}

핵심 디렉토리입니다. 에이전트에 필요한 모든 것이 여기에 있습니다. 에이전트 동작과 관련된 유일한 디렉토리이며, 다른 모든 디렉토리는 여기서 파생됩니다.

### oma-config.yaml {#oma-configcue-and-oma-configyaml}

**`oma-config.yaml`**: 중앙 설정 파일로 다음을 포함합니다.
- `language`: 응답 언어 코드 (en, ko, ja, zh, es, fr, de, pt, ru, nl, pl)
- `date_format`: 타임스탬프 형식 문자열 (`ISO`, `US`, `EU`; 기본값 `ISO`)
- `timezone`: IANA 시간대 식별자. 생략하면 시스템 시간대를 사용합니다.
- `model_preset`: 활성 모델 프리셋 키 (기본값 `auto`, 고정 또는 사용자 정의 프리셋)
- `providers`: 문서, 웹, 코드 인텔리전스, 시맨틱 메모리의 기능 프로바이더
- `auto_update_cli`: 백그라운드 업데이트 확인 (기본값 `true`, `false`로 옵트아웃)
- `telemetry`: 벤더 텔레메트리 옵트인 (기본값 `false`)
- `mcp.devtools_browsers`: 선택적인 브라우저 목록. 설정하지 않으면 기존 항목을 유지합니다.
- `agents`: 에이전트별 오버라이드 (선택, object 전용 `AgentSpec`)
- `models`: 사용자 정의 모델 슬러그 (선택)

이 목록은 자주 쓰는 키만 다룹니다. 지원되는 키와 타입, 기본값은 [설정 레퍼런스](../guide/configuration-reference.md)를, `oma-config.yaml`, 로컬 오버레이 파일이 어떻게 합쳐지는지는 [oma-config 시맨틱](../guide/oma-config-semantics.md)을 참고하세요.

### skills/

스킬 전문성이 담겨 있는 곳입니다. 스킬 디렉토리와 `_shared` 리소스가 들어 있으며, `all` 프리셋은 이 실제 트리에서 확장됩니다.

**`_shared/`**: 모든 에이전트가 사용하는 리소스입니다.
- `core/`: 실행 정책, 코드 인텔리전스 규칙, 라우팅, 컨텍스트 로딩, 명확화 프로토콜, 테스트 접근법, API 컨트랙트 템플릿
- `runtime/`: 메모리 프로토콜, 이벤트 사양, 결과 계약
- `conditional/`: 실험과 교훈, 다이어그램 엔진 (트리거 시에만 로드됨)

**`oma-{skill}/`**: 스킬별 디렉토리. 각각 다음을 포함합니다.
- `SKILL.md`: 레이어 1이며 스킬 라우팅 시 로드됩니다. 정체성, 라우팅, 핵심 규칙을 담습니다.
- `resources/`: 레이어 2입니다. 온디맨드로 로드되며 실행 프로토콜, 예제, 체크리스트, 오류 플레이북, 기술 스택, 스니펫, 템플릿을 담습니다.
- 일부 스킬은 추가 하위 디렉토리를 가집니다: `stack/`(설치 시 선택한 백엔드 변형 또는 `/stack-set`이 생성한 레퍼런스), `variants/`(함께 제공되는 스택 레퍼런스. 변형을 선택하지 않고 설치한 스킬은 `variants/` 디렉토리를 그대로 두고 일치하는 변형을 읽습니다), 스킬별 스크립트와 설정.

**`{workflow}/`**: OMA 워크플로우마다 폴더 하나를 둡니다(`disable-model-invocation: true`와 `metadata.oma-kind: workflow`가 들어간 `SKILL.md`, 그리고 `oma-mode`와 `ultrawork`의 선택적 `resources/`). `SKILL.md`가 실제 파일이므로 Codex와 Antigravity를 포함한 모든 호스트가 중복 없이 워크플로우를 네이티브로 나열합니다. OMA는 워크플로우 폴더를 스킬 수에 넣지 않습니다.

### workflows/ (선택 사항, 사용자 지정 워크플로우) {#workflows}

OMA는 기본 제공 워크플로우를 `.agents/skills/{workflow}/SKILL.md` 아래에 배포합니다. 프로젝트의 사용자 지정 워크플로우를 `.agents/workflows/{name}.md`에 단독 Markdown 파일로 두어도 `oma link`가 계속 `.agents/skills/{name}/SKILL.md`로 링크하며, 업데이트와 제거 시 그대로 보존합니다.

지속 워크플로우: `oma-mode`, `work`, `ultrawork`.
비지속 워크플로우에는 `plan`, `brainstorm`, `architecture`, `deepinit`, `review`, `security`, `debug`, `design`, `scm`, `stack-set`, `convert`, `docs`, `explain`, `recap`, `schedule`, `unslop`, `video`가 포함됩니다.

### agents/

Agent 도구(Claude Code) 또는 CLI를 통해 에이전트를 스폰할 때 사용하는 서브에이전트 정의 파일과, `variants/`에 있는 벤더별 설정입니다. 각 파일은 다음을 정의합니다:
- 프론트매터: `name`, `description`, `skills` (로드할 스킬)
- 실행 프로토콜 참조 (결과 계약과 실행 범위 결과 파일)
- 아키텍처 요약
- 번호가 매겨진 도메인별 규칙
- 명시 사항: "`.agents/` 파일을 절대 수정하지 않는다"

### plan-\{sessionId\}.json

`/plan` 워크플로우가 생성합니다. 에이전트 할당, 우선순위, 의존성, 인수 기준이 포함된 구조화된 태스크 분해를 포함합니다. `/work`에서 사용됩니다. 사람이 읽는 보조 트래커는 `docs/plans/work/{NNN}-{name}.md`에 있으며 라이프사이클은 `Status` 필드로 관리합니다. 보존하는 접근법 제안과 결정은 `docs/decisions/{NNN}-{name}.md`에 둡니다.

### state/

지속 워크플로우의 활성 상태 파일입니다. 이 JSON 파일은 지속 워크플로우가 실행 중일 때만 존재합니다. 파일을 삭제하거나 "workflow done"이라고 말하면 워크플로우가 비활성화됩니다.

`state/memories/` 하위 디렉토리가 표준 조율 메모리 저장소이며, 오케스트레이터 세션 상태, 태스크 보드, 에이전트별 진행·결과 파일, 세션 메트릭, 비용 텔레메트리를 담습니다. CLI가 이 경로를 먼저 해석합니다(오래된 프로젝트는 레거시 `.serena/memories/`로 폴백). 아래 [.agents/state/memories/: 런타임 상태](#agentsstatememories-runtime-state)를 참고하세요.

### results/

에이전트 결과 파일. 완료된 에이전트가 상태(completed/failed), 요약, 변경된 파일, 인수 기준 체크리스트를 기록합니다. 오케스트레이터가 수집 시 읽습니다.

### mcp.json

다음을 포함하는 MCP 서버 설정:
- 서버 정의 (`oma-code` 등)
- 메모리 설정: `memoryConfig.provider`, `memoryConfig.basePath`, `memoryConfig.tools` (읽기/쓰기/편집 도구 이름)

---

## .claude/: IDE 통합

이 디렉토리는 oh-my-agent을 Claude Code와 기타 IDE에 연결합니다.

### settings.json

Claude Code용 훅과 권한을 등록합니다. 이제 각 이벤트 훅 항목은 `oma hook run` 정규 ABI를 씁니다.

```json
{
  "hooks": {
    "UserPromptSubmit": [
      {
        "hooks": [{
          "name": "oma-hook-UserPromptSubmit",
          "type": "command",
          "command": "\"$CLAUDE_PROJECT_DIR/.claude/hooks/oma-hook.sh\" --vendor 'claude' --event 'UserPromptSubmit'",
          "timeout": 15
        }]
      }
    ]
  }
}
```

`statusLine` 항목은 `oma hook run`을 거치지 않고 `bun`을 직접 호출하는 경로로 남아 있습니다(표시 경로라 지연을 아낍니다).

### hooks/

벤더의 `hooks/` 디렉토리에는 **런타임에 그 디렉토리에서 실제로 실행되거나 읽히는 파일만** 들어갑니다. 핸들러 체인 자체(키워드 감지, 지속 모드, 스킬 주입 등)는 `oma hook run`을 통해 `oma` 바이너리 안에서 인프로세스로 동작합니다. 핸들러 `.ts` 파일은 빌드 시점에 CLI로 번들되며, 벤더 디렉토리에는 실체화되지 않습니다.

**`oma-hook.sh`**: `oma link` / `oma install` / `oma update`가 작성하는 생성 래퍼 스크립트입니다. 모든 벤더 훅 이벤트가 이 파일을 거쳐 라우팅됩니다. 런타임 해석 순서는 `$OMA_BIN`(명시적 오버라이드), `command -v oma`(PATH), `$HOME/.bun/bin`이나 `$HOME/.local/share/mise/shims` 같은 알려진 설치 디렉토리(GUI로 실행된 에이전트는 최소한의 PATH만 물려받습니다), 그리고 `exit 0`(fail-open, 에이전트를 절대 막지 않음) 순입니다. 머신에 종속된 값을 스크립트에 쓰지 않으므로 파일은 모든 개발자에게 바이트 단위로 동일하며 커밋해도 안전합니다. `"$@"`를 그대로 전달하기 때문에 `--vendor`, `--event`, `--matcher` 인자가 `oma hook run`까지 변형 없이 도달합니다.

**`hud.ts`**: 상태 바에 `[OMA]` 인디케이터를 렌더링해 모델명, 컨텍스트 사용량(색상 코드: 녹색/노란색/빨간색), 활성 워크플로우 상태를 표시합니다. 렌더링 지연을 아끼려고 `oma hook run`을 거치지 않고 `statusLine` 아래에 직접 등록됩니다.

**`filter-test-output.sh`**: 시끄러운 테스트 러너 출력을 다듬는 셸 필터입니다. 인프로세스 test-filter 핸들러는 감지한 Bash 테스트 명령을 프로젝트의 `.agents/hooks/core/`에 있는 사본, 프로젝트에 없으면 글로벌 설치(`~/.oma`)의 사본으로 파이프하도록 고쳐 씁니다. opencode npm 패키지와 Command Code 모드는 각자 함께 배포하는 사본을 씁니다.

#### 핸들러 로직이 실제로 있는 곳

핸들러 소스의 SSOT는 `.agents/hooks/core/`이며, `oma hook run`을 통해 인프로세스로 동작합니다.

**`keyword-detector.ts`**: 키워드 감지를 담당하는 순수 핸들러(`run(input, ctx): HandlerResult | null`)입니다. 동작은 다음과 같습니다.
1. 입력을 정제합니다 (코드 블록, 인용 문자열, 붙여넣은 시스템 에코 블록 제거)
2. 정제된 입력을 트리거 `keywords`와 대조해 스캔합니다
3. 각 매치 주변 60자 윈도우에서 정보성 패턴을 확인하고, 문장이 워크플로우를 부르는지도 확인합니다(`workflow-call.ts`)
4. `[OMA WORKFLOW: ...]`를 주입하는 `context` 결과를 반환합니다


**`persistent-mode.ts`**: `.agents/state/`의 활성 상태 파일을 확인하고 지속 워크플로우 실행을 강제하는 순수 핸들러(`run()`)입니다. `Stop` 이벤트에서 `oma hook run`을 통해 인프로세스로 호출됩니다.

**`scm-guard.ts`**: `PreToolUse`(Bash/셸 도구)에서 동작하는 순수 핸들러(`run()`)로, 시크릿일 가능성이 있는 파일을 스테이징하려 할 때 `git add`, `git stage`, `git commit -a`를 거부합니다. `.agents/oma-config.yaml`의 `scm.forbidden_patterns`에서 `scm.allowed_exceptions`를 뺀 규칙을 적용하며(없으면 내장 기본값 사용), `*.env.schema`(Varlock)는 항상 허용합니다. claude, codex, cursor, grok, kimi, kiro, qwen 체인에서 `test-filter`보다 먼저 실행되고, opencode 브리지(`tool.execute.before`가 예외를 던져 차단)와 pi 브리지(`tool_call`이 `{ block: true, reason }` 반환)에서도 동작합니다. 사용자의 명시적 승인 뒤에 `OMA_SCM_ALLOW_SECRETS=1` 접두사를 붙인 명령은 가드를 우회합니다. 광범위 스테이징(`git add -A`, `git add .`, `git add <folder>`)은 범위가 넓다는 이유만으로는 차단하지 않습니다. 그 규칙은 훅이 관찰할 수 없는 사용자 동의에 달려 있기 때문입니다. 가드는 Git에 어떤 새 파일이나 바뀐 파일이 스테이징되는지 물어 일치하는 항목이 있을 때만 차단합니다. 그런 명령을 인용만 하는 검색, `echo`, 커밋 메시지는 건드리지 않습니다. 같은 핸들러는 세션의 서브에이전트가 아직 실행 중일 때 `git commit`도 거부합니다. 스테이징되지 않은 변경을 stash하는 pre-commit 훅이 서브에이전트가 쓰는 편집 내용을 날릴 수 있기 때문입니다. 열려 있는 서브에이전트는 호스트의 `SubagentStart` / `SubagentStop` 훅(Claude Code, Codex, Copilot)에서 가져와 `.agents/state/open-subagents/` 아래에 파일 하나로 기록합니다. 종료 없는 시작은 두 시간 뒤에 만료되며, 두 종류의 에이전트는 무시합니다. 내장 읽기 전용인 `Explore`와 `Plan`, 그리고 Claude Code에서 정의가 `Write`, `Edit`, `NotebookEdit`, `Agent`를 빼고 있는 세션 서브에이전트(리뷰어)입니다. 에이전트가 트리를 편집하지 않음을 사용자가 확인한 뒤 `OMA_SCM_ALLOW_BUSY=1`을 붙인 커밋은 이 검사를 우회합니다.

**`code-intelligence-guard.ts`**: `PreToolUse`에서 동작하는 순수 핸들러(`run()`)로, "Code Search" 규칙을 기계적으로 강제합니다. `providers.code_intelligence`가 `oma-code`, `gortex` 또는 `serena`로 해석되고 `providers.code_intelligence_guard`가 `off`가 아닌 동안에는 네이티브 검색 도구(Claude Code의 `Grep`, `Glob`)와, 프로젝트를 검색하기만 하는 셸 명령(`rg`, `ag`, `ack`, `fd`, `grep -r`, `find -name`/`-path`, `git grep`)을 거부하며, 거부 사유는 대신 써야 할 프로바이더 도구(`oma-code`의 경우 `code_search`, `code_files`, `code_symbols`)의 이름을 알려 줍니다. `npm test && grep -rn total src`처럼 다른 작업도 함께 하는 명령을 거부하면 그 작업까지 잃습니다. 그래서 이런 명령은 실행되고, 에이전트는 다음 검색에 쓸 도구를 알려 주는 짧은 힌트를 받습니다. 파일을 읽는 것도 다른 작업으로 치지만 `cd`, `echo`, `| head`는 치지 않습니다. 가드는 반복문, 그룹, `$(…)`, `bash -c '…'`를 포함해 명령줄 전체를 읽습니다. 재귀가 아닌 `grep`(파이프 필터, 단일 파일), 파이프를 거르는 `rg`, 지정한 파일만 찾는 검색, 결과를 다른 프로그램이나 파일에 넘기는 검색(`| xargs sed -i`, `> list.txt`), 이름 조건이 없는 `find`, 읽기는 어떤 경우에도 건드리지 않습니다. claude, codex, cursor, grok, kimi, kiro, qwen에서는 `scm-guard` 바로 뒤에 등록되며, 설치 프로그램이 체인의 matcher를 하나로 합치므로 Claude의 `PreToolUse` 항목은 `Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell`이 됩니다.

**`role-guard.ts`**: `PreToolUse`에서 동작하는 순수 핸들러(`run()`)로, 이벤트에 역할 이름을 함께 보내는 호스트(Claude Code와 Codex)에서 하위 에이전트가 자기 역할의 한도를 지키게 합니다. `qa-reviewer`, `design-reviewer`, `judge`, `research-explorer`가 프로젝트를 고치는 것과, 설치된 역할이 `.agents/`를 고치는 것을 거부합니다. `.agents/results/`, `.agents/state/`, `.agents/mcp.json`이 정한 메모 폴더, 프로젝트 밖의 파일은 그대로 쓸 수 있습니다. `.agents/`가 설치된 것이 아니라 소스인 곳(`_version.json`에 `mode`가 없음)에서는 `.agents/`도 고칠 수 있습니다. 편집 도구와 `apply_patch`의 경로만 읽으므로, 셸 명령이 쓰는 파일은 잡지 못합니다. `role_guard.enabled: false`로 끕니다.

**`triggers.json`**: 키워드-워크플로우 매핑으로, 빌드 시점에 `oma` 바이너리에 정적으로 인라인됩니다(원본은 `.agents/hooks/core/triggers.json`). 다음을 정의합니다.
- `workflows`: 워크플로우 이름에서 `{ persistent: boolean, keywords: { language: [...] } }`로의 매핑. `keywords`는 워크플로우를 시작하는 이름의 목록입니다.
- `informationalPatterns`: 질문을 나타내는 문구 (자동 감지에서 필터링됨)

`keywords`, `informationalPatterns` 내 언어 섹션은 다음 컨벤션을 따릅니다:
- `*`: 공통/영어.
- `en`: 기능적으로 `*`와 동일합니다.
- `ko`/`ja`/`zh`/etc.: 언어별 표현.

모든 섹션은 항상 로드되며, `.agents/oma-config.yaml`의 `language` 설정은 응답 언어만 제어합니다. 단어 경계는 키워드 자체에 따라 달라집니다. ASCII 키워드는 전체 단어일 때만 일치하고, ASCII가 아닌 텍스트를 포함한 키워드는 부분 문자열로 일치합니다.

#### 핸들러 체인을 따로 떼어 디버깅하기

실제 에이전트 세션을 건드리지 않고도 아무 핸들러 체인이나 실제 페이로드로 실행해 볼 수 있습니다.

```bash
# Inspect what keyword-detector injects for a given prompt
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a pre_tool block (Bash tool)
echo '{"tool_name":"Bash","tool_input":{"command":"rm -rf /"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event Stop
```

`oma hook run`은 항상 0으로 종료합니다(fail-open). stdout이 비어 있으면 해당 이벤트에서 체인이 아무 일도 하지 않았다는 뜻입니다. 핸들러가 발동하면 벤더 방언 JSON(kiro 프롬프트의 경우에는 일반 텍스트)이 stdout으로 출력됩니다.

#### oma 8.43.0보다 오래된 설치 업그레이드 {#migration-from-pre-019-installs}

예전 방식의 `bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"` 항목이 남아 있는 oma 8.43.0 이전 설치는 다음에 `oma install`, `oma update`, `oma link`를 실행할 때 자동으로 마이그레이션됩니다. 설치 프로그램은 마커 기반으로 교체하므로, OMA가 관리하는 훅 그룹(`name` / `command` 패턴으로 식별)만 교체되고 사용자가 직접 추가한 훅 그룹은 원래 순서 그대로 보존됩니다. `statusLine` / hud 경로는 바뀌지 않습니다. pi 인프로세스 브릿지도 영향을 받지 않습니다. 라우터 구현은 `apps/cli/commands/hook/command.ts`를, 벤더별 실체화 로직은 `apps/cli/platform/hooks-composer/`를 참고하세요.

### skills/

`.agents/skills/`의 각 스킬과 사용 가능한 워크플로우를 가리키는 심볼릭 링크입니다. Claude Code는 이 폴더만 읽으며, 단일 진실 원천은 그대로 `.agents/`입니다. 다른 대부분의 도구는 `.agents/skills/`를 직접 읽으므로 이런 폴더가 필요하지 않습니다.

### agents/

`.agents/agents/`에서 생성되며 Claude Code의 Agent 도구용으로 포맷된 서브에이전트 정의입니다. 스킬 파일을 참조합니다.

---

## .agents/state/memories/: 런타임 상태 {#agentsstatememories-runtime-state}

오케스트레이션 세션 중 에이전트가 진행 상황을 기록하는 곳입니다. 여기가 표준 조율 메모리 저장소이며, CLI가 이 경로를 먼저 해석하고, 경로가 옮겨지기 전에 만들어진 프로젝트에서는 레거시 `.serena/memories/` 경로로 폴백합니다. 세션과 태스크 보드 파일에는 세션 ID가 들어가며 진행 및 결과 파일에는 에이전트, 태스크, 실행, 세션 ID가 들어갑니다.

| 파일 | 소유자 | 목적 |
|------|--------|------|
| `task-board-{sessionId}.md` | 오케스트레이터 | 태스크 할당: 에이전트, 태스크, 우선순위, 상태, 의존성 |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | 해당 실행 | 무언가 달라졌을 때의 기록: 끝난 부분, 막힌 점, 다른 방법 |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | 해당 실행 | 최종 출력: 완료 상태, 요약, 변경된 파일, 인수 기준 |
| `session-metrics.md` | 오케스트레이터 | 중요한 수정과 실험 증거 |
| `experiment-ledger-{sessionId}.md` | 오케스트레이터/QA | 실제 실험의 증거 행 |
| `lessons-{sessionId}.md` | 오케스트레이터 | 실험 증거로 뒷받침되는 교훈 (조건부) |
| `session-work-{sessionId}.md` | Work 워크플로우 | Work 전용 세션 상태 |
| `session-ultrawork-{sessionId}.md` | Ultrawork 워크플로우 | Ultrawork 전용 단계 추적 |
| `session-oma-mode-{sessionId}.md` | oma-mode 워크플로우 | 실행 1회의 기준, 반복 기록, judge 결과 |
| `session-cost-{sessionId}.md` | 시스템 | 세션별 스폰 비용 텔레메트리 |
| `archive/metrics-{date}.md` | 시스템 | 보관된 세션 메트릭 (30일 보존) |

메모리 파일 경로와 도구 이름은 `.agents/mcp.json`의 `memoryConfig`를 통해 설정할 수 있습니다.

---

## oh-my-agent 소스 리포지토리 구조

oh-my-agent 자체를 개발하는 경우(단순 사용이 아닌), 리포지토리는 모노레포입니다:

```text
oh-my-agent/
├── .agents/              ← EDITABLE in source repo (this IS the source)
├── apps/cli/             ← CLI tool source (TypeScript, run with bun)
│   ├── cli.ts / bin/     ← CLI entry points
│   ├── commands/         ← User-facing command families
│   ├── platform/         ← Agent, vendor, skill, hook, and emit adapters
│   ├── state/ / io/      ← Run receipts, sessions, runtime dispatch
│   ├── vendors/ / utils/ / types/ / dashboard/
│   └── package.json
├── cli/                  ← Public installer URLs
│   ├── install.sh        ← Bootstrap installer (macOS, Linux)
│   └── install.ps1       ← Bootstrap installer (Windows)
├── apps/web/             ← Documentation site (Docusaurus)
│   ├── docs/             ← English documentation pages (base locale)
│   └── i18n/             ← Translated documentation pages
├── apps/update-action/   ← GitHub Action for automated skill updates
├── packages/hook-core/   ← Hook adapters and handler loading
├── packages/config/      ← Domain presets
├── packages/providers/   ← Provider selector choices
├── packages/vendors/     ← OpenCode family metadata
├── action/action.yml     ← Public GitHub Action entry point
├── benchmarks/           ← Benchmark harness and results
├── integrations/         ← dsh, grok-bot, and orca integrations
├── docs/                 ← Translated READMEs and specifications
├── plugin.json / skills/ / mcp.json / com.firstfluke.oma/
│                         ← Agent Plugins package generated from .agents/ by `oma emit` (do not edit)
├── generated/            ← `oma emit` output: agent-skills/, agents-md/ (do not edit)
├── .claude-plugin/       ← Claude Code plugin marketplace generated by `oma emit`
├── .claude/              ← IDE integration
├── AGENTS.md / CLAUDE.md ← Project instructions for agents
└── package.json          ← Root workspace config
```

소스 리포에서는 `.agents/` 수정이 허용됩니다 (이것이 소스 리포 자체에 대한 SSOT 예외입니다). `.agents/`를 수정하지 않는다는 규칙은 소비자 프로젝트에 적용되며, oh-my-agent 리포지토리에는 적용되지 않습니다.

개발 명령어 (리포지토리 루트에서 실행):
- `bun run test`: CLI 테스트 (vitest)
- `bun run lint`: CLI와 web 워크스페이스 린트
- `bun run build`: CLI 빌드
- `bun run typecheck`: CLI와 web 타입 검사
- 커밋은 conventional commit 형식을 따라야 합니다 (commitlint 강제)

---

## 관련 문서

- [워크플로우](./workflows.md): `.agents/skills/` 아래 각 워크플로우의 역할
- [병렬 실행](./parallel-execution.md): 실행 범위 메모리 파일이 만들어지는 방식
- [글로벌 설치](../guide/global-install.md): 프로젝트 모드와 글로벌 모드
- [설정 레퍼런스](../guide/configuration-reference.md)
- [oma-config 시맨틱](../guide/oma-config-semantics.md)
- [문제 해결](../guide/troubleshooting.md)
- [용어집](../getting-started/glossary.md)
