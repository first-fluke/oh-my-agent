---
title: CLI 명령어
description: 모든 oh-my-agent CLI 명령어의 종합 레퍼런스입니다. 구문, 옵션, 예제를 카테고리별로 정리합니다.
---

# CLI 명령어

전역 설치 후(`bun install --global oh-my-agent`) `oma` 또는 `oh-my-agent`를 사용합니다. 설치 없이 일회성으로 사용하려면 `npx oh-my-agent`를 실행합니다.

환경 변수 `OH_MY_AG_OUTPUT_FORMAT`을 `json`으로 설정하면 공통 `--json` / `--output` 옵션을 사용하는 명령에서 JSON이 기본 출력이 됩니다. 명시적으로 지정한 `--output text`가 여전히 우선합니다.

명령이 `Unknown command`, `Unexpected argument`, `Removed option`으로 실패하면 이 페이지의 [제거된 표기](#aliases)를 참고합니다. 설치, 훅, 런타임 문제는 [문제 해결](../guide/troubleshooting.md)을 참고합니다.

## 작업부터 시작하기 {#start-with-a-task}

질문에 답하는 가장 작은 명령을 선택합니다. 아래 명령은 다음 단계로 이동하기 전에 확인할 수 있는 경로 또는 보고서를 출력합니다.

| 작업 | 시작점 | 예상 결과 |
|:-----|:-----------|:----------------|
| 프로젝트 설치 또는 복구 | `oma install` 다음 `oma doctor` | 설치된 리소스와 상태 보고서입니다. 모델 해석이 문제라면 `oma doctor --profile`을 사용합니다. |
| 에이전트에서 명령 또는 옵션 찾기 | `oma describe` 또는 `oma describe "image generate"` | 인자, 옵션, 중첩 명령을 설명하는 JSON입니다. |
| 이미지 생성 | `oma image generate "<prompt>" --output json` | `.agents/results/images/` 아래 이미지 경로와 매니페스트입니다. |
| 비디오 계획 또는 렌더링 | `oma video generate "<brief>" --dry-run` | 계획 산출물이 있는 실행 디렉토리입니다. 컴포지션을 작성한 뒤에만 compose와 render를 실행합니다. |
| 음성 생성 또는 전사 | `oma voice say "<text>" --profile <name>` 또는 `oma voice transcribe <file>` | `.agents/results/voice/` 아래의 WAV 파일 또는 Markdown 전사문과 각각의 매니페스트. |
| 대화형 코드 설명서 만들기 | `/explain` | `.agents/results/explain/` 아래 검증된 자체 완결 HTML 산출물입니다. |
| HTML 설명서 검증 | `oma explain validate <file>` | 자체 완결형 HTML에 대한 결정론적 검사입니다. |
| 커뮤니티 신호 조사 | `oma market detect-trap "<topic>"` | 사전 점검 결과입니다. 통과한 경우에만 `oma market resolve --output json`과 upstream 실행으로 이어갑니다. |
| 논문 변환 또는 검사 | `oma scholar search "<query>"` | Knows, OpenAlex, Semantic Scholar 검색 결과입니다. 사이드카는 `oma scholar get`으로 가져옵니다. |
| 슬라이드 덱 만들기 | `oma slide create --output-dir <dir>` | 작성, 검증, 번들링, 내보내기에 사용할 작업 디렉토리입니다. |
| 문서 드리프트 검토 | `oma docs verify --json` | 깨진 참조를 담은 구조화 보고서와 재생성된 참조 인덱스입니다. |
| 반복 실행 에이전트 예약 | `oma schedule create backend "<task>" --every 2h --dry-run` | 해석된 cron 표현식입니다. `--dry-run` 없이 다시 실행하기 전까지는 아무것도 등록하지 않습니다. |
| 스킬 품질 점검 | `oma skill lint` 또는 `oma skill audit` | 오프라인 보고서입니다. 모델을 호출하는 명령을 실행하기 전에 [스킬 명령 고르기](#choosing-a-skill-command)를 참고합니다. |

아래 표준 이름은 `oma describe`가 반환하는 경로입니다. 공백으로 구분한 이 경로만 받습니다. `slide new`, `slide viewer`, `image list-vendors`, `video list-providers` 같은 예전 표기, `agent:spawn` 같은 콜론 형식, `viz`, `s`, `img` 같은 짧은 이름은 `Unknown command` 또는 `Unexpected argument`로 실패합니다. [별칭과 제거된 표기](#aliases)를 참고합니다.

## 현재 지원하는 명령 {#current-command-surface}

정확한 인자 구문은 각 계열의 `--help` 또는 `oma describe <path>`로 확인하고, 전체 명령 경로의 플래그는 [CLI 옵션](./options.md)에서 확인합니다.

| 계열 | 등록된 경로 |
|:-------|:-----------------|
| `install` | `install` |
| `describe` | `describe` |
| `uninstall` | `uninstall` |
| `update` | `update`, `update mcp` |
| `link` | `link` |
| `intel` | `intel`, `intel suggest` |
| `market` | `market`, `market detect-trap`, `market resolve`, `market update`, `market run` |
| `doctor` | `doctor` |
| `profile` | `profile`, `profile list`, `profile show`, `profile create`, `profile use`, `profile run` |
| `home` | `home`, `home migrate` |
| `retro` | `retro` |
| `code` | `code`, `code install`, `code check`, `code hotspots` |
| `test-smells` | `test-smells` |
| `recap` | `recap` |
| `docs` | `docs`, `docs migrate`, `docs verify`, `docs sync`, `docs i18n`, `docs lint` |
| `emit` | `emit` |
| `cleanup` | `cleanup` |
| `verify` | `verify`, `verify agent`, `verify judge`, `verify reviews` |
| `vault` | `vault`, `vault store`, `vault get`, `vault list`, `vault delete` |
| `star` | `star` |
| `visualize` | `visualize` |
| `search` | `search`, `search providers`, `search web`, `search fetch`, `search meta`, `search media`, `search archive`, `search trust`, `search code`, `search doctor`, `search api`, `search api fetch`, `search api search`, `search rss`, `search rss fetch`, `search rss google` |
| `slide` | `slide`, `slide validate`, `slide bundle`, `slide edit`, `slide doctor`, `slide create`, `slide preview`, `slide export`, `slide export pdf`, `slide export png`, `slide export pptx`, `slide import`, `slide import pptx`, `slide asset`, `slide asset fetch-video`, `slide style`, `slide style list`, `slide style preview`, `slide style get` |
| `scholar` | `scholar`, `scholar search`, `scholar resolve`, `scholar get`, `scholar cite`, `scholar lint` |
| `image` | `image`, `image generate`, `image edit`, `image doctor`, `image vendor`, `image vendor list` |
| `video` | `video`, `video generate`, `video doctor`, `video compose`, `video render`, `video provider`, `video provider list` |
| `voice` | `voice`, `voice say`, `voice transcribe` |
| `explain` | `explain`, `explain render`, `explain lint`, `explain patch`, `explain components`, `explain validate` |
| `help` | `help` |
| `version` | `version` |
| `auth` | `auth`, `auth status` |
| `hook` | `hook`, `hook run`, `hook probe` |
| `state` | `state`, `state emit`, `state migrate`, `state get`, `state list`, `state repair`, `state verify`, `state decisions`, `state decisions list`, `state inject-log`, `state inject-log list`, `state inject-log get`, `state summary`, `state sync-views`, `state trajectory`, `state activate`, `state archive`, `state purge` |
| `goal` | `goal`, `goal set`, `goal status`, `goal cycle` |
| `run` | `run`, `run worktrees`, `run merge` |
| `stack` | `stack`, `stack detect` |
| `stats` | `stats`, `stats get`, `stats reset` |
| `agent` | `agent`, `agent board`, `agent context`, `agent resume`, `agent begin`, `agent verify`, `agent finish`, `agent restore`, `agent spawn`, `agent status`, `agent batch`, `agent review` |
| `model` | `model`, `model check`, `model probe`, `model propose` |
| `memory` | `memory`, `memory keys`, `memory init`, `memory setup`, `memory daemon`, `memory daemon status`, `memory daemon start`, `memory daemon stop`, `memory daemon restart`, `memory service`, `memory service install`, `memory service uninstall`, `memory status`, `memory retry`, `memory retry drain`, `memory hub`, `memory hub scope`, `memory hub sync`, `memory hub serve`, `memory import`, `memory maintain`, `memory maintain backup`, `memory maintain prune`, `memory maintain vacuum`, `memory gc`, `memory upgrade` |
| `skill` | `skill`, `skill audit`, `skill lint`, `skill eval` |
| `schedule` | `schedule`, `schedule create`, `schedule list`, `schedule delete`, `schedule run`, `schedule sync` |

다른 OMA 프로세스는 몇 가지 내부 진입점(`hook script`, `hook cli-update`, `schedule inspect`)을 호출합니다. 이 진입점은 여전히 실행되지만 help와 `oma describe`에는 나오지 않으며, 직접 실행할 필요가 없습니다.

명령이 남은 인자를 다른 도구에 위임하면 레지스트리는 해당 옵션을 의도적으로 열어 둡니다. 이는 `market run`과 `profile run`에 적용됩니다. 변경을 일으키거나 네트워크를 사용하는 작업 전에 해석된 upstream 도움말을 읽습니다.

---

## 설정 및 설치 {#setup--installation}

### install

인자 없이 `oma`를 실행하면 대화형 런타임 설치 프로그램이 시작됩니다. `oma install`은 명시적 형식이며 설치 프리셋과 프로바이더 선택 옵션을 받습니다. 태스크 하나를 위한 임시 지침 로딩은 [설정 방식 선택](../getting-started/choose-setup.md)을 참고하세요.

```bash
oma
oma install
oma install --preset frontend --yes
oma install --web-search native --code-intelligence gortex --semantic-memory agentmemory
oma install --code-intelligence serena
```

| 옵션 | 허용 값 |
|:-------|:----------------|
| `--preset <name>` | 역할 설치 프리셋(`all`, `engineer`, `researcher`, `marketing`)이나 기존 스킬 전용 프리셋(`frontend`, `research`, `fullstack` 등 나머지 [이름이 붙은 스킬 프리셋](../getting-started/installation.md#presets)) 중 하나입니다. 개별 Custom 선택은 대화형 메뉴를 사용합니다. |
| `--web-search <provider>` | `native`, `brave` |
| `--code-intelligence <provider>` | `oma-code`, `gortex`, `serena` |
| `--semantic-memory <provider>` | `agentmemory`, `honcho`, `none` |
| `--honcho-url <url>` | Honcho API origin (새 연결 기본값: `http://127.0.0.1:8000`) |
| `--honcho-workspace <id>` | Honcho 워크스페이스 ID (새 연결 기본값: `oma`) |

`--web-search`, `--code-intelligence`, `--semantic-memory`를 생략하면 저장된 프로바이더 선택을 유지합니다. 선택한 프로바이더가 Honcho일 때 `--honcho-url`과 `--honcho-workspace`로 새 Honcho 연결을 설정합니다. 루트 `-y, --yes` 플래그는 프롬프트를 건너뛰고 기본값을 사용합니다. `--global`은 `$OMA_HOME/.agents/`(기본값 `~/.oma/.agents/`)를 대상으로 합니다. `OMA_HOME`이 설정되어 있어도 프로젝트 설치는 `<cwd>/.agents/`에 그대로 둡니다.

`--preset`은 대화형 프리셋 프롬프트와 비대화형 `all` 기본값보다 우선합니다. 알 수 없는 이름, 빈 값, `custom`은 설치 전에 거부됩니다. 역할 번들은 스킬 목록, DevTools 브라우저 MCP 선택, 코드 인텔리전스 프로바이더를 채우고 `.agents/oma-config.yaml`의 최상위 `preset:`에 저장되며, 채워진 각 값은 자기 프롬프트에서 바꿀 수 있습니다. 기존 스킬 전용 이름은 스킬 콘텐츠만 선택합니다. 두 층 모두 공유 파일, 워크플로우/에이전트 정의, 훅은 걸러내지 않고 기존에 설치된 다른 스킬도 유지합니다. 따라서 [워크플로우 의존성](../getting-started/installation.md#workflows-that-need-skills-outside-a-preset)이 선택한 번들과 다를 수 있습니다.

**수행 내용:**
1. 벤더를 선택하지 않아도 되는 마이그레이션을 실행합니다.
2. 대화형 모드에서는 다른 에이전트 도구를 감지하고 제거할지 묻습니다 (기본값: 유지). `--yes`, `OMA_YES`, CI 설치에서는 유지하며, `oma update`는 제거를 제안하지 않습니다.
3. `--preset`이 전달되면 그 값을 사용하고, 아니면 대화형 모드에서는 먼저 설치 프리셋을 묻습니다(채워진 스킬은 미세 조정하거나 Custom 선택으로 바꿀 수 있습니다). 비대화형 재설치에서는 저장된 `preset:`을 재사용하며, `--preset` 없는 첫 비대화형 설정은 모든 스킬을 설치합니다.
4. 백엔드가 선택된 경우 언어 변형을 요청합니다 (Python, Node.js, Rust, Other).
5. 설정할 CLI 도구를 묻습니다.
6. 레지스트리에서 최신 tarball을 다운로드합니다.
7. 공유 리소스, 워크플로우, 설정, 선택된 스킬을 설치합니다.
8. 선택된 벤더에 대한 벤더 적응을 설치합니다. 프로젝트와 HOME 수준 변경 사항은 [설치 효과](../getting-started/installation.md#what-the-installer-also-does-by-default)를 참고하세요.
9. CLI 심볼릭 링크를 생성합니다.
10. 권장 **전역** git 설정을 제안합니다 (opt-in 확인):
    - `rerere.enabled=true`: 멀티 에이전트 머지 충돌 해결 재사용
    - `init.defaultBranch=main`: 새 저장소의 기본 브랜치 일관성
    - `--yes` / CI에서는 전부 건너뛰고 수동 수정 힌트만 출력
11. 해당되는 경우 MCP 설정을 제안합니다.
12. `gh`가 인증되어 있으면 GitHub star를 제안합니다.

최종 요약은 선택한 스킬을 나열하고, 유지된 스킬과 조건부 분기를 포함해 실제로 존재하는 파일을 기준으로 참조된 스킬 매니페스트를 검사합니다. 워크플로우와 에이전트의 스킬 참조 중 누락되었거나 읽을 수 없는 항목을 보고하고 해당 설치 루트의 doctor 명령을 안내합니다. 이는 정적 매니페스트 검사이며 리소스 내용, 도구, 프로바이더, 실행 여부는 검증하지 않습니다.

**예시:**
```bash
cd /path/to/my-project
oma install --preset frontend
# Confirm the remaining runtime and provider choices
```

### doctor

CLI 설치 상태, MCP 설정, 스킬 상태를 검사합니다.

```text
oma doctor [--json] [--output <format>] [--profile]
```

**옵션:**

| 플래그 | 설명 |
|:-------|:-----|
| `--json` | JSON으로 출력합니다. 보고서의 `issues` 수가 0보다 크면 종료 코드 `1`로 끝납니다. |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |
| `--profile` | 프로필 상태 매트릭스를 표시합니다. 활성 `model_preset`과 `agents:` 오버라이드에서 해석한 에이전트별 모델 슬러그, CLI, 인증 상태를 보여줍니다. [에이전트별 모델](../guide/per-agent-models.md)을 참고합니다. |

**검사 항목:**
- CLI 설치: `claude`, `codex`, `qwen`, `agy`, `grok`, `kiro-cli`, `kimi`, `pi` (버전 및 경로). 없는 CLI는 `oma-config.yaml`의 `vendors:`에 있을 때만 문제로 셉니다.
- 각 CLI의 인증 상태.
- 설치된 각 CLI의 MCP 설정: 호스트가 읽는 파일 가운데 서버가 적힌 첫 번째 파일(프로젝트, 사용자 순).
- 설치된 스킬: 어떤 스킬이 있고 상태가 어떤지.
- 메모리 스토어 디렉토리: `.agents/state/memories/` 존재 여부 및 파일 수 (구버전 프로젝트는 레거시 `.serena/memories/` 경로로 폴백).
- 이중 설치 마커(프로젝트 vs 전역) 및 관련 경고.
- 권장 **전역** git 설정 (JSON의 `gitRecommended`):
  - `rerere.enabled=true`
  - `init.defaultBranch=main`
  - 불일치마다 이슈 합계(JSON의 `issues`)에 반영
- 프로젝트 벤더 컨텍스트 파일 (Codex, Qwen 또는 Claude Code ≥ 2.1.277이 설치된 경우 `AGENTS.md`의 OMA 블록).
- AgentMemory, state/hooks 상태, `oma-code`가 답할 수 있는 언어 및 관련 이슈 카운터.
- `vendors`에 적힌 벤더의 스킬과 워크플로우(JSON의 `hostSkills`): 각 벤더가 읽는 폴더에 빠진 것. 대부분은 `.agents/skills`를 읽고, Claude Code, Hermes, Kiro는 자체 폴더를 읽습니다. 빠진 것이 있는 폴더는 하나마다 이슈 합계에 포함되며, `oma link`가 채웁니다.
- 벤더 폴더의 오래된 항목: oma가 만든 링크와 파일. 벤더를 선택했는지와 무관합니다. 연결된 워크플로우나 스킬이 `.agents/`에 더 이상 없는 항목(JSON의 `danglingWrappers`)은 없는 파일을 열며, 하나마다 이슈 합계에 포함됩니다. 스킬이나 워크플로우를 한 번 더 표시하는 항목(JSON의 `secondEntries`)은 안내만 합니다. `oma link`가 둘 다 제거합니다.
- Git이 텍스트 파일로 쓴 링크(JSON의 `linkTexts`). 개발자 모드가 꺼진 Windows에서 생깁니다. 벤더는 그 자리에서 아무것도 찾지 못하고, OMA는 그 파일을 그대로 둡니다. 보고서는 해당 링크와 도움이 되는 명령을 알려 줍니다. [문제 해결](../guide/troubleshooting.md#find-your-error)을 참고하세요. 모두 합쳐 이슈 하나로 셉니다.
- 지원이 끝난 스킬(JSON의 `retiredSkills`): oma가 설치했지만 이번 릴리스에는 더 이상 포함되지 않는 스킬. 사용자가 수정했는지 디스크에서 확인할 수 없어서 그대로 두며, 보고서에 각 스킬을 제거하는 명령이 표시됩니다. 안내일 뿐 이슈로 세지 않습니다.
- 두 번 표시되는 스킬(JSON의 `pluginDuplicates`): Claude Code나 Codex의 oh-my-agent 플러그인이 켜져 있는데 `oma install`도 같은 스킬을 프로젝트나 사용자에게 설치한 경우입니다. 보고서는 해당 스킬 이름과 이 프로젝트에서 플러그인을 끄는 방법을 알려 줍니다. 아무것도 끄지 않으며 이슈로 세지 않습니다.
- Codex의 보고서(JSON의 `codexReports`): 프로젝트가 Codex를 쓰는데 사용자의 Codex 설정에서는 `.agents/results`와 `.agents/state`가 읽기 전용인 경우입니다. 보고서는 설정을 설명하는 [Codex 권한](../guide/codex-permissions.md) 페이지를 알려 줍니다. 이슈로 세지 않습니다.

**자동 복구:** 누락된 스킬이 감지되면 `doctor`가 대화형으로 설치를 제안합니다. 권장 git 설정이 없거나 다르면 install/update와 동일한 opt-in 전역 수정을 제안합니다. 터미널이 없거나 `CI=true` 또는 `OMA_YES=1`이면 아무것도 묻지 않고, 각 항목을 고치는 명령과 함께 보고만 합니다.

**예시:**
```bash
# Interactive text output
oma doctor

# JSON output for CI pipelines
oma doctor --json

# Pipe to jq for specific checks
oma doctor --json | jq '.clis[] | select(.installed == false)'

# Inspect the profile resolution matrix
oma doctor --profile
```

### update

레지스트리에서 최신 버전으로 스킬을 업데이트합니다.

```text
oma update [-f, --force] [--with-new-skills] [--ci] [-y, --yes] [--all] [--vendor <vendors>] [--preset <name>]
```

**옵션:**

| 플래그 | 설명 |
|:-------|:-----|
| `-f, --force` | 사용자가 커스터마이즈한 설정 파일(`oma-config.yaml`, `mcp.json`) 덮어쓰기 |
| `--with-new-skills` | 이번 릴리스에 새로 추가된 스킬을 설치합니다. 이 옵션이 없으면 저장된 설치 프리셋이 결정합니다(`all`은 새 스킬을 유지하고 엄선된 역할 번들은 유지하지 않습니다). 그 외에는 이미 설치된 스킬만 갱신합니다. |
| `--ci` | 비대화형 CI 모드로 실행 (프롬프트 건너뛰기, 일반 텍스트 출력) |
| `-y, --yes` | 프롬프트를 건너뜁니다. 벤더 범위는 그대로입니다. `--all`이나 `--vendor`를 주지 않으면 이미 있는 벤더 디렉토리만 업데이트합니다. |
| `--allow-downgrade` | 설치된 더 새로운 에셋을 이 오래된 CLI의 릴리스로 교체합니다. 이 옵션이 없으면 `oma update`는 먼저 CLI를 업데이트하고 멈추거나, 에셋을 쓰지 않고 실행할 명령과 함께 오류로 종료합니다(대화형 실행에서는 대신 확인을 물을 수 있습니다). |
| `--all` | 지원하는 모든 프로젝트 범위 벤더를 만들거나 업데이트합니다. |
| `--vendor <vendors>` | 특정 벤더를 만들거나 업데이트합니다. `claude,qwen`처럼 쉼표로 구분한 목록을 받습니다. |
| `--preset <name>` | 다시 적용하고 저장할 설치 프리셋(`all`, `engineer`, `researcher`, `marketing`)입니다. 없으면 저장된 `preset:`이 새 스킬 정책을 결정합니다. `oma update mcp --preset <name>`으로도 받으며, 이 경우 번들의 브라우저 초기값을 다시 적용합니다. |

**수행 내용:**
1. 실행 중인 CLI의 버전을 설치할 릴리스로 사용합니다(`bunx oh-my-agent@25.9.0 update`는 25.9.0을 설치합니다).
2. `.agents/skills/_version.json`의 로컬 버전과 비교합니다.
3. 이미 최신이면 종료합니다.
4. 해당 릴리스의 `agent-skills.tar.gz` 에셋을 다운로드하고, 체크섬을 검증한 뒤 추출합니다. 이 에셋이 없는 릴리스는 실행을 중단합니다.
5. 사용자가 커스터마이즈한 파일을 보존합니다(`--force` 제외).
6. `.agents/` 위에 새 파일을 복사합니다.
7. 보존된 파일을 복원합니다.
8. 벤더 적응을 업데이트하고 심볼릭 링크를 갱신합니다. 기본적으로 프로젝트에 이미 있는 벤더 디렉토리만 건드립니다. 같은 단계에서, 워크플로우나 스킬이 `.agents/`에 더 이상 없는 oma 래퍼를 모든 벤더 폴더에서 제거합니다. 선택하지 않은 벤더와 지원이 끝난 `.gemini/` 폴더도 포함합니다. 이 정리는 설치가 이미 최신일 때도 실행됩니다.
9. 권장 **전역** git 설정을 제안합니다 (install과 동일한 opt-in: `rerere.enabled`, `init.defaultBranch`). `--yes` / `--ci`이거나 터미널이 없으면 건너뜁니다.

**예시:**
```bash
# Standard update (preserves config)
oma update

# Force update (resets all config to defaults)
oma update --force

# CI mode (no prompts, no spinners)
oma update --ci

# CI mode with force
oma update --ci --force

# Update existing vendors without prompts
oma update --yes

# Create/update every supported project-scoped vendor
oma update --all

# Create/update only Claude and Qwen integrations
oma update --vendor claude,qwen

# Also refresh browser MCP selections
oma update mcp --ci
```

`oma update mcp`는 자체 `--yes`, `--ci`, `--all`, `--vendor <vendors>`, `--preset <name>` 옵션을 사용합니다. 선택한 프로젝트 범위 벤더에 대해 지원하는 브라우저 MCP 서버(Aside, Chrome DevTools, Firefox DevTools)를 선택합니다. `providers.code_intelligence`에 해당하는 MCP 항목도 동기화합니다.

### uninstall

선택한 설치 루트에서 OMA가 소유한 파일을 미리 확인하거나 제거합니다.

```bash
oma uninstall --dry-run
oma uninstall --yes
```

`--dry-run`은 파일을 바꾸지 않고 제거 목록을 출력합니다. `--yes`는 확인 프롬프트를 건너뜁니다. 이 명령은 `oma-config.yaml`, `mcp.json`과 사용자가 직접 작성한 스킬, 에이전트, 워크플로우, 규칙을 보존합니다.

호스트 폴더에서는 OMA의 훅, 플러그인, 생성된 에이전트와 규칙, `oma`로 시작하는 MCP 항목, `AGENTS.md`의 OMA 블록을 제거합니다. 같은 파일에 있는 사용자 항목은 그대로 남으며, 미리보기에서는 이런 파일을 `~`로 표시합니다. 권한, `env`, 브라우저 MCP 서버, `.gitignore` 줄, `.githooks/`처럼 OMA가 추가한 다른 설정도 그대로 남습니다.

AgentMemory 서비스, `oma-code`, 이전 버전이 Serena용으로 등록한 타이머는 이 머신의 모든 프로젝트가 함께 쓰므로 `oma uninstall --global`만 이를 제거합니다.

미리보기에서 계속 필요한 파일을 발견하면 중지하고 dry-run 결과를 검토용으로 보관합니다.

### link

다시 설치하지 않고 `.agents/` 원본에서 벤더 네이티브 파일을 재생성합니다.

```text
oma link [vendors...] [--dry-run] [--global]
```

`--dry-run`은 파일을 바꾸지 않고 쓰게 될 내용을 미리 보여줍니다.

**예시:**

```bash
# Preview the files link would write
oma link --dry-run

# Regenerate all configured vendors
oma link

# Regenerate only Claude and Codex files
oma link claude codex

# Regenerate the global install (~/.oma/.agents/) from any directory
oma link opencode --global
```

`--global`이 없으면 link는 `<cwd>/.agents/`를, 있으면 `~/.oma/.agents/`(또는 `$OMA_HOME/.agents/`)를 대상으로 삼습니다. `OMA_HOME`은 프로젝트 대상을 바꾸지 않습니다. [글로벌 설치](../guide/global-install.md)를 참고하세요.

**수행 내용:**
1. `.agents/agents/`에서 벤더 네이티브 에이전트 파일을 다시 만듭니다
2. 선택한 벤더의 훅과 로컬 설정을 갱신합니다
3. Claude Code를 포함해 설정된 모든 벤더의 `AGENTS.md` 통합 블록을 재생성합니다. `CLAUDE.md`와 `GEMINI.md`는 생성하지 않고 OMA 블록도 넣지 않습니다. Claude Code ≥ 2.1.277은 `AGENTS.md`를 직접 읽지만 `CLAUDE.md`가 있으면 `AGENTS.md`를 무시하므로, 사용자가 소유한 `CLAUDE.md`가 있을 때 link는 `@AGENTS.md` import 줄을 하나만 추가합니다. 해당 버전이 감지되거나 `vendors`에 `claude`가 없으면 `oma update`가 `CLAUDE.md`에 남은 레거시 OMA 블록도 제거합니다
4. 대부분의 벤더가 읽는 폴더인 `.agents/skills`에 각 워크플로우를 링크합니다. Claude Code, Hermes, Kiro는 이 폴더를 읽지 않으므로 스킬과 워크플로우 링크를 각자의 폴더에 만들고, 폴더가 없으면 만듭니다. Hermes의 폴더는 HOME에 있으며 `vendors`에 Hermes가 적혀 있을 때만 만듭니다.
5. 링크 대상 벤더뿐 아니라 모든 벤더 폴더에서 oma의 오래된 항목을 제거합니다. 워크플로우나 스킬이 더 이상 없는 링크와 생성된 파일이 대상이며, 벤더가 `.agents/skills`를 직접 읽으면 모든 항목이 대상입니다. 직접 작성했거나 수정한 파일은 그대로 둡니다. 그 파일이 더 이상 없는 워크플로우를 가리키면 안내에 파일 이름이 표시됩니다. `--dry-run`은 제거될 항목을 나열합니다
6. `.agents/mcp.json`에 있는 주소(`url`)로 연결하는 서버를 벤더마다 요구하는 형식으로 각 MCP 파일에 쓰고, 어디에서 로그인하는지 알려 줍니다. 같은 이름의 서버가 이미 있는 벤더에서는 그대로 두며, Cursor와 Antigravity는 공용 파일을 따릅니다. OMA가 Claude Code, Cursor 또는 Antigravity에 복사한 서버는 공용 파일에서 사라지면 제거됩니다. 단, 해당 항목을 직접 바꾼 경우에는 남습니다. 헤더나 주소에 키 또는 참조가 들어 있는 서버는 다른 벤더에 쓰지 않으며, link가 그 서버가 없는 벤더를 알려 줍니다

`.agents/agents/`, `.agents/skills/`, `.agents/rules/`, `.agents/mcp.json`, 훅 정의를 수정한 뒤에 실행하세요.

**모델 동작:**
- 같은 벤더 네이티브 디스패치는 생성된 벤더 에이전트 파일에 정의된 모델을 씁니다.
- 외부 폴백 디스패치는 `.agents/skills/oma-orchestration/config/cli-config.yaml`의 벤더별 `default_model`을 씁니다.

**디스패치 동작:**
- 대상 벤더가 현재 런타임과 같고 그 런타임이 네이티브 역할 에이전트를 지원하면 OMA는 네이티브 디스패치를 씁니다.
- 그렇지 않으면 `oma agent spawn`으로 폴백합니다.

### 기존 설치 다시 구성하기 {#setup-workflow}

`/setup` 워크플로우는 없습니다. 설치된 프로젝트를 바꾸려면 `oma install`을 다시 실행하거나, `oma update mcp`로 브라우저 MCP 서버를 선택합니다. 에이전트별 모델 해석은 `oma doctor --profile`로 확인합니다. 에이전트별 모델 고정은 `.agents/oma-config.yaml`의 `agents:` 아래에 있습니다([에이전트별 모델](../guide/per-agent-models.md)).

---

## 모니터링 및 메트릭 {#monitoring--metrics}

### stats

생산성 메트릭을 확인합니다.

```text
oma stats get [--json] [--output <format>]
oma stats reset [--json] [--output <format>]
```

**옵션:**

| 플래그 | 설명 |
|:-------|:-----|
| `--json` | JSON으로 출력 |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |

**추적되는 메트릭:**
- 세션 수
- 사용된 스킬 (빈도 포함)
- 완료된 태스크
- 총 세션 시간
- 변경된 파일, 추가된 줄, 제거된 줄
- 마지막 업데이트 타임스탬프

**비용 텔레메트리** (`.agents/state/memories/` 아래의 모든 `session-cost-*.md` 파일을 합산):
- 기록된 토큰 (실제 네이티브 사용량과 프롬프트 길이 추정치를 구분해 표시)
- 총 스폰 수
- 예약된 스폰 및 일부만 네이티브 사용량을 포함하는 실행
- 벤더별 단가 표를 사용한 추정 USD (이 추정치는 실제 토큰 수와 별도입니다)
- 벤더별 내역 (토큰 · 스폰 · USD)

USD 추정치는 실제 청구 금액과 정확히 일치하지 않습니다. 기록된 토큰 사용량이나 스폰 횟수가 상한에 도달했을 때 다음 스폰을 차단하려면 `.agents/oma-config.yaml`에서 `session.quota_cap`을 설정합니다. 네이티브 사용량이 빠진 경우에도 명시적 추정치는 유지되며, 실행 중인 자식 프로세스는 중단되지 않습니다. [세션 쿼터 상한](../guide/configuration-reference.md#session-quota-caps)을 참고하세요.

메트릭은 `.agents/state/metrics.json`에 저장되며, 레거시 `.serena/metrics.json`이 있으면 함께 읽습니다. 데이터는 git 통계와 메모리 파일에서 수집됩니다.

**예시:**
```bash
# View current metrics
oma stats get

# JSON output
oma stats get --json

# Reset all metrics
oma stats reset
```

### recap

Claude, Codex, Antigravity, Qwen, Cursor, Grok 세션에 걸친 AI 도구 대화 이력을 요약합니다.

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

**옵션:**

| 플래그 | 설명 | 기본값 |
|:-----|:-----------|:--------|
| `--window <period>` | 시간 구간: `1d`, `3d`, `7d`, `2w`, `30d` | `1d` |
| `--date <date>` | 특정 날짜(`YYYY-MM-DD`). `--window`보다 우선합니다 | |
| `--since <date>` | 기간의 첫날(`YYYY-MM-DD`). `--window`, `--date`와 함께 쓸 수 없습니다 | |
| `--until <date>` | 기간의 마지막 날, 그날 포함(`YYYY-MM-DD`). `--since`가 필요합니다 | 오늘 |
| `--tool <tools>` | 쉼표로 구분한 필터: `grok,claude,codex,qwen,cursor,antigravity` | 전체 |
| `--top <n>` | 상위 N개 프로젝트와 주제 표시 | |
| `--sort <metric>` | `count` 또는 `duration` 기준 정렬 | `count` |
| `--mermaid` | Mermaid 간트 차트로 출력 | |
| `--graph` | 브라우저에서 인터랙티브 그래프 열기 | |
| `--json` / `--output <format>` | 기계 판독 가능한 출력 | `text` |

**예시:**

```bash
oma recap                                     # Today (1d)
oma recap --window 7d                         # 최근 7일
oma recap --date 2026-04-20 --tool grok,claude
oma recap --window 7d --mermaid > week.mmd
oma recap --window 30d --graph                # Interactive browser graph
oma recap --since 2026-04-13 --until 2026-04-19  # One week, both days included
```

### retro

메트릭과 트렌드가 포함된 엔지니어링 회고입니다.

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

**인자:**

| 인자 | 설명 | 기본값 |
|:-----|:-----|:-------|
| `window` | `<n>h`, `<n>d`, `<n>w` 형식의 시간 구간(예: `24h`, `7d`, `2w`)입니다. 월 단위는 받지 않으므로 `30d`를 사용합니다. | 최근 7일 |

**옵션:**

| 플래그 | 설명 |
|:-------|:-----|
| `--json` | JSON으로 출력 |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |
| `--compare` | 현재 구간과 같은 길이의 직전 구간 비교 |

**표시 내용:**
- 공유하기 좋은 한 줄 요약 (메트릭)
- 요약 테이블 (커밋, 변경된 파일, 추가/제거된 줄, 기여자)
- 이전 회고 대비 트렌드 (이전 스냅샷이 존재하는 경우)
- 기여자 리더보드
- 커밋 시간 분포 (시간별 히스토그램)
- 작업 세션
- 커밋 타입 분류 (feat, fix, chore 등)
- 핫스팟 (가장 많이 변경된 파일)

부분 클론(`git clone --filter=blob:none`)에서는 줄 수를 표시하지 않습니다(JSON에서는 `null`). 줄 수를 세려면 Git이 예전 파일 내용을 내려받아야 하기 때문입니다.

**예시:**
```bash
# Last 7 days (default)
oma retro

# Last 30 days
oma retro 30d

# Last 2 weeks
oma retro 2w

# Compare with previous period
oma retro 7d --compare

# JSON for automation
oma retro 7d --json
```

---

## 전역 홈, 세션, 로컬 프로필 {#global-home-sessions-and-local-profiles}

### home migrate

OMA가 소유한 전역 정의와 런타임 메타데이터를 통합 홈으로 복사합니다.

```bash
oma home migrate --dry-run --json
oma home migrate --json
oma schedule sync
```

`OMA_HOME`은 전역 저장 루트를 선택하며 기본값은 `~/.oma`입니다. 정의는 그 아래 `.agents/`를, 예약 작업은 `schedule/`을, vault 키 이름 인덱스는 `state/`를 사용합니다. 프로필 저장소는 `OMA_STATE_HOME`이 다른 프로필 루트를 명시적으로 선택하지 않는 한 `u/`를 사용합니다.

마이그레이션은 원본 내용을 보존하고, 동일한 사본은 건너뛰고, vault 키 이름을 병합하며, 대상 충돌이나 사용 중인 데이터를 보고합니다. 검증된 OMA 소유 스킬 디렉토리는 이전 탐색 경로가 마이그레이션된 사본을 가리키는 관리 링크로 바뀌기 전에 `$OMA_HOME/backup/legacy-global-skills/` 아래에 보관될 수 있습니다. 사용자 스킬과 외부 링크는 그대로 둡니다. 벤더 인증, OS 키체인 시크릿, 외부 메모리 데이터는 옮기지 않습니다. 전역 install/update는 이 마이그레이션을 자동으로 실행합니다. OS 작업 등록은 별개이므로, 예약 작업이 있으면 마이그레이션 뒤에 `oma schedule sync`를 실행합니다.

### state list

현재 프로젝트의 OMA 워크플로우 세션을 나열합니다. 명시적인 전역 탐색은 선택한 로컬 프로필 안에서 여러 프로젝트의 세션을 나열합니다.

```bash
oma state list
oma state list --all-projects --json
oma state list --all-projects --project /path/to/project
oma state list --all-projects --search migration
```

`--all-projects`는 읽기 전용입니다. 세션 활성화나 유지보수와 함께 사용할 수 없습니다. 일반 세션 읽기와 쓰기는 프로젝트 범위를 유지합니다. 다른 저장소의 레거시 세션은 통합 목록에 나타나기 전에 먼저 홈 저장소로 마이그레이션해야 합니다.

### profile

`~/.oma/u/<slot>/` 아래의 로컬 저장 프로필을 관리합니다. 슬롯은 음이 아닌 10진 정수이며 모델 프리셋이나 프로바이더 로그인 계정과는 별개입니다.

```bash
oma profile list --json
oma profile create 1
oma profile show
eval "$(oma profile use 1 --shell zsh)"
oma profile show
oma profile run 1 -- oma state list --all-projects --json
```

`profile use`는 셸 활성화 코드를 출력하며, 이를 평가하면 현재 셸에 `OMA_PROFILE`이 설정됩니다. 명령만 단독으로 실행해서는 부모 셸을 바꾸지 않고, 이미 실행 중인 애플리케이션도 바꾸지 않으며, 별도의 CLI 전용 기본값도 저장하지 않습니다. 활성화한 셸에서 시작한 CLI 명령과 벤더 훅은 같은 프로필을 상속합니다. 기본 프로필은 `0`이며, 저장소는 `OMA_HOME`(기본값 `~/.oma`)을 따릅니다. 명시적인 `OMA_STATE_HOME`은 프로필 저장소만 덮어씁니다. `profile run <slot> -- <command> [args...]`는 해당 명령과 그 자식 프로세스에만 프로필을 선택합니다. 구분 기호 덕분에 `--help`, `--json` 같은 자식 옵션이 자식 명령에 그대로 연결됩니다.

---

## 에이전트 관리 {#agent-management}

### agent spawn

서브에이전트 프로세스를 생성합니다.

```text
oma agent spawn <agent-id> <prompt> <session-id> [--vendor <vendor>] [-w <workspace>] [--isolation <mode>]
```

**인자:**

| 인자 | 필수 | 설명 |
|:-----|:-----|:-----|
| `agent-id` | 예 | 에이전트 타입. `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` 중 하나 |
| `prompt` | 예 | 태스크 설명. 인라인 텍스트 또는 파일 경로 가능. |
| `session-id` | 예 | 세션 식별자 (예: `20260324-143000` 또는 워크플로우 실행의 `sid`) |

**옵션:**

| 플래그 | 설명 |
|:-------|:-----|
| `--vendor <vendor>` | CLI 벤더 오버라이드: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi` |
| `-w, --workspace <path>` | 에이전트의 작업 디렉토리. 생략하거나 `.`로 설정하면 `apps/web`처럼 그 역할이 흔히 쓰는 폴더 중 처음 찾은 것을 쓰고, 없으면 현재 디렉토리를 씁니다. |
| `--resumed-from <run-id>` | 재시도를 선행 run ID에 연결합니다. |
| `--task-id <id>` | 세션 계획의 태스크 ID입니다. 기본값은 에이전트 ID입니다. |
| `--isolation <mode>` | 스폰별 격리 모드입니다. 현재 `worktree`를 지원하며, `${tmpdir}/oma-worktrees/{sessionId}/{agentId}`에 `oma/{sessionId}/{agentId}` 브랜치로 새 git 워크트리를 만들고 거기서 에이전트를 실행합니다. 종료 후에도 워크트리는 에이전트의 변경이 커밋되지 않은 채로 남으며, 확인·커밋·머지·폐기 명령을 출력합니다(자동 머지는 하지 않습니다). |
| `--read-only` | 리뷰어용입니다. 에이전트는 파일을 바꾸지 않고, 마지막 메시지가 `.agents/results/`에 보고서로 저장됩니다. `claude`, `codex`, `grok`, `qwen`은 [`agent review`](#agent-review)의 옵션으로 시작합니다. 이런 에이전트가 할 수 있는 일과 필요한 버전도 그 절에 있습니다. `pi`는 편집 도구와 셸 도구 없이 시작합니다. 다른 벤더는 설정에 `read_only_flag`가 있어야 하며, 없으면 거부됩니다. |
| `--fallback-vendors <vendors>` | 설정된 CLI 벤더를 최대 3개까지 쉼표로 구분해 순서대로 나열한 체인을 명시적으로 선택합니다. 이어서 실행하려면 인식된 쿼터/속도 제한/일시적 실패가 발생했고, 안전하게 인계할 수 있는 최신 체크포인트가 있어야 합니다. |
| `--no-recheck` | 실행을 마무리할 때 누락되거나 오래된 검사를 실행하지 않습니다. 이 옵션이 없으면 상위 프로세스가 에이전트 샌드박스 밖에서 호출자 권한으로 해당 검사를 실행합니다. |

**벤더 해석 순서:** `--vendor` 플래그 > `oma-config.yaml`의 `agents:` 오버라이드 > 활성 `model_preset`의 에이전트 기본값.

**프롬프트 해석:** 프롬프트 인자가 기존 파일의 경로이면 파일 내용이 프롬프트로 사용됩니다. 그렇지 않으면 인자가 인라인 텍스트로 사용됩니다. 실행 정책, 결과 계약, 그 벤더에만 필요한 내용이 자동으로 추가됩니다.

**종료 코드:**

| 코드 | 의미 |
|:-----|:--------|
| `0` | 실행 기록이 `completed`로 끝났습니다. |
| `3` | 벤더 프로세스는 0으로 종료했지만 실행이 검증된 `completed` 실행으로 끝나지 않았고(예: `partial`, `blocked`, `failed`), 코드 `spawn.incomplete-result`인 `blocker.raised` 이벤트가 기록됩니다. `--fallback-vendors`의 후속 벤더를 시작할 수 없을 때도 반환합니다. 스폰이 완료된 것으로 취급하지 마세요. 이유와 결과 파일 경로를 출력합니다. |
| `130` | 중단되었습니다(Ctrl+C 또는 SIGTERM). |
| 그 외 | 벤더 프로세스 자체가 실패했으며, 그 종료 코드를 그대로 전달합니다. |

`completed` 여부를 결정하는 실행 기록과 클레임은 [에이전트 결과 및 재개](../guide/agent-results-and-resume.md)를 참고합니다.

**예시:**
```bash
# Inline prompt, auto-detect workspace
oma agent spawn backend "Implement /api/users CRUD endpoint" 20260324-143000

# Prompt from file, explicit workspace
oma agent spawn frontend ./prompts/dashboard.md 20260324-143000 -w ./apps/web

# Override vendor to Claude
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude -w ./api

# Allow a prepared task handoff to another configured vendor
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude --fallback-vendors codex,qwen -w ./api

# Mobile agent with auto-detected workspace
oma agent spawn mobile "Add biometric login" 20260324-143000

# Run inside an isolated git worktree (useful for hypothesis spawns or
# when parallel agents would touch shared files)
oma agent spawn backend "Try a Drizzle-based rewrite" 20260324-143000 --isolation worktree
```

**벤더 페일오버:** 폴백 후보는 설치된 CLI 설정에 벤더 항목이 있어야 합니다. 각 시도는 대상 벤더의 모델 설정을 사용하며 기존 세션 쿼터 검사를 거칩니다. `pi` 멀티 프로바이더 프록시는 이번 초기 벤더 폴백 기능에서 제외됩니다. 추가 프로바이더 자격 증명이나 유료 API 경로는 만들지 않습니다.

페일오버를 켜면 태스크는 `.agents/results/` 아래에 실행별 안전 인계 기록을 준비하라는 지시를 받습니다. 후속 벤더는 그 기록을 읽고 워크스페이스를 확인한 뒤 남은 작업을 이어갑니다. 쓸 수 있는 체크포인트 없이 쿼터가 소진되면 검토 필요 기록을 남기고 멈춥니다. 취소, 일반적인 태스크 실패, 완료된 실행은 다른 시도를 시작하지 않습니다. `--read-only`도 체크포인트 요구 사항을 면제하지 않습니다.

세션 이벤트에는 전환 이유와 출발·대상 벤더가 기록됩니다. 각 시도는 고유한 실행 ID를 가지며, 후속 시도는 이전 시도에 연결됩니다. 이는 `oma agent spawn`이 실행한 하위 프로세스에 적용되며, 벤더 앱에서 이미 진행 중인 대화형 대화를 자동으로 전환하지는 않습니다. `--fallback-vendors`를 생략하면 평소처럼 단일 벤더로 실행합니다.

### agent status

하나 이상의 서브에이전트 상태를 확인합니다.

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

**인자:**

| 인자 | 필수 | 설명 |
|:-----|:-----|:-----|
| `session-id` | 예 | 확인할 세션 ID |
| `agent-ids` | 아니요 | 공백으로 구분된 에이전트 ID 목록. 생략 시 출력 없음. |

**옵션:**

| 플래그 | 설명 | 기본값 |
|:-------|:-----|:-------|
| `--project-root <path>` | 실행 기록, 메모리, PID 파일을 확인할 프로젝트 | 현재 디렉토리 |

**상태 값:**
- `running`, `completed`, `partial`, `blocked`, `failed`: 세션에서 해당 에이전트의 최신 실행 기록 상태입니다. `finish`와 `spawn`의 마지막에 OMA가 클레임의 누락되거나 오래된 검사를 실행하는 동안에도 `running`이 표시됩니다. 실행 프로세스가 사라진 `running` 기록은 `failed`로 보고합니다. 역할의 짧은 이름과 긴 이름(`backend`, `backend-engineer`)은 같은 실행을 찾습니다.
- `stale`: 실행은 `completed`로 기록되었지만 그 증거가 더 이상 검증되지 않습니다.
- `legacy-<status>`, `unverified`, `legacy-completed`: 실행 기록이 없을 때 예전 `result-<agent>.md` 파일이나 임시 상태 파일에서 읽은 값입니다.
- PID 파일 기반 `running` / `crashed`: 프로세스가 살아 있거나 사라졌습니다.
- `not-found`: 실행 기록, 결과 파일, 상태 파일, PID 파일을 하나도 찾지 못했습니다.

**출력 형식:** 에이전트당 한 줄: `{agent-id}:{status}`

**예시:**
```bash
# Check specific agents
oma agent status 20260324-143000 backend frontend

# Output:
# backend:running
# frontend:completed

# Check another project
oma agent status 20260324-143000 qa --project-root /path/to/project
```

### agent review

외부 AI CLI(codex, claude, qwen, grok)를 사용하여 코드 리뷰를 실행합니다.

```text
oma agent review [--vendor <vendor>] [-p <prompt>] [-w <path>] [--no-uncommitted]
```

**옵션:**

| 플래그 | 설명 |
|:-------|:-----|
| `--vendor <vendor>` | 사용할 CLI 벤더: `codex`, `claude`, `qwen`, `grok`. 설정에서 해석한 벤더가 지원되지 않으면 `codex`가 기본값입니다. |
| `-p, --prompt <prompt>` | 사용자 정의 리뷰 프롬프트. 생략하면 기본 코드 리뷰 프롬프트가 사용됩니다. |
| `-w, --workspace <path>` | 리뷰할 경로. 기본값은 현재 작업 디렉토리. |
| `--no-uncommitted` | 커밋된 변경 사항만 리뷰합니다. 기본 브랜치에 없는 커밋이 대상이며, 없으면 마지막 커밋을 리뷰합니다. |

**수행 내용:**
- 새 세션에서 실행합니다. `--session-id`를 지정하면 그 세션에서 실행합니다.
- `codex`의 경우: 네이티브 `codex review` 서브커맨드를 사용합니다.
- `claude`, `qwen`, `grok`의 경우: 프롬프트 기반 리뷰 요청을 구성하고 리뷰 프롬프트와 함께 CLI를 호출합니다.
- 기본적으로 작업 디렉토리의 커밋되지 않은 변경 사항을 리뷰합니다. Git이 아직 추적하지 않는 파일도 포함합니다.
- `--no-uncommitted` 사용 시 기본 브랜치(`origin/HEAD`, 없으면 `main` 또는 `master`)에서 갈라진 이후의 커밋을 리뷰합니다. 푸시를 마친 기본 브랜치처럼 그런 커밋이 없으면 마지막 커밋을 리뷰합니다. 커밋되지 않은 변경 사항은 제외합니다.

**리뷰어가 할 수 있는 일:**

리뷰는 어떤 파일도 변경하지 않습니다. 각 CLI는 저장소 전체를 읽고 `git diff`, `git show`, `git log`, `git status`를 확인 없이 실행할 수 있는 범위에서 가장 제한된 모드로 시작합니다. 벤더의 `auto_approve_flag`는 사용하지 않습니다. 표보다 오래된 버전은 오류와 함께 거부합니다.

| 벤더 | 필요한 버전 | 쓰기를 막는 방법 |
|:-----|:-----|:-----------|
| `codex` | 0.163.0 이상 | 읽기 전용 샌드박스. Codex 설정과 관계없이 적용됩니다. 앱과 플러그인은 꺼집니다. |
| `claude` | 2.1.323 이상 | 편집 도구가 없습니다. 명령은 Claude Code의 샌드박스 안에서 실행되며, 저장소는 읽기 전용이고 네트워크는 차단됩니다. |
| `qwen` | 0.21.5 이상 | 편집 도구가 없는 플랜 모드. 읽기만 하는 명령만 실행됩니다. |
| `grok` | 1.0.114 이상 | 읽기 전용 샌드박스. 편집 도구도 없습니다. npm의 버전이며, 설치 프로그램으로 설치한 Grok은 이를 `public`으로 표시합니다. |

- 리뷰어가 쓸 수 있는 MCP 도구는 `oma-code`의 읽기 전용 도구뿐입니다. `gortex` 또는 `serena`를 선택하면 `rg`, `grep`, `find`로 검색합니다.
- Linux에서 `claude`의 샌드박스에는 `bubblewrap`과 `socat`이, `grok`의 샌드박스에는 `bubblewrap`이 필요합니다. `bubblewrap`이 없으면 Grok은 시작하지 않습니다. Claude Code는 샌드박스가 꺼져 있다고 알린 뒤, 읽기만 하는 명령과 사용자 설정이 허용한 명령만 실행합니다.
- Windows에서는 `claude`와 `grok`에 이런 샌드박스가 없습니다. 사용자 설정이 허용한 명령은 여전히 파일을 변경할 수 있습니다. OMA는 리뷰를 시작할 때 이를 알립니다.
- 두 가지 빈틈이 남습니다. 사용자 설정이 `sandbox.excludedCommands`에 적어 두고 규칙으로도 허용한 명령은 Claude Code가 샌드박스 밖에서 실행합니다. Linux에서는 Grok의 명령이 파일 권한을 변경할 수 있습니다.
- Grok은 확인이 필요한 첫 명령에서 리뷰를 끝냅니다. 예를 들어 `>`로 파일에 쓰는 명령이 그렇습니다. 그러면 OMA는 리뷰가 완료되지 않았다고 알리고 종료 코드 1로 종료합니다.

**예시:**
```bash
# Review uncommitted changes with default vendor
oma agent review

# Review with codex (uses native codex review command)
oma agent review --vendor codex

# Review with claude using a custom prompt
oma agent review --vendor claude -p "Focus on security vulnerabilities and input validation"

# Review a specific path
oma agent review -w ./apps/api

# Review only committed changes (skip working tree)
oma agent review --no-uncommitted

# Review committed changes in a specific workspace with qwen
oma agent review --vendor qwen -w ./apps/web --no-uncommitted
```

### goal set

활성 지속 워크플로우(oma-mode, ultrawork, work)에 목표 계약을 붙입니다. 이 계약은 지속 모드 Stop 훅이 기계적으로 강제하므로, 완료 여부가 더 이상 모델의 판단에 달려 있지 않습니다.

```text
oma goal set [--workflow <name>] [--session-id <id>] [--gate <keyword>] [--budget-minutes <n>] [--end <status> --reason <text>] [--description <text>]
```

`--gate`, `--budget-minutes`, `--end`, `--description` 중 하나 이상을 전달해야 합니다. 그렇지 않으면 명령이 `Nothing to set`으로 실패합니다. 용어집의 [지속 워크플로우](../getting-started/glossary.md#persistent-workflow)와 [정지 게이트](../getting-started/glossary.md#stop-gate)를 참고합니다.

**옵션:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--gate <keyword>` | 결정론적 정지 게이트로 `typecheck`, `test`, `lint` 중 하나입니다. 같은 이름의 package.json 스크립트로 연결되며 셸 없이 argv 배열로 실행합니다. 설정된 동안 Stop 훅은 **이 스크립트가 통과할 때만** 워크플로우 종료를 허용하고, 실패하면 출력 끝부분과 함께 차단해 에이전트가 무엇을 고쳐야 할지 알게 합니다. 자유 형식 명령은 거부합니다. 게이트 값은 에이전트가 쓸 수 있는 상태 파일에 있으므로, 임의 문자열을 실행하면 권한 계층을 우회하게 되기 때문입니다. |
| `--budget-minutes <n>` | 워크플로우 활성화 시점부터 재는 wall-clock 예산입니다. 이를 넘기면 Stop 훅이 워크플로우를 비활성화하고 솔직하게 부분 완료로 멈추도록 허용합니다(기계 판정이며, 세션 이벤트 기록에 `gate: "budget"`과 함께 `gate.failed`로 남습니다). |
| `--end <status>`, `--reason <text>` | 완료되지 않은 실행을 `partial` 또는 `failed`로 끝내고 무엇 때문에 끝났는지 남깁니다. 다음 종료 때 게이트를 실행하지 않고 워크플로우를 끝내며(Orca 안에서도 같습니다), 그 이유와 함께 실패로 기록합니다. 완료된 실행은 `--gate`로 증명합니다. |
| `--description <text>` | 목표에 대한 사람용 설명입니다. 정보 제공 목적으로만 씁니다. |
| `--workflow <name>` | 여러 지속 워크플로우가 활성일 때 대상 워크플로우를 지정합니다. |
| `--session-id <id>` | 대상 실행입니다. 그 실행의 세션 ID나 상태 파일의 벤더 세션 ID 접미사를 지정합니다. `--end`를 쓸 때와 여러 지속 워크플로우가 활성일 때 필요합니다. |

**동작 참고:**
- 게이트 통과 → 워크플로우가 비활성화되고 `gate.passed`가 발생하며 종료가 허용됩니다.
- 게이트 실행마다 25초 예산이 있습니다(`OMA_GATE_TIMEOUT_MS`로는 줄이기만 할 수 있습니다). 게이트 실패와 타임아웃은 모두 강화 한도(5회)에 반영되므로, 계속 실패하는 게이트가 종료를 영원히 막을 수는 없습니다. `test` 스크립트가 이 예산 안에 넉넉히 끝날 때만 `--gate test`를 사용합니다.
- 세션이 서브에이전트나 백그라운드 명령을 기다리는 동안과 [Orca 안](../core-concepts/parallel-execution.md#inside-orca)에서는 종료를 허용하고 게이트를 실행하지 않습니다. `--budget-minutes`는 그때도 적용됩니다.
- 게이트 통과나 `--end`로 워크플로우가 끝나기 전에, Stop 훅은 그 실행이 기록하지 않은 필수 결정을 한 번 묻습니다. 같은 목록을 [`state verify`](#state)로 볼 수 있습니다.
- 목표 계약이 없으면 지속 모드는 이전과 똑같이 동작합니다(강화 프롬프트만). 계약은 전적으로 선택 사항입니다.

**예시:**
```bash
# Near the end of /ultrawork: the session may end only when typecheck passes
oma goal set --gate typecheck

# Bound an autonomous run: stop honestly after 2 hours even if incomplete
oma goal set --workflow ultrawork --budget-minutes 120

# A limit ended the run before it was complete
oma goal set --session-id 20261225-101500 --end partial --reason "no review round is left"
```

### goal cycle

리뷰를 한 번 더 할 수 있는지 알려 줍니다. 변경 하나에 리뷰는 2라운드까지이고, 수정하면 두 번째 라운드가 필요합니다. 답은 그 리뷰의 실행 영수증에서 나오므로 누가 세어 둘 필요가 없고, 물어봐도 바뀌는 것이 없습니다. `/work`, `/ultrawork`, `/review`는 지적 사항을 고치게 하기 전에 이 명령으로 확인합니다.

```text
oma goal cycle --session-id <id> --task-id <id> [--max <n>]
```

**옵션:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--session-id <id>` | 리뷰가 실행되는 세션입니다. `/ultrawork`와 `/review`에서는 `{sessionId}-reviews`입니다. 필수입니다. |
| `--task-id <id>` | 리뷰의 태스크 ID입니다. 필수입니다. |
| `--max <n>` | 변경 하나에 허용할 리뷰 라운드 수입니다. 기본값은 `2`입니다. |

**동작 참고:**
- 끝까지 마친 리뷰 실행 하나가 한 라운드입니다. 중간에 끊긴 실행은 세지 않지만, 시도가 3회(또는 계획의 `max_attempts`)에 이르면 역시 남은 라운드가 없습니다.
- 계획을 이어받은 새 세션(`lineage_id`)에서도 처음부터 다시 세지 않습니다.

**종료 코드:** 라운드를 더 시작할 수 있으면 `0`, 남은 라운드가 없으면 `3`, 답할 수 없으면(예: 계획에 그 태스크가 없음) `1`.

**예시:**
```bash
oma goal cycle --session-id 20261225-101500-reviews --task-id verify
# Review round 2/2 may start: 1 finished, 1 of 3 attempts used.
```

### run worktrees

계획의 태스크마다 폴더와 브랜치를 따로 만들어, 에이전트들이 서로의 파일을 건드리지 않고 동시에 작업하게 합니다. 지금 시작할 수 있는 태스크가 모두 대상입니다. `oma run merge`를 할 때마다 다시 실행하세요.

```text
oma run worktrees --session-id <id> [--task-id <ids...>]
```

**옵션:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--session-id <id>` | 계획 `.agents/results/plan-{sessionId}.json`의 세션입니다. 필수입니다. |
| `--task-id <ids...>` | 이 태스크만 대상으로 합니다. 이미 병합됐지만 수정이 필요한 태스크에도 씁니다. |

**동작 참고:**
- 폴더는 저장소 옆 `{repository}-{sessionId}-{taskId}`에 `oma/{sessionId}/{taskId}` 브랜치로 생기고, 현재 브랜치의 마지막 커밋에서 시작합니다. 커밋하지 않은 변경은 들어 있지 않으며, 명령이 그 파일 이름을 알려 줍니다.
- 계획과, `docs/plans/`와 `.agents/results/api-contracts/`에서 Git이 무시하는 파일은 들어 있지만, 설치된 패키지와 `.env` 파일은 없습니다.
- `qa`, `design`, `judge`, `explore` 역할은 파일을 고치지 않으므로 폴더를 만들지 않습니다. 실패한 태스크의 폴더는 다음 시도를 위해 남습니다.

### run merge

끝난 태스크가 폴더에 남긴 변경을 커밋하고, 의존성 순서대로 현재 브랜치에 병합한 뒤, 합친 결과에서 계획의 검사를 실행합니다.

```text
oma run merge --session-id <id> [--yes]
```

**옵션:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--session-id <id>` | 계획의 세션입니다. 필수입니다. |
| `-y, --yes` | 묻지 않고 커밋을 씁니다. 에이전트는 사용자가 동의했을 때만 이 옵션을 쓸 수 있습니다. 이 옵션이 없으면 무엇을 할지 보여 주고 묻습니다. 터미널이 없으면 아무것도 바꾸지 않고 `1`로 끝납니다. |

**동작 참고:**
- `oma agent spawn --isolation worktree`, Claude Code, Orca가 만든 worktree도 병합합니다. 어디서 작업했는지는 태스크의 실행 기록에 나와 있습니다.
- 태스크 제목이 커밋 메시지가 됩니다. 커밋은 사용자의 Git 이름과 이메일로 만들어지고, 프로젝트의 Git 훅과 `scm.merge_invariants`를 거칩니다. 공동 작성자 줄은 `scm.co_author`가 요구할 때만 붙습니다. push는 하지 않습니다.
- 사용자의 변경이 커밋되지 않았거나, 새 파일이 양쪽에 모두 있거나, 태스크가 비밀 값으로 보이는 파일이나 `scope` 밖의 파일을 남겼으면 첫 커밋 전에 멈추고 그 파일을 알려 줍니다.
- 충돌은 사용자의 폴더에 열린 채로 남습니다. 해결해서 커밋하고 명령을 다시 실행하면 남은 태스크부터 이어 갑니다. `git merge --abort`로 병합을 되돌릴 수도 있습니다.
- 에이전트가 쓴 보고서, 계획, 계약은 프로젝트로 복사됩니다. `oma run worktrees`가 만든 폴더는 병합이 끝나면 삭제됩니다. Git이 무시하는 파일이 그 폴더에만 있으면 남겨 둡니다.

**종료 코드:** 끝난 작업이 모두 병합되고 검사를 전부 통과하면 `0`, 끝나지 않은 태스크, 충돌, 실패한 검사처럼 남은 일이 있으면 `1`.

**예시:**
```bash
oma run worktrees --session-id 20261225-101500
# task-1  backend   created  /projects/shop-20261225-101500-task-1  on oma/20261225-101500/task-1
# task-2  frontend  waits for task-1
oma agent spawn backend "Build the login API" 20261225-101500 --task-id task-1 -w ../shop-20261225-101500-task-1
oma run merge --session-id 20261225-101500
```

---

## 예약 에이전트 {#scheduled-agents}

### 예약 작업 수명 주기 {#schedule-lifecycle}

예약 작업은 아래 명령을 거쳐 진행됩니다. 각 실행을 발동하는 것은 실행 중인 `oma` 프로세스가 아니라 OS 스케줄러입니다.

```mermaid
flowchart TD
  create["oma schedule create"] --> dry{"--dry-run?"}
  dry -->|yes| preview["Print the resolved cron; write nothing"]
  dry -->|no| rounded{"--every rounded without --accept-rounded?"}
  rounded -->|yes| refuse["Fail and ask for --accept-rounded"]
  rounded -->|no| envfile["Write the optional --env file"]
  envfile --> osjob["Register OS job dev.oma.sch_ID"]
  osjob --> manifest["Write the manifest entry"]
  manifest --> fire["OS scheduler runs: oma schedule run ID"]
  fire --> expired{"Recurring job past --expires-after?"}
  expired -->|yes| remove["Remove the job"]
  expired -->|no| spawn["oma agent spawn, 1-hour timeout"]
  spawn --> runlog["Write run log and update lastFiredAt"]
  runlog --> once{"--once job that exited 0?"}
  once -->|yes| remove
  once -->|no| fire
```

| 단계 | 트리거 | 동작 | 기록 위치 |
|:------|:-------------|:-------------|:------------|
| 미리보기 | `schedule create ... --dry-run` | cron 표현식을 해석하고 `--every` 반올림 안내가 있으면 출력합니다 | stdout만 |
| 등록 | `schedule create` | 요청 시 `--env` 파일을 쓰고, OS 작업을 등록한 다음, 매니페스트 항목을 씁니다 | OS 스케줄러; `~/.oma/schedule/schedules.json`; `~/.oma/schedule/env/<id>` |
| 발동 | OS 스케줄러 | `oma schedule run <id>`를 실행합니다. `--expires-after` 기간이 지난 반복 작업은 실행하지 않고 제거합니다 | — |
| 실행 | `schedule run` | 1시간 타임아웃으로 해당 작업의 `oma agent spawn`을 실행합니다 | `~/.oma/schedule/runs/<id>/` |
| 기록 | `schedule run` | `lastFiredAt`을 갱신합니다. `--once` 작업은 실행이 0으로 종료한 뒤에만 제거합니다 | 매니페스트 |
| 점검 및 복구 | `schedule list`, `schedule sync` | 매니페스트를 OS 스케줄러와 비교하고 드리프트를 복구합니다 | — |
| 제거 | `schedule delete <id>` | 매니페스트와 OS 스케줄러에서 작업을 제거합니다 | — |

`~/.oma`는 기본 `OMA_HOME`입니다. 작업이 발동하지 않는 등의 증상은 [문제 해결](../guide/troubleshooting.md)을 참고합니다.

### schedule create

예약 에이전트 작업을 등록합니다. `--cron`과 `--every` 중 정확히 하나가 필요합니다.

```text
oma schedule create <agent-id> <prompt> (--cron <expr> | --every <phrase>) [--vendor <vendor>] [-w <path>] [--once] [--expires-after <duration>] [--env <KEY1,KEY2>] [--dry-run] [--accept-rounded]
```

**인자:**

| 인자 | 필수 | 설명 |
|:---------|:---------|:-----------|
| `agent-id` | 예 | 발동 시점에 `oma agent spawn`에 전달할 에이전트 ID입니다. 예: `backend`, `frontend`, `qa`, 또는 `qa-reviewer` 같은 에이전트 파일 별칭. 작업이 발동할 때까지 검증하지 않습니다. |
| `prompt` | 예 | 발동 시점에 에이전트에 전달할 태스크 설명 |

**옵션:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--cron "<expr>"` | 5필드 cron 표현식(예: `"0 9 * * *"`). `--every`와 함께 쓸 수 없습니다. |
| `--every "<phrase>"` | 자연어 간격: `5m`, `2h`, `1d`, `every 20m`, `every 5 minutes`. 깔끔한 cron 단계가 아닌 값(예: `7m`)은 반올림되며, `--accept-rounded`를 추가하지 않으면 작업을 **등록하지 않습니다**. `--cron`과 함께 쓸 수 없습니다. |
| `--vendor <vendor>` | `oma agent spawn`에 전달할 CLI 벤더 오버라이드: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`. 기본값은 자동 감지입니다. |
| `-w, --workspace <path>` | 에이전트의 작업 디렉토리입니다. 기본값은 등록 시점의 현재 디렉토리입니다. |
| `--once` | 일회성 모드입니다. 한 번 발동하고, 실행이 성공하면 스스로 제거됩니다. |
| `--expires-after <duration>` | 이 기간이 지난 뒤 첫 발동 시점에 반복 작업을 제거합니다. `30d`처럼 `d` 단위의 일 수로 지정하며, `0`은 무기한입니다. `30` 같은 맨 숫자나 `12h`, `2w` 같은 값은 거부합니다. |
| `--env <KEY1,KEY2>` | 지정한 환경 변수를 `~/.oma/schedule/env/<id>`(권한 0600)에 캡처해 실행 시점에 주입합니다. 나열한 키만 캡처하며, 환경 전체를 덤프하지 않습니다. |
| `--dry-run` | OS 작업, 매니페스트 항목, env 파일을 만들지 않고 해석된 cron과 반올림 안내를 출력합니다. |
| `--accept-rounded` | 미리보기를 검토한 뒤 `--every`가 반올림한 간격을 등록합니다. |

**수행 내용:**
1. cron 표현식을 파싱하고 검증합니다(또는 `--every` 표현을 cron으로 변환합니다). `--dry-run`이면 여기서 멈춥니다.
2. `--env`가 있으면 나열한 변수를 `~/.oma/schedule/env/<id>`에 씁니다.
3. OS 스케줄러에 작업을 등록합니다. macOS에서는 launchd, Linux에서는 systemd `--user` 타이머(systemd를 쓸 수 없으면 사용자 crontab), Windows에서는 작업 스케줄러(`schtasks`), 그 밖의 POSIX 시스템에서는 crontab을 사용합니다. OS 작업은 설정된 간격마다 `oma schedule run <id>`를 호출합니다.
4. 작업을 `~/.oma/schedule/schedules.json`(전역 매니페스트, 권한 0600)에 씁니다.

**예시:**
```bash
# Exact cron: weekdays at 9 AM
oma schedule create qa-reviewer "Run QA review on latest changes" --cron "0 9 * * 1-5"

# Natural language: every 2 hours
oma schedule create backend "Check for slow queries" --every "2h"

# One-shot, pinned vendor and workspace
oma schedule create pm "Generate sprint plan" --cron "0 9 * * 1" --once --vendor claude -w /path/to/project

# Capture specific env vars for the job
oma schedule create backend "Sync external data" --cron "0 * * * *" --env SYNC_API_KEY,SYNC_TARGET_URL

# Expire a recurring job after 30 days
oma schedule create backend "Check for slow queries" --every "2h" --expires-after 30d

# Preview a rounded interval, then register it
oma schedule create backend "Check logs" --every 7m --dry-run
oma schedule create backend "Check logs" --every 7m --accept-rounded
```

`--every 7m`의 미리보기는 다음을 출력합니다.

```text
Preview: requested interval resolves to */6 * * * *
Note: Requested every 7m -- 7 is not a divisor of 60; rounded to every 6m (*/6 * * * *).
Preview only: no OS job, manifest entry, or env file was written.
```

전체 흐름은 [예약 에이전트 가이드](../guide/scheduled-agents.md)를 참고하세요.

### schedule list

모든 프로젝트의 예약 작업을 프로젝트별로 묶어 나열하고 OS 드리프트 상태를 함께 보여줍니다.

```text
oma schedule list [--json] [--output <format>]
```

**옵션:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--json` | JSON으로 출력 |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |

**드리프트 상태:**

| 상태 | 의미 | 복구 |
|:------|:--------|:-------|
| `synced` | 매니페스트 항목과 OS 작업이 일치합니다 | — |
| `stale` | OS 등록이 현재 CLI가 더 이상 받지 않는 명령을 호출합니다 | `oma schedule sync` (`oma update`도 이를 수행) |
| `missing-in-os` | 매니페스트 항목에 해당하는 OS 작업이 없습니다 | `oma schedule sync` |
| `orphan-in-os` | 매니페스트에 없는 작업이 OS에 있습니다 | `oma schedule sync --prune` |

**예시:**
```bash
oma schedule list
oma schedule list --json | jq '.jobs[] | select(.drift != "synced")'
```

### schedule delete

예약 작업을 매니페스트와 OS 스케줄러 양쪽에서 제거합니다.

```text
oma schedule delete <id>
```

**인자:**

| 인자 | 필수 | 설명 |
|:---------|:---------|:-----------|
| `id` | 예 | `schedule list`에서 얻은 작업 ID(형식: `sch_` 뒤에 `a-z`와 `2-7`에서 고른 12자) |

**예시:**
```bash
oma schedule delete sch_k7d2mq4xa3pz
```

### schedule run

ID로 예약 작업을 실행합니다. 발동 시점에 OS 스케줄러가 호출하는 진입점입니다. 보통 직접 실행하지 않지만 작업을 디버깅할 때 쓸 수 있습니다.

```text
oma schedule run <id>
```

**수행 내용:**
1. 매니페스트에서 `<id>`를 찾습니다(없으면 0이 아닌 코드로 종료합니다).
2. `--expires-after` 기간이 지난 반복 작업은 실행하지 않고 제거합니다.
3. `~/.oma/schedule/env/<id>`에서 캡처한 환경 변수를 읽어 주입합니다.
4. 1시간 타임아웃으로 `oma agent spawn <agentId> <prompt> schedule-<id>-<epoch-ms> [--vendor <vendor>] --workspace <workspace>`를 호출합니다. `--vendor`는 작업에 벤더가 지정된 경우에만 전달합니다.
5. 결과를 `~/.oma/schedule/runs/<id>/<timestamp>.md`에 씁니다.
6. 매니페스트의 `lastFiredAt`을 갱신합니다. `--once` 작업은 실행이 0으로 종료한 뒤에만 제거하며, 실패한 일회성 작업은 다음 일치 시각에 다시 발동합니다.
7. 인증이 만료되면 요란하게 실패합니다. 0이 아닌 코드로 종료하고 stderr에 `re-auth required: <vendor>`를 출력합니다. 다른 실패도 0이 아닌 코드로 종료합니다. 조용히 성공한 척하지 않습니다.

**예시:**
```bash
# Invoke manually to debug a job
oma schedule run sch_k7d2mq4xa3pz
```

### schedule sync

매니페스트를 OS 스케줄러와 다시 동기화합니다. 시스템 마이그레이션이나 OS 스케줄러 초기화 후 드리프트를 복구합니다.

```text
oma schedule sync [--prune]
```

**옵션:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--prune` | 매니페스트에 없는 OS 작업(orphan-in-os)도 함께 제거합니다. `--prune`이 없으면 고아 작업을 보고만 하고 제거하지 않습니다. |

**예시:**
```bash
# Repair missing-in-os jobs
oma schedule sync

# Repair missing-in-os AND remove orphans
oma schedule sync --prune
```

---

## 메모리 관리 {#memory-management}

### memory init

조율 메모리 저장소 스키마를 초기화합니다.

```text
oma memory init [--json] [--output <format>] [--force]
```

**옵션:**

| 플래그 | 설명 |
|:-------|:-----|
| `--json` | JSON으로 출력 |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |
| `--force` | 비어 있거나 기존 스키마 파일 덮어쓰기 |

**수행 내용:** 에이전트와 워크플로우가 조율 상태를 읽고 쓰는 데 사용하는 초기 스키마 파일과 함께 `.agents/state/memories/` 디렉토리 구조를 생성합니다.

**예시:**
```bash
# Initialize memory
oma memory init

# Force overwrite existing schema
oma memory init --force
```

---

## 통합 및 유틸리티 {#integration--utilities}

### auth status

지원되는 모든 CLI의 인증 상태를 확인합니다.

```text
oma auth status [--json] [--output <format>]
```

**옵션:**

| 플래그 | 설명 |
|:-------|:-----|
| `--json` | JSON으로 출력 |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |

**확인 항목:** GitHub CLI(`gh`), Claude CLI, Codex CLI, Command Code, Cursor CLI, Qwen CLI, Antigravity CLI(`agy`), Grok, Kimi Code CLI, Kiro CLI, pi, OpenCode CLI. `--json`은 키마다 불리언 하나를 출력합니다. 예: `{ "github": true, "claude": true, "codex": false, ... }`.

**예시:**
```bash
oma auth status
oma auth status --json
```

### stack detect

매니페스트를 바탕으로 프로젝트의 backend, frontend, mobile 부분을 나열합니다. 읽기만 하며, Git이 추적하거나 무시하지 않는 파일이 대상이고 의존성 폴더와 빌드 폴더는 제외합니다. `/stack-set`은 이 명령으로 시작합니다.

```text
oma stack detect [dir] [--json] [--output <format>]
```

`dir`이 없으면 프로젝트 루트를 읽습니다. 각 부분에는 `path`, `language`, `framework`, `skill`(그 부분을 `stack/`에 기술하는 스킬), `from`(판단의 근거가 된 파일), `details`(버전과 라이브러리)가 있습니다. 답이 하나로 정해지지 않는 폴더는 이유와 함께 `unsure`에 표시됩니다. 예를 들어 `package.json`과 `pyproject.toml`이 나란히 있는 경우입니다.

**예시:**
```bash
oma stack detect --json
```

### verify

서브에이전트 출력을 예상 기준에 따라 검증합니다.

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

**`verify agent` 인자:**

| 인자 | 필수 | 설명 |
|:-----|:-----|:-----|
| `agent-type` | 예 | 역할(`architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore`) 또는 에이전트 전체 이름(`db-engineer`) |

**옵션:**

| 플래그 | 설명 | 기본값 |
|:-------|:-----|:-------|
| `-w, --workspace <path>` | 검증할 워크스페이스 경로 | 현재 디렉토리 |
| `--session-id <id>` | 세션의 계획과 결과 보고서 선택 | |
| `--task-id <id>` | 태스크 하나의 범위와 보고서 선택. 세션 또는 실행 ID 필요 | |
| `--run-id <id>` | 해당 실행의 보고서 선택. 로컬 실행 기록에서 세션·태스크 ID 확인 | |
| `--json` | JSON으로 출력 | |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) | |

**수행 내용:** 지정된 에이전트 타입에 설정된 테스트, 정적 검사, 범위 검사를 실행합니다. 태스크나 실행을 선택해도 코드 검사는 워크스페이스를 대상으로 수행합니다.

여러 세션 계획이나 실행 기록이 일치하면 파일 이름으로 하나를 고르지 않고 실패하여 명시적인 ID를 요구합니다. 새 실행에 보고서가 없더라도 이전 실행의 보고서를 재사용하지 않습니다. `--run-id`는 실행 기록의 에이전트와 워크스페이스가 일치하는지 확인한 뒤 세션·태스크 ID를 사용합니다. 로컬 실행 기록이 없으면 세 ID를 모두 지정해야 합니다. 태스크·실행 구분이 없는 기존 TDD 보고서는 기존 `.agents/plan.json` 계획에서만 허용합니다.

`verify judge`는 `/oma-mode`의 judge 게이트입니다. 아티팩트만 읽으며, `.agents/results/result-judge-{sessionId}-iter{N}.md`가 콘텐츠 해시로 세션 `{sessionId}-judge`의 완료된 `judge`(또는 `qa-reviewer`) 실행 영수증에 묶여 있고 그 워크스페이스 지문이 여전히 일치하거나, 세션 파일에 `judge-inline-fallback at iteration {N}`이 기록되어 있으면 `0`으로 종료합니다. `--iteration`으로 지정하지 않으면 최신 반복을 검사하며, 그렇지 않거나 `/oma-mode`의 한도인 5회를 넘는 반복이면 사유와 조치 방법과 함께 `1`로 종료하고 `--no-emit`이 없으면 활성 세션에 `gate.failed` 이벤트를 추가합니다. 각 `warning:` 줄은 실행을 막지 않으며, 인라인 judge를 알리는 줄과 judge가 구현자와 같은 벤더·모델을 쓴 경우를 알리는 줄이 있습니다.

`verify reviews`는 `/ultrawork`의 리뷰 게이트입니다. 해야 할 리뷰를 적은 `.agents/results/reviews-{sessionId}.json`과 실행 영수증을 읽습니다. 해야 할 리뷰(`plan`, `verify`, `refine`, `flow`, `release`)마다 세션 `{sessionId}-reviews`에 그 태스크 ID로 끝난 `qa-reviewer` 실행이 있어야만 `0`으로 종료합니다. `verify`는 항상 해야 하고, 리뷰마다 이유가 적힌 항목이 있어야 하며, 같은 리뷰는 가장 새 실행으로 봅니다. 영수증에는 에이전트가 적히지 않으므로, 한 에이전트가 여러 실행을 직접 시작하고 끝낸 것은 알아내지 못합니다. 실패하면 `--no-emit`을 주지 않는 한 활성 세션에 `gate.failed` 이벤트를 남깁니다.

등록된 경로는 `verify agent`이며, 예전 최상위 표기인 `oma verify <agent-type>`은 `Unexpected argument`로 거부됩니다.

**공통 검사 (모든 에이전트 타입):**
- **범위 검사**: 프로젝트 루트의 `.agents/results/plan-{sessionId}.json`에서 태스크 범위를 읽습니다. `--workspace`가 하위 폴더이거나 별도 worktree여도 같습니다. `git diff`에 나오는 파일이나 추적되지 않는 새 파일이 에이전트의 범위 밖에 있으면 실패합니다. 같은 계획의 다른 태스크 파일, 계획 이전부터 있던 새 파일, OMA 자체 파일은 세지 않습니다.
- **TDD 증거**: 해당하는 각 태스크의 보고서에 정확한 태스크 ID와 비어 있지 않은 `red:`, `green:` 항목이 모두 있어야 합니다. 다른 세션이나 재시도 보고서로 선택한 보고서를 대신할 수 없습니다.
- **하드코딩된 시크릿**: `.py`, `.ts`, `.tsx`, `.js`, `.dart` 파일에서 `password = "..."`, `api_key = "..."` 같은 패턴을 스캔합니다 (테스트/예제 파일은 제외). Git이 추적하거나 무시하지 않는 파일만 읽습니다.
- **Test Smells**: 작업 트리가 `HEAD` 대비 변경한 테스트 파일(추적되지 않는 파일 포함)을 파싱해, 코드와 무관하게 통과하는 테스트가 있으면 실패합니다. 아무것도 실행하지 않습니다. JS/TS(`*.test.*`, `*.spec.*`, `__tests__/`)는 `oxc-parser`로 파싱합니다: 단언 없음(`JS001`), 집중 테스트(`JS002`), 건너뛴 테스트(`JS003`), 중복 제목(`JS004`), 중복 훅(`JS005`), 처리하지 않은 프로미스(`JS006`), 항진 단언(`JS007`). Python(`test_*.py`, `*_test.py`)은 `uv run --no-project python`으로 표준 라이브러리 `ast`를 실행하고, 없으면 `python3`으로 폴백합니다: 단언 없음(`TS001`), `if`/`for`/`while`/`except` 안에서만 단언(`TS002`), 삼킨 예외(`TS003`), 무조건 건너뛰기 또는 비엄격 `xfail`(`TS004`), 항진식(`TS005`). 크래시 여부만 확인하는 테스트는 제목이나 주석에 이를 밝힙니다(`smoke`, `does not throw`). 그 밖의 의도한 예외는 보고된 줄이나 그 윗줄 주석에 `test-smell: ignore[CODE] <reason>`을 적습니다. 바뀐 테스트 파일이 없으면 건너뛰며, 바뀐 테스트 파일을 파싱하지 못하면 경고합니다. `--json`은 모든 항목을 `details`에 나열합니다.
- **TODO/FIXME 주석**: `TODO`, `FIXME`, `HACK`, `XXX` 주석 수를 집계합니다 (발견 시 경고).

**에이전트별 검사:**

| 에이전트 타입 | 추가 검사 |
|:------------|:---------|
| `backend` | `.agents/skills/oma-backend/stack/stack.yaml` (`/stack-set`이 생성)의 `verify` 커맨드로 실행하는 구문 검증, SQL 인젝션이 의심되는 코드 검색 (Python은 `uvx`로 실행하는 ruff 규칙 `S608`, 그 외에는 텍스트 패턴), 테스트 실행. 이 파일이 없으면 건너뜀 |
| `frontend` | `.agents/skills/oma-frontend/stack/stack.yaml` (`angular-developer` 스킬이 설치되어 있으면 `.agents/skills/angular-developer/stack/stack.yaml`)의 `verify` 커맨드로 실행하는 구문 검증과 테스트 실행. 이 파일이 없으면 TypeScript 컴파일 (`tsc --noEmit`)과 프론트엔드 테스트 (`vitest`). 항상 실행: 인라인 스타일 감지 (`style={{`, 경고만), `any` 타입 사용 (3개 초과 시 실패) |
| `mobile` | `.agents/skills/oma-mobile/stack/stack.yaml`의 `verify` 커맨드로 실행하는 구문 검증과 테스트 실행. 이 파일이 없으면 Flutter/Dart 분석 (`flutter analyze` 또는 `dart analyze`)과 Flutter 테스트 (`flutter test`) |
| `engineer` | 변경이 닿는 도메인마다 `backend`, `frontend`, `mobile` 체크를 실행합니다. 대상은 플랜의 태스크가 스킬 이름(`oma-backend`, `oma-frontend`, `oma-mobile`)을 적은 도메인이며, 플랜이나 그런 이름이 없으면 `oma stack detect`가 알려 주는 파트 중 바뀐 파일이 있는 곳입니다. 각 체크에는 도메인이 표시되고, 바뀐 파일이 없는 도메인은 빠집니다 |
| `qa` | 세션의 QA 보고서(`.agents/results/result-qa-*.md`)가 없거나 판정(`PASS`, `WARNING`, `FAIL`, `NOT_ASSESSED`)이 없으면 실패 |
| `debug` | 감지된 프로젝트 타입에 따라 Python 테스트 또는 프론트엔드 테스트 실행 |
| `pm` | `.agents/results/plan-{sessionId}.json`이 존재하고 유효한 JSON인지 검증 |
| `refactor` | 기존 테스트 파일이 수정되거나 삭제되면 경고 |
| `db` | Alembic, Prisma Migrate, SQLx, sea-orm-migration의 새 마이그레이션에 되돌리는 방법도 `irreversible: <reason>` 주석도 없으면 실패 |
| `docs` | 이 태스크가 바꾼 문서에 `oma docs verify`가 찾는 깨진 참조가 있으면 실패 |
| `tf-infra` | 바뀐 파일에 `terraform fmt -check`, 해당 모듈에 `terraform validate` 실행. terraform이나 `terraform init`이 없으면 건너뜀 |
| `architecture` | `docs/decisions/`와 `.agents/results/` 밖에서 바뀐 파일을 경고 |
| 그 외 역할 | 공통 체크만 |

`stack.yaml`은 워크스페이스에서 읽고, 없으면 프로젝트 루트에서 읽습니다. 그 안의 명령은 해당 `.agents/`가 있는 폴더, 또는 그 아래의 `verify.cwd`(모노레포의 한 부분 등)에서 실행됩니다.

`engineer`, `refactor`, `db`, `docs`, `tf-infra`, `architecture` 체크는 플랜이 작성된 뒤 해당 역할이 바꾼 내용(커밋 포함)을 대상으로 하며, 플랜이 없으면 커밋하지 않은 변경을 대상으로 합니다. 다른 태스크 스코프의 파일은 그 태스크에 맡깁니다.

**출력 형식:**
각 검사는 `PASS`, `FAIL`, `WARN`, `SKIP` 중 하나를 상세 메시지와 함께 보고합니다. 전체 결과는 실패한 검사가 0건일 때만 `ok: true`입니다.

**예시:**
```bash
# Verify backend output in default workspace
oma verify agent backend

# Verify frontend in specific workspace
oma verify agent frontend -w ./apps/web

# JSON output for CI
oma verify agent backend --json

# Verify one run's scope and evidence
oma verify agent backend --run-id run-123 --json

# Check that the /oma-mode judge ran as an independent run
oma verify judge --session-id 20260101-120000

# Check that each due /ultrawork review ran as a run of its own
oma verify reviews --session-id 20260101-120000
```

### hook run {#hook}

oma의 단일 훅 진입점을 통해 벤더 훅 이벤트를 디스패치합니다. 모든 벤더가 생성한 `oma-hook.sh` 래퍼가 호출하는 표준 ABI입니다. 핸들러 체인을 따로 떼어 디버깅하거나 테스트할 때 직접 쓸 수도 있습니다.

```text
oma hook run --vendor <v> --event <nativeEvent> [--matcher <tool>]
```

**옵션:**

| 플래그 | 필수 | 설명 |
|:-----|:---------|:-----------|
| `--vendor <v>` | 예 | 벤더 식별자: `antigravity`, `claude`, `codex`, `commandcode`, `cursor`, `grok`, `kimi`, `kiro`, `qwen` 중 하나입니다. |
| `--event <e>` | 예 | 벤더 설정에 등록된 네이티브 훅 이벤트 이름(예: `UserPromptSubmit`, `PreToolUse`, `Stop`) |
| `--matcher <m>` | 아니요 | 훅 등록에서 넘어온 선택적 도구 이름이나 매처(예: `Bash`) |
| `--raw` | 아니요 | 핸들러 결과를 JSON으로 출력합니다. 인프로세스 브릿지가 쓰며, 이때 `--vendor`에 `pi`, `opencode`, `kilo`도 쓸 수 있습니다 |

**stdin / stdout 계약:**
- **stdin**: 벤더 네이티브 JSON 페이로드(벤더가 훅 프로세스에 넘기는 것과 같은 객체).
- **stdout**: 핸들러가 발동하면 벤더 방언 JSON(kiro 프롬프트는 일반 텍스트), 아무 핸들러도 출력하지 않으면 빈 값.
- **종료 코드**: 항상 `0`입니다(fail-open. 오류는 stderr로 나가고 에이전트를 절대 막지 않습니다).

**런타임 데이터 흐름:**

```mermaid
flowchart TD
  fire["Vendor fires oma-hook.sh --vendor claude --event UserPromptSubmit"] --> stdin["stdin: vendor JSON payload with prompt, cwd, sessionId"]
  stdin --> resolve["Resolve the handler chain from the route table built into the CLI (source: .agents/hooks/variants/claude.json)"]
  resolve --> run["Run in-process: keyword-detector, state-boundary, skill-injector, code-intelligence-primer"]
  run --> merge["Merge results: context concatenates; pre_tool last mutate wins; stop any block wins"]
  merge --> emit["Emit vendor dialect JSON on stdout"]
  emit --> exit["Exit 0"]
```

**핸들러 체인을 따로 떼어 디버깅하기:**

```bash
# Test what keyword-detector injects for a given prompt (Claude)
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a Bash pre_tool block (Claude): scm-guard denies staging a likely-secret file
echo '{"tool_name":"Bash","tool_input":{"command":"git add .env"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement (Codex)
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor codex --event Stop

# Test Antigravity prompt-time injection (agy fires PreInvocation)
echo '{"prompt":"brainstorm","cwd":"/path/to/project"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

stdout이 비어 있으면 해당 이벤트에서 체인이 아무 일도 하지 않았다는 뜻입니다. 벤더의 경로 테이블에 등록되지 않은 이벤트 이름(예: `antigravity`의 `BeforeTool`)은 빈 체인을 실행하고 아무것도 출력하지 않습니다. stdout에 나온 JSON 객체는 에이전트 세션이 받게 될 벤더 방언입니다.

**범위 참고:**
- `statusLine`과 hud 항목은 `oma hook run`을 거치지 않습니다(자주 호출되는 표시 경로는 `bun`을 직접 호출합니다).
- 프로젝트 설치와 전역 설치가 같은 이벤트를 등록하면 전역 쪽은 `oma hook run`에서 아무것도 하지 않고, 프로젝트 훅이 처리합니다.

라우터 구현은 `apps/cli/commands/hook/command.ts`를, 벤더별 호환성 매트릭스는 `apps/cli/commands/hook/probe/`를 참고하세요.

**예시:**
```bash
# Inspect Claude keyword-detection output for a real prompt
echo '{"prompt":"plan the new checkout feature","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Verify a Qwen Stop event fires the persistent-mode block
echo '{"cwd":"'$(pwd)'"}' | oma hook run --vendor qwen --event Stop

# Check Antigravity hook output format
echo '{"prompt":"brainstorm","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

`oma hook script --vendor <v> --script <name>`은 설치된 훅 핸들러 하나를 CLI 메모리 어댑터를 통해 실행합니다.

---

### hook probe

벤더별 훅 호환성을 확인하고 커버리지 매트릭스를 출력합니다.

```text
oma hook probe [--vendor <list>] [--output <fmt>] [--hooks-dir <dir>]
```

**옵션:**

| 플래그 | 설명 | 기본값 |
|:-----|:-----------|:--------|
| `--vendor <list>` | 확인할 벤더를 쉼표로 구분 | `claude,codex,cursor,grok,kimi,kiro,qwen,antigravity` |
| `--output <fmt>` | 출력 형식: `text`, `md`, `json` | `text` |
| `--hooks-dir <dir>` | `.agents/hooks/core` 디렉토리 오버라이드 | 자동 감지 |

**확인 항목:** 벤더마다 코어 훅 스크립트(`keyword-detector`, `persistent-mode` 등)가 있는지, 변형 JSON이 이벤트를 핸들러 체인에 올바르게 매핑하는지 확인합니다. 어느 벤더든 `failed` 상태를 보고하면 종료 코드는 `1`입니다.

**예시:**
```bash
# Text matrix for all vendors
oma hook probe

# Markdown matrix (useful in CI PR comments)
oma hook probe --output md

# JSON for programmatic consumption
oma hook probe --output json | jq '.results[] | select(.status == "failed")'

# Probe a subset of vendors
oma hook probe --vendor claude,codex,antigravity
```

---

### vault

API 키를 비롯한 시크릿을 OS 키체인(macOS Keychain, Linux Secret Service, Windows Credential Manager)에서 관리합니다. `@napi-rs/keyring`을 기반으로 합니다. 값은 셸 히스토리나 환경 파일에 절대 남지 않으며, 키 이름만 `~/.oma/state/vault-index.json`에 기록해 `oma vault list`가 값을 노출하지 않고도 목록을 보여줄 수 있게 합니다.

```text
oma vault store <name> [--value <value>]
oma vault get <name>
oma vault list [--json]
oma vault delete <name>
```

**서브커맨드:**

| 서브커맨드 | 설명 |
|:------------|:-----------|
| `store <name>` | 시크릿 값을 숨김 입력으로 받아 OS 키체인의 `name` 아래에 씁니다. `--value <value>`는 비대화형용으로 값을 인라인으로 받습니다(셸 히스토리에 남으므로 프롬프트를 권장합니다). |
| `get <name>` | 저장된 값을 아무 장식 없이 stdout에 출력하므로 셸 안에서 바로 쓸 수 있습니다: `export ANTHROPIC_API_KEY=$(oma vault get anthropic)`. 키가 없으면 종료 코드 `2`로 끝납니다. |
| `list` | 저장된 키 이름과 `createdAt` 타임스탬프를 나열합니다. 값은 절대 표시하지 않습니다. |
| `delete <name>` | 키체인과 인덱스에서 시크릿을 제거합니다. 예전 `vault rm` 표기는 거부됩니다. |

**키 이름 규칙:** `[A-Za-z0-9._-]`로 이루어진 1~64자입니다. 예: `anthropic`, `openai-prod`, `github_pat`, `sentry.dsn`.

**네이티브 의존성:** `@napi-rs/keyring` 네이티브 모듈은 지연 로딩합니다. 로딩에 실패하면(예: `libsecret`이나 `gnome-keyring`이 없는 헤드리스 리눅스) 조용히 폴백하지 않고 설치 힌트와 함께 명시적인 오류를 냅니다.

**예시:**
```bash
# Store with a hidden interactive prompt
oma vault store anthropic

# Non-interactive (note: value is visible in shell history)
oma vault store openai --value sk-test-...

# Use in a shell pipeline
export ANTHROPIC_API_KEY=$(oma vault get anthropic)
oma agent spawn backend "Refactor /api/auth" 20260517-150000

# List entries (names only)
oma vault list

# Remove
oma vault delete anthropic
```

### cleanup

고아 서브에이전트 프로세스 및 임시 파일을 정리합니다.

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

**옵션:**

| 플래그 | 설명 |
|:-------|:-----|
| `--dry-run` | 변경하지 않고 정리할 항목을 표시 |
| `--json` | JSON으로 출력 |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |

**정리 대상:**
- OS 임시 디렉토리(`os.tmpdir()`: Linux에서는 보통 `/tmp`, macOS에서는 `$TMPDIR`, Windows에서는 `%TEMP%`)의 고아 `subagent-*.pid` 파일.
- 같은 디렉토리의 고아 `subagent-*.log` 파일.

**예시:**
```bash
# Preview what would be cleaned
oma cleanup --dry-run

# Clean up
oma cleanup

# JSON output for automation
oma cleanup --json
```

### code

코드에 관한 에이전트의 질문에 답하는 프로그램 `oma-code`를 준비하고, 이 프로그램으로 Dart 패키지를 검사합니다.

```text
oma code install
oma code check [--project <path>] [--dart-sdk <path>] [--timeout <duration>] [--staged]
```

**서브커맨드:**

| 명령 | 설명 |
|:--------|:-----------|
| `code install` | 이 OMA 버전에 맞는 `oma-code`를 `$OMA_HOME/tools/oma-code/`(기본값 `~/.oma/tools/oma-code/`)로 내려받고 SHA-256으로 검증합니다. `oma install`과 `oma update`도 같은 작업을 합니다. |
| `code check` | 프로젝트의 Dart SDK로 Dart 패키지를 분석합니다. Git 훅에서 쓸 수 있습니다. `--project` 기본값은 `apps/mobile`이고, `--timeout`(기본값 `60s`)은 질문마다 적용됩니다. `--staged`는 Git 인덱스와 다른 입력을 거부합니다. |

`oma-code`가 답할 수 있는 내용과 지원 언어: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).

### code hotspots

자주 바뀌고 복잡한 코드 파일의 순위를 보여 줍니다. 먼저 리팩터링할 후보입니다.

```text
oma code hotspots [path] [--limit <n>] [--json] [--output <format>]
```

**인자:**

| 인자 | 설명 | 기본값 |
|:-----|:-----|:-------|
| `path` | 순위를 매길 파일이 있는 폴더 | 현재 디렉토리 |

**옵션:**

| 플래그 | 설명 |
|:-------|:-----|
| `--limit <n>` | 출력할 파일 수 (기본값: `30`) |
| `--json` | JSON으로 출력 |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |

**표시 내용:** 파일마다 `changes`(최근 1년 동안의 커밋 수), `complexity`(모든 함수의 순환 복잡도 합계), `score`(두 값의 곱)를 점수가 높은 순서로 표시합니다. 가장 많이 바뀐 코드 파일 300개를 측정합니다.

[lizard](https://github.com/terryyin/lizard)가 필요합니다. `uv tool install lizard` 또는 `pip install lizard`로 설치합니다.

**예시:**
```bash
oma code hotspots --limit 4
```

```text
score  changes  complexity  file
12328       67         184  apps/cli/commands/update/run.ts
11250       45         250  apps/cli/__tests__/hooks-keyword-detector.test.ts
10192       49         208  apps/cli/commands/update/update-global.test.ts
10040       20         502  apps/cli/commands/skills/eval.test.ts
```

### visualize

프로젝트 구조를 의존성 그래프로 시각화합니다.

```text
oma visualize [--focus <node-or-path>] [--affected <paths...>] [--json] [--output <format>]
```

**옵션:**

| 플래그 | 설명 |
|:-------|:-----|
| `--focus <node-or-path>` | 해당 노드나 경로가 (전이적으로) 필요로 하는 참조만 선택 |
| `--affected <paths...>` | 이 경로의 변경에 영향받는 정의, 워크플로우, 검사 찾기 |
| `--json` | JSON으로 출력 |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |

**수행 내용:** 프로젝트 구조를 분석하고 스킬, 에이전트, 워크플로우, 공유 리소스 간의 관계를 보여주는 의존성 그래프를 생성합니다.

**예시:**
```bash
oma visualize
oma visualize --json
```

### search

fetch, 메타데이터, RSS, 미디어, 코드, 신뢰도 점수를 아우르는 기계적 검색 프리미티브입니다. 대부분의 서브커맨드는 stdout에 JSON을 출력합니다(`--pretty`를 주면 보기 좋게 출력). `rss google`은 URL을 출력합니다.

```text
oma search <subcommand> ...
```

**서브커맨드:**

| 서브커맨드 | 용도 |
|:-----------|:--------|
| `fetch <url>` | 자동 에스컬레이션 전략 파이프라인(api → probe → impersonate → browser → archive)으로 URL을 가져옵니다 |
| `api fetch <url>` | 매칭된 플랫폼 API 핸들러로 가져옵니다(`fetch`가 처음 시도하는 전략) |
| `api search <query>` | 지원하는 플랫폼에 키워드 검색을 병렬로 보냅니다 (`--platforms <list>`) |
| `meta <url>` | OGP / JSON-LD / Schema.org 메타데이터를 추출합니다 |
| `rss fetch <url>` | RSS / Atom 피드를 찾아 파싱합니다 |
| `rss google <query>` | 쿼리에 대한 Google News RSS URL을 만듭니다(`--locale`, 기본값 `en-US`) |
| `web <query>` | 선택한 웹 프로바이더로 검색합니다(`--provider`, `--limit`, `--timeout`) |
| `providers` | 네트워크 요청 없이 등록된 프로바이더를 나열합니다 |
| `media <url>` | `yt-dlp`로 미디어 메타데이터를 추출합니다 (1858개 사이트) |
| `archive <url>` | AMP / archive.today / Wayback 폴백으로 가져옵니다 |
| `trust <domain>` | 도메인의 신뢰 수준과 점수를 해석합니다 |
| `code <query>` | `gh`(GitHub)나 `glab`(GitLab)으로 코드를 검색합니다 |
| `doctor` | 의존성을 확인합니다 (Chrome, `python3` + `curl_cffi`, `yt-dlp`, `gh`) |

**URL과 쿼리 서브커맨드의 공통 옵션:**

| 플래그 | 설명 | 기본값 |
|:-----|:-----------|:--------|
| `--timeout <duration>` | 전략별 타임아웃(예: `15s`). `trust`와 `code`는 받지 않습니다 | `15s` (`media`는 `30s`) |
| `--locale <value>` | `Accept-Language` 헤더 | `en-US,en;q=0.9` |
| `--pretty` | JSON 출력을 보기 좋게 정렬 | `false` |

**`fetch` 전용:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--only <strategies>` | 실행할 전략을 쉼표로 구분 (`api,probe,impersonate,browser,archive`) |
| `--skip <strategies>` | 건너뛸 전략을 쉼표로 구분 |
| `--include-archive` | 마지막 폴백으로 archive 전략을 덧붙임 |

**`media` 전용:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--subs` | 자막 저장 |
| `--sub-lang <list>` | 자막 언어를 쉼표로 구분 (기본값: `en`) |
| `--format <spec>` | yt-dlp 포맷 스펙 |

**`code` 전용:**

| 플래그 | 설명 | 기본값 |
|:-----|:-----------|:--------|
| `--host <github\|gitlab>` | 호스트 | `github` |
| `--language <lang>` | 언어 필터 | |
| `--repo <owner/repo>` | 특정 저장소로 범위 지정 | |
| `--limit <n>` | 최대 결과 수 | `20` |

**종료 코드:** `0` ok, `1` error, `2` blocked, `3` not-found, `4` invalid-input, `5` auth-required, `6` timeout.

**예시:**

```bash
# Auto-escalating fetch
oma search fetch https://example.com/article --pretty

# Force a single strategy
oma search fetch https://example.com --only browser

# Cross-platform keyword search via API handlers
oma search api search "RAG patterns" --platforms hackernews,reddit

# Find a repo's trust score
oma search trust github.com

# Code search (defaults to GitHub)
oma search code "useEffect cleanup" --language ts --limit 10

# Verify your local dependencies
oma search doctor
```

레지스트리는 다음의 명시적 탐색 도우미도 제공합니다.

```bash
# Inspect which providers are registered without making a network request
oma search providers --json

# Use the selected web provider with bounded output
oma search web "latest browser automation" --limit 10 --timeout 30s --pretty

# Fetch metadata and feeds directly
oma search meta https://example.com/article --pretty
oma search media https://example.com/video --subs --sub-lang en --pretty
oma search archive https://example.com/article --pretty

# Platform API and RSS routes
oma search api fetch https://example.com/article --pretty
oma search api search "RAG patterns" --platforms hackernews,reddit --pretty
oma search rss fetch https://example.com/feed.xml --pretty
oma search rss google "browser automation"
```

`search`는 `--json` 없이도 JSON을 출력합니다(URL을 출력하는 `rss google`은 예외). `--pretty`는 표시만 바꾸며 결과 스키마는 바꾸지 않습니다. `search web`은 `--provider`, `--limit`, `--timeout`, `--json`, `--pretty`를 받습니다. 전략이 차단되거나 의존성이 없으면 위 종료 코드 표를 사용하고 전략을 바꾸기 전에 `oma search doctor`를 다시 실행합니다.

### image

로그인된 벤더로 AI 이미지를 생성하며, 여러 벤더로 만들어 비교할 수도 있습니다.

```text
oma image <subcommand> ...
```

**서브커맨드:**

| 서브커맨드 | 용도 |
|:-----------|:--------|
| `generate <prompt...>` | `codex`(ChatGPT 플랜), `antigravity`(`agy` CLI, Gemini Code Assist 로그인 시 무료), `pollinations`(API 키, pollen 잔액에서 차감)로 이미지를 생성합니다 |
| `edit <picture> <change...>` | `codex` 또는 `antigravity`로 그림의 한 부분을 고칩니다. 원본은 그대로입니다 |
| `doctor` | 벤더별로 사용할 수 있는지, 무엇을 할 수 있는지, 이미지 한 장의 비용을 보여 줍니다 |
| `vendor list` | 등록된 벤더와 지원 모델을 나열합니다 |

**`image generate` 옵션:**

| 플래그 | 설명 | 기본값 |
|:-----|:-----------|:--------|
| `--vendor <name>` | `auto`(처음 준비된 벤더) \| `codex` \| `antigravity` \| `pollinations` \| `all`(비교) | `image.default_vendor`, 없으면 `auto` |
| `--size <size>` | 양쪽 변이 16으로 나누어지고 16~3840 범위이며 종횡비가 1:3~3:1인 모든 `WxH`. `auto`도 받습니다. | `1024x1024` |
| `--quality <level>` | `low` \| `medium` \| `high` \| `auto` | `auto` |
| `-n, --count <n>` | 이미지 개수 (1~5) | `1` |
| `--output-dir <path>` | 출력 디렉토리 | `.agents/results/images/{timestamp}-{shortid}/` (`--vendor all`이면 `-compare` 접미사) |
| `--allow-external-output` | `$PWD` 밖의 출력 경로 허용 | `false` |
| `--model <name>` | `pollinations` 벤더의 모델입니다. `codex`와 `antigravity`는 모델을 스스로 선택합니다. | `flux` |
| `--timeout <duration>` | 이미지당 타임아웃 | `180s` |
| `-r, --reference <path>` | 참조 이미지입니다. 반복하거나 쉼표로 구분합니다. `codex`는 5장까지, `antigravity`는 3장까지 받고 `pollinations`는 받지 않습니다. 각각 5MB 이하의 PNG/JPEG/GIF/WebP(매직 바이트로 검증)입니다. | |
| `-y, --yes` | 비용 확인 생략 | `false` |
| `--no-prompt-in-manifest` | 원문 대신 프롬프트의 SHA256 저장 | `false` |
| `--dry-run` | 계획과 비용 추정만 출력하고 실행하지 않음 | `false` |
| `--output <format>` | CLI 출력 형식: `text` \| `json` | `text` |

모든 실행은 생성된 이미지 옆에 `manifest.json`을 작성해 벤더, 모델, 프롬프트(또는 해시), 크기, 품질, 비용을 기록합니다. 기존 파일은 바꾸지 않습니다. 이미 있는 폴더에는 `manifest-2.json`, `manifest-3.json` 순으로 쓰고 그 경로를 출력합니다.

**`image edit` 옵션:** `--vendor auto|codex|antigravity`(`auto`는 `codex`, 그다음 `antigravity`), `--output-dir`, `--allow-external-output`, `--timeout`, `-y`, `--no-prompt-in-manifest`, `--dry-run`, `--output`(`generate`와 같음). 결과는 기존 파일을 바꾸지 않고 `<name>-edit.<ext>`로 저장합니다. `pollinations`와 `--vendor all`은 종료 코드 4로 거부됩니다. 벤더는 그림 전체를 다시 그리고 크기와 형식을 정합니다. [그림 고치기](../guide/image-generation.md#editing-a-picture)를 참고하세요.

**예시:**

```bash
# Needs at least one authenticated vendor: POLLINATIONS_API_KEY (free key),
# a Codex login, or a signed-in agy. Check first with: oma image doctor
oma image generate "minimalist sunrise over mountains"

# Specific vendor + size + count, skip cost prompt
oma image generate "logo concept" --vendor codex --size 1024x1024 -n 3 -y

# All vendors in parallel for comparison
oma image generate "cat astronaut" --vendor all

# Cost estimate without spending
oma image generate "test prompt" --dry-run

# Use a reference image to guide style / subject (codex or antigravity)
oma image generate "same otter in dramatic lighting" --vendor codex -r ~/Downloads/otter.jpeg

# Multiple references (repeatable or comma-separated)
oma image generate "blend these styles" --vendor antigravity -r a.png -r b.png
oma image generate "blend these styles" --vendor antigravity -r a.png,b.png

# 그림의 한 부분 고치기. cup.png는 그대로, out/cup-edit.png가 새로 생김
oma image edit cup.png "make only the background light gray" --output-dir out

# Per-vendor doctor check
oma image doctor --output json
```

### video

숏폼, 설명, 데모 영상을 계획하고 작성하고 렌더링합니다. `generate`는 brief, 스크립트, 렌더 사양, 실행 매니페스트를 만들며, 실제 MP4를 렌더링하려면 컴포지션과 동작하는 compositor가 필요합니다.

```text
oma video generate "three ways to reduce build times" --mode shorts --dry-run --output json
oma video generate "product walkthrough" --mode demo --polish --capture ./capture.mp4 --output json
oma video doctor --output json
oma video provider list --output json
oma video compose <runDir> --output json
oma video render <runDir> --output json
```

`generate`는 `--mode shorts|explainer|demo`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor hyperframes|mpt`, `--capture`, `--source file|web`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout`, `--capture-stop duration:<seconds>|selector:<css>`를 받습니다. 데모는 `--capture`로 전달한 녹화본을 사용합니다. 기본값은 `--source file`이며, `--source web --url <url>`은 URL을 컨텍스트로 추가할 뿐입니다(CLI는 브라우저를 열거나 녹화하지 않습니다). `--polish`는 캡처를 `Demo` 컴포지션에 통과시키며, 개인정보는 이 컴포지션에서 마스킹됩니다. `--polish`가 없으면 출력 MP4는 마스킹되지 않은 원본 캡처입니다. `--visual stock`은 키가 설정되어 있을 때 Pexels 프로바이더를 선택하며, 슬라이드 비주얼은 스크립트의 `visual.ref`가 기존 덱 디렉토리를 가리켜야 합니다. `--output-dir`는 실행 루트를 선택하고, `--allow-external-output`은 `$PWD` 밖의 경로를 허용하며, `--max-usd`는 비용 상한을 지정하고, `-y, --yes`는 비용 확인을 건너뛰고, `--seed`는 계획 입력을 안정화하고, `--timeout`은 비주얼·음악 프로바이더 호출마다 제한 시간을 두고, `--script`는 에이전트가 작성한 `script.json`을 주입하고, `--no-brief-in-manifest`는 텍스트 대신 brief 해시를 저장합니다. `--dry-run`은 계획 뒤 중지합니다. `--output text|json`은 CLI 봉투 형식을 정합니다. `--force`는 모든 그림을 다시 만듭니다. 없으면 요청한 내용이 바뀌지 않은 그림은 이전 실행의 것을 그대로 씁니다.

`doctor`는 캐시된 HyperFrames/MPT 도구 체인을 검사하며 `--install`, `--upgrade`, `--install-mpt`, `--install-strudel`을 받습니다. `provider list`는 프로바이더 가용성과 키 상태를 보고합니다. `compose`는 실행 컴포지션을 만들거나 새로 고치고 작성 계약을 보고하며, `render`는 lint와 렌더링을 실행하고 출력을 검사합니다. compositor, 컴포지션, 도구 체인 의존성이 없으면 오류입니다. 테스트 전용 `OMA_VIDEO_MOCK=1` 경로만 placeholder 모드이며, 일반 실행은 텍스트나 아주 작은 파일을 MP4로 대신하지 않습니다.

성공한 JSON 출력에는 `runDir`, `manifestPath`, `scriptPath`, `renderSpecPath`가 포함됩니다. 매니페스트에는 선택된 프로바이더, 입력, 생성된 자산이 기록됩니다. `compose` 뒤에는 생성된 `AUTHORING.md`에 따라 컴포지션을 작성하고 `render`를 다시 실행합니다. 프로바이더 키가 없으면 `oma video doctor`를 실행하고, 데모 실행이 녹화 안내를 출력하고 멈추면 `--capture`로 녹화본을 전달하며, 렌더링이 실패하면 컴포지션 진단을 해결한 뒤 재시도합니다.

### voice

로컬 Voicebox 앱이나 VoiceStudio 백엔드(`voice.backend`)로 텍스트를 WAV 파일로, 음성 파일을 전사문으로 만듭니다.

```text
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe standup.m4a --output-file standup.md --language en
```

`say`는 `--profile`, `--output-file`, `--language`, `--engine`, `--force`, `--no-manifest`를 받습니다. `--profile`이 없으면 `voice.asset_profile`을 씁니다. `--language`와 `--engine`은 Voicebox에서만 동작하며, 아무것도 재생하지 않습니다. `transcribe`는 `--output-file`, `--language`, `--model`, `--force`를 받습니다. `--output-file`이 없으면 결과는 `.agents/results/voice/` 아래의 새 폴더에 들어갑니다. 둘 다 `manifest.json`을 기록하며, `--force`가 없으면 기존 파일을 그대로 둡니다. Voicebox는 모델이 없으면 거부합니다. VoiceStudio는 음성 엔진을 처음 쓸 때 가중치를 내려받을 수 있습니다.

### star

GitHub에서 oh-my-agent에 스타를 남깁니다.

```text
oma star
```

옵션 없음. `gh` CLI가 설치되어 있고 인증되어 있어야 합니다. `first-fluke/oh-my-agent` 리포지토리에 스타를 남깁니다.

**예시:**
```bash
oma star
```

### describe

런타임 인트로스펙션을 위해 CLI 명령을 JSON으로 설명합니다.

```text
oma describe [command-path]
```

**인자:**

| 인자 | 필수 | 설명 |
|:-----|:-----|:-----|
| `command-path` | 아니요 | 설명할 명령. 생략 시 루트 프로그램을 설명합니다. |

**수행 내용:** 명령의 이름, 설명, 인자, 옵션, 서브커맨드가 포함된 JSON 객체를 출력합니다. AI 에이전트가 사용 가능한 CLI 기능을 이해하는 데 사용됩니다. 경로는 `skill eval`처럼 공백으로 구분합니다. 콜론 형식과 그 밖의 제거된 표기는 `Unknown command`를 반환합니다. `--json`도 받지만 응답이 항상 JSON이므로 결과는 바뀌지 않습니다.

**예시:**
```bash
# Describe all commands
oma describe

# Describe a specific command
oma describe "agent spawn"

# Describe a subcommand
oma describe "agent status"
```

---

## 리서치 및 산출물 명령 {#research-and-artifact-commands}

출력이 리서치 산출물, 프레젠테이션 또는 보고서일 때 유용한 계열입니다. 여기서는 의도적으로 짧게 설명하며, 워크플로우와 복구 선택은 연결된 가이드에서 자세히 다룹니다.

### intel suggest

시장 및 저장소 신호에서 제품 작업을 제안합니다.

```bash
oma intel suggest --topic "developer onboarding" --target ./my-product --dry-run
oma intel suggest --config .agents/intel.yaml --json
```

`--config`는 전체 설정을 제공합니다. 일회성 실행에서는 `--topic`, `--target`, `--repos`, `--since`, `--last-commits`로 입력을 선택합니다. `--output-dir`는 로컬 보고서 위치를 정하고, `--fixture`는 결정론적 검토를 위한 로컬 JSON fixture를 제공합니다. `--create-issue`는 승인된 후보를 GitHub에 등록하며 설정된 대상과 확인이 필요합니다. 저장소를 고르려면 `--base-repo <owner/name>`을 함께 사용하고, `--yes`는 이미 승인된 자동화 컨텍스트에서만 사용합니다. `--dry-run`과 `--json`은 안전한 검사 경로입니다.

### market

market 계열은 해석된 upstream `last30days` 엔진에 작업을 위임합니다. 게이트와 해석기부터 시작합니다.

```bash
TOPIC="browser automation pain points"
oma market detect-trap "$TOPIC"
oma market resolve --output json
oma market run "$TOPIC" --days 30 --emit=compact
```

`market detect-trap`은 키워드 트랩이나 지나치게 넓은 주제를 재구성안과 함께 종료 코드 2로 반환합니다. 사용자가 계속하기를 명시적으로 원할 때만 `--force`로 게이트를 우회합니다. `market resolve`는 `--refresh`와 `--offline`을 받고, `market update`는 OMA가 검토한 last30days 버전을 설치하거나 설치된 엔진을 그 버전으로 맞춥니다. 설치하기 전에 묻습니다. 터미널이 없거나 `--json`을 붙이면 `--yes` 없이는 아무것도 설치하지 않습니다. `market run`은 남은 인자를 해석된 Python 엔진에 전달하고 주제가 제공되면 `market.save_dir`에서 `--save-dir`를 추가합니다. upstream 플래그를 고르기 전에 [시장 조사](../guide/market-research.md)를 읽습니다. `--help` 출력은 관리 엔진의 것이며 릴리스에 따라 바뀝니다.

### docs

문서 드리프트를 검사할 때 docs 계열을 사용합니다. 명령은 보고서 중심이며 `sync`는 호스트 에이전트용 후보를 나열할 뿐 파일을 직접 수정하지 않습니다.

```bash
oma docs verify --json
oma docs verify --no-urls --report-file .agents/results/docs-drift.md
oma docs sync HEAD~3..HEAD --json
oma docs i18n --json --min-severity HIGH
oma docs lint --json --locales ko,ja
```

`verify`는 로컬 참조를 검사하고 `docs/generated/doc-refs.json`을 재생성합니다. `--urls-sync`는 선택적 `lychee` URL 검사가 끝날 때까지 기다립니다. `sync`는 staged 변경을 기본으로 사용하고, 없으면 `HEAD~1..HEAD`를 사용하며 `{doc, changedFiles, matchedRefs}` 후보를 출력합니다. `i18n`은 원문과 번역의 구조적 드리프트를 보고하고, `lint`는 번역 문서의 스타일 문제(`cjk-em-dash`, `wrong-language`, `broken-bold`)를 보고합니다. 둘 다 `web/docs`와 `web/i18n`의 Docusaurus 폴더를 읽습니다. 다른 위치는 [`oma-config.yaml`의 `docs.i18n`](../guide/configuration-reference.md)에 적습니다. 읽을 문서를 찾지 못한 검사는 오류로 끝납니다. 이 서브커맨드들은 문서를 자동으로 수정하지 않습니다.

### slide

`oma slide`는 1920×1080 HTML 슬라이드 조각이 있는 작업 디렉토리에서 동작합니다. 가장 작은 작업 경로는 다음과 같습니다.

```bash
oma slide create --output-dir .agents/results/slides/demo
# author slide-01.html and meta.json in that directory
oma slide validate --workspace .agents/results/slides/demo --output json
oma slide preview --workspace .agents/results/slides/demo
oma slide bundle --workspace .agents/results/slides/demo
```

품질 게이트는 overflow, overlap, 글꼴 크기 문제를 보고합니다. 단일 슬라이드 검사에는 `--slide <file>`을 사용하고, JSON 출력과 함께 `--report-file <path>`를 사용합니다. 검증 후에만 내보냅니다.

```text
oma slide export pdf --workspace <dir> --output-file <file>
oma slide export png --workspace <dir> --output-dir <dir> --resolution 1080p
oma slide export pptx --workspace <dir> --output-file <file>
```

PPTX 내보내기는 실험적입니다. 각 슬라이드의 그림 위에 텍스트 상자로 글자가 놓이며, `--pictures-only`를 쓰면 모든 글자가 그림에 남습니다. `slide import pptx <file>`, `slide asset fetch-video <url>`, `slide style list|preview|get <slug>`는 입력 자산과 스타일 탐색을 담당합니다. 작성 결정과 고정 스테이지 제약은 [oma-slide](../guide/content-and-research.md#slides-and-presentations)를 참고합니다.

### scholar

논문과 연구 메타데이터를 검색한 다음 공유 전에 사이드카를 검증합니다.

```bash
oma scholar search "vision language action" --limit 10
oma scholar resolve "Attention Is All You Need"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
```

`search`는 `--year-min`으로 OpenAlex 결과를 제한하고 `--always-fallback`으로 Semantic Scholar를 더할 수 있습니다. `get --section`은 `statements`, `evidence`, `relations`, `artifacts`, `citation`을 받습니다. `lint --lenient`는 연결되지 않은 레코드 간 참조를 경고로 낮추고, `--fail-on-warning`은 CI에서 경고도 실패로 처리합니다. CLI는 Knows와 OpenAlex를 함께 검색하고, OpenAlex에 결과가 없으면 Semantic Scholar를 쓰며, 제목이 같은 논문은 한 번만 보여 줍니다. 사이드카를 upstream에 제출하지는 않습니다. `cite`는 DOI나 `arXiv:<id>`의 참고문헌을 DOI 등록 기관의 레코드로 BibTeX, APA, IEEE(`--style`) 형식으로 출력합니다. 레코드에 없는 항목은 뺍니다.

### explain

`/explain`은 작성 워크플로우입니다. CLI는 워크플로우가 쓴 초안을 렌더링하고 결과를 검증합니다.

```bash
oma explain render draft.md
oma explain render draft.md --template doc --theme card
oma explain lint draft.md
oma explain components flow
oma explain patch .agents/results/explain/2026-09-09-change.html --panel C panel.md
oma explain validate .agents/results/explain/2026-09-09-change.html
oma explain validate --input-dir .agents/results/explain --output json --report-file .agents/results/explain/report.json
```

`render`는 Markdown 초안(파일 또는 `-`로 받는 stdin)을 자체 완결 HTML 한 장으로 만들어 `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`에 저장합니다. 다른 경로는 `--output-file`로 지정합니다. 초안에는 내용만 씁니다. `## ` 제목 하나가 패널 하나이고, 그 안에 컴포넌트 블록(`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`)을 넣습니다. 다이어그램 배치, 패널 행 구성, 테마(`--theme blueprint|card`, `--mode auto|light|dark`)는 렌더러가 정합니다. `--style off|warn|strict`는 문장 검사 수준이며 `strict`에서는 경고가 하나라도 있으면 렌더가 실패합니다. `components [name]`은 컴포넌트 문법을 출력합니다. `patch`는 페이지에 들어 있는 초안을 써서 패널 하나만 바꿉니다. `render --template sheet|doc`은 패널 격자와 목차가 있는 한 열 문서 중 하나를 고릅니다. `lint`는 렌더링 없이 초안의 문장만 검사합니다.

파일 또는 `--input-dir` 중 하나만 전달합니다. 검증은 자체 완결 HTML 계약을 검사하고 기계 판독 가능한 실패를 보고하지만, 설명의 정확성을 판단하지는 않습니다. [코드 설명서](../guide/code-explainer.md)를 참고합니다.

## 상태, 모델 및 메모리 검사 {#state-model-and-memory-inspection}

다음 계열은 지속 워크플로우 상태와 모델/프로바이더 진단을 제공합니다. 정리 성격의 작업에는 `--dry-run`을 우선 사용하고, 다른 프로그램이 결과를 소비하면 `--json`을 사용합니다.

### state

```text
oma state list --json
oma state list --all-projects --project /path/to/project --search migration
oma state get <session-id> --json
oma state trajectory <session-id>
oma state trajectory <session-id> --open
oma state decisions list work --json
oma state verify --workflow work --session-id <session-id> --json
oma state verify --workflow work --checkpoint remediation-choice --instance <review-round> --session-id <session-id> --json
oma state archive --older-than 90d --dry-run --json
oma state purge --older-than 90d --dry-run --json
```

`state verify --workflow <name>`은 `work`, `ultrawork`, `oma-mode` 실행이 기록했어야 하는데 기록하지 않은 결정을 보여 줍니다. 어떤 결정이 필요했는지는 실행 영수증으로 알 수 있습니다. `--checkpoint`와 `--instance`를 주면 어느 워크플로우든 결정 하나만 확인합니다. 워크플로우의 체크포인트 목록은 `state decisions list <workflow>`로 확인합니다. `state summary [session-id]`는 세션 요약을 조율 저장소로 내보냅니다.

`state emit`은 명시적인 category와 세션 메타데이터를 포함한 [L1](../getting-started/glossary.md#l1-and-l2-memory) 이벤트를 하나 기록합니다. 워크플로우가 요구하는 결정에 무엇에 관한 결정인지 알려 주는 `instanceId`가 없으면 거부합니다. `state migrate`는 레거시 세션을 선택한 프로필로 옮깁니다. `state repair`는 잘못된 상태 파일을 복구합니다. `state decisions list`와 `state inject-log list|get`은 필수 결정과 주입 감사 항목을 검사합니다. `state trajectory`는 세션의 L1 이벤트를 그 세션이 실행된 벤더 세션의 트랜스크립트와 합쳐, 프롬프트, 모델 응답, 도구 호출, 소요 시간, 토큰 사용량을 턴 단위로 정리한 기록 하나로 보여줍니다. `--open`을 붙이면 웹 대시보드의 `/trajectory`에서 엽니다. 트랜스크립트는 각 벤더의 세션 저장소에서 읽으며, Claude Code, Codex, Antigravity, Grok, Qwen Code, Kiro, pi, Command Code, Kimi, DeepSeek Harness, Cursor를 지원합니다. `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `KIMI_SHARE_DIR`, `DSH_HOME`을 따릅니다. Kiro는 프롬프트에만 시각을 기록하고 Cursor는 시각과 도구 결과를 기록하지 않으므로, Cursor 트랜스크립트는 세션 구간으로 자르지 않고 전체를 보여줍니다. 트랜스크립트를 읽을 수 없는 벤더는 L1 이벤트만 나옵니다. `state activate`, `state archive`, `state purge`는 명시적 작업이며 예전 불리언 작업 플래그는 거부됩니다. 이 명령은 로컬 상태를 바꾸므로 dry-run을 검토한 뒤에만 archive 또는 purge를 실행합니다.

### model

```bash
oma model check --json
oma model check --owner openai --fail-on-drift
oma model probe openai/gpt-5 --timeout 30s --json
oma model propose --owner anthropic --json
```

`model check`는 레지스트리와 실제 벤더 목록을 비교하고 새 후보를 probe할 수 있습니다. `model probe`는 벤더 CLI로 단일 슬러그를 테스트합니다. `model propose`는 `oma-config`의 `models:` 패치를 출력하며, 설정을 바꿀 의도일 때만 `--write`를 사용합니다. 벤더 가용성과 쿼터 때문에 레지스트리 항목이 유효해도 probe가 실패할 수 있습니다.

### agent 증거 명령 {#agent-evidence-commands}

네이티브 에이전트 실행은 증거 기반 순서를 사용합니다.

```bash
SESSION_ID="session-$(date +%Y%m%d-%H%M%S)"
oma agent context docs --difficulty Medium
oma agent begin docs docs "$SESSION_ID" --workspace .
# Use the runId and claimPath printed by begin.
oma agent verify "<run-id>" --required
# Or record one check and its real exit code
oma agent verify "<run-id>" -- bun run test
oma agent finish "<run-id>" "<claim-path>"
# Inspect, recheck without agents, or resume a session
oma agent resume "$SESSION_ID" --dry-run
oma agent resume "$SESSION_ID" --no-agents
# Run failed checks again, for example after a service was down
oma agent resume "$SESSION_ID" --no-agents --rerun-failed
# Preview or restore delivered files that changed after a claim
oma agent restore "<run-id>" --dry-run
oma agent restore "<run-id>"
```

- `agent context`: 역할에 맞는 그래프 선택 컨텍스트를 읽습니다.
- `agent begin`: 실행을 시작해 생성된 run ID와 `claimPath`를 출력하며, 이 체크아웃에 세션 계획이 없으면 경고합니다.
- `agent verify`: 고정된 검사(`--required`)를 실행하거나 `--affected`로 범위를 줄이거나 `--` 뒤의 명령을 실행합니다. 표준 출력에는 JSON 검증 기록만 출력하고, 검사 출력은 표준 오류로 보냅니다.
- `agent finish`: 클레임을 기록하고 누락되었거나 오래된 검사를 실행한 뒤 결과를 결정합니다. `begin` 전에 작성된 파일이나 다른 실행의 `claimPath`는 거부하며 실행을 열린 상태로 둡니다.
- `agent resume`: `--dry-run`은 각 작업을 `reused`, `ready`(`due`: `recheck` 또는 `agent`), `running`, `blocked`로 분류합니다. `--no-agents`는 에이전트를 시작하지 않고 필요한 재검사만 실행해 결정합니다. `--rerun-failed`는 파일이 바뀌지 않았어도 실패한 검사를 다시 실행합니다. `--max-attempts <n>`(기본값 `3`)은 계획이 허용하는 에이전트 재시도 횟수를 제한합니다.
- `agent restore <run-id> [files...]`: `finish` 때 보관한 사본에서 전달 파일을 바이트 단위로 되돌리고 덮어쓴 내용의 사본을 남깁니다. `--dry-run`은 쓰지 않고 표준 출력에 JSON, 표준 오류에 diff를 출력합니다. 수락된 다른 클레임에 현재 내용이 필요한 파일은 이름을 직접 지정하지 않는 한 그대로 둡니다.

자동 검사를 건너뛰려면 `agent finish`, `agent resume`, `agent spawn`에 `--no-recheck`를 전달하세요. 이 옵션이 없으면 호출자 권한으로 실행되며, `spawn`에서는 에이전트 샌드박스 밖에서, 네이티브 에이전트가 `finish`를 직접 호출할 때는 그 샌드박스 안에서 실행됩니다. `agent verify`, `agent finish`, `agent restore`, `agent resume`은 다른 프로젝트를 대상으로 하는 `--project-root <path>`를 받습니다.

계획과 클레임 형태는 [에이전트 결과 및 재개](../guide/agent-results-and-resume.md)를 참고하세요. 이 명령은 OMA 실행 계약용이며, 일반 사용자 작업은 `agent spawn`이나 `agent review`를 사용하면 됩니다.

### memory

```bash
oma memory status --json
oma memory keys --kind connection --dry-run --json
oma memory init --json
oma memory setup --port 3111 --dry-run --json
oma memory import --source claude --since 7d --dry-run --json
oma memory gc --scope sessions --keep 20 --dry-run --json
```

`memory gc --scope`는 `all`(기본값), `sessions`, `serena`를 받습니다. `--max-age <duration>`에는 `50d`처럼 단위가 필요하며, `0`이면 기간 기반 정리를 끕니다. 세션을 정리할 때 `memory gc`는 제거된 세션의 실행만 참조하는 전달 파일 사본과 작업 트리 스냅샷도 함께 지우며(JSON의 `prunedRunFiles`), 실행 기록 자체는 남습니다.

`memory keys`는 Honcho 연결 또는 임베딩 자격 증명을 설정합니다. `--dry-run`은 키를 읽거나 쓰지 않고 대상을 미리 보여줍니다. `memory setup`은 AgentMemory 엔드포인트를 준비하며 필요하면 `--install` 또는 `--start`를 사용할 수 있습니다. `memory daemon`과 `memory service`는 로컬 프로세스 또는 OS 서비스 통합을 관리합니다. `memory maintain backup|prune|vacuum`, `memory retry drain`, `memory upgrade`, `memory gc`는 유지보수 작업이므로 적용 전에 JSON 또는 dry-run 결과를 검사합니다. 백업은 `~/.agentmemory`를 복사하고, AgentMemory가 저장소를 다른 폴더에 두면 그 폴더도 `data-dir/`로 함께 복사합니다.

[기기 간 작업 이어받기](https://github.com/first-fluke/oh-my-agent/blob/main/docs/memory-hub.md)는 기본적으로 꺼져 있습니다. 기기별 인증 정보는 저장소 밖에 보관하세요. `oma memory hub scope --namespace <id>`로 현재 체크아웃과 정확한 브랜치, 선택 사항인 `OMA_HANDOFF_WORK`의 연결 범위를 미리 확인합니다. 게이트웨이 호스트에서는 테일넷 전용 HTTPS 프록시 뒤에서 `oma memory hub serve`를 실행합니다. 게이트웨이는 루프백에서만 연결을 받습니다. 다른 벤더의 CLI를 열기 전에 `oma memory hub sync`를 실행하면 민감한 정보를 제거한 요약을 주고받고 로컬 캐시에 참고 자료로 저장합니다.

## 스킬 관리 {#skill-management}

### 스킬 명령 고르기 {#choosing-a-skill-command}

오프라인 명령부터 시작합니다. **라이브**로 표시된 명령은 설정된 벤더 CLI를 통해 모델을 호출하므로 쿼터나 비용이 듭니다. 대부분은 비용 미리보기를 출력하고, `--yes`를 전달하지 않으면 확인을 요청합니다.

| 목표 | 명령 | 모델 호출 | 쓰는 대상 | 전제 조건 |
|:-----|:--------|:------------|:-------|:-------------|
| 스킬 간 설명 중복 확인 | `oma skill audit` | 없음 | 없음 | 설치된 스킬 |
| SKILL.md 작성 품질 lint | `oma skill lint [--skill <id>]` | 없음 | 없음 | 설치된 스킬 |
| 기록된 유용성 판정 재생 | `oma skill eval --skill <id>` (mock, 기본값) | 없음 | 없음 | 기록된 `_rollouts/`가 있는 `.agents/eval/<id>/`의 태스크 픽스처. 판정에는 채점 가능한 태스크가 최소 5개 필요 |
| 스킬 유용성 측정 | `oma skill eval --skill <id> --live [--record]` | **라이브**: 태스크마다 baseline과 treatment 갈래(`--trials`로 반복), 그리고 judge 호출 | `--record`일 때만 `_rollouts/` | 태스크 픽스처 |

"no coverage"나 "insufficient" 결과는 [문제 해결](../guide/troubleshooting.md)을 참고합니다.

### skill audit {#skills-audit}

설치된 스킬에서 설명이 겹치는지, 지나치게 일반적인 블랙홀 스킬이 있는지, 라이브러리 크기에 따른 라우팅 저하가 있는지 검사합니다.

```text
oma skill audit [--json] [--output <format>]
```

**옵션:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--json` | CI/CD용 JSON으로 출력 |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |

**검사 항목:**
- **설명 쌍 유사도**: 설치된 스킬을 두 개씩 짝지어 TF-IDF 코사인 유사도를 계산합니다. 60% 이상이면 경고, 75% 이상이면 실패합니다.
- **블랙홀 탐지**: 나머지 전부에 대한 평균 유사도가 양의 이상치(평균 + 1.5 × 표준편차 이상)인 스킬을 표시합니다. 설명이 지나치게 일반적이어서 라우팅을 가로챌 수 있다는 뜻입니다.
- **라이브러리 크기 저하**: 스킬이 60개를 넘으면 경고합니다(라이브러리가 커질수록 라우팅 정확도가 로그 함수 꼴로 떨어집니다).
- **집중도 검사**: 스킬이 번들처럼 비대해지면 경고합니다. 참조 문서가 20개를 넘거나(`SKILL.md` 외의 `.md` 파일, 벤더링된 트리는 제외) `SKILL.md` 본문이 25,000자를 넘는 경우입니다. 집중된 스킬이 번들보다 성능이 좋으며(SkillsBench, arXiv:2602.12670), 해법은 삭제가 아니라 분할입니다.

**종료 코드:** 경고 구간이거나 아무것도 없으면 `0`, 실패 구간에 든 쌍이 하나라도 있으면 `1`.

**예시:**
```bash
oma skill audit
oma skill audit --json | jq '.findings'
```

### skill lint {#skills-lint}

스킬 하나하나의 작성 스멜을 탐지합니다. 스킬 *사이의* 관계를 보는 `skill audit`과 달리, 단일 `SKILL.md` 안의 품질 결함을 봅니다. arXiv:2607.01456의 스킬 스멜 분류를 따릅니다(실제로 쓰이는 SKILL.md의 99% 이상이 스멜을 최소 하나 갖고 있습니다).

```text
oma skill lint [--skill <id>] [--json] [--output <format>]
```

**옵션:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--skill <id>` | 스킬 하나만 검사 |
| `--json` | CI/CD용 JSON으로 출력 |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |

**스멜:**

| 스멜 | 심각도 | 의미 |
|:------|:---------|:--------|
| `missing-name` | fail | 프론트매터 `name`이 없거나 비어 있음 |
| `missing-description` | fail | 프론트매터 `description`이 없거나 비어 있음. 라우팅이 여기에 달려 있음 |
| `weak-description` | warn | 설명이 40자 미만이라 라우팅 근거로 너무 빈약함 |
| `body-too-long` | warn | SKILL.md 본문이 500줄을 넘음. 세부 내용을 점진적 공개 뒤의 `resources/`로 옮길 것 |
| `template-placeholder` | warn | 코드 스팬 밖에 `{Placeholder}` 텍스트가 남아 있음 |
| `broken-reference` | fail | 존재하지 않는 `resources/`, `config/`, `scripts/`, `assets/` 파일을 참조함 |
| `verbose-description` | warn | 설명이 350자를 넘음. 라우팅 트리거와 제외 조건만 남기고 동작 세부 사항은 참조 문서로 옮길 것 |
| `malformed-frontmatter` | fail | SKILL.md가 유효한 YAML 프론트매터 매핑으로 시작하지 않음 |
| `invalid-directory`, `missing-skill-file`, `unreadable-skill-file` | fail | `--skill`로 선택한 스킬이 디렉토리가 아니거나, SKILL.md가 없거나, 읽을 수 없음 |

**종료 코드:** fail 심각도 스멜이 없으면 `0`, 하나라도 있으면 `1`.

**예시:**
```bash
oma skill lint
oma skill lint --skill oma-scholar
oma skill lint --json | jq '.smells'
```

### skill eval {#skills-eval}

스킬별 유용성을 측정합니다. 스킬을 로딩하면 held-out 태스크 결과가 실제로 좋아지는지 봅니다. 설명 경계의 중복을 재는 `skill audit`의 *유용성* 측 대응물입니다. `audit`이 "두 스킬이 중복인가?"를 묻는다면, `eval`은 "이 스킬이 도움이 되는가?"를 묻습니다.

```text
oma skill eval [--skill <id>] [--mock | --live] [--record] [--yes]
               [--against <path>]
               [--task-dir <path>] [--max-tasks <n>] [--trials <n>]
               [--neg-transfer] [--routing] [--require-coverage]
               [--json] [--output <format>]
```

**옵션:**

| 플래그 | 설명 |
|:-----|:-----------|
| `--skill <id>` | 평가할 스킬이나 워크플로우(단순 이름이며 경로 구분자를 쓰지 않습니다). 기본값은 `_all`입니다. |
| `--mock` | `_rollouts/`에 기록된 롤아웃을 재생합니다(기본값. 결정론적이며 LLM을 호출하지 않습니다). CI에서 안전합니다. |
| `--live` | 실제 에이전트를 디스패치합니다. 태스크마다 내부 디스패치로 baseline과 treatment 두 갈래를 실행합니다. 비용 미리보기를 출력하고 `--yes`가 없으면 확인을 받습니다. |
| `--against <path>` | 다른 `SKILL.md`나 그것이 든 폴더도 실행해 두 글을 비교합니다. `--live`와 `--skill`이 필요합니다. |
| `--record` | 캡처한 라이브 롤아웃(judge 판정 포함)을 `_rollouts/`에 저장해 이후 `--mock` 재생에 씁니다. `--live`와 함께일 때만 의미가 있습니다. |
| `--yes` | 비용 미리보기 확인을 생략합니다. `--live`와 함께일 때만 의미가 있습니다. |
| `--task-dir <path>` | 태스크 픽스처 디렉토리를 오버라이드합니다(워크스페이스 루트 안이어야 합니다). 기본값은 `.agents/eval/<skill>/`입니다. |
| `--max-tasks <n>` | 평가할 태스크 수를 제한합니다(결정론적 정렬 순서로 적용). |
| `--trials <n>` | 모든 갈래를 번갈아 가며 n번 반복합니다(1~10, `--live`에서만). |
| `--neg-transfer` | 부정적 전이를 감지하기 위해 같은 도메인의 인접 태스크도 표본으로 뽑습니다(기본값은 꺼짐). |
| `--routing` | 활성화를 측정합니다. 즉 태스크마다 모델이 어떤 설치된 스킬을 로딩할지 봅니다(`--live`는 측정하고, mock은 기록을 재생합니다). |
| `--require-coverage` | 태스크가 5개 미만이면 0이 아닌 코드로 종료합니다(CI가 조용히 초록으로 지나가는 것을 막습니다). |
| `--json` | CI/CD용 JSON으로 출력 |
| `--output <format>` | 출력 형식 (`text` 또는 `json`) |

**동작 방식:**

`.agents/eval/<skill>/`의 태스크 픽스처마다 이렇게 진행합니다.
1. **baseline 갈래**: 스킬을 로딩하지 않은 채 태스크 프롬프트를 디스패치합니다.
2. **treatment 갈래**: 프롬프트 앞에 `SKILL.md`를 붙인 뒤 디스패치합니다. 스킬의 파일은 프롬프트가 알려 주는 폴더에 놓입니다.
3. 각 갈래를 체커가 채점합니다(기본은 judge이며, 결정론적으로 쓰려면 assert나 regex를, 프로젝트를 고치는 태스크에는 command를 선택합니다).
4. `utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)`.

**판정:**

| 판정 | 조건 |
|:---------|:---------|
| `pass` | 2회 이상 시행에서 `utilityLift ≥ 5%`이고, 95% 구간이 0보다 위 |
| `warn` | `utilityLift > 0%`이지만 `pass`에는 모자람 |
| `fail` | `utilityLift ≤ 0%` (종료 코드 1) |
| `insufficient` | 채점 가능한 태스크가 5개 미만 (`--require-coverage`일 때만 종료 코드 1) |

**권장 모드:** 실제 스킬 유용성은 judge 체커와 함께 `--live`로 측정하세요. `--mock`은 기록된 judge 판정을 오프라인으로 재생하거나 결정론적 `assert`/`regex` 계약 검사를 실행할 때 사용합니다.

**모드 선택:** 모드는 플래그만으로 정해집니다. `--live`를 전달할 때만 라이브로 실행하며, 기본값은 mock 재생입니다. 이를 바꾸는 환경 변수는 없으므로 CI 명령에는 `--live`를 넣지 마세요.

**종료 코드:** pass나 warn이면 `0`, fail이거나 `--require-coverage`와 함께 insufficient면 `1`.

**예시:**
```bash
# Replay recorded rollouts (CI-safe)
oma skill eval --skill oma-scholar

# Live run with cost preview
oma skill eval --skill oma-scholar --live

# Live run, record results for future mock replay, skip prompt
oma skill eval --skill oma-scholar --live --record --yes

# JSON output for CI
oma skill eval --skill oma-scholar --json

# Fail CI when no tasks exist
oma skill eval --skill oma-scholar --require-coverage

# Compare a shorter text with the installed one
oma skill eval --skill oma-scholar --live --trials 3 --against drafts/oma-scholar/SKILL.md

# Limit to 10 tasks
oma skill eval --skill oma-scholar --max-tasks 10
```

`.agents/eval/` 픽스처 형식과 체커 종류는 [스킬 유용성 평가 가이드](../guide/skill-eval.md)를 참고하세요.

---

### help

도움말 정보를 표시합니다.

```text
oma help
```

사용 가능한 모든 명령이 포함된 전체 도움말 텍스트를 표시합니다.

### version

버전 번호를 표시합니다.

```text
oma version
```

현재 CLI 버전을 출력하고 종료합니다.

---

## 문제 해결 {#troubleshooting}

| 증상 | 원인 | 해결 |
|:--------|:------|:----|
| `Unknown command: ... Use oma --help.` | 짧은 별칭(`viz`, `s`, `img`), 콜론 표기(`agent:spawn`, `memory:init`), 또는 복수형 `skills audit` / `lint` / `eval` | [별칭과 제거된 표기](#aliases)의 표준 경로를 사용합니다 |
| `Unexpected argument for oma <path>. Use oma <replacement>.` | `vault rm`, `search api <url>`, `verify backend`처럼 이름이 바뀐 서브커맨드 | `vault delete`, `search api fetch <url>`, `verify agent backend` |
| `Removed option -r. Use --project-root.` (`--root`, `--session`, `--timeout-minutes`, `--max-age-days`도 해당) | 옵션 이름이 바뀌었습니다 | 메시지가 출력하는 표기를 사용합니다: `--project-root`, `--session-id`, `--timeout`, `--expires-after` 또는 `--max-age` |
| `Invalid duration: 30. Include a unit, e.g. 30s or 2m.` | `--expires-after`나 `--max-age` 같은 기간 옵션에 맨 숫자를 넣었습니다 | `30d`처럼 단위를 붙입니다 |
| `Interval was rounded. Review with --dry-run, then re-run with --accept-rounded to register it.` | `--every` 값이 깔끔한 cron 단계가 아닙니다 | `--dry-run`으로 미리 본 뒤 `--accept-rounded`를 추가하거나 `--cron`을 사용합니다 |
| `Nothing to set: pass at least one of --gate, --budget-minutes, --end, --description` | 계약 없이 `oma goal set`을 실행했습니다 | `--gate`, `--budget-minutes`, `--end`, `--description` 중 하나를 추가합니다 |

설치, 벤더, 훅, 예약 작업 문제는 [문제 해결 가이드](../guide/troubleshooting.md)를 참고합니다.

---

## 환경 변수 {#environment-variables}

| 변수 | 설명 | 사용처 |
|:-----|:-----|:-------|
| `OH_MY_AG_OUTPUT_FORMAT` | `json`으로 설정하면 JSON이 기본 출력이 됩니다. 명시적인 `--output text`가 우선합니다 | 공통 `--json` / `--output` 옵션을 사용하는 명령 |
| `MEMORIES_DIR` | 메모리 디렉토리 경로 오버라이드 | `agent status` |
| `OMA_GATE_TIMEOUT_MS` | `oma goal set --gate`가 설정한 25초 정지 게이트 예산을 줄임 | 지속 모드 Stop 훅 |

`oma skill eval`에는 모드를 바꾸는 환경 변수가 없습니다. `--live`만 라이브 실행을 만듭니다.

---

## 별칭과 제거된 표기 {#aliases}

별칭은 `oma` 하나뿐입니다. `oh-my-agent`의 짧은 바이너리 이름이며, 두 이름 모두 패키지와 함께 설치됩니다.

예전 표기는 `Unknown command`, `Unexpected argument`, `Removed option`으로 거부됩니다. 표준 형식을 사용합니다.

| 예전 표기 | 사용할 형식 |
|:-------------|:----|
| `viz`, `s`, `img`, `vid`, `sl` | `visualize`, `search`, `image`, `video`, `slide` |
| `agent:spawn`, `memory:init`, `schedule:add` 같은 콜론 형식 | `agent spawn`, `memory init`, `schedule create` |
| `skills audit`, `skills lint`, `skills eval` | `skill audit`, `skill lint`, `skill eval` |
| `verify <agent-type>` | `verify agent <agent-type>` |
| `vault rm` | `vault delete` |
| `recap --tool gemini`, `memory import --source gemini` | 대체 없음. Gemini CLI 기록 읽기는 제거되었습니다. Antigravity는 별도로 지원합니다(`--tool antigravity`) |
| `bridge <url>`, `OMA_BRIDGE_URL` | MCP 클라이언트에 URL을 직접 지정하세요 |
| `serena check`, `serena setup` | `code check`, `code install` |
| `oma-dart-check` | `oma code check` |
| `search api <url>`, `search api:search`, `search rss <url>`, `search rss:google` | `search api fetch <url>`, `search api search`, `search rss fetch <url>`, `search rss google` |
| `slide new`, `slide viewer`, `image list-vendors`, `video list-providers` | `slide create`, `slide preview`, `image vendor list`, `video provider list` |
| `-r`, `--root` | `--project-root` |
| `--session` | `--session-id` |
| `--timeout-minutes <n>` | `--timeout <duration>` |
| `--max-age-days <n>` | `--expires-after <duration>` (`schedule create`) 또는 `--max-age <duration>` (`memory gc`) |

이전 버전이 스케줄러, MCP 파일, Git 훅에 기록한 항목은 계속 동작합니다. `schedule:run`, `bridge`, `serena check`, `serena reap`, `serena daemon:gc`는 여전히 해석됩니다.
