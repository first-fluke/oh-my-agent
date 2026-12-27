# oh-my-agent

**하루에 기여 400건 이상을 내세요.**

[![npm version](https://img.shields.io/npm/v/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![npm downloads](https://img.shields.io/npm/dm/oh-my-agent?color=cb3837&logo=npm)](https://www.npmjs.com/package/oh-my-agent) [![GitHub stars](https://img.shields.io/github/stars/first-fluke/oh-my-agent?style=flat&logo=github)](https://github.com/first-fluke/oh-my-agent) [![License](https://img.shields.io/badge/license-MITNC--1.0-blue)](https://github.com/first-fluke/oh-my-agent/blob/main/LICENSE) [![Last Updated](https://img.shields.io/github/last-commit/first-fluke/oh-my-agent?label=updated&logo=git)](https://github.com/first-fluke/oh-my-agent/commits/main)

[English](../README.md) | [中文](./README.zh.md) | [Português](./README.pt.md) | [日本語](./README.ja.md) | [Français](./README.fr.md) | [Español](./README.es.md) | [Nederlands](./README.nl.md) | [Polski](./README.pl.md) | [Русский](./README.ru.md) | [Deutsch](./README.de.md) | [Tiếng Việt](./README.vi.md) | [ภาษาไทย](./README.th.md)

<a id="install"></a>
## 설치

### 직접 설치하기

프로젝트 루트에서 다음을 실행하세요.

```bash
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.sh | bash
```

### AI 에이전트로 설치하기

코딩 에이전트에게 다음 요청을 전달하세요.

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

[에이전트용 설치 안내](./agent-install.md)에는 비대화형 설치와 확인 절차가 있습니다. 이 문서를 읽는 에이전트는 해당 안내에 따라 설치를 진행하세요.

그다음 에이전트를 열고 `/oma-mode build a TODO app with login`을 입력하세요.

oh-my-agent(`oma`)는 Claude Code, Codex CLI, Cursor와 다른 코딩 에이전트를 팀으로 바꿉니다. 플래너가 작업을 나누고, 엔지니어가 병렬로 만들고, 리뷰어가 결과를 확인하며, 디버거가 근본 원인을 고칩니다.

## 작업에 맞게 시작하기

태스크를 고르세요. 이미 쓰는 에이전트에 스킬 하나를 불러오거나, 팀 전체를 설치합니다.

| 할 일 | 시작 방법 | 첫 요청 |
|---|---|---|
| [AI가 작성한 코드 리뷰](../web/docs/tasks/review-ai-code.md) | `bunx skills use first-fluke/oh-my-agent@oma-qa` | "이 diff의 버그와 빠진 검사를 리뷰해 줘. 해당 줄을 인용해." |
| [어드민 화면 설계](../web/docs/tasks/design-admin-ui.md) | `bunx skills use first-fluke/oh-my-agent@oma-design` | "우리 어드민 페이지의 위계와 테이블 밀도를 검토해 줘." |
| [실패하는 테스트 수정](../web/docs/tasks/debug-failing-tests.md) | `bunx skills use first-fluke/oh-my-agent@oma-debug` | "이 테스트 실패를 재현하고 원인을 고친 뒤, 영향받는 검사를 실행해 줘." |
| 시스템 경계 검토 | `bunx skills use first-fluke/oh-my-agent@oma-architecture` | "API와 워커의 경계를 검토해 줘." |
| 팀 전체 실행 | [oma 설치](#install) | `/oma-mode add login to this app` |

에이전트 터미널에서 `skills use` 명령을 실행하세요. 스킬 하나를 불러옵니다. 워크플로우까지 포함한 팀 전체가 필요하면 [oma를 설치](#install)하세요. 다른 선택지는 [설정 선택](../web/docs/getting-started/choose-setup.md)에 있습니다.

[![Oh-My-Agent: A 6+1-Layer Harness Architecture](./assets/architecture/oh-my-agent-architecture.png)](./assets/architecture/oh-my-agent-architecture.svg)

설치한 뒤에는 `oma doctor`를 실행하세요. [처음 5분](#your-first-5-minutes)은 팀 워크플로우 전에 읽기 전용 태스크부터 시작합니다.

## 얻을 수 있는 것

**워크플로우**는 직접 입력하는(또는 그냥 말로 요청하는) 것입니다. 워크플로우는 전문가인 **역할**을 불러옵니다. **스킬**은 노하우입니다. 역할마다 자기 스킬을 갖고 있고, 나머지 스킬은 태스크에 필요할 때마다 에이전트가 불러옵니다.

| | 제공하는 것 | 써 보기 |
|---|---|---|
| **전문 역할** | PM, 아키텍트, 백엔드·프런트엔드·모바일·데이터베이스·인프라 엔지니어, QA 리뷰어, 디버거, 리팩터러, 문서 큐레이터, 리서처([팀 소개](#meet-the-team)) | `/oma-mode build a TODO app with login` |
| **워크플로우** | `/brainstorm`, `/plan`부터 `/review`, `/debug`, `/scm`까지의 슬래시 커맨드. persistent 모드는 평범한 요청에서 이름을 부르는 것으로도 시작됩니다 | "ultrawork: add rate limiting" |
| **스킬** | 태스크에 필요할 때만 불러오는 도메인 노하우: UI, API, 스키마, Terraform, CI, 보안, git, 관측성 | 저절로 불러옴. 예: "add a Terraform S3 bucket" |
| **직접 열어 볼 수 있는 파일** | 계획, 설계 문서, API 계약, ADR, 버그 노트, 에이전트별 결과, 보안 증거, HTML 설명서, 리캡 | `ls .agents/results` |
| **리서치와 콘텐츠** | 출처가 달린 검색, 시장 조사, 논문, 슬라이드 덱, MP4 영상, 이미지, 로컬 음성, PDF/HWP/Office를 Markdown으로 변환 | `/video`, `/convert` |
| **폴더 하나, 여러 런타임** | 이식 가능한 `.agents/` 디렉터리 하나를 각 런타임의 자체 설정 파일에 기록 | `oma link cursor` |

**[설치](#install)** · **[처음 5분](#your-first-5-minutes)** · **[팀](#meet-the-team)** · **[어떤 워크플로우?](#how-the-team-works-together)** · **[들어 있는 모든 것](#everything-in-the-box)** · **[지원 런타임](#works-with)** · **[FAQ](#faq)** · **[문서](https://firstfluke.com/oh-my-agent/)**

## 설치 상세

스크립트는 [bun](https://bun.sh)이 없으면 설치하고, `oma` 커맨드를 전역으로 설치한 뒤(`bun install --global oh-my-agent`, PATH에 이미 `oma`가 있으면 건너뜀) 대화형 설정을 시작합니다. hook(키워드 감지와 Stop 게이트) 및 여러 워크플로우는 전역 설치된 `oma` 커맨드를 호출합니다. hook은 `oma`를 찾지 못하면 경고 없이 아무 작업도 하지 않습니다. 스크립트를 쓰지 않는다면 `bun install --global oh-my-agent`로 직접 설치하세요(`npm install --global oh-my-agent`나 `brew install oh-my-agent`도 됩니다).

<details>
<summary>Windows, 또는 설치 스크립트 없이 설치하기</summary>

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/cli/install.ps1 | iex
```

```bash
# bun이 설치된 모든 OS: 같은 설정에 전역 `oma` 커맨드까지 설치
bun install --global oh-my-agent
oma
```

Windows에서는 설치 프로그램이 Antigravity, Hermes, Kimi를 숨기고, hook 래퍼는 bash 스크립트입니다. 기본 Aside 브라우저 MCP는 `bash`로 설치되므로, bash가 없다면 선택을 해제하세요.

</details>

응답 언어는 기존 설정을 유지하며, 설정이 없으면 시스템 언어를 자동으로 적용합니다. 설정 과정에서는 먼저 **설치 프리셋**을 묻고, 그 선택으로 채워진 값을 조정할 수 있게 합니다: 에이전트 런타임, 기능 프로바이더, 브라우저 MCP, 모델 프리셋, 스킬. **모든 워크플로우가 참조하는 스킬을 포함하려면 `All`을 고르세요.** 역할별 프리셋에는 다른 역할에 속한 스킬이 빠져 있습니다. 프로바이더의 사용 가능 여부와 실제 작업 검증은 별도로 확인합니다.

```bash
oma install --preset engineer --yes
oma install --preset researcher --yes
oma install --preset marketing --yes
```

| 프리셋 | 프로젝트가 이런 경우 | 스킬 | 브라우저 MCP | 코드 인텔리전스 |
|--------|----------------------|------|--------------|-----------------|
| **all** | 모든 프로젝트, 또는 모든 워크플로우가 바로 동작해야 하는 경우 | 레지스트리의 모든 스킬 | 기존 프롬프트(대화형은 Aside, `--yes`/CI는 없음) | `oma-code` |
| **engineer** | 구현, 리뷰, 디버깅, 인프라, 저장소 워크플로우를 하는 소프트웨어 저장소 | architecture, backend, brainstorm, db, debug, design, dev-workflow, docs, explanation, frontend, mobile, observability, orchestration, pm, qa, refactor, scm, search, security, tf-infra, unslop | 기존 프롬프트 | `oma-code` |
| **researcher** | 문헌, 시장, 문서 연구와 학술 작성 | academic-writing, explanation, hwp, market, pdf, scholar, scm, search, translation | 없음 | `oma-code` |
| **marketing** | 시장 조사, 시각 디자인, 콘텐츠 제작, 덱 | design, image, market, pm, scm, slide, translation, unslop, video, voice | Chrome DevTools | `oma-code` |

선택한 프리셋은 `.agents/oma-config.yaml`의 `preset:`에 저장되며 `oma update`가 다시 적용합니다. 다시 `--preset`을 넘기면 덮어쓸 수 있습니다(`oma update --preset <name>`, 브라우저만 바꾸려면 `oma update mcp --preset <name>`). 기존 스킬 전용 이름(`fullstack`, `frontend`, `research`, `content` 등)도 계속 사용할 수 있으며 스킬 축만 선택합니다. 자세한 내용은 아래 **스킬 프리셋** 표를 참고하세요. 대화형 설치에서는 채워진 스킬 목록을 계속 직접 조정할 수 있습니다. [프리셋 값](../web/docs/getting-started/installation.md#presets)과 [워크플로우 의존성](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset)을 확인하세요.

<details>
<summary>설치 프로그램이 기본으로 함께 하는 일</summary>

- **bun**을 설치합니다(필수). PDF, 슬라이드, 시장 조사 스킬에 필요한 **uv** 설치도 시도하고, **`oma-code`** 프로그램을 `~/.oma/tools/`로 내려받아 SHA-256으로 검증합니다. 이 중 하나가 실패해도 경고만 남기고 계속 진행합니다.
- 대화형 설정에서 **Aside** 브라우저 MCP를 미리 선택해 두며, 선택을 유지한 경우에만 `curl -fsSL https://releases.aside.com/install.sh | bash`로 설치합니다. 브라우저 MCP 단계에서 선택을 해제하거나, 나중에 `oma update mcp`로 바꿀 수 있습니다.
- 시맨틱 메모리로 **AgentMemory**를 사용합니다. 이때 `bun install -g @agentmemory/agentmemory`를 실행하고 로그인 서비스(launchd, systemd 사용자 유닛 또는 Windows 예약 작업)로 등록합니다. 건너뛰려면 프로바이더로 `none`을 고르거나 `OMA_NO_AGENTMEMORY=1`을 설정하세요.
- 홈 디렉터리의 Hermes 폴더에 스킬을 링크하기 전에는 먼저 묻습니다. `--global` 없이 `$HOME`에서 실행하면 확인을 요청합니다.
- 프로젝트 밖의 일부 파일은 묻지 않고 씁니다. `~/.claude.json`(프로젝트를 신뢰할 수 있는 Claude Code 워크스페이스로 표시), `~/.cursor/cli-config.json`(Cursor의 커밋 attribution 끄기), `~/.grok/config.toml`(텔레메트리), `~/.gemini/antigravity-cli/`(HUD)이며, 각 파일은 선택한 벤더에 대해서만 씁니다.
- 벤더 설정에 **텔레메트리 옵트아웃**을 씁니다. Claude에는 `DISABLE_TELEMETRY=1`을 넣고(이 값은 Claude Code Remote Control도 끕니다), Gemini, Qwen, Codex, Grok에서는 사용 통계를 끕니다. 벤더 기본값을 유지하려면 `telemetry: true`를 설정하세요.
- 설정이 없을 때 `memory.enableManagedAutoMemory: false`를 넣어 **Qwen Code 자동 메모리 저장**을 끕니다. 명시적인 `true` 또는 `false`와 다른 메모리 설정은 유지합니다.
- `.claude/settings.json`에 아직 설정하지 않은 Claude Code 설정을 추가합니다. `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180`과 함께 auto memory, adaptive thinking, 오류 보고, 내장 git 지침을 끄는 env 플래그가 포함됩니다. 이미 설정한 값은 그대로 유지됩니다.
- Claude Code가 `git add`, `ls`, `oma`, `oma-code`의 도구를 **묻지 않고** 실행하게 합니다(`.claude/settings.json`의 `permissions.allow`). Qwen Code는 `ls`와 `oma`입니다(`.qwen/settings.json`). 다시 묻게 하려면 같은 항목을 `permissions.ask`에도 적으세요. 지우기만 한 항목은 다음 `oma update` 때 다시 들어갑니다.
- **공동 작성자 트레일러**를 추가합니다. Claude Code의 커밋 attribution이 `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`이 되고, PR에는 "Generated with oh-my-agent" 줄이 붙습니다. 끄려면 `scm.co_author.enabled: false`를 설정하세요.
- 목록에 없는 `Co-authored-by` 주소를 거부하는 **commit-msg 가드**를 `.githooks/`에 설치합니다. `git config --local core.hooksPath .githooks`는 프로젝트를 처음 설치할 때만, 그리고 hook을 관리하는 다른 수단이 없을 때만 설정합니다. 사용하지 않으려면 `scm.co_author.enforce_hook: false`를 설정하세요.
- `oma update`는 백그라운드에서 `oma` CLI를 업데이트하고(멈추려면 `auto_update_cli: false` 또는 `OMA_SKIP_VERSION_CHECK=1`), 그에 맞는 `oma-code`를 내려받습니다. CLI가 프로젝트의 에셋보다 오래되었으면 `oma update`가 CLI를 업데이트한 뒤 멈추므로 다시 실행하면 됩니다. 업데이트할 수 없으면 아무것도 바꾸지 않고 종료합니다(`--allow-downgrade`로 무시할 수 있습니다).
- 프로젝트 에셋이 `oma` CLI보다 새로우면 `oma hook`이 CLI를 업데이트할 때까지 훅이 건너뛰어질 수 있다는 사실을 세션마다 한 번 에이전트에게 알리고, `auto_update_cli: false`가 아니면 CLI만 백그라운드에서 업데이트합니다(최대 6시간에 한 번, 결과는 `.agents/state/cli-self-update.json`에 남습니다). 훅에서 `oma update`를 실행하지는 않습니다. `OMA_SKIP_VERSION_CHECK=1`로 이 확인을 끌 수 있습니다.
- 비대화형 실행(`-y`, `OMA_YES=1`, `CI=true`)은 `--preset`으로 지정한 설치 프리셋(또는 기존 스킬 프리셋)을 사용하며, 생략하면 `All`을 사용합니다. `model_preset: auto`, 백엔드 언어 Python을 사용하고, `mcp.devtools_browsers`에 이미 브라우저가 들어 있지 않으면 브라우저 MCP를 선택하지 않습니다(Aside 설치 스크립트도 건너뜁니다).

</details>

<details>
<summary>스킬 프리셋</summary>

| 프리셋 | 스킬 |
|--------|--------|
| **All** | **모든 스킬** (권장) |
| Fullstack | architecture, backend, brainstorm, db, debug, design, dev-workflow, frontend, mobile, orchestration, pm, qa, scm, tf-infra |
| Fullstack Web | Fullstack에서 mobile, tf-infra 제외 |
| Fullstack Mobile | Fullstack에서 frontend, tf-infra 제외 |
| Frontend | architecture, brainstorm, debug, design, frontend, orchestration, pm, qa, scm |
| Backend | architecture, backend, brainstorm, db, debug, dev-workflow, orchestration, pm, qa, scm |
| Mobile | architecture, brainstorm, debug, mobile, orchestration, pm, qa, scm |
| DevOps | architecture, brainstorm, debug, dev-workflow, observability, orchestration, pm, qa, scm, tf-infra |
| Research | academic-writing, hwp, market, pdf, scholar, scm, search, translation |
| Content | academic-writing, design, image, scm, translation, voice |
| Custom | 스킬을 하나씩 직접 선택 |

이름이 붙은 프리셋 중에서 docs, security, refactor, explanation, recap, video, slide, skill-creation을 포함하는 것은 `All`뿐입니다(또는 `Custom`에서 직접 고르세요). Research와 Content에는 `/plan`, `/review`, `/debug`, `/architecture`, `/brainstorm`이 쓰는 스킬이 없습니다. [프리셋 밖의 스킬이 필요한 워크플로우](../web/docs/getting-started/installation.md#workflows-that-need-skills-outside-a-preset)를 참고하세요.

</details>

<a id="your-first-5-minutes"></a>
## 처음 5분

1. **설치 범위를 고릅니다.** 아래 작업을 하려면 `bunx skills use first-fluke/oh-my-agent@oma-scm`으로 `oma-scm`을 불러오거나, 위의 런타임 설치 커맨드를 사용하세요. [설치 방식 선택](../web/docs/getting-started/choose-setup.md)에서 두 경로를 설명합니다.
2. **런타임을 설치했다면 상태를 확인합니다.**

   ```bash
   oma doctor
   ```

   CLI와 스킬 파일 상태가 표시됩니다. 스킬 수에는 기존에 남아 있는 스킬도 포함되므로, 이번 프리셋에서 선택한 수와 다를 수 있습니다. `oma`를 찾지 못하면 새 터미널을 열거나 `bun install --global oh-my-agent`를 실행하세요.
3. **기존 Git 저장소에서 읽기 전용 작업 하나를 요청합니다.** `oma-scm`은 이름이 있는 모든 프리셋에 포함됩니다. Custom으로 개별 선택할 때는 이 스킬을 포함하세요.

   ```text
   Use oma-scm to inspect this repository's current branch and working tree. Do not edit, stage, commit, or contact remotes. Report staged, unstaged, and untracked changes, with the Git commands and exit statuses actually observed.
   ```

4. **결과를 확인합니다.** 보고한 브랜치와 변경 내역이 실제 Git 출력과 일치해야 합니다. 지침을 불러왔거나 설치가 끝났다는 사실만으로 작업 실행이 확인되지는 않습니다.

더 큰 작업에는 필요한 스킬이 설치된 워크플로우를 선택하세요. `/oma-mode`는 평범한 문장으로 적은 목표를 받아 워크플로우를 대신 골라 줍니다. [팀이 함께 일하는 방식](#how-the-team-works-together)에서 팀 워크플로우를 비교합니다.

<a id="meet-the-team"></a>
## 팀 소개

팀을 이끄는 것은 지금 쓰는 에이전트 자신입니다. `/work`와 `/ultrawork`에서는 각 작업을 알맞은 전문가에게 넘기고, 전문가는 각자 서브에이전트로 실행됩니다. `/plan`, `/architecture`, `/docs`는 해당 역할의 스킬을 가지고 현재 세션에서 실행되며, `/review`와 `/debug`는 범위가 클 때 해당 전문가를 부릅니다. 역할이 다른 벤더의 CLI에 배정되어 있으면 `oma agent spawn`이 그 CLI에서 실행합니다. [Orca](https://github.com/stablyai/orca) 안에서는 모든 전문가가 역할에 설정된 벤더의 Orca 워커로 실행됩니다.

| 전문가 | 갖춘 스킬 | 부르는 방법 | 남기는 것 |
|---|---|---|---|
| **프로덕트 매니저** (`pm-planner`) | oma-pm | `/plan` | Medium·Complex 작업에는 plan JSON과 `docs/plans/work/`의 트래커(Simple 요청에는 바로 권고안) |
| **아키텍트** (`architecture-reviewer`) | oma-architecture | `/architecture` | `.agents/results/architecture/`의 ADR 또는 권고안 |
| **백엔드, 프런트엔드, 모바일, 데이터베이스, 인프라 엔지니어** | oma-backend, oma-frontend + oma-design, oma-mobile, oma-db, oma-tf-infra | `/work` | 코드, 테스트, 태스크마다 `result-<agent>` 파일 |
| **QA 리뷰어** (`qa-reviewer`) | oma-qa | `/review` | CRITICAL부터 LOW까지 순위를 매긴 발견 사항. 각각 file:line과 수정 코드 포함 |
| **디버거** (`debug-investigator`) | oma-debug | `/debug` | 최소한의 수정, 회귀 테스트, `.agents/results/bugs/`의 버그 리포트 |

<details>
<summary>나머지 역할, 그리고 역할이 없는 스킬</summary>

| 전문가 | 갖춘 스킬 | 부르는 방법 | 남기는 것 |
|---|---|---|---|
| **리팩터러** (`refactor-engineer`) | oma-refactor | `/ultrawork`의 REFINE phase | 동작을 보존하는 작은 단계의 변경, 태스크마다 `result-<agent>` 파일 |
| **문서 큐레이터** (`docs-curator`) | oma-docs | `/docs`, 또는 "verify docs" | `docs/generated/doc-refs.json`과 승인한 문서 패치 |
| **리서처** (`research-explorer`) | oma-search, oma-market, oma-scholar | 리서치 요청 | 어디서 어떻게 얻었는지가 표시된 출처, `.agents/results/market/`의 시장 브리프 |
| **엔지니어** (`engineer`) | 변경에 필요한 스킬 | `/oma-mode`, `/work` | API와 그 화면처럼 여러 스킬에 걸친 변경과 `result-<agent>` 파일 |
| **판정 에이전트** (`judge`) | — | `/oma-mode` | 완료 기준마다의 판정, `.agents/results/`에 저장 |

인프라 엔지니어(`tf-infra-engineer`)는 파괴적이거나 프로덕션을 대상으로 하는 `apply`, `destroy`를 실행하기 전에 먼저 묻도록 지시받습니다. 나머지 스킬(brainstorm, security, scm, dev-workflow, observability, explanation, recap, translation, orchestration, skill-creation, 콘텐츠와 미디어)에는 전담 역할이 없습니다. 에이전트가 직접 불러오며, 대부분은 스킬 인젝터가 프롬프트를 보고 알맞은 스킬을 제안합니다.

</details>

<a id="how-the-team-works-together"></a>
## 팀이 함께 일하는 방식

```text
 THINK   /brainstorm ......................... docs/decisions/<NNN>-<feature>.md
 PLAN    /plan · /architecture ............... plan JSON, API contracts, ADR
 DESIGN  /design ............................. DESIGN.md + tokens
 BUILD   /work · /ultrawork .................. code + result-<agent> files, engineers in parallel
 CHECK   /review · /security · /debug ........ findings, security evidence, regression test
 SHIP    /scm · /docs ........................ Conventional Commits, doc fixes
```

각 단계는 다음 단계에 파일을 넘깁니다. `/brainstorm`이 저장한 설계를 `/plan`이 읽고, `/plan`은 모든 태스크에 에이전트, 의존성, 인수 기준, 확인 커맨드가 지정된 계획을 씁니다. `/work`는 기존 `plan-*.json`을 불러오거나 없으면 PM이 새로 쓴 뒤, 엔지니어를 티어별로 병렬 실행하고 태스크를 확인한 다음 QA 리뷰와 수정 루프를 돕니다. `/ultrawork`는 게이트가 있는 다섯 phase에 변경에 필요한 만큼 격리된 리뷰를 더합니다. 필요 없는 단계는 건너뛰세요. 모든 단계는 단독으로도 동작합니다.

**어떤 워크플로우로 팀을 움직일까요?**

| 원하는 것 | 실행 | 끝나는 방식 |
|---|---|---|
| 목표만 말하고 진행은 oma에 맡기기 | `/oma-mode` | 경로를 고른 뒤 어느 것을 쓸지 묻지 않고 실행하고, 새 컨텍스트의 judge가 모든 완료 기준을 통과로 판정할 때까지 계속 진행. 기준이 막히거나 5회 iteration이 지나면 부분 보고서를 내고 멈춤 |
| 계획만 | `/plan` | 여러 영역에 걸친 작업이면 계획 파일, 작은 작업이면 바로 권고안 |
| 여러 영역에 걸친 기능, 또는 이미 있는 `/plan` 파일 실행 | `/work` | 기존 `plan-*.json`을 불러오거나 PM이 새로 쓰고, 엔지니어가 티어별로 병렬 구축한 뒤 태스크마다 체크를 확인(최대 3번 시도)하고 QA 리뷰와 수정 루프를 실행(CRITICAL과 HIGH 발견 사항, 리뷰는 최대 2라운드) |
| 같은 구축에 격리된 리뷰를 더한 것 | `/ultrawork` | 게이트가 있는 다섯 phase(PLAN, IMPL, VERIFY, REFINE, SHIP)와 변경에 필요한 만큼, 최대 10개의 리뷰. 모든 리뷰는 새 리뷰어 세션에서 실행 |
| 정해진 주기로 일하는 팀 | `oma schedule create qa-reviewer "review open PRs" --every 2h` | 실행마다 `~/.oma/schedule/runs/<id>/`에 Markdown 로그 하나 |

워크플로우는 슬래시 커맨드로 시작합니다. 대부분의 런타임에서는 `/work`, Kimi Code와 Pi에서는 `/skill:work`입니다. OpenCode에서는 `@work`, ZCode에서는 `$work`를 쓰고, Codex에서는 메시지에 워크플로우 이름을 적습니다([자세히](./SUPPORTED_AGENTS.md#skills-and-workflows)). 평범한 요청은 워크플로우를 시작하지 않지만, 프롬프트 hook이 있는 런타임에서는 스킬 힌트를 받습니다. 다국어 키워드 뱅크가 프롬프트와 일치하는 키워드를 찾아 에이전트에 맞는 스킬을 알려 줍니다("run a security audit"은 `oma-qa`를 불러옵니다). 힌트는 권고일 뿐이며, 코드 블록 안의 키워드는 무시됩니다.

`/oma-mode`, `/work`, `/ultrawork`는 슬래시 커맨드로든 평문으로든("ultrawork: add rate limiting") 이름으로 호출하면 **persistent** 워크플로우가 됩니다. 이때 에이전트가 일찍 멈추려 하면 "**workflow done**"이나 그냥 "그만"이라고 말할 때까지 다시 작업으로 돌려보냅니다(메시지를 보낼 때마다 최대 5회). 평범한 문장으로 시작할 수 있는 워크플로우는 이들뿐이며, 그것도 이름으로 호출할 때만 시작됩니다.

**아직 재지 않았습니다.** oma가 순수 Claude Code보다 나은 결과를 내는지는 아직 알 수 없습니다. [프롬프트 하나로 돌려 본 시험](../benchmarks/README.md)은 oma가 어떻게 작동하고 비용이 얼마나 드는지를 보여 줍니다. oma로 만든 빌드 네 번은 각각 $4.04~$8.19, 순수 Claude Code로 만든 한 번은 $2.37이 들었습니다. 이 정도 횟수로는 도구의 순위를 매길 수 없습니다.

<details>
<summary>워크플로우 전체</summary>

| 커맨드 | 하는 일 |
|---------|--------------|
| `/architecture` | 설계 트레이드오프를 따져 권고안, 리뷰, ADR을 작성 |
| `/brainstorm` | 아이디어와 제약을 탐색해 계획 전에 승인된 설계를 도출 |
| `/convert` | PDF/HWP/Office를 Markdown으로 변환하거나 ffmpeg로 이미지, 영상, 오디오를 트랜스코딩 |
| `/debug` | 버그를 재현하고 근본 원인을 고친 뒤 회귀 테스트를 작성하고 비슷한 패턴을 찾아봄 |
| `/deepinit` | 기존 코드베이스에 필요한 AGENTS.md를 작성 (다른 문서는 요청할 때) |
| `/design` | 디자인 태스크의 범위를 정하고 oma-design으로 발견 사항, DESIGN.md, 토큰을 전달 |
| `/docs` | 깨진 문서 참조를 찾고 diff가 건드린 문서에 대한 패치를 제안 |
| `/explain` | diff, PR, 브랜치, 주제를 self-contained 인터랙티브 HTML 설명서로 변환 |
| `/oma-mode` | 목표를 받아 경로를 고르고 실행한 뒤, 목표를 달성하거나 한도에 이를 때까지 계속 진행 (persistent) |
| `/plan` | 기능을 API 계약이 포함된 우선순위 태스크로 분해 |
| `/recap` | 하루 또는 기간 단위로 AI 대화 이력을 요약 |
| `/review` | 보안(OWASP Top 10), 성능, 접근성(WCAG 2.2 AA), 코드 품질을 리뷰 |
| `/schedule` | 정해진 주기로 반복 실행되는 에이전트 작업을 등록 |
| `/scm` | 브랜치, 머지, 충돌, 워크트리, Conventional Commits를 처리 |
| `/security` | 소스, 에이전트 스킬, MCP 구성 요소를 스캔하고 발견 사항을 검증한 뒤 CI 게이트를 설정 |
| `/stack-set` | 기술 스택을 감지해 도메인 스킬용 스택별 레퍼런스를 생성 |
| `/ultrawork` | 다섯 phase(PLAN, IMPL, VERIFY, REFINE, SHIP), 리뷰마다 새 리뷰어 세션에서 실행 (persistent) |
| `/unslop` | 제품 화면, 랜딩 페이지, 초안의 문구를 검토하고 다듬습니다 |
| `/video` | 키 없이도 동작하는 파이프라인으로 브리프를 완성된 MP4로 제작 |
| `/work` | PM 계획과 QA 리뷰를 곁들여 여러 도메인에 걸친 프로젝트에서 여러 에이전트를 조율 (persistent) |

테스트로 라벨링된 영어·한국어 프롬프트 212개 코퍼스로 감지기를 평가합니다. 오발화가 10%를 넘거나 미발화가 20%를 넘으면 CI가 실패합니다. 최근 측정값: **미발화 0%, 오발화 0%**. 전체 레퍼런스: [Workflows](https://first-fluke.github.io/oh-my-agent/docs/core-concepts/workflows/).

</details>

<a id="everything-in-the-box"></a>
## 들어 있는 모든 것

<details>
<summary><strong>계획과 설계</strong>: <code>/brainstorm</code>, <code>/plan</code>, <code>/architecture</code>, <code>/design</code></summary>

| 커맨드 | 하는 일 | 쓰는 파일 |
|---|---|---|
| `/brainstorm` | 한 번에 하나씩 확인 질문을 던지고, 서로 다르게 동작하는 접근법 2~3가지를 제안한 뒤 `/plan`으로 넘깁니다. 코드는 쓰지 않습니다 | `docs/decisions/<NNN>-<feature>.md` |
| `/plan` | 작업 규모를 Simple, Medium, Complex로 판정합니다. Medium과 Complex 작업은 태스크로 나누어 각 태스크에 에이전트, 의존성, 인수 기준, 확인 커맨드를 지정하고, 작업이 경계를 넘으면 API 계약을 정의합니다 | `.agents/results/plan-<sid>.json`, `docs/plans/work/<NNN>-<name>.md`, 필요하면 `.agents/results/api-contracts/`의 계약 |
| `/architecture` | 이전 결정부터 읽고, 최소 2개의 옵션을 비교하며, 대체된 ADR은 superseded로 표시합니다 | `.agents/results/architecture/`의 ADR 또는 권고안 |
| `/design` | 범위와 컨텍스트를 확인하고 태스크에 맞는 디자인 가이드를 고른 뒤, 감사 발견 사항이나 `DESIGN.md`, 또는 프로젝트의 기존 토큰 시스템에 매핑한 토큰을 전달합니다 | 발견 사항, `DESIGN.md`, 디자인 토큰 |

</details>

<details>
<summary><strong>구축</strong>: 도메인 스킬, 그리고 스택에 맞춰 주는 <code>/stack-set</code></summary>

| 스킬 | 만드는 것 |
|---|---|
| oma-frontend | 토큰, i18n, 접근성 규칙을 따르는 React/Next.js 또는 Angular UI |
| oma-backend | API, 인증, 데이터 접근. router → service → repository 계층 구조 |
| oma-mobile | Flutter, React Native, Swift 앱 |
| oma-db | 스키마, 마이그레이션, 쿼리 튜닝, 벡터/RAG 검색 계획 |
| oma-tf-infra | 모든 클라우드용 Terraform. drift, 파괴적 변경, 비용 위험을 짚어 줌 |
| oma-dev-workflow | mise 태스크, lint/format/typecheck, commitlint, git hook, CI/CD, 릴리스 |
| oma-observability | OpenTelemetry, SLO, 알림, 인시던트 포렌식 |

`/stack-set`은 매니페스트를 읽어 backend, frontend, mobile 스킬용 스택별 레퍼런스를 씁니다. 모노레포에서는 프런트엔드, 백엔드, 모바일 엔지니어가 `apps/web`이나 `apps/api`처럼 흔히 쓰는 폴더 중 처음 찾은 곳에서 시작합니다. 다른 폴더는 `-w`로 지정합니다.

</details>

<details>
<summary><strong>리뷰, 수정, 배포</strong>: <code>/review</code>, <code>/security</code>, <code>/debug</code>, refactor, <code>/scm</code></summary>

| 커맨드 또는 스킬 | 하는 일 | 쓰는 파일 |
|---|---|---|
| `/review` | 의존성 감사를 한 뒤 OWASP Top 10, 성능, WCAG 2.2 AA, 코드 품질을 리뷰합니다. 모든 발견 사항에 file:line과 수정 코드가 붙습니다 | 채팅의 보고서와 `.agents/results/result-review-<session>.md` |
| `/security` | 소스, 에이전트 스킬, MCP 서버를 스캔하고(Cisco Skill and MCP Scanner, 요청 시 Deepsec 또는 Cloudflare `security-audit`) 발견 사항을 검증합니다. 펜테스트는 명시적으로 요청한 경우에만, 사용자가 제공하고 검토한 런타임 플랫폼을 대상으로 실행합니다. 워크플로우는 실행에 실패한 엔진을 깨끗하다고 보고하지 말고 실패로 보고하도록 요구합니다 | `.agents/results/security/<run-id>/` |
| `/debug` | 실패를 재현하고, 최소한의 변경으로 근본 원인을 고치고, 회귀 테스트를 추가한 뒤, 같은 패턴이 다른 곳에도 있는지 찾아봅니다 | 수정과 테스트, `.agents/results/bugs/`의 버그 리포트 |
| oma-refactor | 동작은 그대로 두고 구조만 바꿉니다. 특성화 테스트를 먼저 쓰고, 그다음 리팩토링만 작은 단계로 진행합니다 | `.agents/results/refactor/` |
| `/scm` | 논리적 변경 단위로 나눈 Conventional Commits. 브랜치, 머지, 리베이스, 워크트리 | 커밋과 브랜치 |

</details>

<details>
<summary><strong>문서와 지식</strong>: <code>/deepinit</code>, <code>/docs</code>, <code>/explain</code>, <code>/recap</code>, translation</summary>

| 커맨드 또는 스킬 | 하는 일 | 쓰는 파일 |
|---|---|---|
| `/deepinit` | 코드만 봐서는 알 수 없는 것을 적어, 에이전트가 기존 리포지토리에서 제대로 일하게 합니다 | `AGENTS.md` |
| `/docs` | 깨진 참조를 찾고, diff가 건드린 문서를 패치하고(승인한 패치만), 오래된 번역을 찾습니다 | `docs/generated/doc-refs.json`, 패치된 문서 |
| `/explain` | PR, 브랜치, 스테이징된 변경을 5문항 퀴즈가 있는 HTML 해설로, 주제를 한 페이지짜리 시각 설명서로 만듭니다 | `.agents/results/explain/<date>-<slug>.html` |
| `/recap` | 여러 도구에 걸친 AI 대화를 하루 또는 기간 단위로 요약합니다 | `.agents/results/recap/<date>.md` |
| oma-translation | 원어민이 쓴 것처럼 읽히는 번역. 플레이스홀더, 코드, 로케일 키는 바뀌지 않습니다 | 번역된 텍스트 |

</details>

<details>
<summary><strong>리서치</strong>: 검색, 시장 조사, 논문, 학술 글쓰기</summary>

| 스킬 | 하는 일 | 쓰는 파일 |
|---|---|---|
| oma-search | 문서, 웹, 코드 검색. 실제로 읽은 것과 발췌만 본 것을 구분해 표시합니다 | 출처가 달린 결과 |
| oma-market | 커뮤니티 시그널에서 페인 포인트, 트렌드, 경쟁사를 찾아 SWOT, Porter's 5 Forces, PESTEL로 정리합니다 | `.agents/results/market/<topic>-<date>.md` |
| oma-scholar | 전체 PDF(약 10K 토큰) 대신 압축된 claims 파일(Knows 형식, 약 700 토큰)을 읽는 논문 검색 | `<paper>.knows.yaml` |
| oma-academic-writing | 루브릭에 맞춰 학술 문장을 작성하고 감사합니다 | 사용자의 파일 |

</details>

<details>
<summary><strong>콘텐츠와 미디어</strong>: <code>/video</code>, <code>/convert</code>, 슬라이드, 이미지, 음성</summary>

| 커맨드 또는 스킬 | 만드는 것 | 쓰는 파일 |
|---|---|---|
| `/video` | 숏폼, 설명 영상, 데모를 완성된 MP4로. 키가 필요한 프로바이더에는 키 없이 쓰는 대체 경로가 있습니다 | manifest가 포함된 `.agents/results/videos/<run>/` |
| oma-slide | 1920×1080 HTML 덱. PDF, PNG, PPTX로 내보내기 | `.agents/results/slides/<session>/` |
| oma-image | 로그인되어 있는 벤더 CLI로 만든 이미지. 원하면 나란히 비교 | `.agents/results/images/<run>/` |
| oma-voice | Voicebox 앱을 통한 로컬 TTS와 음성 인식 | `.agents/results/voice/<run>/` |
| `/convert` | PDF, HWP, Office 파일을 Markdown으로 변환. ffmpeg로 이미지, 영상, 오디오 변환 | 입력 파일 옆 |

이 파이프라인들은 소스나 벤더 키가 없을 때 빈약한 결과를 조용히 돌려주는 대신 그 사실을 보고합니다.

</details>

<details>
<summary><strong>요청하지 않아도 실행되는 hook</strong></summary>

| Hook | 하는 일 | 끄는 방법 / 한도 |
|---|---|---|
| 키워드 시작 | 평범한 요청이 `/oma-mode`, `/work`, `/ultrawork`를 이름으로 부르면 그 워크플로우를 시작합니다 | 질문, 이름을 언급만 하는 문장, 붙여 넣은 텍스트, 코드 블록은 건너뜀 |
| 스킬 인젝터 | 프롬프트에 맞는 스킬을 에이전트에 알려 줍니다 | persistent workflow가 활성 상태인 동안 일시 중지 |
| Stop 게이트 | persistent workflow를 다시 작업으로 돌려보냅니다(Orca 안이거나 서브에이전트가 아직 일하는 동안은 제외). `oma goal set --gate test`를 설정하면 그 스크립트가 25초 안에 0으로 종료될 때 종료를 허용합니다 | "workflow done"이라고 말하기. 메시지 없이 5번 차단돼도 풀림 |
| 리팩터 가드 | 종료 시점에 500줄이 넘는 수정 파일을 `refactor-engineer`용으로 표시합니다 | 옵트인: `refactor_guard.enabled` |
| 역할 가드 | Claude Code와 Codex에서, 리뷰나 조사만 하는 역할은 프로젝트를, 모든 역할은 `.agents/`를 고치지 못하게 합니다 | `role_guard.enabled: false`. 셸로 고치는 것은 잡지 못합니다 |
| 시크릿 가드 | `*.env`, `*.pem`, `id_rsa*`, `*.tfstate` 같은 파일의 `git add`를 막습니다 | 그 커맨드 하나 앞에 `OMA_SCM_ALLOW_SECRETS=1`을 붙이기 |
| 코드 검색 가드 | 프로젝트 안에서 네이티브 재귀 검색을 막아 에이전트가 `oma-code`, Serena나 Gortex를 쓰게 합니다. 다른 작업도 함께 하는 명령은 실행하고 힌트를 줍니다 | `providers.code_intelligence_guard: off` |
| 테스트 필터 | 테스트 출력에서 실패와 요약만 남겨 토큰을 덜 씁니다 | `OMA_TEST_FILTER=0` |
| 세션 메모리 | 세션을 전환하거나 재개할 때(또는 컴팩션 후) 활성 세션의 최근 이벤트와 AgentMemory 회상 결과를 다시 주입합니다 | 메모리 프로바이더 `none` 또는 `OMA_NO_AGENTMEMORY=1`로 회상을 끔. 로컬 이벤트 스냅샷은 유지 |

`oma hook probe`는 oma의 프롬프트 hook이 각 런타임의 hook 입력을 받아들이는지 확인합니다(런타임을 실행하지는 않습니다). 런타임별로 어떤 hook이 연결되는지는 [호스트별 차이](#host-differences)에 있습니다.

</details>

<details>
<summary><strong>병렬 에이전트와 세션</strong></summary>

- `oma agent spawn <role> "<task>" <sid>`는 Antigravity, Claude Code, Codex, Cursor, Grok, Kimi Code, Kiro, OpenCode, pi, Qwen Code에서 역할을 실행하며 `--isolation worktree`와 `--fallback-vendors`를 지원합니다. 이 디스패치 대상은 설치 프로그램이 연동하는 런타임 중 일부입니다.
- `oma run worktrees`는 계획의 태스크마다 폴더를 따로 만듭니다. `oma run merge`는 먼저 묻고, 끝난 태스크를 커밋해 병합한 뒤 합친 결과에서 계획의 검사를 실행합니다.
- 리뷰에는 `--read-only`를 붙입니다. 에이전트는 파일을 바꾸지 않고, 답변은 보고서로 저장됩니다. Claude Code, Codex, Grok, Qwen Code는 `oma agent review`와 같은 방식으로 시작하고, Pi는 `edit`, `write`, `bash`, `powershell` 없이 시작합니다. 다른 CLI에는 명시적인 `read_only_flag`가 있어야 합니다. 플래그가 없거나 비어 있거나 충돌이 알려져 있으면 디스패치가 멈춥니다. 사용자 정의 플래그는 사용하는 CLI나 래퍼에서 지원을 선언합니다. Pi가 제외하는 도구는 임의의 확장이나 MCP 도구까지 막지는 않습니다. OMA는 운영체제 샌드박스를 더하지 않습니다.
- `oma state list --all-projects`와 `oma state get <sid>`: 세션과 기록된 모든 이벤트.
- `oma stats get`(생산성 지표), `oma retro`(git 회고), `oma recap --window 7d`(여러 AI 도구에서 한 일).
- `oma visualize --affected <paths>`: 변경한 `.agents/` 파일에 의존하는 스킬, 워크플로우, 에이전트, 체크.

</details>

<details>
<summary><strong>코드 인텔리전스, 메모리, MCP</strong></summary>

| 슬롯 | 기본값 | 대안 |
|---|---|---|
| 문서 | Context7 | — |
| 웹 검색 | 런타임 네이티브 검색 | Brave Search |
| 코드 인텔리전스 | `oma-code` | Serena, Gortex(실험적) |
| 시맨틱 메모리 | AgentMemory | Honcho(실험적), none |
| 브라우저 MCP | Aside | Chrome DevTools, Firefox DevTools, ego lite |

`oma-code`는 코드에 관한 질문에 답하는 OMA 자체 프로그램입니다. 모든 파일을 검색하고, TypeScript, JavaScript, Python, Dart에서는 심볼, 정의, 사용처, 오류를 찾습니다. 지원되는 호스트에서는 편집하거나 셸 명령을 실행할 때마다 어떤 오류가 새로 생겼는지도 에이전트에 알려 줍니다. 질문마다 필요한 것을 시작하고 다시 종료하므로 상주하는 프로세스가 없습니다. 프로바이더 선택은 에이전트 런타임과 별개이며, 기능은 프로바이더와 호스트에 따라 다릅니다.

TypeScript, Python, Dart 코드에 대한 새 질문 883개에서 `oma-code 0.3.1`은 874개, Serena는 869개, Gortex는 지원하는 853개 중 677개를 맞혔습니다. `oma-code`는 TypeScript와 JavaScript에서 앞서고, Serena는 Dart와 에이전트가 질문하는 빈도대로 가중치를 둔 비교에서 앞섭니다. 모든 유형을 합치면 두 도구의 차이는 우연일 수 있습니다. 질문은 직접 작성했습니다. 전체 수치와 공정하지 않은 점: [`crates/README.md`](../crates/README.md#benchmark) · [Capability Providers](./capability-providers.md#oma-code).

에이전트는 외부 서비스 없이 `.agents/state/`의 평범한 파일로 서로 조율합니다. 자세한 내용: [기능 프로바이더](./capability-providers.md).

</details>

<details>
<summary><strong>쓸수록 나아지는 구조</strong></summary>

- `oma skill eval`은 홀드아웃 태스크에서 baseline과 비교해 스킬이 성능을 얼마나 끌어올리는지 측정합니다([skill-eval 가이드](../web/docs/guide/skill-eval.md)).
- `oma emit`은 `.agents/` 소스를 Agent Skills 패키지, Agent Plugins 패키지, Claude Code 플러그인 마켓플레이스, 또는 `AGENTS.md`로 내보냅니다.

</details>

<details>
<summary><strong>설정과 안전장치</strong></summary>

- 사용자가 소유하는 `.agents/oma-config.yaml` 하나는 업데이트 후에도 유지됩니다(`oma update --force`만 초기화합니다). 그 위에 비공개 `.local.yaml` 오버레이를 얹을 수 있습니다. `language`는 응답 언어를 정합니다.
- 프로젝트 규칙(backend, commit, database, debug, design 등)는 Claude Code와 Cursor에서 네이티브 규칙으로 불러오고, Codex, Qwen Code, Pi용으로 작성되는 관리형 `AGENTS.md` 블록에 색인됩니다.
- 업데이트할 때 설정과 마이그레이션 백업이 `.agents/backup/`에 남습니다. 기본 제공 스킬과 워크플로우는 그 자리에서 교체되므로 로컬 변경은 그 밖에 두세요. `oma uninstall --dry-run`은 무엇이 제거될지 보여 줍니다. `first-fluke/oma-update-action@v1`은 CI에서 `oma update`를 실행하고 PR을 엽니다.

</details>

<details>
<summary><strong>스킬 전체</strong></summary>

| 스킬 | 하는 일 |
|---|---|
| **oma-academic-writing** | 학술 문장을 작성하고 수정하며 점검 |
| **oma-architecture** | 아키텍처 트레이드오프를 검토하고 모듈 경계를 정의하며 ADR/ATAM/CBAM 분석 수행 |
| **oma-backend** | Python, Node.js, Rust로 API, 인증, 데이터 접근을 구현 |
| **oma-brainstorm** | 구현에 들어가기 전에 함께 아이디어를 탐색 |
| **oma-db** | 스키마, 마이그레이션, 인덱스, vector store 설계 |
| **oma-debug** | 근본 원인을 찾아 버그를 수정하고 회귀 테스트 작성 |
| **oma-design** | 토큰, 접근성, 반응형 레이아웃을 갖춘 디자인 시스템 구축 |
| **oma-dev-workflow** | CI/CD, 릴리스, monorepo 작업 자동화 |
| **oma-docs** | 문서의 깨진 참조를 점검하고 코드 변경에 맞춰 동기화하며 번역 드리프트를 표시 |
| **oma-explanation** | diff, PR, 브랜치 또는 주제를 self-contained HTML 설명서로 만들고, 코드 변경에는 퀴즈를 추가 |
| **oma-frontend** | React/Next.js 또는 Angular로 UI 구축 |
| **oma-hwp** | HWP, HWPX, HWPML, Word, Excel, PowerPoint 파일을 Markdown으로 읽기 |
| **oma-image** | 이미지와 레퍼런스 기반 변형을 생성하고, 그림의 한 부분을 고치며, AI 공급업체별 결과를 나란히 비교 |
| **oma-market** | 커뮤니티 시그널로 시장을 조사하고 SWOT, 5F, PESTEL로 정리 |
| **oma-mobile** | Flutter, React Native, 네이티브 Swift로 모바일 앱 구축 |
| **oma-observability** | 메트릭, 로그, 트레이스, SLO, 인시던트 포렌식을 아우르는 관측성 작업을 라우팅 |
| **oma-orchestration** | CLI에서 여러 에이전트를 병렬로 실행 |
| **oma-pdf** | PDF 파일을 Markdown으로 변환 |
| **oma-pm** | 태스크를 계획하고 요구사항을 분해하며 API 계약을 정의 |
| **oma-qa** | 변경 사항을 정확성, OWASP 보안, 성능, 접근성 관점에서 리뷰 |
| **oma-recap** | 대화 이력을 주제별 작업 요약으로 정리 |
| **oma-refactor** | 핫스팟 선정, 특성화 테스트, 리팩토링만 하는 작은 단계로 동작을 바꾸지 않고 리팩토링 |
| **oma-scholar** | 학술 문헌을 검색하고, 주장·근거·동료 평가를 담은 Knows 논문 sidecar를 생성 |
| **oma-scm** | 브랜치, 머지, 워크트리, Conventional Commits 관리 |
| **oma-search** | 각 쿼리를 가장 적합한 소스로 라우팅하고, 결과마다 출처와 실제로 읽었는지 여부를 보고 |
| **oma-security** | 소스, 에이전트 스킬, MCP 구성 요소를 스캔하고 발견 사항을 검증. 펜테스트는 사용자가 제공하고 검토한 플랫폼에서만 실행 |
| **oma-skill-creation** | 새 OMA 스킬을 작성하고 점검 |
| **oma-slide** | HTML 프레젠테이션 덱을 생성하고 PDF/PNG/PPTX로 내보냄 |
| **oma-tf-infra** | Terraform으로 멀티 클라우드 인프라를 프로비저닝 |
| **oma-translation** | 원어민이 쓴 것처럼 읽히도록 번역 |
| **oma-unslop** | 제품 화면과 랜딩 페이지의 문구를 검토하고 다듬습니다. |
| **oma-video** | 키 없이도 동작하는 HyperFrames 파이프라인으로 숏폼, 설명 영상, 데모 영상 생성 |
| **oma-voice** | 온디바이스로 보이스오버를 생성하고 오디오를 텍스트로 변환 |

</details>

<a id="works-with"></a>
## 지원 런타임

설치 프로그램 대상: Claude Code, Codex CLI, Cursor, Antigravity, Qwen Code, Grok, Kiro, Kimi, OpenCode, Pi, GitHub Copilot, Hermes, CommandCode, ZCode. 건너뛴 런타임은 `oma link <vendor>`로 연결하세요. 런타임마다 제공하는 hook이 다르며, 전체 매트릭스는 [지원 에이전트](./SUPPORTED_AGENTS.md)에 있습니다.

- **Orca IDE:** [OMA for Orca](../integrations/orca/README.md)는 사이드바 패널과 명령 팔레트 액션을 추가합니다(실험적 플러그인을 켠 Orca 1.4.197 이상).
- **DeepSeek Harness:** [OMA for DeepSeek Harness](../integrations/dsh/README.md)는 Cordis 플러그인으로 OMA 검사를 연결합니다. `PATH`에 `oma`가 있어야 합니다.

<details>
<summary>런타임 로고(설치 프로그램 대상과 Amp, DeepSeek Harness)</summary>

네이티브 = oma가 런타임 자체의 설정 파일을 씁니다. 어댑터 = oma가 hook이나 에이전트 shim도 추가합니다. Amp는 `.agents/skills/`를 스스로 읽으며 설치 프로그램 대상이 아닙니다.

<table>
<colgroup>
<col span="6" style="width:16.67%" />
</colgroup>
<tr>
<td align="center">
<a href="https://claude.com/product/claude-code"><img src="https://github.com/anthropics.png?size=120" alt="Claude Code" width="48" height="48" /></a><br/>
<strong>Claude Code</strong><br/>
<sub>네이티브 + 어댑터</sub>
</td>
<td align="center">
<a href="https://github.com/openai/codex"><img src="https://github.com/openai.png?size=120" alt="Codex CLI" width="48" height="48" /></a><br/>
<strong>Codex CLI</strong><br/>
<sub>네이티브 + 어댑터</sub>
</td>
<td align="center">
<a href="https://antigravity.google"><img src="./assets/agents/antigravity.png" alt="Antigravity" width="48" height="48" /></a><br/>
<strong>Antigravity</strong><br/>
<sub>네이티브 SSOT</sub>
</td>
<td align="center">
<a href="https://cursor.com"><img src="https://github.com/cursor.png?size=120" alt="Cursor" width="48" height="48" /></a><br/>
<strong>Cursor</strong><br/>
<sub>네이티브 + 어댑터</sub>
</td>
<td align="center">
<a href="https://github.com/QwenLM/qwen-code"><img src="https://github.com/QwenLM.png?size=120" alt="Qwen Code" width="48" height="48" /></a><br/>
<strong>Qwen Code</strong><br/>
<sub>네이티브 디스패치</sub>
</td>
<td align="center">
<a href="https://github.com/deepseek-ai/deepseek-harness"><img src="https://github.com/deepseek-ai.png?size=120" alt="DeepSeek Harness" width="48" height="48" /></a><br/>
<strong>DeepSeek Harness</strong><br/>
<sub>Cordis 플러그인</sub>
</td>
</tr>
<tr>
<td align="center">
<a href="https://pi.dev/"><img src="./assets/agents/pi.svg" alt="Pi" width="48" height="48" /></a><br/>
<strong>Pi</strong><br/>
<sub>네이티브 호환</sub>
</td>
<td align="center">
<a href="https://github.com/anomalyco/opencode"><img src="./assets/agents/opencode.png" alt="OpenCode" width="48" height="48" /></a><br/>
<strong>OpenCode</strong><br/>
<sub>네이티브 호환</sub>
</td>
<td align="center">
<a href="https://ampcode.com"><img src="./assets/agents/amp.png" alt="Amp" width="48" height="48" /></a><br/>
<strong>Amp</strong><br/>
<sub>.agents/skills 읽기</sub>
</td>
<td align="center">
<a href="https://github.com/features/copilot"><img src="https://github.com/github.png?size=120" alt="GitHub Copilot" width="48" height="48" /></a><br/>
<strong>GitHub Copilot</strong><br/>
<sub>네이티브 + 어댑터</sub>
</td>
<td align="center">
<a href="https://grok.x.ai"><img src="./assets/agents/grok.png" alt="Grok Build" width="48" height="48" /></a><br/>
<strong>Grok Build</strong><br/>
<sub>네이티브 hook</sub>
</td>
<td align="center">
<a href="https://kiro.dev"><img src="./assets/agents/kiro.png" alt="Kiro CLI" width="48" height="48" /></a><br/>
<strong>Kiro CLI</strong><br/>
<sub>네이티브 hook + 에이전트</sub>
</td>
</tr>
</table>

<p align="center"><sub><a href="./SUPPORTED_AGENTS.md">& 더 보기</a></sub></p>

</details>

<a id="host-differences"></a>
<details>
<summary>호스트별 차이: 키워드 감지와 Stop 게이트를 지원하는 런타임</summary>

| 런타임 | 키워드 감지 | Stop 게이트 |
|---|---|---|
| Claude Code, Codex CLI, Qwen Code, Grok, Kimi | 예 | 예 |
| Cursor | 예 | 예(후속 메시지로 다시 진입) |
| Antigravity | 예 | 예(`oma` 래퍼가 아니라 bun으로 핸들러 실행) |
| OpenCode, Pi | 예 | 최선 노력(Pi는 `agent_settled`가 있는 빌드 필요) |
| Kiro | 예 | 아니요: Kiro는 Stop hook 출력을 무시 |
| CommandCode | 프롬프트 hook 없음 | 예 |
| GitHub Copilot | 일부: Copilot은 프롬프트 hook의 텍스트를 버림 | 예 |
| Hermes, ZCode | hook 없음 | hook 없음 |

</details>

<a id="per-agent-models"></a>
<details>
<summary>에이전트별 모델</summary>

`.agents/oma-config.yaml`의 `model_preset`으로 에이전트 역할마다 어떤 모델을 쓸지 정합니다. 기본값 `auto`는 실행 중인 런타임 자체의 에이전트·모델 설정을 따릅니다.

```yaml
language: en
model_preset: auto   # auto | free | antigravity | claude | codex | cursor | kiro | mixed | qwen

# Optional per-agent overrides; they win over the preset
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
```

- `mixed`는 오케스트레이터, 아키텍처, QA, PM, 문서에 Claude를, 구현 역할에 Codex `gpt-6.1-terra`를 사용하므로 Claude Code와 Codex CLI가 모두 필요합니다.
- `free`는 FreeLLMAPI 게이트웨이를 거치며, `FREELLM_API_KEY`와 실행 중인 서버가 필요합니다.
- `kiro`는 설치 프로그램 메뉴에 없으므로 설정 파일에서 지정하세요.
- `oma doctor --profile`은 역할별로 해석된 모델을 출력합니다.
- 전체 가이드: [에이전트별 모델](https://first-fluke.github.io/oh-my-agent/docs/guide/per-agent-models/)

</details>

## FAQ

<details>
<summary><strong>모든 스킬이 필요한가요?</strong></summary>

아닙니다. [스킬 프리셋](#install)을 참고하세요. `All`이 안전한 기본값입니다.

</details>

<details>
<summary><strong>제대로 동작하는지 어떻게 알 수 있나요?</strong></summary>

`oma doctor`는 설치된 스킬을 보여 주고, hook이 `oma`를 찾지 못하면 경고합니다. persistent workflow 중에는 `oma state list`가 활성 세션을, `oma state get <sid>`가 그 세션의 게이트 이벤트를 보여 줍니다. CLI가 프로젝트의 에셋보다 오래되었을 때도 경고합니다.

</details>

<details>
<summary><strong>토큰이 더 드나요?</strong></summary>

대체로 그렇습니다. 스킬은 태스크에 필요할 때만 불러오지만, 멀티 에이전트 워크플로우와 새 컨텍스트 리뷰에는 더 많이 듭니다. [프롬프트 하나로 돌려 본 시험](../benchmarks/README.md)에서 oma 빌드의 비용은 순수 Claude Code의 1.7~3.5배였습니다.

</details>

<details>
<summary><strong>Stop hook이 계속 막아요. 어떻게 빠져나오나요?</strong></summary>

"그만", "취소", "workflow done" 중 하나만 적어 보내거나(지원하는 다른 언어로도 됩니다) `.agents/state/<workflow>-state-<sid>.json`을 삭제하세요. 둘 다 하지 않아도 메시지 없이 5번 차단되면 저절로 풀리고, 워크플로우는 실패로 기록됩니다.

</details>

<details>
<summary><strong>업데이트나 제거는 어떻게 하나요?</strong></summary>

`oma update`는 설정은 그대로 두고 스킬, 워크플로우, hook을 새로 고칩니다(`--with-new-skills`는 이번 릴리스에서 새로 나온 스킬을 추가하고, `oma update mcp`는 브라우저 MCP를 다시 고릅니다). `oma uninstall --dry-run`은 무엇이 제거될지 보여 주고, `oma uninstall`은 실제로 제거하되 `oma-config.yaml`, `mcp.json`, 직접 작성한 스킬은 남겨 둡니다. 다른 해결 방법: [문제 해결](https://first-fluke.github.io/oh-my-agent/docs/guide/troubleshooting/).

</details>

<details>
<summary><strong>oh-my-agent는 무엇을 모델에 맡기나요?</strong></summary>

계획과 다음 단계 선택은 에이전트의 모델이 맡습니다. oma에는 고정된 워크플로우 그래프가 없습니다. oma가 모델 바깥에서 강제하는 것은 도구 가드레일(시크릿 가드와 검색 가드), 예산, 재시도와 종료 한도, 이벤트 로그, 그리고 게이트를 설정했을 때 프로젝트 자체 체크가 통과할 때까지 기다리는 종료입니다.

</details>

## 더 알아보기

- **[문서 사이트](https://first-fluke.github.io/oh-my-agent/)**: 가이드, 튜토리얼, CLI 레퍼런스. [Quick Start](https://first-fluke.github.io/oh-my-agent/docs/getting-started/quick-start/)와 [Installation](https://first-fluke.github.io/oh-my-agent/docs/getting-started/installation/)부터 시작하세요.
- **[왜 oh-my-agent인가](https://first-fluke.github.io/oh-my-agent/docs/getting-started/why-oh-my-agent/)**: 언제 선택하면 좋은지와 트레이드오프
- **[벤치마크 리포트](../benchmarks/README.md)**: 프롬프트 하나로 oma, 순수 Claude Code, superpowers, ECC, oh-my-claudecode를 시험한 결과. 방법론, 점수, 스크린샷, 유의사항 포함
- **[지원 에이전트](./SUPPORTED_AGENTS.md)**: 런타임별 지원 현황
- **[상세 문서](./AGENTS_SPEC.md)**: 기술 스펙과 아키텍처
- **[기능 프로바이더](./capability-providers.md)**: `oma-code`, Serena, 그리고 실험적 Gortex와 Honcho의 설정, 라우팅, 제약

> GitHub에서 프로젝트에 별표를 표시하려면:
>
> ```bash
> gh api --method PUT /user/starred/first-fluke/oh-my-agent
> ```
>
> 스타터 템플릿: [fullstack-starter](https://github.com/first-fluke/fullstack-starter)

## Star History

[![Star History Chart](https://star-history.dera.page/svg?repos=first-fluke/oh-my-agent&type=date&legend=bottom-right)](https://star-history.dera.page/#first-fluke/oh-my-agent&type=date&legend=bottom-right)

## 참고문헌

<details>
<summary>기반이 된 연구 (논문 6편)</summary>

- Li, X., Liu, Y., Chen, W., You, B., Di, Z., He, Y., Zheng, S., Choe, K. W., Sun, J., Wang, S., Tao, C., Li, B., Zhao, X., Geng, H., Wu, X., Zhou, J., Chen, X., Xing, H., Li, Y., … Song, D. (2026). *SkillsBench: Benchmarking how well agent skills work across diverse tasks* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2602.12670
- Yu, G., & Wang, X. (2026). *Knows: Agent-native structured research representations* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.17309
- Liang, Q., Wang, H., Liang, Z., & Liu, Y. (2026). *From skill text to skill structure: The scheduling-structural-logical representation for agent skills* (Version 4) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2604.24026
- Chen, C., Yu, Q., Gu, Y., Huang, Z., Li, H., Liu, H., Liu, S., Liu, J., Peng, D., Wang, J., Yan, Z., Meng, F., Qin, E., Che, C., & Hu, M. (2026). *The scaling laws of skills in LLM agent systems* (Version 1) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.16508
- Huang, Z., Xu, J., Yang, Y., Gong, Z., Yang, Q., Tian, M., Wang, X., Lv, C., Gao, X., Dai, Q., Liu, B., Qiu, K., Yang, X., Chen, D., Zheng, X., & Luo, C. (2026). *From raw experience to skill consumption: A systematic study of model-generated agent skills* [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2605.23899
- Hong, D. B., Imani, A., & Ahmed, I. (2026). *From anatomy to smells: An empirical study of SKILL.md in agent skills* (Version 2) [Preprint]. arXiv. https://doi.org/10.48550/arXiv.2607.01456

</details>

## 라이선스

MIT + NO CLAUDE License (MITNC-1.0). See [LICENSE](LICENSE).
Versions and contributions before 2026-12-20 were released under the MIT License; this is historical context only and is not a license for the current code.
