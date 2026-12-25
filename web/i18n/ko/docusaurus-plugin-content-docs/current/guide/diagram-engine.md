---
title: "가이드: 다이어그램 엔진(archify와 stack-diagram)"
sidebar_label: 다이어그램
description: "oh-my-agent가 구조 다이어그램은 upstream tt-a1i/archify 스킬로(Mermaid가 텍스트 SSOT이자 폴백), 기술 스택 포스터는 Caru-ini/stack-diagram으로 보내는 방식을 설명합니다. 둘 다 스킬 라우팅만으로 동작하며 전용 oma 명령도, 설정 키도 없습니다."
---

# 다이어그램 엔진 {#diagram-engine}

`/architecture`(ADR, 권장 사항, 검토)와 `/explain`(선택적 archify 사이드카)은 대화형 다이어그램을 만들 수 있습니다. `/architecture` 산출물에는 Markdown으로 된 **Mermaid** 블록이 항상 들어가며, 이 블록이 오래 남고 git diff로 비교할 수 있는 텍스트 SSOT입니다. `/explain`은 기본적으로 인라인 SVG 다이어그램을 그립니다.

대화형 HTML 다이어그램이 필요하면 oh-my-agent는 두 upstream 에이전트 스킬로 보냅니다. `oma-slide`(`ppt-master`)와 `oma-explanation`(`Understand-Anything`)이 쓰는 것과 같은 스킬 라우팅 방식이며, **`oma diagram` 명령도, `diagram:` 설정 키도 없습니다**.

- **구조 route: [archify](https://github.com/tt-a1i/archify)**(Apache-2.0, Node ≥ 18, 런타임 의존성 없음): 타입이 있는 JSON IR을 대화형 검증 HTML 다이어그램으로 바꿉니다(다크/라이트 테마, 이동·확대/축소, 검색, 관계 추적, PNG/SVG/WebM 내보내기).
- **stack route: [stack-diagram](https://github.com/Caru-ini/stack-diagram)**(MIT, Python 3.9 이상, 로고용 네트워크 접근): 벤더 제품으로 이루어진 스택이나 인프라 토폴로지를 공식 벤더 로고가 들어간 HTML 포스터로 바꿉니다.

Mermaid는 사라지지 않습니다. Markdown 산출물 안에 남는 텍스트 SSOT입니다. 두 upstream 스킬이 만드는 HTML은 그 옆에 놓이는 파생 파일이며, 링크만 하고 삽입하지 않습니다.

---

<a id="always-the-latest-archify--nothing-to-install"></a>
## upstream 스킬 불러오기 {#load-the-upstream-skills}

따로 설치할 것은 없습니다. 에이전트는 사용 중인 런타임에 설치된 사본을 쓰고, `archify`는 `ARCHIFY_HOME`의 폴더도 확인합니다. 없으면 그 작업을 위해 [OMA가 검토한 버전](../core-concepts/skills.md#skills-from-other-repositories)을 불러옵니다. 해당 폴더(`$SKILL_DIR`)의 `SKILL.md`를 읽고 upstream 스크립트를 거기서 실행합니다.

skills CLI가 보안 감사를 이유로 `archify`를 거부하면, 사용자가 `archify`를 직접 언급한 경우에만 에이전트가 물어봅니다. 그 밖에는 Mermaid 다이어그램을 받게 됩니다.

---

## route 선택 {#route-selection}

공유 프로토콜은 `.agents/skills/_shared/conditional/diagram-engine.md`에 있습니다.

| 신호(가장 먼저 일치하는 것을 적용) | route |
|---|---|
| 프롬프트가 `archify`를 언급 | 구조(`archify`) |
| 프롬프트가 Mermaid만 요청 | 구조(Mermaid만) |
| 프롬프트가 `stack-diagram`을 언급하거나 벤더 로고를 요청 | stack |
| 노드 대부분이 벤더 제품이나 서비스(AWS, Vercel, Postgres, Hono 등)이고 스택, 인프라, 배포 토폴로지를 원함 | stack |
| 경계, 호출 순서, 데이터 흐름, 수명 주기 또는 모든 ADR 구조 | 구조(해석할 수 있으면 `archify`, 아니면 Mermaid) |

---

## 구조 route(`archify` ↔ Mermaid) {#structural-route-archify--mermaid}

결정이 구조를 바꿀 때 `/architecture`는 다음 순서를 따릅니다.

1. 먼저 Mermaid 블록을 작성합니다(항상).
2. 위에서 설명한 대로 `archify`를 불러옵니다. 사용할 수 없거나 Node.js ≥ 18이 없으면 Mermaid만 전달하고 이유를 보고합니다.
3. `$SKILL_DIR/SKILL.md`, 해당 스키마, 예시 하나를 읽은 뒤 Mermaid 토폴로지의 의미에 맞게 `<artifact-stem>.archify.json`을 작성합니다.
4. `ARCHIFY_UPDATE_CHECK_DISABLED=1`을 붙여 `$SKILL_DIR/bin/archify.mjs`로 `validate` → 수정 → `deliver`를 직접 실행합니다(스킬이 온라인으로 업데이트를 확인하지 않게 합니다).

```bash
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" validate architecture adr-auth.archify.json --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" deliver  architecture adr-auth.archify.json adr-auth.archify.html --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" visual-check adr-auth.archify.html --json   # optional; exit 2 = no Chrome
```

5. 수정 횟수는 제한됩니다. 사양이 통과하거나, archify의 수렴 규칙이 발동하거나, 수정 3회 / 10분(`/architecture`) 또는 2회 / 5분(`/explain`)에 이르거나, 같은 진단이 반복되면 멈춥니다. 통과만을 위해 의미 레이블을 삭제하지 않습니다.
6. Markdown 산출물 옆의 HTML을 링크합니다. HTML을 삽입하지 않습니다.

```mermaid
flowchart TD
  pick["Pick route in diagram-engine.md"] --> author["Author the Mermaid block"]
  author --> resolve{"archify skill resolves?"}
  resolve -->|no| mermaidOnly["Deliver Mermaid and report skip reason"]
  resolve -->|yes| spec["Author .archify.json from Mermaid using SKILL.md + schemas"]
  spec --> loop["validate and repair (bounded)"]
  loop -->|passes| deliver["deliver .archify.html"]
  loop -->|"bound or convergence reached"| keep["Keep Mermaid, leave .archify.json, report diagnostics"]
  deliver --> link["Link .archify.html from Markdown"]
```

### `/architecture` {#architecture}

경계, 의존성, 데이터 흐름 같은 구조적 결정에만 사용합니다. Markdown 산출물 옆의 `docs/decisions/` 또는 `.agents/results/architecture/`에 다음을 출력합니다.

```text
adr-notification-service.md            # Mermaid block + "Interactive:" link
adr-notification-service.archify.json  # frozen spec (kept even on failure)
adr-notification-service.archify.html  # delivered viewer
```

### `/explain` {#explain}

프롬프트에서 요청할 때만 쓰는 선택 사항입니다(`/explain 640 with archify`). 설명서 자체의 계약(자체 완결형 단일 파일, CSS 변수 테마)은 두 번째 완전한 HTML 문서를 삽입하는 것을 허용하지 않습니다. 그래서 에이전트는 `diagram-engine.md`에 따라 upstream `archify` 스킬을 해석하고, 설명서의 주요 `flow` 또는 `sequence` 다이어그램으로 `{date}-{slug}.archify.html`(과 `.archify.json`)을 만든 뒤(최대 2회 / 5분) 일반 상대 앵커로 연결합니다. 스킬이 없거나 사이드카가 실패해도 설명서 전달을 막지는 않습니다.

---

## 스택 포스터(`stack-diagram`) {#stack-posters-stack-diagram}

다이어그램이 기술 스택이나 인프라 토폴로지이고 노드가 벤더 제품(AWS, Vercel, Postgres 등)이며 로고를 요청하면 `/architecture`는 **stack route**를 탑니다.

- 불러오기: 위에서 설명한 대로입니다. 스킬을 불러오지 못하면 워크플로우는 구조 route로 폴백하고 그 사실을 알립니다.
- 출력: Markdown 산출물 옆의 `<artifact-stem>.stack.html`이며 Diagram 섹션 아래에 `Stack: …`으로 링크합니다. Mermaid 블록이 SSOT로 남습니다.
- HTML 전용입니다. upstream의 PNG와 draw.io 출력, 스크린샷 확인은 Playwright + Chromium이 필요하며, oma는 이를 설치하지도 실행하지도 않습니다.
- upstream 갤러리 업로드(`share.py`)는 사용자가 명시적으로 게시를 요청하지 않는 한 건너뜁니다.
- 상한: build 2회, 총 5분. `build.py`가 깨끗하게 끝나면 합격입니다.

프롬프트에 "archify"라고 쓰면 구조 route를, "stack-diagram" 또는 "로고 포함"이라고 쓰면 stack route를 강제합니다.

---

## 실패 상황 {#failure-modes}

| 상황 | 결과 |
|---|---|
| upstream 스킬을 해석할 수 없음(오프라인, `bunx` 없음, Node/Python 없음) | Mermaid(`/explain`에서는 본래 HTML)를 전달하고, 건너뛰거나 실패한 이유를 보고합니다 |
| `archify`의 `validate`가 수렴하지 않음 | Mermaid가 전달되는 다이어그램으로 남고, 마지막 `.archify.json`은 사람이 검토할 수 있도록 보존됩니다. 진단은 원문 그대로 보고합니다 |
| `visual-check`에 Chrome 없음 | 통과가 아니라 `skipped`로 보고합니다 |
| `stack-diagram`의 `build.py`가 2회 시도 또는 5분 안에 성공하지 못함 | Mermaid가 전달되는 다이어그램으로 남고, HTML 소스는 그 옆에 보존됩니다. 마지막 오류를 보고합니다 |

---

## 다음 단계 {#next-steps}

- [코드 설명서](./code-explainer.md): `/explain`, 선택적 archify 사이드카, `Understand-Anything` route
- [`/architecture` 워크플로우](../core-concepts/workflows.md#architecture): Mermaid 블록을 담는 ADR과 리뷰
- archify upstream: [tt-a1i/archify](https://github.com/tt-a1i/archify)
- stack-diagram upstream: [Caru-ini/stack-diagram](https://github.com/Caru-ini/stack-diagram)
