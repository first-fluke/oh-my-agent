---
title: 워크플로우
description: OMA의 22개 워크플로우 레퍼런스입니다. 슬래시 명령, 지속·비지속 모드, 11개 언어의 트리거 키워드, 단계, 읽기·쓰기 파일, triggers.json과 keyword-detector.ts를 통한 자동 감지, 정보성 패턴 필터링, 지속 모드 상태 관리를 다룹니다.
---

# 워크플로우

워크플로우는 슬래시 명령으로 시작하는 구조화된 다단계 프로세스이며, 지속 모드 다섯 가지는 평범한 요청에서 그 이름을 부를 때도 시작됩니다. 단일 단계 유틸리티부터 복잡한 5단계 품질 게이트까지 에이전트가 태스크에서 어떻게 협업하는지 정의합니다.

22개의 워크플로우가 있으며, 그 중 5개는 [지속](../getting-started/glossary.md#persistent-workflow) 워크플로우입니다(상태를 유지하며 실수로 중단할 수 없습니다).

## 워크플로우 한눈에 보기

| 워크플로우 | 용도 | 지속 |
|---|---|---|
| [`/oma-mode`](#oma-mode) | 자율 모드: 목표를 말하면 경로를 고르고 실행하며, 목표를 달성할 때까지 계속 진행 | 예 |
| [`/work`](#work) | 한 번의 실행으로 끝내는 멀티 도메인 구축: PM 계획, 병렬 구현, 전체 결과 QA, 수정 루프 | 예 |
| [`/ultrawork`](#ultrawork) | 12개의 격리된 리뷰 스텝을 포함한 5단계 품질 워크플로우 | 예 |
| [`/ralph`](#ralph) | 사용 중단된 `/oma-mode` 별칭 | 예 |
| [`/orchestrate`](#orchestrate) | 기존 계획 실행: 병렬 디스패치와 태스크별 검증 | 예 |
| [`/plan`](#plan) | 의존성과 API 컨트랙트를 포함한 PM 태스크 분해 | 아니오 |
| [`/brainstorm`](#brainstorm) | 기획 전 디자인 우선 아이디어 탐색 | 아니오 |
| [`/architecture`](#architecture) | 아키텍처 결정, 리뷰, ADR | 아니오 |
| [`/deepinit`](#deepinit) | 기존 코드베이스용 AGENTS.md, ARCHITECTURE.md, `docs/` 생성 | 아니오 |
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

---

## 스킬과 워크플로우 선택 기준 {#choosing-a-skill-or-workflow}

작업에 필요한 조율과 검증 수준에 따라 선택합니다. 이미 워크플로우를 지정했다면 해당 워크플로우를 따릅니다. 실행 중인 워크플로우는 명시적으로 취소하거나 변경하기 전까지 이어갑니다. 아직 워크플로우를 선택하지 않은 새 작업에는 다음 기준을 적용합니다.

| 작업에 필요한 것 | 선택 | 예시 |
|---|---|---|
| 에이전트 간 조율이 필요 없는 단일 도메인 작업 | [단일 스킬](/docs/guide/single-skill) | API 엔드포인트를 추가하고 유효성 검사를 테스트 |
| 워크플로우를 고르지 않고 완료까지 맡기고 싶은 목표 | `/oma-mode` | 이 앱에 로그인을 추가하고 검사를 통과할 때까지 계속 진행 |
| 여러 도메인에 걸친 작업을 한 번의 실행으로 계획, 구현, 리뷰 | `/work` | API 변경과 웹, 모바일 클라이언트 수정을 조율 |
| 명시적으로 요청한 종합 품질 검토 절차 | `/ultrawork` | 계획, 구현, 검증, 개선, 출시 준비 상태를 모두 리뷰 |
| 작성된 그대로 실행하고 태스크마다 따로 검증해야 하는 계획 | `/orchestrate` | `/plan`의 태스크를 병렬로 실행하고 태스크별로 completed, partial, failed 상태를 확인 |

`/work`와 `/orchestrate`는 모두 독립적인 태스크를 병렬로 실행합니다. 두 워크플로우는 계획을 어디서 가져오는지와 결과를 어떻게 확인하는지가 다릅니다. `/work`에서는 PM이 새 계획을 작성해 제시하고, 구현이 끝나면 QA가 전체 결과를 리뷰하며, CRITICAL과 HIGH 발견 사항은 수정 루프로 보냅니다. `/orchestrate`는 사용할 수 있는 계획을 불러오고, 계획이 없으면 `/plan`으로 생성하므로 사용자가 `/plan`을 먼저 실행할 필요는 없습니다. 첫 디스패치 시점에 그 계획을 고정하고 태스크를 하나씩 따로 검증하며, 시도 횟수를 모두 쓴 태스크는 partial 또는 failed로 보고합니다. 어느 쪽을 쓸지 확실하지 않으면 `/oma-mode`로 시작합니다. `/oma-mode`는 이 경로들 가운데 하나를 대신 선택합니다. PM이 주도하고 QA가 전체 결과를 한 번에 리뷰하는 흐름을 원하면 `/work`를, 계획이 이미 확정되어 있으면 `/orchestrate`를 직접 선택합니다.

단일 스킬 작업에도 인수 기준과 테스트가 들어갑니다. `/oma-mode`는 이를 완료 기준으로 기록하고, 각 반복 뒤에 독립적인 judge가 모든 기준을 다시 확인하게 합니다. 한도가 적용되면 미완료되거나 차단된 작업을 남긴 채 멈출 수 있습니다.

이 표는 선택 가이드이며 자동 워크플로우 라우터가 아닙니다. 호스트 에이전트가 적절한 방식을 추천할 수 있지만, 워크플로우를 추천하거나 설명하는 것만으로 실행을 시작하지는 않습니다. 슬래시 명령으로 워크플로우를 명시적으로 선택할 수 있습니다. 키워드 감지 훅이 활성화된 환경에서는 설정된 키워드나 패턴이 일치하면 정보성 질문 필터를 거쳐 워크플로우가 활성화될 수도 있습니다. 감지기는 도메인 수를 분류하거나 계획의 실행 준비 상태를 확인하지 않으며, 이 표를 우선순위 알고리즘으로 적용하지도 않습니다.

계획 리뷰에서는 작업에 대해 이미 받은 승인을 적용합니다. 에이전트는 결과에 영향을 주는 미결정 사항이나 승인 범위를 벗어난 행동에 대해서만 확인합니다. 출시 준비 상태를 리뷰했다고 해서 게시나 배포까지 승인된 것은 아닙니다.

---

## 지속 워크플로우 {#persistent-workflows}

지속 워크플로우는 모든 태스크가 완료될 때까지 계속 실행됩니다. `.agents/state/`에 상태를 유지하고, 명시적으로 비활성화될 때까지 매 사용자 메시지에 `[OMA PERSISTENT MODE: ...]` 컨텍스트를 재주입합니다.

지속 모드는 **명시적 호출**, 즉 워크플로우의 슬래시 커맨드(`/ultrawork`, 또는 `/oma:ultrawork` 같은 네임스페이스 형식)나 평문으로 쓴 워크플로우 자체의 이름으로 호출할 때만 시작됩니다(`triggers.json`의 `explicit` 목록: "oma-mode", "orchestrate"와 그 번역어, "ultrawork"/"ulw", "work mode"/"work workflow", "ralph"/"랄프"). 키워드 훅은 그 밖의 문장으로는 워크플로우를 열지 않습니다.

### /oma-mode

**설명:** 자율 모드. 사용자가 목표를 말하면 경로를 선택하고, 어떤 워크플로우를 쓸지 묻지 않고 실행하며, 독립적인 judge가 모든 완료 기준을 통과로 판정하거나 한도에 도달할 때까지 계속 진행합니다.

**지속:** 예. 상태 파일: `.agents/state/oma-mode-state-{sessionId}.json`.

**트리거 키워드:**
| 언어 | 키워드 |
|----------|----------|
| 명시적 호출 (지속) | "oma-mode" |

**단계:**
1. **Step 1 (목표 읽기):** 원하는 결과, 명시적인 선택이나 한도, 그리고 종료 조건을 파악합니다. 종료 조건은 각각 judge가 실행할 수 있는 검증을 담은 완료 기준(사용자가 지정한 검사, 없으면 설명한 동작에서 도출한 검사)으로 작성하며, 첫 경로를 실행하기 전에 고정합니다.
2. **Step 2 (경로 선택):** 처음으로 일치하는 행을 적용합니다. 이름으로 지정한 워크플로우나 스킬, 질문에는 읽기 전용 답변, 잘못된 동작에는 `/debug`, 리뷰에는 `/review`, 계획만 필요하면 `/plan`, 해당 결과를 담당하는 다른 워크플로우, 명시적으로 요청한 경우에만 `/ultrawork`, 미지수가 많아 사전 계획을 믿고 밀기 어려운 대규모·횡단 변경에는 **Open-ended**(`open-ended-protocol.md`로 가장 위험한 미지수 우선 검증, 검증 하네스 선구축, 독립 착지 단위 분해), 에이전트 하나로 끝낼 수 있는 변경에는 담당자 하나(담당 스킬의 스페셜리스트 서브에이전트, 해당 역할이 없으면 이 세션), 여러 스페셜리스트가 각자 독립적으로 만들 수 있는 부분으로 나뉘거나 단일 에이전트 컨텍스트에 담기지 않는 변경에는 `/orchestrate` 순입니다. `oma-orchestration`이 설치되어 있지 않으면 변경은 `/work`로 보내고, `/work`도 사용할 수 없으면 담당 스킬로 보냅니다.
3. **Step 3 (알림과 기록):** `Route:` 줄 하나를 출력하고 선택 내용을 라우팅 결정으로 기록합니다. 확인을 기다리지 않습니다.
4. **Step 4 (실행):** 선택한 워크플로우, Open-ended 시퀀스 또는 스킬을 변경 없이 그대로 따릅니다. 작업이 다른 행에 해당하는 것으로 드러나면 새 `Route:` 줄을 출력하고 경로를 바꿉니다. 경로의 각 단계나 단위는 이름 그대로 task list에 복사되고, 완료 또는 사유를 붙인 건너뜀으로 표시됩니다.
5. **Step 5 (판정과 계속):** 새 컨텍스트로 별도 디스패치된 judge가 모든 기준의 검증을 실행하고 PASS, FAIL, REGRESSED 또는 BLOCKED를 기록합니다. 모두 PASS이면 실행을 마칩니다. FAIL이나 REGRESSED 기준이 있으면 남은 작업만 대상으로 다음 반복을 시작합니다. 실행은 5회 반복 뒤, 또는 경로가 자체 시도 예산, 비용 한도, 기한에 도달하면 멈춥니다. 이 모드는 그 한도를 넘기려고 다른 경로를 시작하지 않습니다. 각 판정 뒤에는 `oma verify judge`가 아티팩트를 확인합니다. 보고서는 증거가 현재 워크스페이스와 일치하는 완료된 `qa-reviewer` 실행 영수증에 묶여 있거나, 인라인 폴백이 기록되어 있어야 합니다. 이 확인에 실패한 반복은 판정된 것으로 보지 않습니다.
6. **Step 6 (보고):** 거친 경로, 변경 사항, 각 기준의 최종 상태와 judge의 근거, 남은 작업을 `anti-ai-prose.md` 기준에 맞춰 군더더기 없는 직접적인 문장으로 보고합니다. 그런 다음 세션이 멈출 수 있도록 지속 모드를 종료합니다. 보고서에는 마지막 `oma verify judge` 실행이 출력한 경고를 모두 싣습니다. judge가 구현자와 같은 벤더·모델로 실행된 경우의 경고도 포함합니다.

**사용 시기:** 워크플로우를 고르는 대신 목표를 맡기고 싶을 때 사용합니다. 네이티브 `/goal` 루프가 있는 호스트(Claude Code, Codex CLI 등)에서는 종료 조건을 `/oma-mode` judge 보고서가 모든 기준을 통과하는 상태로 지정해 `/goal`로 바깥쪽 재시도를 구동할 수 있습니다. 게시, 배포, 파괴적 작업, 명시한 예산을 넘는 지출, 빌드에는 여전히 사용자의 승인이 필요합니다.

---

### /work

**설명:** 멀티 도메인 작업을 위한 팀 워크플로우. PM이 먼저 계획하고, 승인된 범위 안에서 에이전트가 실행한 후, QA 리뷰와 이슈 수정이 이어집니다.

**지속:** 예. 상태 파일: `.agents/state/work-state-{sessionId}.json`.

**트리거 키워드:**
| 언어 | 키워드 |
|----------|----------|
| 명시적 호출 (지속) | "work mode", "work workflow" |

단독으로 쓴 "work"는 일상적인 어휘("Does this work on Windows?")이므로 트리거가 아닙니다. "step by step"과 그 번역어도 이 워크플로우를 시작하지 않습니다.

**단계:**
1. **Step 0 (준비):** 스킬, 컨텍스트 로딩, 메모리 프로토콜 읽기. 세션 시작 기록.
2. **Step 1 (요구사항 분석):** 관련 도메인 식별. 단일 도메인이면 직접 에이전트 사용 제안.
3. **Step 2 (PM 에이전트 기획):** PM이 요구사항 분해, API 컨트랙트 정의, 우선순위 태스크 분해 생성, `.agents/results/plan-{sessionId}.json`에 저장.
4. **Step 3 (계획 리뷰):** 사용자에게 계획을 제시하고 기존 승인 범위 안에서 진행합니다. 중요한 미결정 사항이나 새로운 승인이 필요한 경우에만 확인합니다.
5. **Step 4 (에이전트 스폰):** 우선순위 티어별 스폰, 같은 티어 내 병렬, 별도 워크스페이스.
6. **Step 5 (모니터링):** 진행 파일 폴링, 에이전트 간 API 컨트랙트 정렬 확인.
7. **Step 6 (QA 리뷰):** 보안(OWASP), 성능, 접근성, 코드 품질을 위한 QA 에이전트 스폰.
8. **Step 6.1 (측정)** (조건부): 정의된 비교가 필요할 때 기준선을 기록합니다.
9. **Step 7 (반복):** CRITICAL/HIGH 이슈 발견 시 담당 에이전트 재스폰. 2회 시도 후에도 같은 이슈 지속 시 Exploration Loop 활성화.

**사용 시기:** 여러 도메인에 걸친 기능에서 PM이 주도하는 흐름을 원할 때 사용합니다. 한 번의 실행으로 계획하고, 병렬로 구축하고, 전체 결과를 리뷰합니다.

---

### /ultrawork

**설명:** 품질에 초점을 둔 워크플로우입니다. 5단계, 17개 스텝, 그 중 12개가 별도 리뷰 스텝이며 모든 단계에는 진행 전 통과해야 하는 게이트가 있습니다.

**지속:** 예. 상태 파일: `.agents/state/ultrawork-state-{sessionId}.json`.

**트리거 키워드:**
| 언어 | 키워드 |
|----------|----------|
| 명시적 호출 (지속) | "ultrawork", "ulw" |

**단계 및 스텝:**

| 단계 | 스텝 | 에이전트 | 리뷰 관점 |
|-------|-------|-------|-------------------|
| **PLAN** | 1-4 | PM 에이전트 (작성, Step 1) + CCR 리뷰어 (Step 2-4) | 완전성, 메타 리뷰, 과잉 엔지니어링/단순성 |
| **IMPL** | 5 | Dev 에이전트 (스폰) | 구현 |
| **VERIFY** | 6-8 | CCR 리뷰어 | 정렬, 안전성 (OWASP), 회귀 방지 |
| **REFINE** | 9-13 | Refactor 에이전트 (Step 9, 11, 13) + CCR 리뷰어 (Step 10, 12) | 파일 분할, 재사용성, 연쇄 영향, 일관성, 데드 코드 |
| **SHIP** | 14-17 | CCR 리뷰어 | 코드 품질 (lint/커버리지), UX 흐름, 관련 이슈, 배포 준비 |

각 리뷰 스텝은 새 컨텍스트로 시작하는 별도의 리뷰어 서브에이전트로 실행됩니다([교차 컨텍스트 리뷰](../getting-started/glossary.md#cross-context-review-ccr)). PM 에이전트는 자신이 작성한 계획을 인라인으로 리뷰하지 않습니다.

**게이트 정의:**
- **PLAN_GATE:** 계획 문서화, 가정 나열, 대안 검토, 과잉 엔지니어링 리뷰 완료, 작업 범위 승인.
- **IMPL_GATE:** 산출물을 생성하지 않는 해당 검사와 테스트 통과, 계획된 파일만 수정, 실제 실험의 기준선 증거 기록. 빌드 검사는 명시적으로 요청한 경우에만 실행합니다.
- **VERIFY_GATE:** 구현이 요구사항과 일치, CRITICAL 0건, HIGH 0건, 회귀 없음, 해당하는 프로젝트 측정 목표 충족.
- **REFINE_GATE:** 프로젝트 유지보수성 규칙 준수, 통합 기회 포착, 부작용 확인, 코드 정리, 해결되지 않은 회귀 없음.
- **SHIP_GATE:** 품질 검사 통과, UX 확인, 관련 이슈 해결, 배포 체크리스트 완료, 해당하는 프로젝트 측정 목표를 최신 증거로 충족. 기존 승인을 적용하며, 게시나 배포에는 해당 행동에 대한 승인이 필요합니다.

**게이트 실패 동작:**
- 첫 번째 실패: 관련 스텝으로 돌아가 수정 후 재시도.
- 같은 이슈에서 두 번째 실패: 원인을 재평가하고, 남은 예산 안에서 테스트할 가치가 있는 대안이 있으면 격리된 실험을 요구 동작과 정의된 지표 기준으로 비교.
- 한도: PLAN 실패는 첫 태스크 디스패치 전에만 Step 1로 돌아갑니다(이후에는 계획을 변경할 수 없습니다). VERIFY와 REFINE 재시도는 게이트 실패 횟수가 설정된 최대치(기본 VERIFY + REFINE 5사이클)에 도달하거나 세션 비용 한도를 넘으면 중단됩니다.

```mermaid
flowchart TD
  S1["Step 1: PM Agent writes the plan JSON"] --> PR["Steps 2-4: 3 CCR reviewers, completeness, meta-review, simplicity"]
  PR --> PG{"PLAN_GATE"}
  PG -->|"fail, before first dispatch"| S1
  PG -->|pass| S5["Step 5: implementation agents in parallel"]
  S5 --> IG{"IMPL_GATE"}
  IG -->|"fail: re-spawn failed agents"| S5
  IG -->|pass| VR["Steps 6-8: 3 CCR reviewers, alignment, safety, regression"]
  VR --> VG{"VERIFY_GATE"}
  VG -->|fail| VL{"cycle limit or cost cap reached?"}
  VL -->|"no: root-cause fix"| S5
  VG -->|pass| RF["Steps 9-13: 2 CCR reviews, then refactor actions"]
  RF --> RG{"REFINE_GATE"}
  RG -->|fail| RL{"cycle limit or cost cap reached?"}
  RL -->|"no: re-spawn Refactor Agent"| RF
  RG -->|"pass, or recorded skip"| SR["Steps 14-17: 4 CCR reviewers, quality, UX, related issues, deployment"]
  SR --> SG{"SHIP_GATE"}
  SG -->|"fail: re-run affected steps"| SR
  SG -->|pass| DONE(["Final results; optional oma docs verify"])
  VL -->|yes| STOP(["Stop: save step results, report unresolved items"])
  RL -->|yes| STOP
```

**조건부 기능 확장:** 정의된 지표 비교, 실험 결정과 증거, 예산이 정해진 가설 탐색, 재사용 가능한 원인이 뒷받침하는 교훈.

**REFINE 건너뛰기 조건:** 50줄 미만의 Simple 태스크.

**사용 시기:** 결과가 출시 준비 상태인지 직접 판단하기 전에 전체 리뷰 절차를 실행할 때 사용합니다. 워크플로우는 검사와 발견 사항을 기록하지만 프로덕션 준비 여부를 대신 결정하지 않습니다.

---

### /ralph

**설명:** 사용 중단된 [`/oma-mode`](#oma-mode) 별칭입니다. 더 이상 `/ultrawork`를 감싸지 않습니다. 기존에 담당하던 완료 기준, 독립적인 [judge](../getting-started/glossary.md#judge), 5회 반복 한도는 이제 `/oma-mode`의 일부입니다.

**지속:** 예. 상태 파일: `.agents/state/ralph-state-{sessionId}.json`.

**트리거 키워드:**
| 언어 | 키워드 |
|------|--------|
| 명시적 호출 (지속) | "ralph", "랄프" |

**동작 방식:** 두 가지 설정을 고정한 채 `/oma-mode`를 실행합니다. 첫 경로를 실행하기 전에 완료 기준을 항상 정의하고, 단일 지정 편집을 포함해 프로젝트를 변경한 모든 반복에 대해 judge 검증을 실행합니다.

**사용 시기:** 대신 `/oma-mode`를 사용하세요. 이 변경으로 `oma ralph verify` 명령과 해당 명령이 실행하던 ultrawork 산출물 게이트는 제거되었습니다.

---

### /orchestrate

**설명:** 자동화된 CLI 기반 병렬 에이전트 실행. CLI로 서브에이전트를 스폰하고, 파일로 보존되는 실행 상태와 실행 기록으로 조율하며, 진행 상황을 모니터링하고, 검증 루프를 실행합니다.

**지속:** 예. 상태 파일: `.agents/state/orchestrate-state-{sessionId}.json`.

**트리거 키워드:**
| 언어 | 키워드 |
|----------|----------|
| 명시적 호출 (지속) | "orchestrate", "オーケストレート", "orquestar", "orchestrer", "orchestrieren", "orquestrar", "оркестровать", "orkestreren", "orkiestrować" |

"do everything", "전부 해줘", "앱 만들어줘" 같은 문장은 이 워크플로우를 시작하지 않습니다.

**단계:**
1. **Step 0 (준비):** 코디네이션 스킬, 컨텍스트 로딩 가이드, 메모리 프로토콜 읽기. 벤더 감지.
2. **Step 1 (계획 로딩/생성):** `.agents/results/plan-{sessionId}.json`을 확인하고, 없으면 가장 최근의 `plan-*.json`을 확인합니다. 계획이 없거나 태스크별 에이전트, 우선순위, 의존성, 인수 기준이 빠져 있으면 같은 세션 ID로 `/plan`을 실행해 계획을 생성합니다. 계획을 제시하고 기존 승인을 적용하며, 위임 전에 중요한 미결정 사항이나 새로운 승인이 필요한 경우에만 확인합니다.
3. **Step 2 (세션 초기화):** `oma-config.yaml`을 로딩하고 CLI 매핑 테이블을 표시합니다. 계획 생성 시 사용한 세션 ID를 재사용하거나 새 ID(`session-YYYYMMDD-HHMMSS`)를 생성합니다. 태스크마다 설치된 스킬의 인텐트 시그니처와 태스크를 대조해 필요한 스킬 레퍼런스를 선택합니다. 확실하게 일치하는 스킬 하나면 충분합니다. 설정된 메모리 저장소에 `orchestrator-session-{sessionId}.md`와 `task-board-{sessionId}.md`를 만들고, 태스크별로 선택한 레퍼런스와 선택 이유를 거기에 기록합니다. 이 기록은 코디네이터 메모이며, 런처가 강제하지는 않습니다.
4. **Step 3 (에이전트 스폰):** 각 우선순위 티어(낮은 번호부터: 티어 1, 그다음 티어 2 순)마다 벤더에 맞는 방법으로 에이전트를 스폰합니다(현재 런타임과 대상 벤더가 일치하면 네이티브 서브에이전트, 외부 또는 다른 벤더 작업에는 `oma agent spawn`). 각 에이전트는 자신의 태스크, API 컨트랙트, 로딩 조건이 붙은 선택된 레퍼런스를 받습니다. MAX_PARALLEL(기본값 3)을 초과하지 않습니다.
5. **Step 4 (모니터링):** `oma agent status`로 프로세스 상태를 확인합니다. 호스트의 완료 알림을 우선 사용하고, 없으면 실행 범위가 지정된 `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` 파일 가운데 변경된 것을 상한이 있는 백오프로 폴링합니다. 구조화된 실행 기록을 읽고 태스크 보드를 업데이트합니다. 완료, 실패, 크래시를 감시합니다.
6. **Step 5 (검증):** 완료된 에이전트마다 기계적 자체 검사(lint, 타입 검사, 테스트, diff 범위 확인. 최대 3사이클)를 실행한 뒤 `verify.sh {agent-type} {workspace}`(backend, frontend, mobile, qa, debug, pm 대상이며 나머지 에이전트 유형은 `SKIP`으로 기록)를 실행하고, 이어서 QA 교차 리뷰를 진행합니다. verify가 실패하면 에러 컨텍스트와 함께 재스폰합니다. 반복되는 실패는 대안 가설을 검토할 이유가 될 수 있지만, 원래 시도와 각 재시도, 각 가설은 모두 같은 복구 예산 총량(`max_attempts`, 원래 시도를 포함해 기본 3회)을 소비합니다. 예산으로 비교 라운드를 감당할 수 없으면 해결되지 않은 증거를 보존합니다.
7. **Step 6 (수집):** 실행 범위가 지정된 결과 파일과 구조화된 클레임을 읽고 요약을 정리합니다.
8. **Step 7 (최종 보고서):** 세션 요약 제시. 실험을 실행한 경우 증거와 결정을 요약하고, 재사용 가능한 원인이 규명된 경우에만 교훈을 남깁니다.

```mermaid
flowchart TD
  S1{"Step 1: usable plan JSON?"} -->|no| MK["Create the plan inline with /plan, same session ID"]
  S1 -->|yes| S2
  MK --> S2["Step 2: session ID, task references, task board"]
  S2 --> S3["Step 3: dispatch by priority tier, tier 1 first; native subagent or oma agent spawn --task-id"]
  S3 --> S4["Step 4: monitor with oma agent status and progress files"]
  S4 --> SC["Step 5: mechanical self-check, up to 3 cycles"]
  SC --> VS{"verify.sh, or SKIP for unsupported agent types"}
  VS -->|"PASS or SKIP"| QA{"QA cross-review"}
  QA -->|"FAIL: findings back to the agent"| SC
  QA -->|PASS| S6["Step 6: collect claims; emit and verify the QA verdict"]
  S6 --> S7(["Step 7: final report"])
  VS -->|FAIL| CL{"classify the failure"}
  CL -->|"workflow evidence"| EV(["one metadata-only repair, then partial handoff if it still fails"])
  CL -->|product| BG{"attempts left in max_attempts?"}
  BG -->|"yes: retry with error context or a 2-3 hypothesis round"| S3
  BG -->|no| STOP(["preserve partial evidence; report partial or failed"])
  QA -.->|"review limit reached"| STOP
```

**읽는 파일:** `.agents/results/plan-{sessionId}.json`, `.agents/oma-config.yaml`, 실행 범위 진행·결과 파일, 구조화된 실행 기록.
**쓰는 파일:** 설정된 메모리 저장소의 세션·태스크 보드 상태, 구조화된 실행 기록과 클레임, 최종 보고서.

**사용 시기:** 이미 확정된 계획을 실행할 때 사용하며, 보통 `/plan` 직후입니다. 태스크를 하나씩 따로 검증하고 태스크별 상태를 받고 싶을 때 적합합니다. 전체 결과에 대한 QA 리뷰 없이 끝나므로, 필요하면 이후에 `/review`를 실행합니다.

---

## 비지속 워크플로우

### /plan

**설명:** PM 주도 태스크 분해. 요구사항 분석, 기술 스택 선택, 의존성이 있는 우선순위 태스크 분해, API 컨트랙트 정의.

**트리거 키워드:** 없음. `/plan`으로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 요구사항 수집 -> 기술 실현 가능성 분석 (MCP 코드 분석) -> 복잡도 평가 (Simple/Medium/Complex) -> API 컨트랙트 정의 (경계를 넘는 경우) -> 태스크 분해 -> 사용자 리뷰 -> 계획 산출물 저장 (기계가 읽는 JSON과, Medium/Complex일 때 사람이 읽는 Markdown 트래커).

**출력:** `.agents/results/plan-{sessionId}.json`, 메모리 기록, (Medium/Complex인 경우) 태스크 표, 결정 로그, 진행 메모가 담긴 `docs/plans/work/{NNN}-{name}.md`. 라이프사이클은 Markdown 헤더의 `Status` 필드(`Active` -> `Completed`)로 추적하며, 계획 파일을 폴더 간에 옮기지 않습니다. `/brainstorm`으로 선택한 접근 방식은 `docs/decisions/{NNN}-{name}.md`에 저장됩니다.

**실행:** 인라인 (서브에이전트 스폰 없음). `/orchestrate` 또는 `/work`에서 소비하며, 실행 중에 태스크와 상태 필드를 업데이트합니다.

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

**단계:** 결정 프레이밍(신규 아키텍처 / 리뷰 / 트레이드오프 분석 / 투자 우선순위 / ADR 작성) -> 진단 라우팅으로 방법론 선택 -> Serena REPL(`s.lsp.get_symbols_overview`, `s.lsp.find_symbol`, `s.lsp.find_referencing_symbols`)으로 현재 아키텍처 분석 -> 이해관계자 입력 종합(비용을 정당화할 만큼 교차 관심사일 때만) -> 명시적 가정, 트레이드오프, 리스크, 검증 단계와 함께 권장안 생성 -> 구현이 필요한 경우 `/plan`으로 인계.

**규칙:** 이 워크플로우에서 구현 코드나 태스크 계획을 작성하지 않습니다. 아키텍처 결정 후 `/plan`으로 인계합니다. MCP 도구를 일관되게 사용하며, 원시 파일 읽기나 grep으로 대체하지 않습니다.

**사용 시기:** 시스템 아키텍처 선택, 모듈/서비스/오너십 경계 결정, 리팩터링 우선순위, ADR 작성, 아키텍처 고통 조사(변경 증폭, 숨겨진 의존성, 어색한 API).

---

### /deepinit

**설명:** 전체 프로젝트 초기화. 기존 코드베이스를 분석하고, AGENTS.md, ARCHITECTURE.md, 구조화된 `docs/` 지식 베이스를 생성합니다.

**트리거 키워드:** 없음. `/deepinit`으로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 준비 -> 코드베이스 분석 (프로젝트 유형, 아키텍처, 암묵적 규칙, 도메인, 경계) -> ARCHITECTURE.md 생성 (도메인 맵, 200줄 미만) -> `docs/` 지식 베이스 생성 (decisions/, plans/, generated/, product-specs/, references/, 도메인 문서) -> 루트 AGENTS.md 생성 (약 100줄, 목차) -> 경계 AGENTS.md 파일 생성 (모노레포 패키지, 각 50줄 미만) -> 기존 하네스 업데이트 (재실행 시) -> 검증 (깨진 링크 없음, 줄 수 제한).

**출력:** AGENTS.md, ARCHITECTURE.md, docs/decisions/, docs/plans/, docs/PLANS.md, docs/QUALITY-SCORE.md, docs/CODE-REVIEW.md, 그리고 발견된 도메인별 문서.

---

### /review

**설명:** 전체 QA 리뷰 파이프라인. 보안 감사(OWASP Top 10), 성능 분석, 접근성 검사(WCAG 2.2 AA), 코드 품질 리뷰.

**트리거 키워드:** 없음. `/review`로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 리뷰 범위 식별 -> 자동화 보안 검사 (`npm audit`, `bandit` 또는 스택에 맞는 동등한 도구) -> 수동 보안 리뷰 (OWASP Top 10) -> 성능 분석 -> 접근성 리뷰 (WCAG 2.2 AA) -> 코드 품질 리뷰 -> QA 보고서 생성.

**범위:** 범위는 요청에서 가져옵니다. 특정 파일, 기능 브랜치, PR, 프로젝트 전체가 될 수 있습니다. PR이나 브랜치는 베이스 브랜치와 비교합니다. 범위가 주어지지 않으면 워크플로우는 현재 커밋되지 않은 변경과 브랜치 변경을 리뷰하고, 그렇게 가정했다는 점을 밝힙니다. 범위를 정할 근거가 전혀 없을 때만 질문합니다.

**선택적 수정-검증 루프** (`--fix`): QA 보고서 후 CRITICAL/HIGH 이슈를 수정하기 위해 도메인 에이전트를 스폰, QA 재실행, 최대 3회 반복.

**위임:** 범위가 클 경우 2-7단계를 스폰된 QA 에이전트 서브에이전트에 위임합니다.

---

### /security

**설명:** 소스 코드, 에이전트 스킬 또는 MCP 구성 요소를 대상으로 `oma-security` 스킬을 실행합니다. 워크플로우는 대상에 맞는 엔진을 선택하고, 커버리지와 증거를 기록하며, 발견 사항을 검증하고 설정된 CI 게이트를 적용합니다. 범위가 정해진 웹 테스트 배포의 침투 테스트는 ARTEX를 명시적으로 요청한 경우에만, 사용자가 제공하고 검토를 마친 ARTEX 플랫폼을 대상으로 실행합니다.

**진입점:** `/security`. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다. 워크플로우 안에서는 대상과 인텐트에 따라 Deepsec와 Cisco 스캐너를 고릅니다. 저장소 스캔은 소스만 선택하며, 스킬, MCP, 런타임 스캔이 암묵적으로 추가되지는 않습니다.

**대상과 엔진:**

| 대상 | 엔진 |
|------|------|
| 소스 코드 | 기본은 Vercel Deepsec이며, 요청 시 Cisco AI Deep SAST 사용 |
| 에이전트 스킬 패키지 | Cisco Skill Scanner |
| MCP 구성 요소 또는 서버 | Cisco MCP Scanner |
| 웹 테스트 배포 (런타임 침투 테스트) | 기본 엔진 없음. 명시적으로 요청한 경우에만, 사용자가 제공하고 검토한 ARTEX 플랫폼에서 승인된 대상과 실행 범위 내로 ARTEX 사용 |

런타임 테스트에는 번들된 엔진이 없습니다. 스킬은 ARTEX 플랫폼을 설치하거나 빌드하거나 배포하지 않습니다. 명시적인 ARTEX 요청, 구체적인 웹 테스트 배포, 검토한 플랫폼 가운데 하나라도 없으면 워크플로우는 빠진 전제 조건을 밝히고 런타임 단계를 `skipped`로 기록한 뒤, 선택된 나머지 작업을 계속합니다.

Cloudflare 감사 방법론은 독립 검증과 로컬 샌드박스 재현에 적용합니다. 별도 스캐너를 추가하거나 탐지 정확도가 더 높음을 입증하는 방법은 아닙니다.

**단계:**

1. `.agents/skills/oma-security/SKILL.md`를 읽고, 대상과 인텐트에 필요한 리소스만 읽습니다.
2. 대상(`source`, `skill`, `mcp`, `web_runtime`)과 인텐트(`setup`, `scan`, `diff`, `pentest`, `triage`, `validate`, `ci`, `troubleshoot`)를 해석합니다. 선택한 엔진의 버전, 사용 가능한 인터페이스, 자격 증명, 실행 예산을 확인합니다.
3. 합의된 범위 내에서 선택한 엔진을 실행합니다. 해당하는 경우 기존 Deepsec 상태를 재사용합니다. 명시적으로 요청한 ARTEX 실행은 제공된 플랫폼의 검토 후 고정한 버전으로 실행하며, 격리된 배포, 계정, 대상 허용 목록, 예산을 실행에 연결합니다. ARTEX는 검토한 스냅샷의 검증된 UI/API 또는 수동/외부 작업으로 실행합니다. CI 자동화에는 검증된 어댑터와 작업 실행 기록이 필요합니다.
4. 원시 결과와 엔진 종료 코드를 보존한 뒤, 출처와 판단 차이를 유지하면서 발견 사항을 정규화합니다. 후보를 독립적으로 검토하며, 정적 검증 결과와 실제로 관찰한 재현 결과를 분리해 기록합니다.
5. 커버리지, 발견 사항, 증거, 미완료 작업, 적용되는 CI 결과를 보고합니다. 수정은 영향을 받는 구성 요소를 담당하는 전문가에게 전달합니다.

**리소스:** `deepsec-setup.md`, `deepsec-scanning.md`, `deepsec-config.md`, `deepsec-matchers.md`는 Deepsec를 다룹니다. `cisco-source.md`, `skill-scanning.md`, `mcp-scanning.md`, `artex.md`는 다른 엔진을 다룹니다. `findings-contract.md`, `validation.md`, `ci.md`는 공통 증거, 검증, 게이트 규칙을 정의합니다. 모든 리소스는 `.agents/skills/oma-security/resources/`에 있습니다.

**규칙:** 자격 증명을 보고서나 버전 관리에 포함하지 않습니다. 소스와 스캐너 출력은 신뢰할 수 없는 입력으로 취급합니다. 로컬 재현은 OS 샌드박스에서 실행하고, ARTEX 트래픽은 승인된 런타임 범위 내로 제한합니다. 실패하거나 일부만 완료되거나 건너뛴 스캔, 성공하지 못한 익스플로잇 시도는 대상이 안전하다는 근거가 되지 않습니다. `confirmed`로 판단하려면 기록된 리비전 또는 배포에서 독립 검증과 직접 관찰한 증거가 있어야 합니다. 정적 분석으로만 뒷받침되면 `needs_validation`으로 유지합니다.

**사용 시기:** 소스, 에이전트 스킬, MCP 구성 요소의 보안 스캔, 발견 사항 분류와 검증, CI 보안 게이트, 또는 이미 운영 중인 ARTEX 플랫폼에서 테스트 배포를 대상으로 하는 범위가 한정된 침투 테스트에 사용합니다. 코드 품질, 접근성, 성능까지 검토하려면 `/review`를 사용합니다.

---

### /debug

**설명:** 회귀 테스트 작성과 유사 패턴 스캔이 포함된 구조화된 버그 진단 및 수정.

**트리거 키워드:** 없음. `/debug`로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 에러 정보 수집 -> 재현 (Serena REPL `s.fs.search_for_pattern`, `s.lsp.find_symbol`) -> 근본 원인 진단 (Serena REPL `s.lsp.find_referencing_symbols`로 실행 경로 추적) -> 최소 수정 제안 (사용자 확인 필수) -> 수정 적용 + 회귀 테스트 작성 -> 유사 패턴 스캔 (범위가 10파일을 넘으면 debug-investigator 서브에이전트를 스폰할 수 있음) -> 메모리에 버그 문서화.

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
5. **산출물 작성:** 디자인 시스템 작업은 `design-md-spec.md`에 따라 `DESIGN.md`를 만들거나 업데이트하며, Section 9(Agent Prompt Guide)를 포함한 아홉 섹션을 모두 유지합니다. 토큰은 `design-tokens.md`를 따르며, 시맨틱 역할을 프로젝트의 기존 토큰 시스템과 테마 형식에 매핑합니다. 감사는 검사한 위치, 증거, 영향, 권장 사항을 담은 발견 사항을 돌려주며 아무것도 수정하지 않습니다.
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

**설명:** 미디어 범주에 따라 라우팅하여 파일을 다른 형식으로 변환합니다. **문서**(`opendataloader-pdf`/`oma-pdf` 기반 PDF, `kordoc`/`oma-hwp` 기반 HWP/HWPX/HWPML)는 Markdown으로 추출됩니다. **이미지**, **비디오**, **오디오** 파일은 `ffmpeg`(이미 `oma-video`용으로 준비됨)로 대상 형식으로 트랜스코딩됩니다.

**트리거 키워드:** 없음 (입력 파일 경로와 함께 명시적으로 호출).

**단계:** 입력 검증 및 범주별 라우팅(문서 `.pdf`/`.hwp*`; 이미지 `.jpg`/`.png`/`.webp`/…; 비디오 `.mp4`/`.mov`/…; 오디오 `.mp3`/`.wav`/…) -> 대상 형식 결정(문서 기본값 = Markdown; 미디어 = 명시적 `--to`) -> 변환(PDF: `uvx opendataloader-pdf`, 스캔된 PDF는 하이브리드 OCR 사용; HWP: `bunx kordoc@latest`; 미디어: `ffmpeg`) -> 문서 정규화(PDF: `uvx mdformat`; HWP: `flatten-tables.ts`) -> 검증(Markdown 읽기 / `ffprobe`로 미디어 확인) -> 원본→대상 형식 및 품질/코덱 선택 사항 보고.

**규칙:** 범주별로 라우팅하며, 미디어 파일에 문서 변환기를 돌리거나 그 반대로 하지 않습니다. 기본 출력 위치는 입력 파일과 같은 디렉토리입니다. 미디어의 품질/코덱 선택 사항을 보고합니다(트랜스코딩은 무손실이 아닙니다). 단계를 건너뛰지 않습니다. 응답 언어는 `.agents/oma-config.yaml`을 따릅니다.

**사용 시기:** LLM/RAG 수집을 위해 PDF나 한국어 HWP 계열 문서를 Markdown으로 변환, 또는 이미지(jpg→webp/png), 비디오(mov→mp4, mp4→gif), 오디오(wav→mp3)를 형식 간 트랜스코딩.

---

### /docs

**설명:** `oma-docs`를 통한 문서 드리프트 탐지와 동기화입니다. verify 모드는 저장소의 모든 마크다운(기본 글롭 `**/*.md`)에서 깨진 참조를 찾고, sync 모드는 git diff의 영향을 받는 문서에 문서별 패치를 제안합니다. 인라인으로 실행하며(서브에이전트를 스폰하지 않습니다), 모든 벤더가 `oma docs`를 직접 호출합니다.

**트리거 키워드:** 없음. `/docs`로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 모드 감지(기본은 `verify`이며, 프롬프트에 sync가 언급되거나 git diff 범위가 주어지면 `sync`) -> 사전 점검(`command -v oma`. sync에서는 쓸 만한 diff를 확인하고 없으면 `HEAD~1..HEAD`로 폴백) -> verify는 `oma docs verify --json`(문제가 없으면 종료 코드 `0`, 깨진 참조가 있으면 `1`), sync는 해당 범위에 `oma docs sync --json` -> 호스트 LLM 계약에 따라 발견 사항 종합(verify는 CRITICAL/HIGH/MEDIUM/LOW로 묶어 구체적인 수정안 제시, sync는 최소 unified-diff 패치 작성) -> 각 sync 패치를 대화형으로 제시(`[y] 적용 [n] 건너뛰기 [d] diff 보기 [s] 전체 제안 보기`. 절대 자동 적용하지 않습니다) -> 적용하면 `oma docs verify --json`으로 인덱스 재생성 -> 모드, 종류별 건수, `docs/generated/doc-refs.json`과 `url-drift.json` 위치 보고.

**규칙:** sync 패치를 절대 자동 적용하지 않습니다(문서마다 `[y]` 확인 필요). `.agents/`를 절대 수정하지 않습니다(SSOT). `oma docs`가 없으면 설치 힌트를 출력하고 종료합니다. 수동 grep으로 대체하지 않습니다.

**읽는 파일:** 대상 마크다운(`**/*.md` 또는 요청한 글롭), sync의 `changedFiles`를 위한 `git diff`.
**쓰는 파일:** `docs/generated/doc-refs.json`(verify가 항상 재생성), `docs/generated/url-drift.json`(URL 검사를 돌릴 때), 승인된 문서 패치(sync에서 `[y]`를 누를 때).

**사용 시기:** 문서가 아직 코드베이스와 맞는지 확인할 때(깨진 파일 경로, CLI 명령, 설정 키, 환경 변수), 또는 코드 변경 후 문서 패치를 제안할 때.

---

### /recap

**설명:** `oma-recap`을 통한 일간 또는 기간 작업 회고입니다. 자연어에서 날짜나 구간을 해석하고, 여러 AI 도구 이력(Grok, Claude, Codex, Qwen, Cursor, Antigravity)에 걸쳐 `oma recap --json`을 호출하고, 테마 분석과 Markdown 서식은 스킬에 위임한 뒤, TL;DR과 저장 경로를 보고합니다. 인라인으로 실행하며(서브에이전트를 스폰하지 않습니다), 모든 벤더가 `oma recap`을 직접 호출합니다.

**트리거 키워드:** 없음. `/recap`으로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:** 모드 감지와 구간 해석(기본은 오늘 기준 `daily`. "이번 주"나 "지난 7일" 같은 표현이 `--window Nd`로 해석되면 `period`) -> 사용자가 도구를 명시적으로 지목할 때만 `--tool` 필터 추출(`grok, claude, codex, qwen, cursor, antigravity`) -> 사전 점검(`command -v oma`) -> `oma recap --json` 실행(daily는 `--date YYYY-MM-DD` 또는 생략, period는 `--window 7d` / `30d`) -> 스킬 계약에 따라 종합하고 저장(15분 테마 임계값, 일간과 다일간 템플릿 구분) -> 3줄 TL;DR과 저장 경로 보고.

**규칙:** `.agents/`를 절대 수정하지 않습니다(SSOT). 저장된 회고에서 기술 용어(프로젝트 이름, 도구 이름, CLI 플래그)를 자동 번역하지 않습니다. 원본이 없을 때 회고를 지어내지 않습니다.

**읽는 파일:** AI 도구 대화 이력(`oma recap`을 통해).
**쓰는 파일:** `.agents/results/recap/{date}.md` 또는 `.agents/results/recap/{start}~{end}.md`.

**사용 시기:** 하루 또는 한 기간(주·월) 동안 여러 AI 도구에서 무엇을 했는지 요약할 때. 필요하면 특정 도구로 좁힐 수 있습니다.

---

### /stack-set

**설명:** 프로젝트 기술 스택을 자동 감지하고, 해석된 도메인 스킬을 위한 언어별 레퍼런스를 생성합니다. 백엔드 매니페스트는 `oma-backend`로, 모바일 스택(`Package.swift`/`.xcodeproj`로 Swift/iOS, `settings.gradle.kts`로 Kotlin/Android, `pubspec.yaml`로 Flutter, `package.json` + react-native로 React Native)은 `oma-mobile`로, 프론트엔드 매니페스트(Angular, Next.js, React, Vue, Svelte)는 `oma-frontend`로 라우팅합니다. 도메인이 둘 이상 감지되었는데 요청이 그중 하나를 지목하지 않으면 워크플로우가 어느 쪽을 설정할지 묻습니다.

**트리거 키워드:** 없음 (자동 감지에서 제외).

<!-- oma-docs:ignore-start -->
**단계:** 감지 (매니페스트 스캔: pyproject.toml, package.json, Cargo.toml, pom.xml, go.mod, mix.exs, Gemfile, *.csproj, Package.swift, *.xcodeproj, pubspec.yaml) -> 확인 (감지된 스택 표시, 사용자 확인) -> 생성 (`stack/stack.yaml`, `stack/tech-stack.md`, 필수 패턴 8개가 담긴 `stack/snippets.md`, 백엔드의 경우 `stack/api-template.*`. 모바일 스택은 API 서비스 또는 리포지토리 스니펫을 `stack/snippets.md`에 둡니다) -> 검증.
<!-- oma-docs:ignore-end -->

**출력:** 해석된 도메인 스킬의 `stack/` 디렉토리에 파일 생성(예: `.agents/skills/oma-backend/stack/` 또는 `.agents/skills/oma-mobile/stack/`). SKILL.md나 `resources/`는 수정하지 않습니다.

---

### /video

**설명:** `oma-video` 스킬을 엔드 투 엔드로 구동합니다. 브리프 → 스크립트 → 내레이션 → 비주얼 → 자막 → render-spec → 관리되는 HyperFrames(또는 MoneyPrinterTurbo) 컴포지터 순으로 진행합니다. 재현 가능한 실행 디렉토리를 만들며 컴포지터와 ffprobe 검사를 통과한 뒤에만 실제 `.mp4`를 내보냅니다. 지원되는 에셋 폴백에는 키를 선택적으로 설정할 수 있지만 컴포지터나 도구 체인의 실패는 실패한 실행으로 남습니다. 인라인으로 실행합니다(서브에이전트를 스폰하지 않습니다).

**트리거 키워드:** 없음. `/video`로 시작합니다. 키워드 훅은 문장만으로 이 워크플로우를 열지 않습니다.

**단계:**
1. **브리프와 모드 결정:** `shorts`(9:16), `explainer`(16:9), `demo`(`--capture`로 제공하는 사람의 화면 녹화) 중 하나를 고르고 모드 기본값을 적용합니다. 플래그로 덮어쓸 수 있습니다.
2. **스크립트 작성:** 장면과 내레이션을 생성합니다(키가 있으면 LLM으로, 없으면 브리프에서 결정론적 개요로).
3. **에셋 합성:** 내레이션은 `oma-voice`, 비주얼은 기본적으로 `oma-image`, 자막은 키가 필요 없는 정렬로 만들며, `demo`에서는 가져온 사람의 녹화본을 씁니다. `oma-slide` 프레임은 `visual.ref`가 기존 덱 디렉토리를 가리키는 장면에만 사용합니다. 스톡(Pexels)과 AIGC(Pixelle) 비주얼은 해당 키가 설정되어 있을 때 `--visual stock` 또는 `--visual aigc`로 사용합니다. `--source web --url`은 URL 컨텍스트만 추가하며, CLI는 브라우저를 열거나 녹화하지 않습니다. 각 프로바이더는 결정론적 폴백으로 저하됩니다.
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

**설명:** `oma-explanation` 스킬을 엔드 투 엔드로 구동합니다. diff, PR, 브랜치, 커밋 범위 또는 주제를 자체 완결형 인터랙티브 HTML 설명서(변경의 경우 Background / Intuition / Code / Quiz)로 바꿉니다. 인라인으로 실행합니다(서브에이전트를 스폰하지 않습니다).

**트리거 키워드:** 없음. "explain"은 일상 어휘라서 키워드 감지를 걸면 "이 함수 설명해줘" 같은 평범한 질문에 오탐이 나므로, 슬래시로만 호출합니다.

**단계:** 인자 해석(대상 ref는 명시적 PR 번호 / 브랜치 / SHA 범위 → 스테이징된 변경 → 더티 트리 → `HEAD~1..HEAD` 순, 독자 수준은 `onboarding` 또는 `reviewer`, 출력 언어, 퀴즈 개수) -> 계약 로드(`oma-explanation` SKILL.md와 리소스) -> 수집과 게이팅(diff와 주변 코드, 생성 전 시크릿 스캔, diff와 PR 텍스트는 철저히 데이터로만 취급) -> 생성(초안을 작성한 뒤 `oma explain render <draft.md>`로 렌더링) -> 검증(`oma explain validate <file>`과 최종 HTML 시크릿 스캔, 수정 루프 최대 3회) -> 전달(`oma explain render --open`으로 페이지를 열며 열기에 실패해도 경고로만 처리, TL;DR과 경로 제시).

**출력:** `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`(oma-config의 `timezone` 날짜 기준이고 설정이 없으면 시스템 시간대를 쓰며, 같은 날짜와 슬러그로 다시 실행하면 덮어씁니다). [코드 설명서 가이드](../guide/code-explainer.md)를 참고하세요.

---

### /unslop

`/unslop review path/to/landing.md`는 파일을 수정하지 않고 검토 결과를 보여줍니다. 파일을 수정하려면 `/unslop edit path/to/landing.md`를 실행하세요. `/unslop` 뒤에 문구를 붙여 넣으면 대화에서 수정안을 받을 수 있습니다. 페이지에서 독자나 다음 행동이 분명하지 않다면 함께 알려 주세요.

페이지 순서와 메뉴, 중복을 먼저 살핀 뒤 제목과 링크 문구를 다듬습니다. FAQ 제목이라면 `환자가 묻는 순간, 우리 홈페이지가 답합니다`를 `환자가 자주 묻는 질문`으로 바꿀 수 있습니다. 동의가 필요하거나 전자의무기록에 직접 복사해 붙여넣어야 한다면 해당 동작 가까이에 안내를 남깁니다.

디자인, 프런트엔드, 모바일, QA, 제품 현지화에서도 같은 기준을 사용합니다. Frontend와 Content 프리셋에는 `oma-unslop`이 포함됩니다. 스킬 선택 메뉴를 쓰는 도구에서는 `unslop`을 선택하세요.

---

## 스킬 vs. 워크플로우

| 측면 | 스킬 | 워크플로우 |
|--------|--------|-----------|
| **정의** | 에이전트 전문성 (에이전트가 아는 것) | 오케스트레이션 프로세스 (에이전트가 협업하는 방법) |
| **위치** | `.agents/skills/oma-{name}/` | `.agents/workflows/{name}.md` |
| **활성화** | 호스트가 스킬 이름과 설명을 맞추고, skill injector가 힌트를 더할 수 있음 | 슬래시 명령. `oma-mode`, `orchestrate`, `ultrawork`, `work`, `ralph`는 프롬프트가 모드 이름을 말할 때도 시작 |
| **범위** | 단일 도메인 실행 | 다단계, 종종 멀티 에이전트 |
| **예시** | "React 컴포넌트 만들어줘" | "기능 계획 -> 구현 -> 리뷰 -> 커밋" |

---

## 자동 감지: 동작 원리

### 훅 시스템

oh-my-agent은 각 사용자 메시지가 처리되기 전에 실행되는 `UserPromptSubmit` 훅을 사용합니다. 벤더 설정은 `<hookDir>/oma-hook.sh --vendor <v> --event <e>` 항목 하나를 등록하고, 이 항목이 인프로세스 핸들러 체인이 실행되는 `oma hook run`으로 연결됩니다. 체인은 다음으로 구성됩니다:

1. **`triggers.json`** (`.agents/hooks/core/triggers.json`, `oma` 바이너리에 인라인됨): `workflows` 표는 `oma-mode`, `orchestrate`, `ultrawork`, `work`, `ralph`만 키워드로 라우팅하고, 각 모드의 명시적 이름만 사용합니다. 같은 파일의 skill 키워드 힌트는 그대로입니다.
2. **`keyword-detector.ts`** (`.agents/hooks/core/keyword-detector.ts`): 사용자 입력에서 그 명시적 이름을 찾아 워크플로우 활성화 컨텍스트를 주입하는 TypeScript 로직.
3. **`persistent-mode.ts`** (`.agents/hooks/core/persistent-mode.ts`): 활성 상태 파일을 확인하고 워크플로우 컨텍스트를 다시 주입해 지속 워크플로우 실행을 강제합니다.

### 감지 흐름

1. 사용자가 프롬프트를 입력합니다.
2. 훅이 프롬프트가 `/command`로 시작하는지 확인합니다. 그러면 키워드 주입을 건너뛰고 명령이 워크플로우를 로드합니다. 지속 모드의 슬래시 명령은 그 모드의 상태 파일을 기록합니다.
3. 훅이 입력을 정제(코드 블록, 인용 문자열, 붙여넣은 시스템 에코 블록 제거)한 뒤 `.agents/hooks/core/triggers.json`의 `workflows` 키워드 목록을 스캔합니다. 그 목록에는 `oma-mode`, `orchestrate`, `ultrawork`, `work`, `ralph`의 명시적 이름만 있습니다. 강화 가드는 동일 워크플로우가 최근 60초 내에 2회 이상 발동된 경우 재트리거를 억제합니다.
4. 매칭이 발견되면, 입력이 정보성 패턴에 해당하는지 확인합니다.
5. 정보성이면 필터링되며(예: "what is orchestrate?"), 워크플로우는 트리거되지 않습니다.
6. 명시적 이름이 일치하면 `[OMA WORKFLOW: {workflow-name}]`를 주입하고 그 워크플로우를 바로 시작하라고 알립니다. 여러 명시적 이름이 일치하면 더 긴 키워드가 우선하고, 그다음이 선언 순서입니다.
7. 같은 명시적 일치가 지속 모드 상태 파일을 기록합니다. 짧은 질문 안에 모드 이름이 있으면 시작합니다(`ultrawork로 해줄래?`). 모드에 대한 질문(`What is ultrawork?`)은 시작하지 않습니다.
8. 에이전트가 주입된 태그를 읽고 `.agents/workflows/`에서 해당 워크플로우 파일을 로드합니다.

### 언어 섹션 컨벤션

`.agents/hooks/core/triggers.json`은 `keywords`, `patterns`, `informationalPatterns`에 대해 언어별 섹션 구조를 사용합니다.

| 섹션 | 동작 |
|---------|----------|
| `*` | 공통. 영어 콘텐츠(공용어)와 진정한 언어 무관 토큰(예: 워크플로우 이름 `"orchestrate"`)에 사용합니다. |
| `en` | 영어. 기능적으로 `*`와 동일합니다. |
| `ko`, `ja`, `zh`, `es`, `fr`, `de`, `pt`, `ru`, `nl`, `pl` | 언어별 표현. |

모든 섹션은 항상 로드됩니다. 사용자는 자신이 생각하는 언어로 프롬프트를 입력하며, `.agents/oma-config.yaml`의 `language` 설정은 응답 언어만 제어하기 때문입니다. 한 언어로 쓴 키워드는 그 언어의 문자가 들어 있는 프롬프트에만 일치할 수 있으므로, 모든 섹션을 합쳐도 관련 없는 프롬프트에서 발동하지 않습니다.

단어 경계는 키워드 자체에만 좌우되며 `language` 설정과는 무관합니다. ASCII 키워드는 전체 단어일 때만 일치하므로 "work"는 "network"와 일치하지 않고 "ulw"는 더 긴 식별자와 일치하지 않습니다. ASCII가 아닌 텍스트를 포함한 키워드는 CJK 조사가 단어에 바로 붙기 때문에 부분 문자열로 일치합니다("랄프로").

### Pattern 필드 (원시 정규식) {#pattern-field-raw-regex}

detector는 워크플로우 `patterns` 필드를 여전히 컴파일할 수 있습니다. `iu` 플래그의 원시 정규식이며, 키워드 목록으로 표현하기 어려운 멀티 토큰 의도에 씁니다. 배포된 `workflows` 표는 `patterns`를 선언하지 않습니다. 명시적 이름은 모두 `keywords`에도 있어야 합니다. 매칭된 키워드 문자열이 그 워크플로우의 `explicit` 목록에 있을 때만 명시적 호출로 세기 때문입니다.

```jsonc
{
  "workflows": {
    "orchestrate": {
      "persistent": true,
      "explicit": ["orchestrate", "オーケストレート", "orquestar"],
      "keywords": {
        "*": ["orchestrate"],
        "ja": ["オーケストレート"],
        "es": ["orquestar"]
      }
    }
  }
}
```

작성 규칙:
- 문자열은 그대로 컴파일됩니다. JSON용으로 한 번, 정규식용으로 한 번씩 백슬래시를 이스케이프해야 합니다 (`\\b`, `\\s+`).
- 자동 단어 경계 래핑이 없습니다. 패턴 작성자가 직접 `\b`를 처리해야 합니다.
- 잘못된 정규식은 런타임에 조용히 무시됩니다 (설정 편집 시점에 테스트 실패로 확인 가능).

### 정보성 패턴 필터링

`.agents/hooks/core/triggers.json`의 `informationalPatterns` 섹션은 명령이 아닌 질문을 나타내는 구문을 정의합니다. 잠재적 워크플로우 매치 주변 60자 윈도우에서 확인됩니다.

| 섹션 | 패턴 예시 |
|---------|----------------------|
| `*` (공통 영어) | "what is", "what are", "how to", "how does", "how do", "should we", "should i", "could we", "would you", "what if", "what about", "why build", "false positive", "trigger when", "auto-trigger" |
| `ko` | "뭐야", "무엇", "어떻게", "설명해", "알려줘", "트리거", "발동", "메타", "왜 만들", "어떻게 만들", "어떨까", "한다면", "할까요" |
| `ja` | "とは", "って何", "どうやって", "説明して" |
| `zh` | "是什么", "什么是", "怎么", "解释" |

입력이 명시적 모드 이름과 정보성 패턴 모두에 매칭되면, 정보성 패턴이 우선하고 워크플로우는 트리거되지 않습니다. 다음과 같은 프롬프트가 차단되는 이유입니다.
- `"what is orchestrate?"`: `*`의 `what is`가 `orchestrate` 키워드를 차단
- `"orchestrate 트리거 해주면 되나요?"`: `ko`의 `트리거`가 `orchestrate` 키워드를 차단

### 키워드 훅이 열지 않는 워크플로우

`oma-mode`, `orchestrate`, `ultrawork`, `work`, `ralph`를 제외한 모든 워크플로우는 슬래시 명령으로 시작합니다. 절차 파일은 `.agents/workflows/`에 그대로 있습니다. `excludedWorkflows`에는 `stack-set`, `schedule`, `convert`가 있어서, 나중에 키워드 은행을 추가해도 이 셋은 라우팅되지 않습니다. `/explain`은 "explain"이 일상 어휘라서 슬래시로만 시작합니다. 같은 파일의 skill 키워드 힌트는 별개이며 계속 skill 컨텍스트를 주입합니다.

---

## 지속 모드 메커니즘 {#persistent-mode-mechanics}

### 상태 파일

지속 워크플로우(oma-mode, orchestrate, ultrawork, work, ralph)는 명시적으로 호출되면 `.agents/state/`에 상태 파일을 생성합니다([지속 워크플로우](#persistent-workflows) 참조):

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── orchestrate-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
├── work-state-{sessionId}.json
└── ralph-state-{sessionId}.json
```

`{sessionId}`는 호스트 세션 ID이므로 동시에 실행되는 세션이 같은 파일을 공유하지 않습니다. 파일에는 워크플로우 이름, 세션 ID, 활성화 시각, 강화 횟수가 기록되며, `oma goal set` 이후에는 목표 계약도 함께 기록됩니다. 단계 진행 상황은 이 파일이 아니라 `session-ultrawork.md` 같은 메모리 파일에 남습니다.

### 강화

지속 워크플로우가 활성인 동안 `persistent-mode.ts` 훅이 모든 사용자 메시지에 `[OMA PERSISTENT MODE: {workflow-name}]`를 주입합니다. 이를 통해 대화 턴이 바뀌어도 워크플로우가 계속 실행됩니다.

### 목표 계약 (선택적 정지 게이트와 예산)

`oma goal set`은 활성 지속 워크플로우에 기계적으로 확인 가능한 완료 계약을 붙입니다.

- `--gate typecheck|test|lint`: Stop 훅은 **해당 package.json 스크립트가 통과할 때만** 세션 종료를 허용합니다(셸 없이 argv 배열로 실행하며, 자유 형식 명령은 설계상 거부합니다). 실패하면 출력 끝부분과 함께 차단하고, 실패와 타임아웃은 강화 한도에 반영되므로 빨간 게이트가 영원히 막을 수는 없습니다.
- `--budget-minutes <n>`: 활성화 시점부터의 wall-clock 예산입니다. 이를 넘기면 워크플로우를 비활성화하고 솔직하게 부분 완료로 멈추도록 허용하며, 세션 이벤트 기록에 남깁니다.

계약이 없으면 지속 모드는 위에서 설명한 대로 동작합니다. 계약은 선택 사항입니다. [CLI 명령 레퍼런스](../cli-interfaces/commands.md#goal-set)의 `goal set`을 참고하세요.

### 비활성화

지속 워크플로우를 비활성화하려면 사용자가 "workflow done"(또는 설정 언어의 동등 표현)이라고 말합니다. 그러면 다음이 일어납니다:
1. `.agents/state/`에서 상태 파일 삭제
2. 지속 모드 컨텍스트 주입 중지
3. 정상 동작으로 복귀

모든 스텝이 완료되고 마지막 게이트를 통과하면 자연스럽게 종료될 수도 있습니다. `goal set` 게이트가 설정되어 있으면 그 게이트를 통과할 때 워크플로우가 자동으로 비활성화됩니다.

---

## 일반적인 워크플로우 시퀀스

| 목표 | 시퀀스 |
|------|----------|
| 단일 도메인 기능 | 작업 설명 → 관련 스킬 → 구현 → 범위를 좁힌 검증 |
| 처음부터 끝까지 맡기는 목표 | `/oma-mode` → 경로 선택 → 종료 조건이 충족될 때까지 계속 → 보고 |
| 복잡한 멀티 도메인 프로젝트 | `/work` → PM 계획 → 승인된 범위 내 리뷰 → 에이전트 스폰 → QA 리뷰 → 이슈 수정 → 보고 |
| 확정된 계획 실행 | `/plan` → 태스크 분해 → `/orchestrate` → 의존성 해결 → 독립 태스크 스폰 → 태스크별 검증 → 보고 |
| 최대 품질 제공 | `/ultrawork` → PLAN (계획 + 리뷰 3회) → IMPL → VERIFY (리뷰 3회) → REFINE (리뷰 2회 + 리팩터 작업 3회) → SHIP (리뷰 4회) |
| 버그 조사 | `/debug` → 재현 → 근본 원인 → 최소 수정 → 회귀 테스트 → 유사 패턴 스캔 |
| 디자인에서 구현까지 | `/brainstorm` → 설계 문서 → `/plan` → 태스크 분해 → `/orchestrate` → 병렬 구현 → `/review` → `/scm` |
| 새 코드베이스 설정 | `/deepinit` → AGENTS.md + ARCHITECTURE.md + `docs/` |

---

## 관련 문서

- [병렬 실행](./parallel-execution.md): `oma agent spawn`, `oma agent parallel`, 모니터링
- [프로젝트 구조](./project-structure.md): 워크플로우 상태와 메모리 파일의 위치
- [`oma goal set`](../cli-interfaces/commands.md#goal-set): 지속 워크플로우의 정지 게이트와 예산
- [멀티 에이전트 프로젝트 가이드](../guide/multi-agent-project.md)
- [문제 해결](../guide/troubleshooting.md)
- [용어집](../getting-started/glossary.md)
