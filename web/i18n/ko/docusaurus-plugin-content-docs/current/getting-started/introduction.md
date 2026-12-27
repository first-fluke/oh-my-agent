---
title: 소개
description: oh-my-agent 종합 개요입니다. AI 코딩 어시스턴트를 스킬 패키지, 서브에이전트 정의, 점진적 스킬 로딩, 크로스 IDE 호환성을 갖춘 전문 엔지니어링 팀으로 만드는 멀티 에이전트 오케스트레이션 프레임워크입니다.
---

# 소개

oh-my-agent은 AI 기반 IDE 및 CLI 도구를 위한 멀티 에이전트 오케스트레이션 프레임워크입니다. 하나의 AI 어시스턴트에 모든 것을 맡기는 대신, 작업을 스킬 패키지와 표준 디스패치 역할로 라우팅합니다. 체크인된 서브에이전트 정의 파일이 역할마다 하나씩 구현, 리뷰, 기획, 디버깅, 문서화, 연구, 인프라 페르소나를 제공합니다. `research-explorer.md`는 표준 `explore` 역할에 매핑됩니다.

OMA는 호출하거나 해당 검사를 포함하는 워크플로우를 선택했을 때 기계적 검사를 제공합니다. `oma verify agent <agent-type>`는 선택한 에이전트 유형의 검사를 실행하고, `/oma-mode`는 완료 기준을 점검하는 [judge](./glossary.md#judge) 루프를 추가하며, 활성화된 벤더 Stop 훅([정지 게이트](./glossary.md#stop-gate))은 설정된 검사가 실행되는 동안 워크플로우를 유지할 수 있습니다. 스킬 로딩만으로 인수 기준이 생기지 않으며 일반 프롬프트가 모든 워크플로우 게이트를 자동으로 실행하지도 않습니다. 완료 여부는 워크플로우의 인수 기준과 생성된 파일로 판단하세요.

전체 시스템은 프로젝트 내부의 이식 가능한 `.agents/` 디렉토리에 존재합니다. Claude Code, Codex CLI, Antigravity CLI 또는 IDE, Cursor, OpenCode, 기타 지원 도구 사이를 전환해도 에이전트 설정이 코드와 함께 이동합니다.

처음이라면 [설정 선택](./choose-setup.md)부터 시작하세요. 현재 에이전트에서 태스크용 스킬 하나를 불러오거나, 훅과 워크플로우를 위해 런타임 스킬 프리셋을 고르거나, Claude Code 플러그인을 설치합니다. 임시 스킬 로딩은 지침과 지원 파일을 제공하며, CLI, 프로젝트 규칙, 외부 서비스 의존성은 그대로 명시됩니다. 런타임 설치는 [SSOT](./glossary.md#ssot)와 벤더 통합을 만듭니다.

첫 태스크와 실제로 확인한 검사는 [빠른 시작](./quick-start.md)을 사용하세요. `oma doctor`는 런타임 설치를 확인합니다. [중요한 기본값](./important-defaults.md)은 프로바이더와 설정을 설명합니다. 조율이 필요하고 참조하는 스킬이 설치되어 있을 때 `/work`로 넘어가세요.

---

## 멀티 에이전트 패러다임

기존 AI 코딩 어시스턴트는 하나의 프롬프트 컨텍스트에서 프론트엔드, 백엔드, 데이터베이스, 보안, 인프라를 처리하는 경우가 많습니다. 그러면 다음 문제가 생길 수 있습니다.

- **컨텍스트 희석**: 모든 도메인의 지식을 로딩하면 컨텍스트 윈도우가 낭비됩니다
- **소유권 불명확**: 크로스 도메인 태스크에서 각 부분의 경계가 분명하지 않음
- **수동 조율**: 여러 도메인에 걸친 복잡한 기능에는 호스트나 사용자가 선택한 인계가 필요함

OMA는 도메인을 스킬에 할당하고 작업을 에이전트에 라우팅합니다:

1. **각 스킬에는 주된 도메인이 있습니다.** 프론트엔드 스킬은 React/Next.js, shadcn/ui, TailwindCSS v4, FSD-lite 아키텍처를 다룹니다. 백엔드 스킬은 Repository-Service-Router 패턴, 파라미터화된 쿼리, JWT 인증을 다룹니다. 경계에서 도메인이 겹칠 수 있으므로 두 번째 스킬이나 조율 워크플로우가 필요한지는 태스크의 인수 기준으로 판단합니다.

2. **에이전트는 병렬로 실행할 수 있습니다.** 백엔드 에이전트가 API를 구축하는 동안 프론트엔드 에이전트는 별도 워크스페이스에서 작업할 수 있습니다. 오케스트레이터는 파일로 보존되는 실행 범위 파일과 실행 기록으로 조율합니다.

3. **품질 지침이 포함됩니다.** 스킬에는 도메인 체크리스트, 에러 플레이북, [차터](./glossary.md#charter) 규칙이 들어갑니다. 차터 사전 점검(Charter preflight)은 코드 작성 전에 범위를 좁히고, QA 리뷰는 선택한 워크플로우에 포함되거나 사용자가 요청할 때 실행됩니다.

---

## 현재 카탈로그: 스킬, 정의, 워크플로우

카탈로그는 혼동하기 쉬운 세 가지 대상을 분리합니다.

- [**스킬**](./glossary.md#skill)은 `.agents/skills/*/SKILL.md` 아래의 도메인 지식 패키지입니다. 자연어 의도에서 라우팅되고 리소스를 점진적으로 로드합니다.
- [**에이전트 정의**](./glossary.md#agent-definition)는 `.agents/agents/` 아래의 파일입니다. 벤더 네이티브 서브에이전트 페르소나를 제공하고 하나 이상의 스킬을 참조합니다.
- [**워크플로우**](./glossary.md#workflow)는 `.agents/skills/<name>/SKILL.md`(`metadata.oma-kind: workflow`) 아래의 프로세스 정의입니다. `oma-mode`, `work`, `ultrawork`는 [지속 워크플로우](./glossary.md#persistent-workflow)이고 나머지는 보고서까지 실행한 뒤 지속 모드를 유지하지 않습니다.

아래 섹션은 자세한 스킬 카탈로그를 유지합니다. 이름이나 설명이 달라질 때는 실제 `SKILL.md` 프론트매터를 기준으로 삼으세요.

체크인된 정의 파일은 역할마다 하나씩 런타임 역할을 담당합니다. `research-explorer.md`는 `explore`에 매핑되고, 나머지 정의 파일은 [에이전트](../core-concepts/agents.md)에 나열된 역할에 매핑됩니다.

### 아이디어, 아키텍처 및 기획

| 에이전트 | 역할 | 핵심 기능 |
|-------|------|-----------------|
| **oma-brainstorm** | 디자인 우선 아이디어 탐색 | 사용자 의도를 탐색하고, 트레이드오프 분석과 함께 2-3가지 접근 방식을 제안하며, 코드 작성 전에 설계 문서를 생성합니다. `/brainstorm` 워크플로우는 7단계로 진행됩니다: Context, Questions, Approaches, Design, Blind Review, Documentation (`docs/decisions/`), `/plan` 전환. |
| **oma-architecture** | 시스템 아키텍처 전문가 | 모듈/서비스/오너십 경계, 트레이드오프 분석, 이해관계자 종합. 방법론: 진단 라우팅, design-twice 비교, ATAM 방식 리스크 분석, CBAM 방식 우선순위화, ADR 방식 의사결정 기록. 기본적으로 비용을 고려합니다. |
| **oma-pm** | 프로덕트 매니저 | 요구사항을 의존성이 있는 우선순위 태스크로 분해합니다. API 컨트랙트를 정의합니다. `.agents/results/plan-{sessionId}.json`을 오케스트레이터 인계물로 출력하며, 태스크 보드는 오케스트레이터가 만들고 소유합니다. ISO 21500 개념, ISO 31000 리스크 프레이밍, ISO 38500 거버넌스를 지원합니다. |

### 구현

| 에이전트 | 역할 | 기술 스택 및 리소스 |
|-------|------|----------------------|
| **oma-frontend** | UI/UX 전문가 | React, Next.js, TypeScript, TailwindCSS v4, shadcn/ui, FSD-lite 아키텍처. 라이브러리: luxon (날짜), ahooks 또는 @mantine/hooks (훅), es-toolkit (유틸), Jotai/Zustand (클라이언트 상태), orval로 생성한 훅을 통한 TanStack Query (서버 상태), @tanstack/react-form + Zod (폼), better-auth (인증), nuqs (URL 상태). 리소스: `execution-protocol.md`, `tech-stack.md`, `tailwind-rules.md`, `snippets.md`, `angular-rules.md`, `error-playbook.md`, `checklist.md`. |
| **oma-backend** | API 및 서버 전문가 | 클린 아키텍처 (Router-Service-Repository-Models). 스택 불문이며, 프로젝트 매니페스트에서 Python/Node.js/Rust/Go/Java/Elixir/Ruby/.NET을 감지합니다. 인증에 JWT + Argon2id 사용. 기본 제공 프리셋: Python (SQLAlchemy 2 (async)를 Advanced Alchemy로 사용하는 Litestar, msgspec 모델, 내장 JWT 인증), Node.js (NestJS + Prisma, Vitest로 테스트), Rust (Axum + SQLx). 이전 FastAPI 프리셋으로 설치한 프로젝트는 FastAPI를 유지합니다. 리소스: `execution-protocol.md`, `orm-reference.md`, `checklist.md`, `error-playbook.md`, 그리고 스택 레퍼런스(`stack/`가 있으면 `stack/`, 없으면 일치하는 `variants/<language>/`). 언어별 `stack/` 레퍼런스 생성을 위한 `/stack-set` 지원. |
| **oma-mobile** | 크로스 플랫폼 모바일 | Flutter, Dart, Riverpod/Bloc 상태 관리, 인터셉터를 붙인 Dio로 API 호출, GoRouter 네비게이션. 클린 아키텍처: domain-data-presentation. Material Design 3 (Android) + iOS HIG. 60fps 목표. React Native, Swift 네이티브 iOS (iOS 17+에서 SwiftUI + `@Observable`, API 클라이언트용 Apple `swift-openapi-generator`, `App/Core/Features/Shared` 프로젝트 레이아웃), Kotlin 네이티브 Android (Jetpack Compose, Hilt, Ktor 기반으로 생성된 `*Api` 클라이언트)도 지원. 리소스: `execution-protocol.md`, `tech-stack.md`, `checklist.md`, `error-playbook.md`; 플랫폼별 `stack.yaml`, `tech-stack.md`, `snippets.md`(화면, 상태, 데이터 레이어, API 패턴)는 `variants/<platform>/`에 있습니다. 스킬은 `/stack-set`이 `stack/`을 생성했으면 `stack/`을 읽고, 그렇지 않으면 일치하는 variant를 읽습니다. |
| **oma-db** | 데이터베이스 아키텍처 | SQL, NoSQL, 벡터 데이터베이스 모델링. 스키마 설계 (기본 3NF), 정규화, 인덱싱, 트랜잭션, 용량 계획, 백업 전략. ISO 27001/27002/22301 인식 설계 지원. 리소스: `execution-protocol.md`, `document-templates.md`, `anti-patterns.md`, `vector-db.md`, `migration-playbook.md`, `query-tuning.md`, `iso-controls.md`, `checklist.md`, `error-playbook.md`, `examples.md`. |

### 디자인

| 에이전트 | 역할 | 핵심 기능 |
|-------|------|-----------------|
| **oma-design** | 비주얼 시스템 및 디자인 방향 | 비주얼 시스템, `DESIGN.md`, 리디자인 방향을 정의하거나 리뷰합니다: 타이포그래피, 레이아웃, 컬러, 모션, 인터랙션 결정. 프로젝트의 디자인 의도를 파악하고 작업마다 외부 디자인 스킬 하나를 로드합니다(제품 인터페이스에는 Interface Design, 비평·감사·다듬기에는 Impeccable, 그 밖의 웹 아트 디렉션에는 Taste). 문서만 다루는 태스크와 토큰 컨트랙트 태스크는 로컬에서 처리합니다. 기존 브랜드, 스택, CJK 폰트 커버리지를 유지하며 기본 접근성 목표는 WCAG AA입니다. 결과에 실질적인 영향을 주는 미해결 선택만 질문하고, 그런 선택이 열려 있을 때만 대안 방향을 제시합니다. 구현 코드는 작성하지 않고 `oma-frontend` 또는 `oma-mobile`에 인계합니다. 선택적 Stitch 및 getdesign 입력. 리소스: `execution-protocol.md`, `external-design-skills.md`, `product-interface-review.md`, `redesign-protocol.md`, `design-md-spec.md`, `design-tokens.md`, `data-grid.md`, `asset-strategy.md`, `getdesign-fetcher.md`, `stitch-integration.md`, `checklist.md`, `error-playbook.md`. |

### 인프라, DevOps 및 관측성

| 에이전트 | 역할 | 핵심 기능 |
|-------|------|-----------------|
| **oma-tf-infra** | Infrastructure-as-code | 멀티 클라우드 Terraform (AWS, GCP, Azure, Oracle Cloud). OIDC 우선 인증, 최소 권한 IAM, Policy-as-code (OPA/Sentinel), 비용 최적화. ISO/IEC 42001 AI 제어, ISO 22301 연속성, ISO/IEC/IEEE 42010 아키텍처 문서화 지원. 리소스: `multi-cloud-examples.md`, `cost-optimization.md`, `policy-testing-examples.md`, `iso-42001-infra.md`, `checklist.md`. |
| **oma-dev-workflow** | 모노레포 태스크 자동화 | mise task runner, CI/CD 파이프라인, 데이터베이스 마이그레이션, 릴리스 조율, git hooks, pre-commit 검증. 언어별 lint, format, typecheck 도구와 commitlint도 구성합니다. 리소스: `mise-basics.md`, `tooling-profiles.md`, `validation-pipeline.md`, `example-task-wiring.md`(마이그레이션, API 클라이언트 생성, i18n 빌드), `release-coordination.md`, `troubleshooting.md`. |
| **oma-observability** | 의도 기반 관측성 라우터 | MELT+P 시그널 커버리지(metrics/logs/traces/profiles/cost/audit/privacy), 전송 계층 튜닝(UDP/MTU, OTLP gRPC vs HTTP, Collector 토폴로지, 샘플링), W3C Trace Context 전파, SLO 관리와 burn-rate 알람, 인시던트 포렌식(6차원 국소화), 메타 관측성(자체 건강성, 클록 동기화, 카디널리티, 보관). 리소스는 각자의 트리거에 따라 로드되며, Fluentd, Fluent Bit, OTel Collector 중 무엇을 쓸지는 워크로드, 플러그인, 운영 요구사항에 따라 선택합니다. |

### 품질 및 디버깅

| 에이전트 | 역할 | 핵심 기능 |
|-------|------|-----------------|
| **oma-qa** | 품질 보증 | 보안 감사 (OWASP Top 10), 성능 분석, 접근성 (WCAG 2.2 AA), 코드 품질 리뷰. 심각도: CRITICAL/HIGH/MEDIUM/LOW(파일:라인 및 수정 코드 포함). ISO/IEC 25010 품질 특성 및 ISO/IEC 29119 테스트 정렬 지원. 스캐너 기반 스캔과 침투 테스트는 `oma-security`가 담당합니다. 리소스: `execution-protocol.md`, `iso-quality.md`, `checklist.md`, `error-playbook.md`. |
| **oma-debug** | 버그 진단 및 수정 | 재현 우선 방법론. 근본 원인 분석, 최소 수정, 필수 회귀 테스트, 유사 패턴 스캔. 심볼 추적에 코드 인텔리전스 MCP 도구(`oma-code`, Serena 또는 Gortex) 사용. 리소스: `execution-protocol.md`, `bug-report-template.md`, `error-playbook.md`. |
| **oma-refactor** | 동작을 보존하는 리팩터링 | 특성화 테스트 안전망으로 게이팅하는 안전한 점진적 구조 개선. 핫스팟 타기팅(복잡도 × 변경 빈도), 코드 스멜과 SATD 선별, 실패 시 미카도 방식 되돌리기, 상태 변경에는 expand-contract, 리팩터링만 하는 작은 단계(동작 변경을 섞지 않음). 엔진 우선 변환(IDE rename, jscodeshift/ast-grep)과 설치된 `lizard` / `radon` 기반 지표를 씁니다. 성공 기준은 가독성이며 지표는 대리 지표일 뿐입니다. |

### 현지화, 조율 및 Git

| 에이전트 | 역할 | 핵심 기능 |
|-------|------|-----------------|
| **oma-translation** | 컨텍스트 인식 번역 | 번역 방법은 보호 구문과 의미를 읽고, 레지스터를 선택하고, 대상 언어로 재구성하고, 필요한 경우 저자 문체를 보존하는 네 단계입니다. 대상 언어별 프로파일(`resources/lang/{code}.md`)에 레지스터와 타이포그래피 규칙이 들어 있습니다. 리소스: `translation-rubric.md`, `anti-ai-patterns.md`, `style-skills.md`, `lang/{ko,ja,zh,en}.md`. |
| **oma-orchestration** | 자동화된 멀티 에이전트 조율자 | CLI 서브에이전트를 병렬 스폰하고, 파일로 보존되는 세션·태스크 보드·진행·결과 파일을 통해 조율하며, 검증 루프를 모니터링합니다. 한도: 동시에 에이전트 3개, 태스크당 시도 3회(원래 시도, 재시도, 탐색 가설을 모두 합한 횟수), 변경당 리뷰 2라운드. 태스크별 스킬 레퍼런스를 선택해 코디네이터 메모로 기록합니다. 에이전트 간 리뷰 루프와 선택적 세션 증거 포함. 리소스: `subagent-prompt-template.md`. |
| **oma-scm** | 형상관리(SCM) + Git | 브랜치 전략, 머지/리베이스/충돌 해결, 워크트리, 베이스라인, 릴리스 상태 추적을 다룹니다. 안전한 스테이징과 Conventional Commit 메시지를 안내하며 co-author trailer는 활성화된 `scm.co_author` 설정에서 가져옵니다. |

### 검색, 회고 및 문서 처리

| 에이전트 | 역할 | 핵심 기능 |
|-------|------|-----------------|
| **oma-search** | 외부 소스 검색 라우터 | 요청마다 주 경로 하나를 선택합니다: `docs`(Context7, 필요하면 공식 사이트 탐색), `web`(설정된 `native`, `brave`, `exa` 프로바이더), `code`(`gh`/`glab`를 통한 `oma search code`), `fetch`(이미 알고 있는 URL). 경로, 실제 프로바이더, 콘텐츠를 읽었는지 여부, 뒷받침하는 증거, 한계와 함께 소스를 반환하며 숫자 신뢰도 점수는 매기지 않습니다. 다른 경로는 증거 공백을 메워야 할 때만 추가하고, 명시적으로 지정한 프로바이더가 실패하면 조용히 대체하지 않고 보고합니다. 플래그: `--docs`, `--code`, `--web`, `--strict`, `--wide`, `--gitlab`. 로컬 코드 탐색은 설정된 코드 도구를 사용합니다. |
| **oma-recap** | 크로스 도구 작업 회고 | Grok, Claude, Codex, Qwen, Cursor, Antigravity의 대화 이력을 분석합니다. 자연어 날짜/범위 입력을 해석하고, 작업 내용별로 그룹화하며(3일 이상의 범위는 프로젝트별), 테마를 추출하고, 일/기간 요약을 렌더링하며 CLI가 요청 범위를 30일로 제한한 경우 이를 기록합니다. |
| **oma-hwp** | HWP·Office → Markdown | `bunx kordoc@latest`를 통한 HWP/HWPX/HWPML, DOCX, XLSX, PPTX 문서 변환. 헤딩, 표(중첩 포함), 각주, 하이퍼링크, 이미지 보존. 표는 GFM 파이프 표로 출력. 읽기 전용. |
| **oma-pdf** | PDF → Markdown | `uvx opendataloader-pdf`를 통한 PDF 문서 변환. 헤딩, 표, 목록, 이미지 보존; 한국어·영어 스캔은 `kordoc`, 다른 문자는 OCR 하이브리드 모드; Java 11 이상 필요. |

### 학술 및 연구 글쓰기

| 에이전트 | 역할 | 핵심 기능 |
|-------|------|-----------------|
| **oma-academic-writing** | 출판 수준 학술 산문 | 에세이, 보고서, 초록, 요약문, 결론, 문헌 검토를 작성하고 수정하고 감사합니다. 문장 구조 지침(리듬, 도입부, 문단 응집성), 동사 지침(`academic-verb-guide.md`: 정확한 의미와 근거의 강도), 근거에 맞춘 헤징, 안티 AI 산문 감사를 적용합니다. 판단에 앞서 제공된 루브릭 제약을 인용하며, 주장-근거 맵과 역방향 아웃라이닝을 사용합니다. 모드: `draft` / `revise` / `review`. |
| **oma-scholar** | 연구 논문 사이드카 도우미 | Knows `.knows.yaml` 사이드카 스펙(v0.9.0 / `paper@1`)으로 학술 논문을 검색하고, 생성하고, 검증하고, 리뷰하고, 비교합니다. 주장·근거·관계에 토큰 효율적으로 접근합니다(주장만 볼 때 약 700토큰, 전체 PDF는 약 10K). knows.academy를 대상으로 `oma scholar search/resolve/get/lint`를 제공하며, knows.academy와 OpenAlex를 함께 검색하고 OpenAlex에 없으면 Semantic Scholar를 씁니다. 날조 방지 원칙에 따라 모르는 필드는 추측하지 않고 생략합니다. |

### 보안

| 에이전트 | 역할 | 핵심 기능 |
|-------|------|-----------------|
| **oma-security** | 보안 스캔 및 검증 | 애플리케이션 소스, 에이전트 스킬, MCP 컴포넌트를 스캔하고, 발견 사항을 검증하며 스캔 게이트를 구성합니다. 기본적으로 애플리케이션 소스나 diff는 에이전트가 직접 읽고(Cloudflare `security-audit`, Deepsec이나 Cisco AI Deep SAST는 사용자가 이름을 말하거나 비용에 동의하면 씁니다), 에이전트 스킬 패키지는 Cisco Skill Scanner, MCP 컴포넌트는 Cisco MCP Scanner로 검사합니다. 런타임 침투 테스트에는 기본 엔진이 없습니다. 범위가 지정된 웹 테스트 배포의 침투 테스트는 ARTEX를 명시적으로 요청한 경우에만, 사용자가 제공하고 검토한 ARTEX 플랫폼에서 실행합니다. 폭넓은 품질 리뷰에는 `oma-qa`를, 수정에는 도메인 스킬을 사용하세요. |

### 문서화 및 메타 도구

| 에이전트 | 역할 | 핵심 기능 |
|-------|------|-----------------|
| **oma-docs** | 문서 드리프트 탐지기 | `verify` 모드는 `docs/**/*.md`에서 깨진 참조(파일 경로, 스크립트)를 결정론적으로 검사하고 0 또는 1로 종료합니다. `sync` 모드는 git diff를 후보 문서와 연결해 호스트 LLM이 적용할 패치 제안을 문서별 확인과 함께 작성합니다(절대 자동 적용하지 않습니다). URL 검사는 `lychee`에 위임하고, CLI는 구조화된 JSON을 내보내며, 종합은 전부 호스트 LLM이 합니다(벤더 SDK를 호출하지 않습니다). `.agents/`는 절대 수정하지 않습니다. |
| **oma-skill-creation** | 스킬 작성 전문가 | OMA 스킬을 만들고, 갱신하고, 감사합니다. 모델이 스스로 알 수 없는 것만 실제 명령과 파일이 있는 절차 하나로 쓰고, 일을 넘겨받는 인접 스킬을 밝힙니다. `oma skill lint`와 `oma skill audit`으로 깨진 참조와 설명 충돌을 잡습니다(TF-IDF 코사인 60% 이상 경고, 75% 이상 실패). 긴 변형 설명은 `resources/`로 밀어냅니다. |
| **oma-explanation** | 변경 및 주제 설명기 | diff, PR, 브랜치, 커밋 범위를 Background, Intuition, Code, Quiz 섹션이 있는 오프라인 HTML 설명서로 변환하거나, 주제를 한 페이지짜리 시각 자료로 설명합니다. 모델이 초안을 작성하면 `oma explain render`가 `.agents/results/explain/` 아래에 페이지를 기록하고, `oma explain validate`가 이를 검사하며, `oma explain render --open`이 페이지를 엽니다. |

### 시장 조사

| 에이전트 | 역할 | 핵심 기능 |
|-------|------|-----------------|
| **oma-market** | 커뮤니티 신호 인텔리전스 | 업스트림 `last30days` 엔진(실제 추천 수와 댓글이 포함된 Reddit, X, YouTube 자막, TikTok, HN, Polymarket, GitHub, arXiv, Techmeme, Bluesky, 웹 등)을 `oma market run`으로 실행합니다. 엔진은 skills CLI 설치본(`oma market update`)이며, oma는 모든 실행을 `detect-trap`으로 게이팅하고, 의도를 분류하며(pain / trend / competitor / discovery), SWOT / Porter's 5F / PESTEL 섹션을 덧붙입니다. LAW를 준수하는 브리프 하나를 `.agents/results/market/{slug}-{YYYYMMDD}.md`에 내보냅니다. |

### 미디어 및 콘텐츠 생성

| 에이전트 | 역할 | 핵심 기능 |
|-------|------|-----------------|
| **oma-image** | 멀티 벤더 이미지 라우터 | 처음 준비된 벤더를 쓰거나 모든 벤더를 비교합니다. Codex(ChatGPT OAuth, CLI 우선), Antigravity(`agy` CLI와 Gemini Code Assist), Pollinations(API 키, 이미지 비용은 pollen 잔액에서 차감)를 지원합니다. 제공된 세부 정보와 합리적인 기본값으로 브리프를 확정하고 결과에 실질적인 영향을 주는 누락된 선택만 질문하며, 참조 이미지를 Codex는 최대 5개, Antigravity는 최대 3개까지 받고, 비용 가드레일(0.20달러 이상이면 확인)과 재현용 `manifest.json`을 제공합니다. 설정은 `.agents/oma-config.yaml`의 `image:` 아래에 있습니다. CLI는 `oma image generate`, `oma image edit`(Codex 또는 Antigravity로 그림의 한 부분 고치기), `oma image doctor`, `oma image vendor list`입니다. |
| **oma-slide** | 애니메이션이 풍부한 HTML 덱 생성기 | 1920×1080 고정 스테이지에서 "AI slop"을 피한 개성 있는 발표 덱을 작성한 뒤, 지오메트리를 결정론적으로 검증하고 단일 파일 HTML로 묶고 `oma slide` CLI로 PDF/PNG/PPTX로 내보냅니다. 스타일 프리셋과 과감한 템플릿, 한국어·일본어·중국어 언어별 폰트, 눈에 보이는 포커스 필수, 최대 3회 자동 수정 검증 루프를 제공합니다. 이미지는 `oma-image`에 위임하며, Canva MCP 내보내기와 가져오기를 선택적으로 지원합니다. CLI는 `oma slide create`, `oma slide style get`, `oma slide asset fetch-video`, `oma slide validate`, `oma slide bundle`, `oma slide export pdf|png|pptx`입니다. |
| **oma-video** | 숏폼·설명·데모 라우터 | `oma video` CLI로 숏폼·릴스(9:16), 설명 영상(16:9), 사람이 녹화하는 데모(16:9)를 만듭니다. 결정론적 에셋 버스(`script.json` → `timing.json` → `render-spec.json`)가 관리되는 HyperFrames 컴포지터로 이어지며, 에셋 프로바이더는 로컬 폴백을 사용할 수 있지만 컴포지션·도구 체인·렌더 오류는 실행을 실패시킵니다. 스톡 비주얼은 `--visual stock`으로 사용하며, 슬라이드 비주얼에는 기존 덱을 가리키는 `visual.ref`가 필요합니다. 데모는 `--polish`가 있어야 마스킹된 전달 가능한 영상이 만들어지며, 없으면 출력은 원본 캡처입니다. 사람의 캡처 과정에서 자격 증명을 자동화하지 않습니다. 설정은 `.agents/oma-config.yaml`의 `video:` 아래에 있습니다. |
| **oma-voice** | 로컬 우선 TTS와 STT | 음성 파일과 전사는 `oma voice`로 로컬 Voicebox나 VoiceStudio를, 말로 알리는 알림은 Voicebox MCP를 사용하며, 클라우드 호출이나 호출당 비용이 없습니다. TTS 기본 출력은 WAV이고 로컬에서 MP3로 변환할 수 있습니다. 긴 TTS 텍스트(50,000자까지)는 Voicebox가 나누고 STT 입력은 30분으로 제한되며, 음성 파일과 전사는 매니페스트를 기록합니다. |

---

## 점진적 공개 모델

oh-my-agent은 컨텍스트 윈도우 소진을 방지하기 위해 2계층 스킬 아키텍처를 사용합니다:

**Layer 1: SKILL.md (스킬이 라우팅될 때 로딩됨)**
에이전트의 정체성, 라우팅 조건, 핵심 규칙, "언제 사용할지 / 언제 사용하지 말아야 할지" 가이드가 포함됩니다. 에이전트가 작업 중이 아닐 때 로딩되는 것은 이것뿐입니다.

**Layer 2: resources/ (필요 시 로딩)**
실행 프로토콜, 기술 스택 레퍼런스, 코드 스니펫, 에러 플레이북, 체크리스트, 예제가 포함됩니다. 에이전트가 태스크를 수행할 때만 로딩되며, 그때도 특정 태스크 유형에 해당하는 리소스만 로딩됩니다(읽는 시점은 `context-loading.md`에 정해져 있습니다).

이 구조로 절약되는 컨텍스트 양은 스킬과 태스크에 따라 달라지므로, 수치를 가정하지 말고 측정하세요. 측정 스크립트와 그 추정치가 무엇을 포함하는지는 [토큰 절약 계산](../core-concepts/skills.md#token-savings-math)을 참고하세요.

---

## .agents/: 단일 진실 원천(SSOT)

oh-my-agent에 필요한 모든 것은 `.agents/` 디렉토리에 있습니다:

```text
.agents/
├── oma-config.yaml   # Shared preferences and provider/model settings
├── mcp.json          # MCP server configuration
├── skills/           # Skill and workflow directories + _shared resources
│   ├── _shared/      # Core resources used by all agents
│   ├── oma-{skill}/  # Per-skill SKILL.md + resources/variants
│   └── {workflow}/   # Workflow SKILL.md (metadata.oma-kind: workflow)
├── agents/           # Subagent definitions
├── hooks/            # Hook sources, including core/triggers.json
├── rules/            # Project rules projected into vendor files
├── results/          # Plans (plan-{sessionId}.json) and agent results
└── state/            # Active workflow state files
```

`.claude/` 디렉토리는 IDE 통합 레이어로만 존재합니다. `.agents/`를 가리키는 심볼릭 링크와 키워드 감지용 훅, HUD 상태바가 포함됩니다. 오케스트레이션 중 런타임 조율 상태는 `.agents/state/memories/`에 보관하며, 오래된 프로젝트에서는 레거시 `.serena/memories/`로 폴백합니다.

이 아키텍처 덕분에 에이전트 설정은 다음 성질을 갖습니다:
- **이식 가능**: 재설정 없이 IDE를 전환할 수 있습니다
- **버전 관리 가능**: `.agents/`를 코드와 함께 커밋합니다
- **공유 가능**: 팀원이 동일한 에이전트 설정을 그대로 받습니다

---

## 지원 IDE 및 CLI 도구

oh-my-agent은 선택한 AI IDE와 CLI의 네이티브 스킬·프롬프트 로딩 또는 생성된 통합 파일을 통해 작동합니다:

| 도구 | 통합 방식 | 병렬 에이전트 |
|------|-------------------|----------------|
| **Claude Code** | 네이티브 스킬 + Agent 도구 | Agent 도구를 통한 완전한 병렬 처리 |
| **Antigravity CLI/IDE** | 스킬 자동 로딩, `agy`용 MCP 설정 투영 | `oma agent spawn` |
| **Codex CLI** | 스킬 자동 로딩 | 모델 중재 병렬 요청 |
| **Cursor** | 스킬 자동 로딩, `.cursor/`의 규칙, 훅, 에이전트 | `Task` (`/agent-name`) + `oma agent spawn` |
| **OpenCode** | 스킬 + 인프로세스 플러그인 브릿지 + 생성된 서브에이전트 (`.opencode/agents/`) | `oma agent spawn --vendor opencode` |
| **Kimi Code CLI** | 스킬 자동 로딩, `~/.kimi-code/`의 훅, 프로젝트 범위 `oma-code` MCP | `oma agent spawn --vendor kimi` |

에이전트 스폰은 선택한 벤더와 활성 설정에 맞춰 조정됩니다. 같은 벤더 런타임은 네이티브 서브에이전트를 사용할 수 있고, 벤더가 다르면 `oma agent spawn`으로 폴백합니다. 디스패치 규칙은 [병렬 실행](../core-concepts/parallel-execution.md)을 참고하세요.

---

## 요청 처리 흐름

키워드 훅, 스킬 인젝터, Stop 훅은 훅 통합이 활성화된 호스트에서만 실행됩니다. 키워드 훅과 스킬 인젝터는 같은 프롬프트에 대해 차례로 실행되며, 각각 주입한 컨텍스트는 합쳐집니다.

```mermaid
flowchart TD
  P["User prompt"] --> SL{"Starts with a /command?"}
  SL -->|yes| WF["Workflow: .agents/skills/name/SKILL.md"]
  SL -->|no| KD["Keyword hook checks triggers.json"]
  KD -->|"explicit name of oma-mode, ultrawork, or work"| CTX["Inject OMA WORKFLOW context"]
  CTX --> WF
  KD -->|"then, unless a persistent workflow is active"| SI["Skill injector adds up to 3 skill hints"]
  SI --> HOST["Host picks skills by name, most hosts also by description"]
  WF --> SK["Skills: .agents/skills/*/SKILL.md"]
  HOST --> SK
  WF --> AG["Agents: native subagent or oma agent spawn"]
  AG --> GATE["Workflow gates: verify script, QA review, oma-mode judge"]
  GATE --> STOP["Stop hook keeps a persistent workflow open until done or 'workflow done'"]
```

출처: `.agents/hooks/core/keyword-detector.ts`(슬래시 명령 건너뛰기, 명시적 모드 이름 매칭), `.agents/hooks/core/skill-injector.ts`, `.agents/hooks/core/persistent-mode.ts`, 그리고 `.agents/skills/*/SKILL.md` 아래의 워크플로우 파일입니다. 모든 워크플로우에 모든 게이트가 있는 것은 아닙니다. `/work`는 검증 스크립트를, `/review`는 QA 리뷰를 실행하고, `/oma-mode`는 [judge](./glossary.md#judge)를 추가합니다.

---

## 스킬 라우팅 시스템

호스트는 설치된 스킬의 이름을 보고, 대부분은 설명도 함께 보고 스킬을 고릅니다. OMA의 라우팅 맵(`.agents/skills/_shared/core/skill-routing.md`)은 어떤 결과를 어떤 스킬이 담당하는지 정의합니다. 키워드만 보지 말고 요청된 결과와 그 의존성을 기준으로 라우팅하세요. 스킬을 선택했다고 해서 워크플로우가 시작되거나 위임이 승인되지는 않습니다.

| 요청된 결과 | 담당 스킬 |
|---|---|
| 애플리케이션 API, 서버 인증, 서비스·데이터 접근 로직 | oma-backend |
| 스키마, 마이그레이션 설계, 인덱싱, 쿼리 튜닝, 데이터베이스 운영 | oma-db |
| 웹 컴포넌트, 페이지, 폼, 클라이언트 상태 | oma-frontend |
| 모바일 화면, 위젯, 플랫폼 통합 | oma-mobile |
| 시스템 경계, 아키텍처 트레이드오프, ADR | oma-architecture |
| 잘못된 동작의 진단과 수정 | oma-debug |
| 정확성, 보안, 접근성, 성능 리뷰 | oma-qa |
| 비주얼 시스템, DESIGN.md, 리디자인 방향 | oma-design |
| 요청된 아이디어 탐색 또는 대안 탐색 | oma-brainstorm |
| 요구사항, 의존성, 인수 기준 | oma-pm |
| 요청된 병렬 전문가 실행 | oma-orchestration |
| Git 브랜치, 커밋, 머지, 저장소 이력 | oma-scm |

그 밖의 도메인은 호스트가 설치된 스킬 가운데에서 고릅니다. 여러 도메인에 걸친 작업에는 고정된 실행 순서가 없습니다. 정해지지 않은 아키텍처나 제품 결정을 먼저 해결하고, 공유 API 컨트랙트를 쓸 수 있게 되면 백엔드와 클라이언트 작업을 병렬로 진행할 수 있습니다.

---

## HUD 상태바

Claude Code에서 실행 시, oh-my-agent은 상태바에 지속적으로 `[OMA]` 표시기를 보여줍니다:
- 모델명 (예: Opus, Sonnet)
- 컨텍스트 사용량 색상 코딩 (초록 < 70%, 노랑 70-85%, 빨강 > 85%)
- 활성 워크플로우 상태 (지속 워크플로우 실행 중인 경우)

HUD는 `.agents/hooks/core/hud.ts`에서 Claude Code의 `statusLine` 훅 기능을 사용합니다.

### Command Code

Command Code에는 자유 형식의 `statusLine` 명령이 없습니다. 입력창 아래 줄은 `~/.commandcode/settings.json`의 구조화된 `statusline` 객체이며 `/statusline`으로 설정합니다. OMA는 Command Code를 설치하거나 링크할 때 사용자만의 `statusline`이 아직 없는 경우에만 기본 레이아웃을 **한 번** 넣습니다. OMA HUD에 해당하는 내장 항목(모델, 컨텍스트 사용량, Git 브랜치, 그리고 백그라운드 작업·권한 모드·IDE·풀 리퀘스트·taste·단축키 힌트 배지)과 오른쪽에 고정된 단계 모델 및 `legacy-mods` 그룹을 켭니다. 이미 있는 `statusline`은 덮어쓰지 않고 다른 설정 키도 그대로 둡니다. `oma uninstall`은 이 키가 OMA가 넣은 초기값과 완전히 같을 때만 지우며, 사용자가 직접 설정했거나 `/statusline`으로 바꾼 내용은 건드리지 않습니다.

내장 항목으로 보여 줄 수 없는 정보(세션 비용, 5시간/7일 사용량 한도, 추가·삭제 줄 수, 서브에이전트 및 대기열 상태, 실행 중인 OMA 워크플로우, 토큰 수, `[OMA]` 표시)는 `cmd.ui.setStatus`를 쓰는 Command Code 모드 세그먼트가 필요합니다. OMA는 아직 이 세그먼트를 포함하지 않습니다. 비용과 사용량 한도가 담긴 벤더 상태 줄 페이로드가 모드에 전달되지 않고, `oh-my-agent-commandcode` 모드도 `cmd mods add`로 따로 설치해야 하기 때문입니다. 초기에 넣어 둔 `legacy-mods` 그룹이 켜져 있으므로 나중에 모드 세그먼트가 생기면 설정을 바꾸지 않아도 그대로 표시됩니다.

---

## 자동 감지

슬래시 명령은 워크플로우를 시작합니다. 평범한 요청의 경우 oh-my-agent의 훅 시스템이 `.agents/hooks/core/triggers.json`의 키워드 테이블과 입력을 대조하며, 이 테이블은 `oma` 바이너리에 인라인되어 모든 벤더가 공유합니다. 한국어, 영어, 일본어, 중국어, 스페인어, 프랑스어, 독일어, 포르투갈어, 러시아어, 네덜란드어, 폴란드어를 다룹니다.

- **스킬 힌트** (예: "보안 감사 실행해줘") → 스킬 인젝터가 일치하는 스킬을 최대 3개까지 알려 줌. 이 안내는 권고 사항이며 워크플로우를 시작하지 않음
- **지속 워크플로우** (`oma-mode`, `work`, `ultrawork`) → 프롬프트가 워크플로우의 명시적 이름을 쓸 때만 평문에서 시작 (예: `ultrawork: add rate limiting`)
- **그 밖의 모든 워크플로우** → 해당 `/command`로만 시작
- **정보 요청 입력** (예: "ultrawork가 뭐야?") → 필터링, 워크플로우를 트리거하지 않음
- **명시적 `/command`** → 중복 방지를 위해 훅이 감지 건너뜀
- **활성 지속 워크플로우**는 "workflow done"이라고 말할 때까지, 에이전트가 일찍 멈추려 하면 다시 작업으로 돌려보냄

모든 훅 이벤트는 `oma hook run` 표준 ABI로 전달됩니다. 벤더가 `oma-hook.sh --vendor <v> --event <nativeEvent>`를 호출하면 인프로세스 핸들러 체인으로 라우팅되고, 벤더별 형식의 출력을 stdout으로 내보냅니다(항상 exit 0, fail-open).

---

## 크로스 벤더 지원

oh-my-agent은 Claude Code에 한정되지 않습니다. 훅을 지원하는 벤더는 동일한 `oma hook run` ABI를 공유하고, 확장 벤더는 인프로세스 브리지를 사용합니다.

| 벤더 | 훅 전달 방식 | StatusLine |
|--------|--------------|------------|
| **Claude Code** | `oma-hook.sh --vendor claude --event UserPromptSubmit` / `PreToolUse` / `Stop` | `bun .agents/hooks/core/hud.ts` (직접 호출, 변경 없음) |
| **Codex CLI** | `oma-hook.sh --vendor codex --event UserPromptSubmit` / `PreToolUse` / `Stop` | 없음 |
| **Qwen Code** | `oma-hook.sh --vendor qwen --event UserPromptSubmit` / `PreToolUse` / `Stop` | `ui.statusLine`을 통한 `bun` 경로 |
| **Cursor** | `oma-hook.sh --vendor cursor --event beforeSubmitPrompt` / `preToolUse` / `stop`. 새 터미널 프로그램(Grok Build 2)은 Grok과 같음 | 없음 |
| **Grok** | `oma-hook.sh --vendor grok --event UserPromptSubmit` / `PreToolUse` / `Stop` | 없음 |
| **Kiro** | `oma-hook.sh --vendor kiro --event userPromptSubmit` / `preToolUse` / `stop` | 없음 |
| **Kimi Code** | `oma-hook.sh --vendor kimi --event UserPromptSubmit` / `PreToolUse` / `Stop` (`~/.kimi-code/config.toml`의 글로벌 전용 TOML `[[hooks]]`) | 없음 |
| **Antigravity** | `.agents/hooks.json` → `oma hook script --vendor antigravity` (`PreInvocation` / `PreToolUse` / `PostToolUse` / `Stop`) | `statusLine` → `~/.gemini/antigravity-cli/settings.json` |
| **CommandCode** | `oma-hook.sh --vendor commandcode --event SessionStart` / `PostToolUse` / `Stop` | 구조화된 `statusline` 초기 설정 → `~/.commandcode/settings.json` (내장 항목, 자유 명령 없음) |
| **OpenCode** | 인프로세스 브릿지(`installOpencodePlugin`) → `oma hook run --raw` | 없음 |
| **pi** | 인프로세스 브릿지(`installPiExtension`) → `oma hook run --raw` | 없음 |

`.agents/` 디렉토리는 소스 오브 트루스입니다. 설치 과정은 선택한 벤더에 스킬, 워크플로우, 훅, 에이전트 정의를 연결하거나 투영하며, 벤더마다 지원 범위가 다릅니다. 같은 벤더의 네이티브 서브에이전트와 CLI로 스폰한 크로스 벤더 에이전트 모두 이 소스를 읽습니다.

---

## 다음 단계

- **[설치](./installation.md)**: 세 가지 설치 방법, 프리셋, CLI 설정, 검증
- **[에이전트](/docs/core-concepts/agents)**: 스킬, 디스패치 역할, 승인과 명확화 정책 심층 분석
- **[스킬](/docs/core-concepts/skills)**: 2계층 아키텍처 설명
- **[워크플로우](/docs/core-concepts/workflows)**: 트리거와 단계가 포함된 전체 워크플로우
- **[사용 가이드](/docs/guide/usage)**: 단일 태스크부터 전체 오케스트레이션까지 실제 예제
