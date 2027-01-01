---
title: 워크플로우
description: OMA 워크플로우 레퍼런스입니다. 슬래시 명령, 지속·비지속 모드, 다국어 트리거 키워드, 단계, 읽기·쓰기 파일, triggers.json과 keyword-detector.ts를 통한 자동 감지, 정보성 패턴 필터링, 지속 모드 상태 관리를 다룹니다.
---

# 워크플로우

워크플로우는 슬래시 명령으로 시작하는 구조화된 다단계 프로세스이며, 지속 모드는 평범한 요청에서 그 이름을 부를 때도 시작됩니다. 단일 단계 유틸리티부터 복잡한 5단계 품질 게이트까지 에이전트가 태스크에서 어떻게 협업하는지 정의합니다.

일부는 [지속](../getting-started/glossary.md#persistent-workflow) 워크플로우입니다. 상태를 유지하며 실수로 중단할 수 없습니다. 아래 표에 표시되어 있습니다.

## 워크플로우 한눈에 보기

| 워크플로우 | 용도 | 지속 |
|---|---|---|
| [`/oma-mode`](#oma-mode) | 자율 모드: 목표를 말하면 경로를 고르고 실행하며, 목표를 달성할 때까지 계속 진행 | 예 |
| [`/work`](#work) | 한 번의 실행으로 끝내는 멀티 도메인 구축: 계획을 불러오거나 PM이 새로 작성, 태스크별 체크가 붙은 병렬 구현, QA 리뷰, 수정 루프 | 예 |
| [`/ultrawork`](#ultrawork) | 변경에 필요한 만큼, 최대 10개의 격리된 리뷰를 하는 5단계 품질 워크플로우 | 예 |
| [`/plan`](#plan) | 의존성과 API 컨트랙트를 포함한 PM 태스크 분해 | 아니오 |
| [`/brainstorm`](#brainstorm) | 기획 전 디자인 우선 아이디어 탐색 | 아니오 |
| [`/architecture`](#architecture) | 아키텍처 결정, 리뷰, ADR | 아니오 |
| [`/deepinit`](#deepinit) | 기존 코드베이스용 AGENTS.md 작성 (다른 하네스 문서는 요청할 때) | 아니오 |
| [`/review`](#review) | 보안, 성능, 접근성, 코드 품질 QA 리뷰 | 아니오 |
| [`/security`](#security) | 소스, 에이전트 스킬, MCP 구성 요소의 보안 스캔, 발견 사항 검증, CI 게이트 | 아니오 |
| [`/debug`](#debug) | 회귀 테스트를 포함한 버그 진단과 수정 | 아니오 |
| [`/design`](#design) | 디자인 발견 사항, DESIGN.md, 리디자인 방향 또는 디자인 토큰 | 아니오 |
| [`/scm`](#scm) | Git 작업과 Conventional Commits | 아니오 |
| [`/convert`](#convert) | 문서와 미디어 형식 변환 | 아니오 |
| [`/docs`](#docs) | 문서 드리프트 탐지와 동기화 | 아니오 |
| [`/recap`](#recap) | 여러 AI 도구에 걸친 일간 또는 기간 작업 회고 | 아니오 |
| [`/stack-set`](#stack-set) | 도메인 스킬용 스택별 레퍼런스 | 아니오 |
| [`/video`](#video) | `oma-video` 스킬을 통한 MP4 생성 | 아니오 |
| [`/schedule`](#schedule) | 반복되는 시간 기반 에이전트 작업 | 아니오 |
| [`/unslop`](#unslop) | 제품 화면, 랜딩 페이지, 초안 문구 검토 및 수정 | 아니오 |
| [`/explain`](#explain) | 코드 변경이나 주제에 대한 인터랙티브 HTML 설명서 | 아니오 |

표는 대부분의 호스트에서 쓰는 형식입니다. Kimi Code와 Pi에서는 `/skill:work`, OpenCode에서는 `@work`, ZCode에서는 `$work`를 사용합니다. Codex에서는 "work 워크플로우를 실행해 줘"처럼 메시지에 워크플로우 이름을 적으세요. 호스트별 내용은 [벤더 기능](../guide/vendor-capabilities.md)을 참고하세요.

---

## 스킬과 워크플로우 선택 기준 {#choosing-a-skill-or-workflow}

작업에 필요한 조율과 검증 수준에 따라 선택합니다. 이미 워크플로우를 지정했다면 해당 워크플로우를 따릅니다. 실행 중인 워크플로우는 명시적으로 취소하거나 변경하기 전까지 이어갑니다. 아직 워크플로우를 선택하지 않은 새 작업에는 다음 기준을 적용합니다.

| 작업에 필요한 것 | 선택 | 예시 |
|---|---|---|
| 에이전트 간 조율이 필요 없는 단일 도메인 작업 | [단일 스킬](/docs/guide/single-skill) | API 엔드포인트를 추가하고 유효성 검사를 테스트 |
| 워크플로우를 고르지 않고 완료까지 맡기고 싶은 목표 | `/oma-mode` | 이 앱에 로그인을 추가하고 검사를 통과할 때까지 계속 진행 |
| 여러 도메인에 걸친 작업을 한 번의 실행으로 계획, 구현, 리뷰 | `/work` | API 변경과 웹, 모바일 클라이언트 수정을 조율 |
| 명시적으로 요청한 종합 품질 검토 절차 | `/ultrawork` | 계획, 구현, 검증, 개선, 출시 준비 상태를 모두 리뷰 |

`/work`는 독립적인 태스크를 병렬로 실행합니다. 사용할 수 있는 계획을 불러오고, 계획이 없으면 PM이 `/plan`으로 생성하므로 사용자가 `/plan`을 먼저 실행할 필요는 없습니다. 첫 디스패치 시점에 그 계획을 고정하고, 태스크를 하나씩 따로 검증한 뒤 QA가 결과를 리뷰하며, CRITICAL과 HIGH 발견 사항은 수정 루프로 보냅니다. 시도 횟수를 모두 쓴 태스크는 partial 또는 failed로 보고합니다. 어느 쪽을 쓸지 확실하지 않으면 `/oma-mode`로 시작합니다. `/oma-mode`는 이 경로들 가운데 하나를 대신 선택합니다.

단일 스킬 작업에도 인수 기준과 테스트가 들어갑니다. `/oma-mode`는 이를 완료 기준으로 기록하고, 각 반복 뒤에 독립적인 judge가 모든 기준을 다시 확인하게 합니다. 한도가 적용되면 미완료되거나 차단된 작업을 남긴 채 멈출 수 있습니다.

이 표는 선택 가이드이며 자동 워크플로우 라우터가 아닙니다. 호스트 에이전트가 적절한 방식을 추천할 수 있지만, 워크플로우를 추천하거나 설명하는 것만으로 실행을 시작하지는 않습니다. 슬래시 명령으로 워크플로우를 명시적으로 선택할 수 있습니다. 키워드 감지 훅이 활성화된 환경에서는 설정된 키워드나 패턴이 일치하면 정보성 질문 필터를 거쳐 워크플로우가 활성화될 수도 있습니다. 감지기는 도메인 수를 분류하거나 계획의 실행 준비 상태를 확인하지 않으며, 이 표를 우선순위 알고리즘으로 적용하지도 않습니다.

계획 리뷰에서는 작업에 대해 이미 받은 승인을 적용합니다. 에이전트는 결과에 영향을 주는 미결정 사항이나 승인 범위를 벗어난 행동에 대해서만 확인합니다. 출시 준비 상태를 리뷰했다고 해서 게시나 배포까지 승인된 것은 아닙니다.

---

## 지속 워크플로우 {#persistent-workflows}

지속 워크플로우는 모든 태스크가 완료될 때까지 계속 실행됩니다. `.agents/state/`에 상태를 유지하고, 에이전트가 일찍 멈추려 하면 Stop 훅이 다시 작업으로 돌려보냅니다.

지속 모드는 **명시적 호출**, 즉 워크플로우의 슬래시 커맨드(`/ultrawork`, 또는 `/oma:ultrawork` 같은 네임스페이스 형식)나 워크플로우를 그 이름으로 부르는 문장("oma-mode", "ultrawork"/"ulw", "work mode"/"work workflow", "work 모드", "oma 모드", "울트라워크")으로만 시작됩니다. 이름을 언급만 하는 문장("work mode 버튼 추가해줘", "oma-mode 상태 파일 지워줘")이나 그 밖의 문장으로는 아무것도 시작되지 않습니다.

### /oma-mode

**설명:** 자율 모드. 사용자가 목표를 말하면 경로를 선택하고, 어떤 워크플로우를 쓸지 묻지 않고 실행하며, 독립적인 judge가 모든 완료 기준을 통과로 판정하거나 한도에 도달할 때까지 계속 진행합니다.

**지속:** 예. 상태 파일: `.agents/state/oma-mode-state-{sessionId}.json`.

**트리거 키워드:**
| 언어 | 키워드 |
|----------|----------|
| 명시적 호출 (지속) | "oma-mode", "oma mode", "oma 모드" |

**단계:**
1. **Step 1 (목표 읽기):** 원하는 결과, 명시적인 선택이나 한도, 그리고 종료 조건을 파악합니다. 종료 조건은 각각 judge가 실행할 수 있는 검증을 담은 완료 기준(사용자가 지정한 검사, 없으면 설명한 동작에서 도출한 검사)으로 작성하며, 첫 경로를 실행하기 전에 고정합니다.
2. **Step 2 (경로 선택):** 처음으로 일치하는 행을 적용합니다. 이름으로 지정한 워크플로우나 스킬, 질문에는 읽기 전용 답변, 잘못된 동작에는 `/debug`, 리뷰에는 `/review`, 계획만 필요하면 `/plan`, 해당 결과를 담당하는 다른 워크플로우, 명시적으로 요청한 경우에만 `/ultrawork`, 미지수가 많아 사전 계획을 믿고 밀기 어려운 대규모·횡단 변경에는 **Open-ended**(`open-ended-protocol.md`로 가장 위험한 미지수 우선 검증, 검증 하네스 선구축, 독립 착지 단위 분해), 요청이 팀이나 병렬 실행을 원하거나 에이전트 하나로 끝낼 수 없는 변경(컨텍스트에 담기지 않거나 병렬로 일할 별도 담당자가 필요한 경우)에는 `/work`, 그 밖의 변경에는 담당자 하나(담당 스킬을 모두 가진 역할의 스페셜리스트 서브에이전트, 없으면 `engineer`, 요청이 내용을 전부 정한 변경이거나 서브에이전트를 띄울 수 없으면 이 세션) 순입니다. `/work`를 사용할 수 없으면 변경은 담당 스킬로 보냅니다.
3. **Step 3 (알림과 기록):** `Route:` 줄 하나를 출력하고 선택 내용을 라우팅 결정으로 기록합니다. 확인을 기다리지 않습니다.
4. **Step 4 (실행):** 선택한 워크플로우, Open-ended 시퀀스 또는 스킬을 변경 없이 그대로 따릅니다. 작업이 다른 행에 해당하는 것으로 드러나면 새 `Route:` 줄을 출력하고 경로를 바꿉니다. 경로의 각 단계나 단위는 이름 그대로 task list에 복사되고, 완료 또는 사유를 붙인 건너뜀으로 표시됩니다.
5. **Step 5 (판정과 계속):** 새 컨텍스트로 별도 디스패치된 judge가 모든 기준의 검증을 실행하고 PASS, FAIL, REGRESSED 또는 BLOCKED를 기록합니다. 모두 PASS이면 실행을 마칩니다. FAIL이나 REGRESSED 기준이 있으면 남은 작업만 대상으로 다음 반복을 시작합니다. 실행은 5회 반복 뒤(그 이후 반복은 `oma verify judge`가 실패 처리), 또는 경로가 자체 시도 예산, 비용 한도, 기한에 도달하면 멈춥니다. 이 모드는 그 한도를 넘기려고 다른 경로를 시작하지 않습니다. 각 판정 뒤에는 `oma verify judge`가 아티팩트를 확인합니다. 보고서는 증거가 현재 워크스페이스와 일치하는 완료된 `judge` 실행 영수증에 묶여 있거나, 인라인 폴백이 기록되어 있어야 합니다. 이 확인에 실패한 반복은 판정된 것으로 보지 않습니다.
6. **Step 6 (보고):** 거친 경로, 변경 사항, 각 기준의 최종 상태와 judge의 근거, 남은 작업을 `anti-ai-prose.md` 기준에 맞춰 군더더기 없는 직접적인 문장으로 보고합니다. 그런 다음 세션이 멈출 수 있도록 지속 모드를 종료합니다. 보고서에는 마지막 `oma verify judge` 실행이 출력한 경고를 모두 싣습니다. judge가 구현자와 같은 벤더·모델로 실행된 경우의 경고도 포함합니다.

**사용 시기:** 워크플로우를 고르는 대신 목표를 맡기고 싶을 때 사용합니다. 네이티브 `/goal` 루프가 있는 호스트(Claude Code, Codex CLI 등)에서는 종료 조건을 `/oma-mode` judge 보고서가 모든 기준을 통과하는 상태로 지정해 `/goal`로 바깥쪽 재시도를 구동할 수 있습니다. 게시, 배포, 파괴적 작업, 명시한 예산을 넘는 지출, 빌드에는 여전히 사용자의 승인이 필요합니다.

---

### /work

**설명:** 멀티 도메인 작업을 위한 팀 워크플로우. 사용할 수 있는 계획을 불러오거나 PM이 새로 작성하고, 우선순위 티어별로 스페셜리스트를 디스패치한 뒤, 태스크를 하나씩 검증하고 QA 리뷰를 거쳐 발견 사항을 반복 수정합니다.

**지속:** 예. 상태 파일: `.agents/state/work-state-{sessionId}.json`.

**트리거 키워드:**
| 언어 | 키워드 |
|----------|----------|
| 명시적 호출 (지속) | "work mode", "work workflow", "work 모드", "work 워크플로우" |

단독으로 쓴 "work"는 일상적인 어휘("Does this work on Windows?")이므로 트리거가 아닙니다. "step by step"과 그 번역어도 이 워크플로우를 시작하지 않습니다.

**단계:**
1. **Step 0 (팀이 필요한가):** 에이전트 하나로 끝낼 수 있고 팀을 요청하지 않았다면 담당 스킬이나 역할이 바로 처리합니다. 세션도, 계획도, 기록도 만들지 않습니다.
2. **Step 1 (계획):** 이번 실행의 [세션 ID](../guide/multi-agent-project.md#session-id-strategy) 하나를 정합니다. 호출자의 ID, 중단된 실행의 ID, 훅의 `sid`, 또는 새 ID입니다. `.agents/results/plan-{sessionId}.json`을 씁니다. 다른 계획은 사용자가 지정했거나 목표가 이 요청과 같을 때만 씁니다. 없으면 `/plan`으로 만듭니다. 모든 태스크에는 에이전트, 우선순위 티어, 의존성, 인수 기준이 있어야 합니다. 계획을 보여 주고, 빠진 결정이나 권한만 묻습니다.
3. **Step 2 (시작):** 태스크마다 스킬 레퍼런스를 고르고, 태스크를 `task-board-{sessionId}.md`나 Orca Tasks에 기록한 뒤, 의존성이 끝난 태스크를 모두 시작합니다. Orca 안에서는 Orca 워커로, 이 세션이 그 역할의 CLI로 네이티브 서브에이전트를 띄울 수 있으면 그것으로, 그 밖에는 `oma agent spawn`으로 띄웁니다.
4. **Step 3 (대기):** 에이전트가 끝났다는 알림을 기다립니다. 호스트가 알림을 보내지 않을 때만 간격을 늘려 가며 `oma agent status`로 확인합니다.
5. **Step 4 (검사):** 끝난 태스크마다 계획의 필수 검사가 담긴 receipt, 범위·비밀 값·역할별 항목을 보는 `oma verify agent`, 함께 쓰는 API 계약을 확인합니다.
6. **Step 5 (병합):** `oma run merge`가 별도 worktree에서 한 작업을 의존성 순서대로 병합하고, 합친 상태를 한 번 검사합니다. 사용자의 브랜치에 커밋을 쓰는 일이므로, 첫 worktree를 만들기 전에 한 번 묻습니다. 다음 티어는 그 커밋에서 시작합니다.
7. **Step 6 (리뷰):** QA 에이전트 하나가 합친 결과의 보안(OWASP), 성능, 접근성, 코드 품질을 리뷰합니다. `WARNING`은 MEDIUM 지적만 있다는 뜻이며 통과로 봅니다. 지적은 보고서에 적습니다.
8. **Step 7 (수정):** CRITICAL과 HIGH 지적마다 결정을 기록하고, 코드를 맡은 에이전트에게 수정을 보냅니다. 시도는 태스크당 모두 3회(또는 `max_attempts`), 리뷰는 변경당 2라운드입니다. `session.quota_cap`은 `oma agent spawn` 실행만 세고 Orca 워커는 세지 않습니다.
9. **Step 8 (보고):** `docs/plans/work/`의 진행표를 고치고, 선택적으로 문서를 검증한 뒤(`docs.auto_verify`), 완료·부분 완료·실패한 것을 정리합니다.

```mermaid
flowchart TD
  T{"Step 0: can one agent finish it?"} -->|yes| SOLO(["Owning skill or role; no session, plan, or notes"])
  T -->|no| P["Step 1: take the plan of this request, or create it with /plan"]
  P --> D["Step 2: start every task whose dependencies are done; Orca worker, native subagent, or oma agent spawn --task-id"]
  D --> W["Step 3: wait for the message of each agent"]
  W --> C{"Step 4: receipt, oma verify agent, API contracts"}
  C -->|pass| M["Step 5: merge the worktrees of the tier, check once"]
  M -->|"tasks left"| D
  M -->|"no task left"| Q{"Step 6: one QA review of the merged result"}
  Q -->|"PASS or WARNING"| R(["Step 8: update the tracker, final report"])
  Q -->|"FAIL: CRITICAL or HIGH"| L{"Step 7: attempt and review round left?"}
  C -->|fail| L
  L -->|"yes: fix the cause, or try two hypotheses"| D
  L -->|no| STOP(["keep the results; report partial or failed"])
```

**Orca 안에서:** 세션이 [Orca](https://github.com/stablyai/orca) 안에서 실행되면(환경에 `ORCA_CLI_COMMAND` 또는 `ORCA_TERMINAL_HANDLE`이 있음) 모든 에이전트는 `orca orchestration worker-start --agent <vendor>`로 시작하는 Orca 워커이며, Orca에 설치된 어떤 벤더로도 실행할 수 있습니다. 각 워커는 자신의 `oma agent begin`/`verify`/`finish` 실행 기록을 남기고, QA 워커는 지시문으로만 읽기 전용이 됩니다. [병렬 실행](./parallel-execution.md#inside-orca)을 참조하세요.

**읽는 파일:** `.agents/results/plan-{sessionId}.json`, `.agents/oma-config.yaml`, 실행 범위가 지정된 progress/result 파일, 구조화된 실행 기록.
**쓰는 파일:** 설정된 메모리 저장소의 실행 범위 세션/태스크 보드 상태, 구조화된 실행 기록과 claim, 최종 보고서.

**사용 시기:** 여러 도메인에 걸친 기능이나 `/plan`이 이미 작성한 계획을 실행할 때 사용합니다. 필요하면 계획하고, 병렬로 구축하고, 태스크를 하나씩 검증한 뒤 결과를 리뷰하는 과정을 한 번의 실행으로 끝냅니다.

---

### /ultrawork

**설명:** 품질에 초점을 둔 워크플로우입니다. `/work`에 격리된 리뷰를 변경에 필요한 만큼, 최대 10개까지 더한 것으로, 5단계입니다. 모든 단계에는 진행 전 통과해야 하는 게이트가 있습니다.

**지속:** 예. 상태 파일: `.agents/state/ultrawork-state-{sessionId}.json`.

**트리거 키워드:**
| 언어 | 키워드 |
|----------|----------|
| 명시적 호출 (지속) | "ultrawork", "ulw", "울트라워크" |

**단계와 리뷰:**

| 단계 | 리뷰 | 필요한 경우 |
|---|---|---|
| **PLAN** | 완전성, 단순성 | 계획에 작업 태스크가 둘 이상일 때 |
| **IMPL** | 없음. 개발 에이전트가 병렬로 작업 | – |
| **VERIFY** | 정렬, 안전성 (OWASP), 회귀 | 항상 |
| **REFINE** | 재사용, 일관성, 품질 (lint, 타입, 커버리지). 그다음 Refactor 에이전트가 정리 | 변경이 50줄을 넘을 때 |
| **SHIP** | 사용자 흐름 | 사용자가 보는 화면, 라우트, 문구를 바꿀 때 |
| **SHIP** | 릴리스 | 마이그레이션, 시크릿, 배포를 건드릴 때 |

한 행의 리뷰는 새 컨텍스트로 시작하는 별도의 리뷰어 서브에이전트 하나가 맡습니다([교차 컨텍스트 리뷰](../getting-started/glossary.md#cross-context-review-ccr)). 행마다 필요한지와 그 이유는 `.agents/results/reviews-{sessionId}.json`에 적힙니다. PM 에이전트는 자신이 작성한 계획을 인라인으로 리뷰하지 않습니다. 리뷰어는 검사를 직접 실행하지 않습니다. 각 단계 전에 리뷰어에게 필요한 것(테스트와 감사, 나중에는 lint, 타입 검사, 커버리지)을 세션이 한 번 실행하고 그 출력을 넘겨줍니다. SHIP_GATE 전에 `oma verify reviews`가 해야 할 리뷰마다 끝난 전용 실행이 있는지 확인합니다.

**게이트 정의:**
- **PLAN_GATE:** 계획 문서화, 가정 나열, 대안 검토, 과잉 엔지니어링 없음 확인, 작업 범위 승인.
- **IMPL_GATE:** 산출물을 생성하지 않는 해당 검사와 테스트 통과, 계획된 파일만 수정, 실제 실험의 기준선 증거 기록. 빌드 검사는 명시적으로 요청한 경우에만 실행합니다.
- **VERIFY_GATE:** 구현이 요구사항과 일치, CRITICAL 0건, HIGH 0건, 회귀 없음, 해당하는 프로젝트 측정 목표 충족.
- **REFINE_GATE:** 프로젝트 유지보수성 규칙 준수, 통합 기회 포착, 부작용 확인, 코드 정리, 해결되지 않은 회귀 없음.
- **SHIP_GATE:** 품질 검사 통과, UX 확인, 관련 이슈 해결, 배포 체크리스트 완료, 해당하는 프로젝트 측정 목표를 최신 증거로 충족. 기존 승인을 적용하며, 게시나 배포에는 해당 행동에 대한 승인이 필요합니다.

**게이트 실패 동작:**
- 관련 스텝으로 돌아가 원인을 고칩니다. 원인을 알면 지적 사항과 함께 한 번 다시 시도하고, 모르면 서로 다른 가설 두 개를 나란히 시험합니다.
- 한도: PLAN이 실패하면 첫 태스크 디스패치 전에만 계획을 고칠 수 있습니다(이후에는 변경할 수 없습니다). 모든 단계에서 시도는 태스크당 모두 3회(또는 `max_attempts`), 리뷰는 변경당 2라운드입니다. `session.quota_cap`은 `oma agent spawn` 실행만 셉니다. 한도에 이르면 워크플로우는 멈추고 결과를 보존하며, 아직 실패하는 검사와 함께 `partial`로 보고합니다.

```mermaid
flowchart TD
  S1["Write the plan JSON, cleanup included"] --> PR["plan review, when due: completeness, simplicity"]
  PR --> PG{"PLAN_GATE"}
  PG -->|"fail, before first dispatch"| S1
  PG -->|pass| S4["Implementation agents in parallel, then decide which reviews are due"]
  S4 --> IG{"IMPL_GATE"}
  IG -->|"fail: only the failed tasks"| S4
  IG -->|pass| VR["verify review, always: alignment, safety, regression"]
  VR --> VG{"VERIFY_GATE"}
  VG -->|"fail: root-cause fix"| S4
  VG -->|pass| RF["refine review, when due: reuse, consistency, quality; then the Refactor Agent"]
  RF --> RG{"REFINE_GATE"}
  RG -->|"fail: re-spawn Refactor Agent"| RF
  RG -->|"pass, or not due"| SR["flow and release reviews, when due"]
  SR --> SG{"SHIP_GATE"}
  SG -->|"fail: back to the phase of the fault"| S4
  SG -->|pass| DONE(["Final results; optional oma docs verify"])
  PG & IG & VG & RG & SG -->|"attempts or review rounds used up"| STOP(["Stop: keep the results, report partial"])
```

**조건부 기능 확장:** 정의된 지표 비교, 실험 결정과 증거, 예산이 정해진 가설 탐색, 재사용 가능한 원인이 뒷받침하는 교훈.

**사용 시기:** 결과가 출시 준비 상태인지 직접 판단하기 전에 전체 리뷰 절차를 실행할 때 사용합니다. 워크플로우는 검사와 발견 사항을 기록하지만 프로덕션 준비 여부를 대신 결정하지 않습니다.

---

## 비지속 워크플로우

### /plan

**설명:** PM 주도 태스크 분해. 요구사항 분석, 기술 스택 선택, 의존성이 있는 우선순위 태스크 분해, API 컨트랙트 정의.

**트리거 키워드:** 없음. `/plan`으로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 요구사항 수집 -> 기술 실현 가능성 분석 (MCP 코드 분석) -> 복잡도 평가 (Simple/Medium/Complex) -> API 컨트랙트 정의 (경계를 넘는 경우) -> 태스크 분해 -> 계획 제시 -> 계획 산출물 저장 (기계가 읽는 JSON과, Medium/Complex일 때 사람이 읽는 Markdown 트래커).

**출력:** `.agents/results/plan-{sessionId}.json`, (Medium/Complex인 경우) 태스크 표, 결정 로그, 진행 메모가 담긴 `docs/plans/work/{NNN}-{name}.md`. 라이프사이클은 Markdown 헤더의 `Status` 필드(`Active` -> `Completed`)로 추적하며, 계획 파일을 폴더 간에 옮기지 않습니다. `/brainstorm`으로 선택한 접근 방식은 `docs/decisions/{NNN}-{name}.md`에 저장됩니다.

**실행:** 인라인 (서브에이전트 스폰 없음). `/work`에서 소비하며, 실행이 끝날 때 트래커를 한 번 업데이트합니다.

---

### /brainstorm

**설명:** 디자인 우선 아이디어 탐색. 의도를 탐색하고, 제약을 명확히 하며, 접근 방식을 제안하고, 기획 전에 승인된 설계 문서를 생성합니다.

**트리거 키워드:** 없음. `/brainstorm`으로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 프로젝트 컨텍스트 탐색 (MCP 분석) -> 명확화 질문(한 번에 하나씩) -> 트레이드오프와 함께 2-3가지 접근 방식 제안 -> 섹션별 설계 제시(각 단계에서 사용자 승인) -> 블라인드 리뷰 라운드 -> 선택한 접근 방식을 `docs/decisions/{NNN}-{name}.md`에 저장하고 `docs/decisions/index.md` 업데이트 -> 전환: `/plan` 제안.

**규칙:** 설계 승인 전 구현이나 기획 금지. 코드 출력 없음. YAGNI.

---

### /architecture

**설명:** 소프트웨어 아키텍처 워크플로우입니다. 아키텍처 문제를 진단하고, 올바른 분석 방법(진단 라우팅 / design-twice / ATAM / CBAM / ADR)을 선택하고, 옵션을 비교하고, 이해관계자 입력을 종합하여 권장안, 리뷰 또는 ADR을 생성합니다.

**트리거 키워드:** 없음. `/architecture`로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 결정 프레이밍(신규 아키텍처 / 리뷰 / 트레이드오프 분석 / 투자 우선순위 / ADR 작성) -> 진단 라우팅으로 방법론 선택 -> `oma-code`(`code_symbols`, `code_definition`, `code_references`)로 현재 아키텍처 분석 -> 이해관계자 입력 종합(비용을 정당화할 만큼 교차 관심사일 때만) -> 명시적 가정, 트레이드오프, 리스크, 검증 단계와 함께 권장안 생성 -> 구현이 필요한 경우 `/plan`으로 인계.

**규칙:** 이 워크플로우에서 구현 코드나 태스크 계획을 작성하지 않습니다. 아키텍처 결정 후 `/plan`으로 인계합니다. MCP 도구를 일관되게 사용하며, 원시 파일 읽기나 grep으로 대체하지 않습니다.

**사용 시기:** 시스템 아키텍처 선택, 모듈/서비스/오너십 경계 결정, 리팩터링 우선순위, ADR 작성, 아키텍처 고통 조사(변경 증폭, 숨겨진 의존성, 어색한 API).

---

### /deepinit

**설명:** 기존 코드베이스에 필요한 AGENTS.md를 작성합니다. 명령, 이유가 있는 결정, 금지 사항을 담습니다. ARCHITECTURE.md나 `docs/` 지식 베이스 같은 다른 문서는 요청할 때 만듭니다.

**트리거 키워드:** 없음. `/deepinit`으로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 준비 -> 코드만 봐서는 알 수 없는 것 찾기 (명령, 결정과 그 이유, 금지 패턴, 프레임워크 기본값과 다른 점) -> AGENTS.md 작성 (100줄 미만) -> 요청한 다른 문서 작성 (ARCHITECTURE.md, 경계 AGENTS.md, `docs/`) -> 검사와 보고 (깨진 링크 없음, 줄 수 제한).

**출력:** AGENTS.md. 요청할 때: ARCHITECTURE.md, 모노레포 패키지의 AGENTS.md, 결정·계획·CODE-REVIEW.md 같은 `docs/` 아래 문서.

---

### /review

**설명:** 전체 QA 리뷰 파이프라인. 보안 감사(OWASP Top 10), 성능 분석, 접근성 검사(WCAG 2.2 AA), 코드 품질 리뷰.

**트리거 키워드:** 없음. `/review`로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 리뷰 범위 식별 -> 자동화 보안 검사 (`npm audit`, `bandit` 또는 스택에 맞는 동등한 도구) -> 수동 보안 리뷰 (OWASP Top 10) -> 성능 분석 -> 접근성 리뷰 (WCAG 2.2 AA) -> 코드 품질 리뷰 -> QA 보고서를 `.agents/results/result-review-{sessionId}.md`에 저장.

**범위:** 범위는 요청에서 가져옵니다. 특정 파일, 기능 브랜치, PR, 프로젝트 전체가 될 수 있습니다. PR이나 브랜치는 베이스 브랜치와 비교합니다. 범위가 주어지지 않으면 워크플로우는 현재 커밋되지 않은 변경과 브랜치 변경을 리뷰하고, 그렇게 가정했다는 점을 밝힙니다. 범위를 정할 근거가 전혀 없을 때만 질문합니다.

**선택적 수정-검증 루프** (`--fix`): QA 보고서 후 CRITICAL/HIGH 이슈를 수정하기 위해 도메인 에이전트를 스폰, QA 재실행, 리뷰는 최대 2라운드.

**위임:** 범위가 클 경우 리뷰를 스폰된 QA 에이전트 서브에이전트에 위임합니다.

---

### /security

**설명:** 소스 코드, 에이전트 스킬 또는 MCP 구성 요소를 대상으로 `oma-security` 스킬을 실행합니다. 워크플로우는 대상에 맞는 엔진을 선택하고, 커버리지와 증거를 기록하며, 발견 사항을 검증하고 설정된 CI 게이트를 적용합니다. 범위가 정해진 웹 테스트 배포의 침투 테스트는 ARTEX를 명시적으로 요청한 경우에만, 사용자가 제공하고 검토를 마친 ARTEX 플랫폼을 대상으로 실행합니다.

**진입점:** `/security`. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다. 워크플로우 안에서는 대상과 인텐트에 따라 검사 방법을 고릅니다. 저장소 스캔은 소스만 선택하며, 스킬, MCP, 런타임 스캔이 암묵적으로 추가되지는 않습니다.

**대상과 엔진:**

| 대상 | 엔진 |
|------|------|
| 소스 코드 | 기본은 에이전트가 코드를 직접 읽음. Cloudflare `security-audit`, Vercel Deepsec이나 Cisco AI Deep SAST는 사용자가 이름을 말하거나 비용에 동의하면 사용 |
| 에이전트 스킬 패키지 | Cisco Skill Scanner |
| MCP 구성 요소 또는 서버 | Cisco MCP Scanner |
| 웹 테스트 배포 (런타임 침투 테스트) | 기본 엔진 없음. 명시적으로 요청한 경우에만, 사용자가 제공하고 검토한 ARTEX 플랫폼에서 승인된 대상과 실행 범위 내로 ARTEX 사용 |

런타임 테스트에는 번들된 엔진이 없습니다. 스킬은 ARTEX 플랫폼을 설치하거나 빌드하거나 배포하지 않습니다. 명시적인 ARTEX 요청, 구체적인 웹 테스트 배포, 검토한 플랫폼 가운데 하나라도 없으면 워크플로우는 빠진 전제 조건을 밝히고 런타임 단계를 `skipped`로 기록한 뒤, 선택된 나머지 작업을 계속합니다.

Cloudflare의 `security-audit` 스킬은 검토한 커밋 하나로만 쓰는 선택형 엔진입니다. 스캐너가 경고하는 이유는 [oma-security](./agents.md#oma-security)에 있습니다. 로컬 재현은 `oma-security`의 규칙을 따르는 샌드박스에서 실행합니다.

**단계:**

1. `.agents/skills/oma-security/SKILL.md`를 읽고, 대상과 인텐트에 필요한 리소스만 읽습니다.
2. 대상(`source`, `skill`, `mcp`, `web_runtime`)과 인텐트(`setup`, `scan`, `diff`, `pentest`, `triage`, `validate`, `ci`, `troubleshoot`)를 해석합니다. 선택한 엔진의 버전, 사용 가능한 인터페이스, 자격 증명, 실행 예산을 확인합니다.
3. 합의된 범위 내에서 선택한 엔진을 실행합니다. 해당하는 경우 기존 Deepsec 상태를 재사용합니다. 명시적으로 요청한 ARTEX 실행은 제공된 플랫폼의 검토 후 고정한 버전으로 실행하며, 격리된 배포, 계정, 대상 허용 목록, 예산을 실행에 연결합니다. ARTEX는 검토한 스냅샷의 검증된 UI/API 또는 수동/외부 작업으로 실행합니다. CI 자동화에는 검증된 어댑터와 작업 실행 기록이 필요합니다.
4. 원시 결과와 엔진 종료 코드를 보존한 뒤, 출처와 판단 차이를 유지하면서 발견 사항을 정규화합니다. 후보를 독립적으로 검토하며, 정적 검증 결과와 실제로 관찰한 재현 결과를 분리해 기록합니다.
5. 커버리지, 발견 사항, 증거, 미완료 작업, 적용되는 CI 결과를 보고합니다. 수정은 영향을 받는 구성 요소를 담당하는 전문가에게 전달합니다.

**리소스:** `deepsec-setup.md`, `deepsec-scanning.md`, `deepsec-config.md`, `deepsec-matchers.md`는 Deepsec를 다룹니다. `cisco-source.md`, `skill-scanning.md`, `mcp-scanning.md`, `artex.md`는 다른 엔진을 다룹니다. `findings-contract.md`, `validation.md`, `ci.md`는 공통 증거, 검증, 게이트 규칙을 정의합니다. 모든 리소스는 `.agents/skills/oma-security/resources/`에 있습니다.

**규칙:** 자격 증명을 보고서나 버전 관리에 포함하지 않습니다. 소스와 스캐너 출력은 신뢰할 수 없는 입력으로 취급합니다. 로컬 재현은 OS 샌드박스에서 실행하고, ARTEX 트래픽은 승인된 런타임 범위 내로 제한합니다. 실패하거나 일부만 완료되거나 건너뛴 스캔, 성공하지 못한 익스플로잇 시도는 대상이 안전하다는 근거가 되지 않습니다. `confirmed`로 판단하려면 기록된 리비전 또는 배포에서 독립 검증이 있어야 하며 "reproduced" 또는 "not executed"로 표시합니다. 결정적인 사실이 빠져 있으면 `needs_validation`으로 유지합니다.

**사용 시기:** 소스, 에이전트 스킬, MCP 구성 요소의 보안 스캔, 발견 사항 분류와 검증, CI 보안 게이트, 또는 이미 운영 중인 ARTEX 플랫폼에서 테스트 배포를 대상으로 하는 범위가 한정된 침투 테스트에 사용합니다. 코드 품질, 접근성, 성능까지 검토하려면 `/review`를 사용합니다.

---

### /debug

**설명:** 회귀 테스트 작성과 유사 패턴 스캔이 포함된 구조화된 버그 진단 및 수정.

**트리거 키워드:** 없음. `/debug`로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 에러 정보 수집 -> 재현 (`code_search`, `code_symbols`) -> 근본 원인 진단 (`code_references`로 실행 경로 추적) -> 최소 수정 제안 (결정이 빠졌을 때만 질문) -> 실패하는 회귀 테스트 작성 + 수정 적용 -> 유사 패턴 스캔 (범위가 10파일을 넘으면 debug-investigator 서브에이전트를 스폰할 수 있음) -> `.agents/results/bugs/`에 버그 리포트 저장.

**서브에이전트 스폰 기준:** 에러가 여러 도메인에 걸치거나, 스캔 범위 > 10파일이거나, 깊은 의존성 추적이 필요한 경우.

---

### /design

**설명:** 디자인 작업의 범위를 정하고, 해당하는 디자인 지침을 선택한 뒤, `oma-design`을 통해 발견 사항, `DESIGN.md`, 리디자인 방향 또는 디자인 토큰을 전달합니다. 워크플로우는 구현 코드를 작성하지 않으며, 구현은 `oma-frontend`나 `oma-mobile`에 인계합니다. 인라인으로 실행합니다(서브에이전트를 스폰하지 않습니다).

**트리거 키워드:** 없음. `/design`으로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:**

1. **스킬 로드:** `.agents/skills/oma-design/SKILL.md`와 `resources/execution-protocol.md`를 읽습니다. 공급자 선택, 프로젝트 디자인 계약, 전달 증거는 스킬이 담당합니다. 워크플로우는 스킬의 작업 순서를 정할 뿐이며 자체 시각 규칙을 추가하지 않습니다.
2. **범위와 컨텍스트 확정:** 요청된 결과를 발견 사항(감사), 디자인 시스템 문서, 리디자인 방향, 토큰 가운데 하나로 분류합니다. 요청, 기존 `DESIGN.md`, `.design-context.md`(있는 경우), 브랜드 자료, 지원 언어, 영향을 받는 UI를 읽습니다. 기존 사이트나 애플리케이션이라면 `redesign-protocol.md`를 로드하고, 변경을 제안하기 전에 Preserve인지 Overhaul인지 정합니다. 워크플로우는 결과를 실질적으로 바꾸면서 요청, 산출물, 코드베이스에서 답을 찾을 수 없는 선택에 대해서만 질문합니다. `.design-context.md`는 실질적인 탐색 과정이 결정에 반영된 경우에만 만들거나 업데이트합니다.
3. **지침 선택과 레퍼런스 수집:** `external-design-skills.md`를 통해 작업에 쓸 공급자 하나(Interface Design, Taste, Impeccable)를 선택합니다. 문서만 다루는 작업이나 토큰 계약 작업은 로컬에서 처리합니다. 선택 입력은 태스크에 필요할 때만 로드합니다. 요청된 벤더 시드(`getdesign-fetcher.md`), 요청된 Stitch 작업(`stitch-integration.md`), 이미지와 플레이스홀더(`asset-strategy.md`), 데이터 테이블이나 그리드를 중심으로 만든 화면(`data-grid.md`)이 여기에 해당합니다. 사용할 수 없는 통합은 조용히 대체하지 않고 증거의 한계로 보고합니다.
4. **방향 결정:** 선택한 지침을 프로젝트 증거에 적용합니다. 대안 방향은 해결되지 않은 선택이 결과에 실질적으로 영향을 줄 때만 제시합니다. 기존 방향과 승인으로 그 선택에 답할 수 있으면 그것으로 충분합니다.
5. **산출물 작성:** 디자인 시스템 작업은 `design-md-spec.md`에 따라 `DESIGN.md`를 만들거나 업데이트합니다. 디자인 토큰은 front matter에 두고(Google의 DESIGN.md 형식), 그 뒤에 각 섹션과 Agent Prompt Guide를 씁니다. 토큰은 `design-tokens.md`를 따르며, 시맨틱 역할을 프로젝트의 기존 토큰 시스템과 테마 형식에 매핑합니다. 감사는 검사한 위치, 증거, 영향, 권장 사항을 담은 발견 사항을 돌려주며 아무것도 수정하지 않습니다.
6. **검증과 인계:** `checklist.md`에서 해당하는 검사를 실행하고 무엇을 검사했는지 밝힙니다. 전달한 산출물, 선택한 경로와 그 출처, 검증 결과, 남은 한계를 보고한 뒤 구현을 `oma-frontend`(웹) 또는 `oma-mobile`(네이티브)에 인계합니다.

**제약:** 모든 방향은 프로젝트의 브랜드, CJK 언어를 지원하는 경우의 CJK 폰트 커버리지, 기존 구현 스택, 지원하는 가장 작은 뷰포트부터의 반응형 동작을 벗어나지 않으며, 프로젝트가 더 엄격한 목표를 정하지 않았다면 WCAG AA를 따릅니다. 렌더링된 구현이 필요한 검사는 명시하되, 문서만 다루는 작업에서는 실행하지 않은 채로 둡니다.

---

### /scm

**설명:** 자동 기능별 분할이 포함된 Conventional Commits 생성.

**트리거 키워드:** 없음 (자동 감지에서 제외).

**단계:** 변경사항 분석 (git status, git diff) -> 기능 분리 (서로 다른 범위/유형에 걸친 파일이 5개를 넘는 경우) -> 유형 결정 (feat/fix/refactor/docs/test/chore/style/perf) -> 범위 결정 (변경된 모듈) -> 설명 작성 (명령형, 72자 미만) -> 즉시 커밋 실행 (확인 프롬프트 없음).

**규칙:** `git add -A` 금지. 시크릿 커밋 금지. 멀티라인 메시지에는 HEREDOC 사용. 유효한 `scm.co_author` 설정이 이를 활성화하고 두 값을 모두 제공할 때만 co-author trailer를 추가합니다.

---

### /convert

**설명:** 미디어 범주에 따라 라우팅하여 파일을 다른 형식으로 변환합니다. **문서**(`opendataloader-pdf`/`oma-pdf` 기반 PDF, `kordoc`/`oma-hwp` 기반 HWP/HWPX/HWPML/DOCX/XLSX/PPTX)는 Markdown으로 추출됩니다. **이미지**, **비디오**, **오디오** 파일은 `ffmpeg`(이미 `oma-video`용으로 준비됨)로 대상 형식으로 트랜스코딩됩니다.

**트리거 키워드:** 없음 (입력 파일 경로와 함께 명시적으로 호출).

**단계:** 입력 검증 및 범주별 라우팅(문서 `.pdf`/`.hwp*`/`.docx`/`.xlsx`/`.pptx`; 이미지 `.jpg`/`.png`/`.webp`/…; 비디오 `.mp4`/`.mov`/…; 오디오 `.mp3`/`.wav`/…) -> 대상 형식 결정(문서 기본값 = Markdown; 미디어 = 명시적 `--to`) -> 변환(PDF: `uvx opendataloader-pdf`, 스캔된 PDF는 kordoc 또는 하이브리드 OCR 사용; HWP/Office: `bunx kordoc@latest --table-format gfm`; 미디어: `ffmpeg`) -> 검증(Markdown 읽기 / `ffprobe`로 미디어 확인) -> 원본→대상 형식 및 품질/코덱 선택 사항 보고.

**규칙:** 범주별로 라우팅하며, 미디어 파일에 문서 변환기를 돌리거나 그 반대로 하지 않습니다. 기본 출력 위치는 입력 파일과 같은 디렉토리입니다. 미디어의 품질/코덱 선택 사항을 보고합니다(트랜스코딩은 무손실이 아닙니다). 단계를 건너뛰지 않습니다. 응답 언어는 `.agents/oma-config.yaml`을 따릅니다.

**사용 시기:** LLM/RAG 수집을 위해 PDF, HWP 계열, Office 문서를 Markdown으로 변환, 또는 이미지(jpg→webp/png), 비디오(mov→mp4, mp4→gif), 오디오(wav→mp3)를 형식 간 트랜스코딩.

---

### /docs

**설명:** `oma-docs`를 통한 문서 드리프트 탐지와 동기화입니다. verify 모드는 저장소의 모든 마크다운(기본 글롭 `**/*.{md,mdx}`)에서 깨진 참조를 찾고, sync 모드는 git diff의 영향을 받는 문서에 문서별 패치를 제안합니다. `i18n` 모드는 오래되었거나 빠진 번역을 나열하고, `lint` 모드는 번역된 문서의 문체를 검사합니다. 인라인으로 실행하며(서브에이전트를 스폰하지 않습니다), 모든 벤더가 `oma docs`를 직접 호출합니다.

**트리거 키워드:** 없음. `/docs`로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 모드 감지(기본은 `verify`이며, 프롬프트에 sync가 언급되거나 git diff 범위가 주어지면 `sync`, 오래되었거나 빠진 번역은 `i18n`, 번역된 문서의 문체는 `lint`) -> 사전 점검(`command -v oma`. sync에서는 쓸 만한 diff를 확인하고 없으면 `HEAD~1..HEAD`로 폴백) -> verify는 `oma docs verify --json`(문제가 없으면 종료 코드 `0`, 깨진 참조가 있으면 `1`), sync는 해당 범위에 `oma docs sync --json`, i18n은 `oma docs i18n --json`, lint는 `oma docs lint --json` -> 호스트 LLM 계약에 따라 발견 사항 종합(verify는 CRITICAL/HIGH/MEDIUM/LOW로 묶어 구체적인 수정안 제시, sync는 최소 unified-diff 패치 작성) -> 먼저 모든 sync 패치의 처리를 결정. 문서 업데이트 요청은 그 범위 안의 패치를 포함하며, 나머지 패치와 선택이 필요한 사항은 사용자에게 확인(`[y] 적용 [n] 건너뛰기 [d] diff 보기 [s] 전체 제안 보기`) -> 실행 전체에 대한 결정 하나를 기록하고, 패치를 적용한 뒤 `oma docs verify --json`으로 인덱스를 한 번 재생성 -> 모드, 종류별 건수, `docs/generated/doc-refs.json`과 `url-drift.json` 위치 보고.

**규칙:** sync 패치는 요청 범위에 포함되거나 사용자가 승인한 경우에만 적용합니다. `i18n`과 `lint` 모드는 보고만 합니다. 번역은 수정이 허용된 경우에만 `oma-translation`으로 고칩니다. `.agents/`를 절대 수정하지 않습니다(SSOT). `oma docs`가 없으면 설치 힌트를 출력하고 종료합니다. 수동 grep으로 대체하지 않습니다.

**읽는 파일:** 대상 마크다운(`**/*.{md,mdx}` 또는 요청한 글롭), sync의 `changedFiles`를 위한 `git diff`.
**쓰는 파일:** `docs/generated/doc-refs.json`(verify가 항상 재생성), `docs/generated/url-drift.json`(URL 검사를 돌릴 때), 승인된 문서 패치(sync를 실행할 때).

**사용 시기:** 문서가 아직 코드베이스와 맞는지 확인할 때(깨진 파일 경로, CLI 명령, 설정 키, 환경 변수), 또는 코드 변경 후 문서 패치를 제안할 때.

---

### /recap

**설명:** `oma-recap`을 통한 일간 또는 기간 작업 회고입니다. 자연어에서 날짜나 구간을 해석하고, 여러 AI 도구 이력(Grok, Claude, Codex, Qwen, Cursor, Antigravity)에 걸쳐 `oma recap --json`을 호출하고, 테마 분석과 Markdown 서식은 스킬에 위임한 뒤, TL;DR과 저장 경로를 보고합니다. 인라인으로 실행하며(서브에이전트를 스폰하지 않습니다), 모든 벤더가 `oma recap`을 직접 호출합니다.

**트리거 키워드:** 없음. `/recap`으로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 모드 감지와 구간 해석(기본은 오늘 기준 `daily`. "이번 주" 같은 달력 기간이나 "지난 7일" 같은 이동 기간은 `period`) -> 사용자가 도구를 명시적으로 지목할 때만 `--tool` 필터 추출(`grok, claude, codex, qwen, cursor, antigravity`) -> `oma recap --json` 실행(daily는 `--date YYYY-MM-DD`, 달력 기간이나 날짜 범위는 `--since` / `--until`, 이동 기간은 `--window 7d` / `30d`) -> 스킬 계약에 따라 종합하고 저장(15분 테마 임계값, 일간과 다일간 템플릿 구분) -> 3줄 TL;DR과 저장 경로 보고.

**규칙:** `.agents/`를 절대 수정하지 않습니다(SSOT). 저장된 회고에서 기술 용어(프로젝트 이름, 도구 이름, CLI 플래그)를 자동 번역하지 않습니다. 원본이 없을 때 회고를 지어내지 않습니다.

**읽는 파일:** AI 도구 대화 이력(`oma recap`을 통해).
**쓰는 파일:** `.agents/results/recap/{date}.md` 또는 `.agents/results/recap/{start}~{end}.md`.

**사용 시기:** 하루 또는 한 기간(주·월) 동안 여러 AI 도구에서 무엇을 했는지 요약할 때. 필요하면 특정 도구로 좁힐 수 있습니다.

---

### /stack-set

**설명:** 프로젝트 기술 스택을 자동 감지하고, 해석된 도메인 스킬을 위한 언어별 레퍼런스를 생성합니다. 백엔드 매니페스트는 `oma-backend`로, 모바일 스택(`Package.swift`/`.xcodeproj`로 Swift/iOS, `settings.gradle.kts`로 Kotlin/Android, `pubspec.yaml`로 Flutter, `package.json` + react-native로 React Native)은 `oma-mobile`로, 프론트엔드 매니페스트(Angular, Next.js, React, Vue, Svelte)는 `oma-frontend`로 라우팅합니다. 도메인이 둘 이상 감지되었는데 요청이 그중 하나를 지목하지 않으면 워크플로우가 어느 쪽을 설정할지 묻습니다.

**트리거 키워드:** 없음 (자동 감지에서 제외).

<!-- oma-docs:ignore-start -->
**단계:** 감지 (`oma stack detect --json`이 모든 폴더의 매니페스트를 읽습니다) -> 제시 (각 부분을 보여 주고 불확실한 것만 묻습니다) -> 생성 (`stack/stack.yaml`, `stack/tech-stack.md`, 필수 패턴 8개가 담긴 `stack/snippets.md`, 백엔드의 경우 `stack/api-template.*`. 모바일 스택은 API 서비스 또는 리포지토리 스니펫을 `stack/snippets.md`에 둡니다) -> 검증.
<!-- oma-docs:ignore-end -->

**출력:** 해석된 도메인 스킬의 `stack/` 디렉토리에 파일 생성(예: `.agents/skills/oma-backend/stack/` 또는 `.agents/skills/oma-mobile/stack/`). SKILL.md나 `resources/`는 수정하지 않습니다.

---

### /video

**설명:** `oma-video` 스킬을 엔드 투 엔드로 구동합니다. 브리프 → 스크립트 → 내레이션 → 비주얼 → 자막 → render-spec → 관리되는 HyperFrames(또는 MoneyPrinterTurbo) 컴포지터 순으로 진행합니다. 재현 가능한 실행 디렉토리를 만들며 컴포지터와 ffprobe 검사를 통과한 뒤에만 실제 `.mp4`를 내보냅니다. 지원되는 에셋 폴백에는 키를 선택적으로 설정할 수 있지만 컴포지터나 도구 체인의 실패는 실패한 실행으로 남습니다. 인라인으로 실행합니다(서브에이전트를 스폰하지 않습니다).

**트리거 키워드:** 없음. `/video`로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:**
1. **브리프와 모드 결정:** `shorts`(9:16), `explainer`(16:9), `demo`(`--capture`로 제공하는 사람의 화면 녹화) 중 하나를 고르고 모드 기본값을 적용합니다. 플래그로 덮어쓸 수 있습니다.
2. **스크립트 작성:** 에이전트가 장면과 내레이션을 쓰고 `--script <path>`로 넘깁니다. 이 파일이 없으면 CLI가 브리프에서 결정론적 개요를 만듭니다. CLI는 LLM을 호출하지 않습니다.
3. **에셋 합성:** 내레이션은 `oma-voice`, 비주얼은 기본적으로 `oma-image`, 자막은 키가 필요 없는 정렬로 만들며, `demo`에서는 가져온 사람의 녹화본을 씁니다. `oma-slide` 프레임은 `visual.ref`가 기존 덱 디렉토리를 가리키는 장면에만 사용합니다. 스톡(Pexels) 비주얼은 해당 키가 설정되어 있을 때 `--visual stock`으로 사용합니다. `--source web --url`은 URL 컨텍스트만 추가하며, CLI는 브라우저를 열거나 녹화하지 않습니다. 각 프로바이더는 결정론적 폴백으로 저하됩니다.
4. **render-spec 구성:** 실행 디렉토리에 `render-spec.json`(결정성의 경계)과 에셋을 씁니다.
5. **렌더:** 관리되는 HyperFrames 프로젝트(또는 MoneyPrinterTurbo)를 서브프로세스로 스폰합니다. 일반 컴포지터나 도구 체인 실패는 실행을 실패시킵니다. 결정론적 플레이스홀더는 명시적인 mock/test 경로(`OMA_VIDEO_MOCK=1`)에서만 사용할 수 있습니다. `demo` 실행에서 캡처를 개인정보가 마스킹되는 `Demo` 컴포지션에 통과시키려면 `--polish`가 필요합니다. `--polish`가 없으면 출력 MP4는 마스킹되지 않은 원본 캡처입니다.

**출력:** `.agents/results/videos/{timestamp}-{shortid}-{mode}/`에 실행 디렉토리가 생기며, `script.json`, `render-spec.json`, `timing.json`, `captions.{srt,vtt}`, `audio/`, `visuals/`, `{composition}.mp4`, `manifest.json`이 들어갑니다. [영상 생성 가이드](../guide/video-generation.md)를 참고하세요.

---

### /schedule

**설명:** `oma schedule <action>` 명령으로 시간 기반 에이전트 작업을 등록하고 관리합니다. 작업은 글로벌 레지스트리(`~/.oma/schedule/`)에 저장되고 OS 네이티브 스케줄러(macOS는 launchd, Linux는 systemd 사용자 타이머, Windows는 schtasks, POSIX 폴백은 crontab)로 발동하며, 실행할 때마다 `oma agent spawn`으로 하네스에 다시 진입합니다.

**트리거 키워드:** 없음 (`oma schedule <action>` 시간 기반 작업을 다루는 슬래시 호출 전용 워크플로우).

**단계:** 의도 해석(add / list / remove / sync) -> 일정 파싱(명시적 `--cron` 또는 `--every`로 받는 자연어) -> `oma schedule create`로 등록(이름을 지정한 환경 변수만 캡처, 파일 권한 0600) -> `oma schedule list`로 검증(매니페스트와 OS 사이의 드리프트를 프로젝트별로 묶어 확인) -> 작업 id와 다음 발동 시각 보고.

**사용 시기:** 반복되는 에이전트 작업, 예를 들어 야간 회고, 예약 스캔, 주기적 정리처럼 대화형 세션이 열려 있지 않아도 발동해야 하는 작업.

---

### /explain

**설명:** `oma-explanation` 스킬을 엔드 투 엔드로 구동합니다. diff, PR, 브랜치, 커밋 범위 또는 주제를 자체 완결형 인터랙티브 HTML 설명서로 바꾸거나(기본값, 인라인), 코드베이스 전체 지식 그래프, 대화형 대시보드, 온보딩 가이드, 도메인 흐름, LLM 위키 그래프 요청을 조건에 따라 upstream [Understand-Anything](https://github.com/KnowifyLab/Understand-Anything)으로 보냅니다.

**트리거 키워드:** 없음. "explain"은 일상 어휘라서 키워드 감지를 걸면 "이 함수 설명해줘" 같은 평범한 질문에 오탐이 나므로, 슬래시로만 호출합니다.

**단계:** route 결정(기본값 `html` 또는 `understand-anything`, `explain.route-selection`으로 기록) -> `understand-anything` route에서는 `resources/understand-anything.md`를 따름(MCP 서버, 설치된 플러그인, 또는 동의 후 체크아웃 -> 해당 `understand*` 스킬 실행 -> 산출물 / 토큰이 포함된 루프백 URL 보고) -> HTML route에서는 인자 해석(대상 ref는 명시적 PR 번호 / 브랜치 / SHA 범위 → 스테이징된 변경 → 더티 트리 → `HEAD~1..HEAD` 순, 독자 수준은 `onboarding` 또는 `reviewer`, 출력 언어, 퀴즈 개수) -> 계약 로드(`oma-explanation` SKILL.md와 리소스) -> 수집과 게이팅(diff와 주변 코드, 생성 전 시크릿 스캔, diff와 PR 텍스트는 철저히 데이터로만 취급) -> 생성(초안을 작성한 뒤 `oma explain render <draft.md>`로 렌더링) -> 검증(`oma explain validate <file>`과 최종 HTML 시크릿 스캔, 수정 루프 최대 3회) -> 전달(`oma explain render --open`으로 페이지를 열며 열기에 실패해도 경고로만 처리, TL;DR과 경로 제시).

**출력:** HTML route에서는 `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`(oma-config의 `timezone` 날짜 기준이고 설정이 없으면 시스템 시간대를 쓰며, 같은 날짜와 슬러그로 다시 실행하면 덮어씁니다), `understand-anything` route에서는 `.ua/` 그래프 산출물 / `docs/UA_ONBOARDING.md` / 루프백 대시보드 URL입니다. [코드 설명서 가이드](../guide/code-explainer.md)를 참고하세요.

---

### /unslop

`/unslop review path/to/landing.md`는 파일을 수정하지 않고 검토 결과를 보여줍니다. 파일을 수정하려면 `/unslop edit path/to/landing.md`를 실행하세요. `/unslop` 뒤에 문구를 붙여 넣으면 대화에서 수정안을 받을 수 있습니다. 페이지에서 독자나 다음 행동이 분명하지 않다면 함께 알려 주세요.

페이지 순서와 메뉴, 중복을 먼저 살핀 뒤 제목과 링크 문구를 다듬습니다. FAQ 제목이라면 `환자가 묻는 순간, 우리 홈페이지가 답합니다`를 `환자가 자주 묻는 질문`으로 바꿀 수 있습니다. 동의가 필요하거나 전자의무기록에 직접 복사해 붙여넣어야 한다면 해당 동작 가까이에 안내를 남깁니다.

디자인, 프런트엔드, 모바일, QA, 제품 현지화에서도 같은 기준을 사용합니다. Frontend와 Content 프리셋에는 `oma-unslop`이 포함됩니다. 스킬 선택 메뉴를 쓰는 도구에서는 `unslop`을 선택하세요.

OMA 소스를 체크아웃한 환경에서는 `oma skill eval --skill oma-unslop --live`로 설정한 평가 에이전트를 써서 합성 문구 사례를 실행합니다. CI는 모델을 호출하지 않고 픽스처 채점과 워크플로우 탐색을 확인합니다.

---

## 스킬 vs. 워크플로우

| 측면 | 스킬 | 워크플로우 |
|--------|--------|-----------|
| **정의** | 에이전트 전문성 (에이전트가 아는 것) | 오케스트레이션 프로세스 (에이전트가 협업하는 방법) |
| **위치** | `.agents/skills/oma-{name}/` | `.agents/skills/{name}/SKILL.md` (`metadata.oma-kind: workflow`) |
| **활성화** | 호스트가 스킬 이름(대부분은 설명도)을 맞추고, skill injector가 힌트를 더할 수 있음 | 슬래시 명령. `oma-mode`, `ultrawork`, `work`는 문장이 모드를 이름으로 부를 때도 시작 |
| **범위** | 단일 도메인 실행 | 다단계, 종종 멀티 에이전트 |
| **예시** | "React 컴포넌트 만들어줘" | "기능 계획 -> 구현 -> 리뷰 -> 커밋" |

---

## 자동 감지: 동작 원리

### 훅 시스템

oh-my-agent은 각 사용자 메시지가 처리되기 전에 실행되는 `UserPromptSubmit` 훅을 사용합니다. 벤더 설정은 `<hookDir>/oma-hook.sh --vendor <v> --event <e>` 항목 하나를 등록하고, 이 항목이 인프로세스 핸들러 체인이 실행되는 `oma hook run`으로 연결됩니다. 체인은 다음으로 구성됩니다:

1. **`triggers.json`** (`.agents/hooks/core/triggers.json`, `oma` 바이너리에 인라인됨): `workflows` 표는 `oma-mode`, `ultrawork`, `work`만 키워드로 라우팅하고, 각 모드의 명시적 이름만 사용합니다. skill 키워드 힌트도 같은 파일에 있습니다.
2. **`keyword-detector.ts`** (`.agents/hooks/core/keyword-detector.ts`): 사용자 입력에서 그 이름을 찾아 워크플로우 활성화 컨텍스트를 주입하는 TypeScript 로직. 옆의 `workflow-call.ts`가 모드를 부르는 문장과 이름을 언급만 하는 문장을 구별합니다.
3. **`persistent-mode.ts`** (`.agents/hooks/core/persistent-mode.ts`): `Stop`에서 실행되어 지속 워크플로우 실행을 강제합니다. 활성 상태 파일이 있는 동안 에이전트를 다시 작업으로 돌려보냅니다.

### 감지 흐름

1. 사용자가 프롬프트를 입력합니다.
2. 훅이 프롬프트가 `/command`로 시작하는지 확인합니다. 그러면 키워드 주입을 건너뛰고 명령이 워크플로우를 로드합니다. 지속 모드의 슬래시 명령은 그 모드의 상태 파일을 기록합니다.
3. 훅이 입력을 정제(코드 블록, 인용 문자열, 붙여넣은 시스템 에코 블록 제거)한 뒤 `.agents/hooks/core/triggers.json`의 `workflows` 키워드 목록을 스캔합니다. 그 목록에는 `oma-mode`, `ultrawork`, `work`의 명시적 이름만 있습니다.
4. 매칭이 발견되면, 입력이 정보성 패턴에 해당하는지 확인합니다.
5. 정보성이면 필터링되며(예: "what is ultrawork?"), 워크플로우는 트리거되지 않습니다.
6. 문장이 모드를 부르면("use ultrawork for this", "work 모드로 고쳐줘") `[OMA WORKFLOW: {workflow-name}]`를 주입하고 그 워크플로우를 바로 시작하라고 알립니다. 이름을 언급만 하는 문장("ultrawork가 너무 느려", "work mode 버튼 추가해줘")은 아무것도 트리거하지 않습니다. 여러 이름을 부르면 더 긴 이름이 우선하고, 그다음은 먼저 나온 이름입니다.
7. 같은 호출이 지속 모드 상태 파일을 기록합니다. 짧은 질문 안에 모드 이름이 있으면 시작합니다(`ultrawork로 해줄래?`). 모드에 대한 질문(`What is ultrawork?`)은 시작하지 않습니다.
8. 에이전트가 주입된 태그를 읽고 `.agents/skills/{name}/SKILL.md`에서 해당 워크플로우 파일을 로드합니다.

### 언어 섹션 컨벤션

`.agents/hooks/core/triggers.json`은 `keywords`, `informationalPatterns`에 대해 언어별 섹션 구조를 사용합니다.

| 섹션 | 동작 |
|---------|----------|
| `*` | 공통. 영어 콘텐츠(공용어)와 진정한 언어 무관 토큰(예: 워크플로우 이름 `"ultrawork"`)에 사용합니다. |
| `en` | 영어. 기능적으로 `*`와 동일합니다. |
| `ko`, `ja`, `zh`, `es`, `fr`, `de`, `pt`, `ru`, `nl`, `pl` | 언어별 표현. |

모든 섹션은 항상 로드됩니다. 사용자는 자신이 생각하는 언어로 프롬프트를 입력하며, `.agents/oma-config.yaml`의 `language` 설정은 응답 언어만 제어하기 때문입니다. 한 언어로 쓴 키워드는 그 언어의 문자가 들어 있는 프롬프트에만 일치할 수 있으므로, 모든 섹션을 합쳐도 관련 없는 프롬프트에서 발동하지 않습니다.

단어 경계는 키워드 자체에만 좌우되며 `language` 설정과는 무관합니다. ASCII 키워드는 전체 단어일 때만 일치하므로 "work"는 "network"와 일치하지 않고 "ulw"는 더 긴 식별자와 일치하지 않습니다. ASCII가 아닌 텍스트를 포함한 키워드는 CJK 조사가 단어에 바로 붙기 때문에 부분 문자열로 일치합니다("디버그해줘"). 이런 키워드가 ASCII 단어로 시작하면 그쪽 경계는 유지됩니다. "work 모드"는 "network 모드"에서 찾히지 않습니다.

### 정보성 패턴 필터링

`.agents/hooks/core/triggers.json`의 `informationalPatterns` 섹션은 명령이 아닌 질문을 나타내는 구문을 정의합니다. 잠재적 워크플로우 매치 주변 60자 윈도우에서 확인됩니다.

| 섹션 | 패턴 예시 |
|---------|----------------------|
| `*` (공통 영어) | "what is", "what are", "how to", "how does", "how do", "should we", "should i", "could we", "would you", "what if", "what about", "why build", "false positive", "trigger when", "auto-trigger" |
| `ko` | "뭐야", "무엇", "어떻게", "설명해", "알려줘", "트리거", "발동", "메타", "왜 만들", "어떻게 만들", "어떨까", "한다면", "할까요" |
| `ja` | "とは", "って何", "どうやって", "説明して" |
| `zh` | "是什么", "什么是", "怎么", "解释" |

입력이 명시적 모드 이름과 정보성 패턴 모두에 매칭되면, 정보성 패턴이 우선하고 워크플로우는 트리거되지 않습니다. 다음과 같은 프롬프트가 차단되는 이유입니다.
- `"what is ultrawork?"`: `*`의 `what is`가 `ultrawork` 키워드를 차단
- `"ultrawork 트리거 해주면 되나요?"`: `ko`의 `트리거`가 `ultrawork` 키워드를 차단

### 키워드 훅이 열지 않는 워크플로우

`oma-mode`, `ultrawork`, `work`를 제외한 모든 워크플로우는 슬래시 명령으로 시작합니다. 절차 파일은 `.agents/skills/{name}/SKILL.md`(`disable-model-invocation: true`, `metadata.oma-kind: workflow` 포함)에 있습니다. `/explain`은 "explain"이 일상 어휘라서 슬래시로만 시작합니다. 같은 파일의 skill 키워드 힌트는 별개이며 계속 skill 컨텍스트를 주입합니다.

---

## 지속 모드 메커니즘 {#persistent-mode-mechanics}

### 상태 파일

지속 워크플로우(oma-mode, ultrawork, work)는 명시적으로 호출되면 `.agents/state/`에 상태 파일을 생성합니다([지속 워크플로우](#persistent-workflows) 참조):

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
└── work-state-{sessionId}.json
```

`{sessionId}`는 호스트 세션 ID이므로 동시에 실행되는 세션이 같은 파일을 공유하지 않습니다. 파일에는 워크플로우 이름, 세션 ID, 활성화 시각, 마지막 활동 시각, 강화 횟수가 기록되며, `oma goal set` 이후에는 목표 계약도 함께 기록됩니다. 단계 진행 상황은 이 파일이 아니라 `session-ultrawork-*.md` 같은 메모리 파일에 남습니다.

### 강화

지속 워크플로우가 활성인 동안 `persistent-mode.ts` 훅은 종료를 막고 `[OMA PERSISTENT MODE: {workflow-name}]`로 답합니다. 워크플로우를 다시 읽고 결과가 없는 첫 단계부터 이어서 하라는 내용입니다. 사용자 메시지 없이 5번 막으면 세션 종료를 허용하고 워크플로우를 실패로 기록합니다.

세션이 기다리는 동안에는 막지도 세지도 않습니다. 서브에이전트나 백그라운드 명령이 아직 실행 중이거나, 세션이 스스로 한 번 깨어나도록 예약해 두었거나, 사용자가 기다리라고 했거나, 워커가 별도의 세션인 [Orca 안](./parallel-execution.md#inside-orca)에서 실행 중일 때입니다.

### 목표 계약 (선택적 정지 게이트와 예산)

`oma goal set`은 활성 지속 워크플로우에 기계적으로 확인 가능한 완료 계약을 붙입니다.

- `--gate typecheck|test|lint`: Stop 훅은 **해당 package.json 스크립트가 통과할 때만** 세션 종료를 허용합니다(셸 없이 argv 배열로 실행하며, 자유 형식 명령은 설계상 거부합니다). 실패하면 출력 끝부분과 함께 차단하고, 실패와 타임아웃은 강화 한도에 반영되므로 빨간 게이트가 영원히 막을 수는 없습니다. 게이트가 통과하면 워크플로우는 어느 스텝에 있든 끝나므로 끝날 무렵에 설정하세요. `/work`와 `/ultrawork`는 프로젝트에 `typecheck`나 `lint` 스크립트가 있고 그것이 통과하면 마지막 스텝에서 게이트를 설정합니다.
- `--budget-minutes <n>`: 활성화 시점부터의 wall-clock 예산입니다. 이를 넘기면 워크플로우를 비활성화하고 솔직하게 부분 완료로 멈추도록 허용하며, 세션 이벤트 기록에 남깁니다.
- `--end partial|failed --reason <text>`: 한도에 걸리거나 권한이 없어서 완료되기 전에 멈춘 실행을 끝냅니다. 다음 종료 때 게이트를 실행하지 않고 워크플로우를 끝내며, 그 이유와 함께 실패로 기록합니다. `/work`와 `/ultrawork`는 마지막 스텝에서 이렇게 합니다.

게이트 통과나 `--end`로 워크플로우가 끝나기 전에, 훅은 그 실행이 기록하지 않은 결정(예: 리뷰 라운드의 판정)을 한 번 묻습니다. 어떤 결정이 필요했는지는 실행 영수증으로 알 수 있습니다. 다음 종료 때도 없는 결정은 세션의 이벤트 로그에 `decision.missing`으로 남습니다.

계약이 없으면 지속 모드는 위에서 설명한 대로 동작합니다. 계약은 선택 사항입니다. [CLI 명령 레퍼런스](../cli-interfaces/commands.md#goal-set)의 `goal set`을 참고하세요.

### 비활성화

지속 워크플로우를 비활성화하려면 사용자가 "그만", "취소", "workflow done" 또는 지원하는 언어의 같은 표현을 보냅니다. 그 말만 보내도 되고, 마지막 작업을 덧붙여도 됩니다("그만하고 커밋해줘"). "개발 서버를 멈춰줘"는 다른 일을 부탁하는 말이므로 워크플로우는 그대로 유지됩니다. "잠깐만", "멈춰봐", "wait"는 다음 메시지까지만 멈춥니다. 비활성화하면 다음이 일어납니다:
1. `.agents/state/`에서 상태 파일 삭제
2. 세션 종료를 다시 허용
3. 정상 동작으로 복귀

모든 스텝이 완료되고 마지막 게이트를 통과하면 자연스럽게 종료될 수도 있습니다. `goal set` 게이트가 설정되어 있으면 그 게이트를 통과할 때 워크플로우가 자동으로 비활성화됩니다.

---

## 일반적인 워크플로우 시퀀스

| 목표 | 시퀀스 |
|------|----------|
| 단일 도메인 기능 | 작업 설명 → 관련 스킬 → 구현 → 범위를 좁힌 검증 |
| 처음부터 끝까지 맡기는 목표 | `/oma-mode` → 경로 선택 → 종료 조건이 충족될 때까지 계속 → 보고 |
| 복잡한 멀티 도메인 프로젝트 | `/work` → PM 계획 → 승인된 범위 내 리뷰 → 에이전트 스폰 → QA 리뷰 → 이슈 수정 → 보고 |
| 확정된 계획 실행 | `/plan` → 태스크 분해 → `/work` → 의존성 해결 → 독립 태스크 스폰 → 태스크별 검증 → 보고 |
| 최대 품질 제공 | `/ultrawork` → PLAN (계획 + 리뷰 2개) → IMPL → VERIFY (리뷰 3개) → REFINE (리뷰 3개 + 정리) → SHIP (리뷰 2개). 변경에 필요한 리뷰만 실행 |
| 버그 조사 | `/debug` → 재현 → 근본 원인 → 최소 수정 → 회귀 테스트 → 유사 패턴 스캔 |
| 디자인에서 구현까지 | `/brainstorm` → 설계 문서 → `/plan` → 태스크 분해 → `/work` → 병렬 구현 → `/review` → `/scm` |
| 새 코드베이스 설정 | `/deepinit` → AGENTS.md |

---

## 관련 문서

- [병렬 실행](./parallel-execution.md): `oma agent spawn` 모니터링
- [프로젝트 구조](./project-structure.md): 워크플로우 상태와 메모리 파일의 위치
- [`oma goal set`](../cli-interfaces/commands.md#goal-set): 지속 워크플로우의 정지 게이트와 예산
- [멀티 에이전트 프로젝트 가이드](../guide/multi-agent-project.md)
- [문제 해결](../guide/troubleshooting.md)
- [용어집](../getting-started/glossary.md)
