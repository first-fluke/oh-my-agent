---
title: 중요한 기본값
description: 라우팅, 모델 선택, 프로바이더, 업데이트, 텔레메트리, 브라우저 MCP, Serena 전송, 워크플로우 복구에 영향을 주는 oh-my-agent의 기본값을 설명합니다.
---

# 중요한 기본값

이 기본값은 설치된 OMA 런타임에 적용됩니다. `skills use`로 스킬 하나만 불러오면 지침은 제공되지만 프로젝트 훅, 프로바이더, 서비스는 설정되지 않습니다. 그 작업 경로나 런타임 설치를 고르려면 [설정 선택](./choose-setup.md)부터 시작하세요.

첫 프로젝트를 바로 사용할 수 있도록 기본값을 정하고, 사용자가 소유한 설정은 안정적으로 유지합니다. 기본값은 런타임에 해석되므로 키를 생략했을 때와 빈 값을 명시했을 때의 동작이 다를 수 있습니다. OMA는 작동하지만 예상과 다르게 동작할 때 이 페이지부터 확인하세요.

## 첫 실행에 영향을 주는 기본값

| 영역 | 기본값 | 결과 | 오버라이드 |
|---|---|---|---|
| 응답 언어 | 저장된 언어, 없으면 시스템 언어. 폴백은 `en` | 설치할 때 묻지 않고 언어를 감지합니다. `ko_KR.UTF-8` → `ko`처럼 지역 로케일은 지원하는 기본 언어로 대응하고, 지원하지 않는 로케일은 `en`을 씁니다. 사용자가 프롬프트에 쓴 언어가 이 설정보다 우선합니다. | `.agents/oma-config.yaml`의 `language` |
| 모델 라우팅([모델 프리셋](./glossary.md#model-preset)) | `auto` | 현재 런타임의 네이티브 에이전트 설정을 사용합니다. 알 수 없는 런타임은 `agents.default.cli`가 설정된 경우 그 값으로 폴백합니다. | `model_preset`, `agents.default.cli`, `agents.<id>` |
| 스킬 내용([스킬 프리셋](./glossary.md#skill-preset)) | 대화형으로 선택합니다. `--preset`을 주지 않은 무인 설정은 `all` | 프리셋은 스킬을 고릅니다. 공유 파일, 워크플로우와 에이전트 정의 전체, 훅, 프로바이더 설정은 런타임 설치에 그대로 포함되고, 이미 있는 다른 스킬은 유지됩니다. | `oma install --preset <name>`. [프리셋 한계](./installation.md#presets)를 참고하세요. |
| 코드 인텔리전스([기능 프로바이더](./glossary.md#capability-provider)) | `serena` | 새로 설치하면 Serena 설치를 시도하고 MCP 설정을 연결합니다. | `providers.code_intelligence: gortex` 또는 `serena` |
| 코드 검색 가드 | `block` | 코드 인텔리전스 프로바이더가 설정된 동안에는 PreToolUse 훅이 네이티브 `Grep`/`Glob`과 재귀 셸 검색(`rg`, `grep -r`, `find -name`)을 거부하고, 에이전트가 프로바이더의 도구를 쓰도록 안내합니다. 확인된 제외 대상 안에서만 이루어지는 검색과 프로젝트 밖 경로의 검색은 허용됩니다. 훅은 프로젝트 소스용 우회 방법을 안내하지 않습니다. | `providers.code_intelligence_guard: off` |
| 역할 가드 | 켜짐 | Claude Code와 Codex에서 PreToolUse 훅이 리뷰나 조사만 하는 역할의 프로젝트 수정과, 모든 역할의 `.agents/` 수정을 거부합니다. 결과 파일은 쓸 수 있습니다. 셸 명령으로 고치는 것은 잡지 못합니다. | `role_guard.enabled: false` |
| 시맨틱 메모리 | `agentmemory` | 설치와 업데이트 시 정상 동작하는 AgentMemory 엔드포인트를 재사용하거나 관리형 로컬 서비스를 설치하고 시작합니다. AgentMemory 설치, 시작 또는 헬스 체크가 실패하면 `oma install`과 `oma update`는 경고를 표시하고 계속 완료됩니다. 복구하려면 `oma memory status`와 `oma memory setup --start`를 실행하세요. 명시적으로 지정한 사용자 정의 엔드포인트는 교체하지 않고 확인만 합니다. | `providers.semantic_memory: honcho` 또는 `none`. `OMA_NO_AGENTMEMORY=1`이면 AgentMemory 설정을 건너뜁니다. |
| 웹 검색 | `native` | 별도 프로바이더를 선택하지 않으면 런타임의 네이티브 웹 채널을 사용합니다. | `providers.web` |
| 문서 프로바이더 | `context7` | 스킬이 요청하면 Context7 프로바이더로 문서를 조회합니다. | `providers.docs` |
| 텔레메트리 | 비활성화 | 링크할 때 OMA가 벤더 옵트아웃 설정을 작성합니다. | `telemetry: true` |
| CLI 자동 업데이트 | 활성화 | 비활성화하지 않으면 CLI가 업데이트를 확인합니다. 프로젝트 에셋이 CLI보다 새로우면 훅이 에이전트에게 알리고 CLI만 백그라운드에서 업데이트합니다. | `auto_update_cli: false` |
| 날짜 형식 | `ISO` | 프로젝트가 형식을 설정하지 않으면 ISO 형식으로 날짜를 표시합니다. | `date_format: US` 또는 `EU` |
| 시간대 | 시스템 시간대 | `timezone`을 생략하면 예약 및 보고 시간이 호스트 시간대를 따릅니다. | `timezone: Australia/Sydney` 또는 다른 IANA 이름 |
| Serena 전송 | `bridge` | 세션이 프로젝트별 Serena 서버 하나를 공유합니다. 브리지가 유일한 경로이며, 세션 도중 데몬이 죽으면 스스로 복구합니다. stdio로의 자동 폴백은 없습니다. | `serena.mode: stdio` |
| Serena 자동 업데이트 | 활성화 | 가능한 경우 `oma update`가 로컬 Serena 도구를 업그레이드합니다. | `serena.auto_update: false` |
| Serena 프로젝트 신뢰 | 모든 프로젝트 신뢰 | `trusted_project_path_patterns`가 없거나 비어 있는 새로운 Serena 2.x 설정에서 OMA가 `["**"]`를 설정해 프로젝트의 `ls_specific_settings`가 적용되도록 합니다. 프로젝트를 신뢰하면 해당 `activation_command`도 허용됩니다. 사용자가 정의한 패턴은 절대 덮어쓰지 않습니다. | `serena.trust_all_projects: false` |
| 브라우저 DevTools MCP | 설정되지 않음 | 기존 브라우저 항목을 유지하며, 새 대화형 설치에서는 `aside`를 제안합니다. | `mcp.devtools_browsers: [aside]`, `[chrome]`, `[firefox]`, `[ego]`, 또는 `[]` |
| Serena Reaper | 예약 경로 비활성화 | `serena_reaper.enabled: false`이면 주기적인 정리가 비활성화됩니다. 대화형 `oma serena reap`은 계속 실행됩니다. | `serena_reaper.enabled: true`와 `oma serena reaper enable` |

프로바이더 이름과 기본값은 런타임 로더와 설치 프로그램 프롬프트에서 가져옵니다. 설치 프로그램이 생성하는 설정 파일에는 사용 가능한 섹션의 주석이 포함되어 있으므로 해당 주석을 버전에 맞는 스키마 안내로 사용하세요.

## 설정 우선순위

OMA는 `$OMA_HOME/.agents/`(기본값 `~/.oma/.agents/`)에서 전역 기본값을 읽은 다음, 가장 가까운 프로젝트 `.agents/`의 공유 설정과 로컬 파일을 그 위에 덮어씁니다. 서로 다른 상위 프로젝트 루트는 병합하지 않습니다. 파일을 읽은 뒤에는 `OMA_MODEL_PRESET`이 `model_preset`을 덮어씁니다. 로컬 설정이 잘못되면 로딩이 중단됩니다. 각 범위에서 `oma-config.local.yaml`의 값이 `oma-config.yaml`의 같은 키보다 우선합니다.

고정 프리셋 순서를 적용하기 전에 모델 라우팅에는 두 가지 예외가 있습니다.

- `model_preset: auto`이면 현재 런타임의 네이티브 에이전트/모델 설정을 사용합니다. 명시적인 `agents.<id>` 오버라이드는 여전히 우선하며, 알 수 없는 런타임은 `agents.default.cli`를 사용할 수 있습니다.
- `model_preset: free`(또는 다른 `providers.<name>` LLM 프로바이더)이면 자식 스폰이 그 게이트웨이를 사용합니다. `providers.free.default_model`이 게이트웨이 모델을 선택하고 에이전트별 모델 고정을 대체합니다. 생략하면 `FREELLM_MODEL` 또는 프로바이더 폴백 `auto`를 사용합니다.

고정 프리셋에서 실제 순서는 다음과 같습니다.

1. `agents.<id>`의 명시적 오버라이드
2. 빌트인 프리셋의 해당 역할 항목. 프리셋에 없는 역할은 `auto`와 마찬가지로 런타임을 따릅니다.

`agents.default.cli`는 `oma agent spawn`만 읽습니다. 런타임을 알 수 없을 때 스폰할 벤더를 지정합니다. `custom_presets`와 `agents.orchestrator`는 더 이상 읽지 않으며, 설정 파일에 남아 있으면 `oma doctor`가 알려 줍니다.

`free` 프리셋은 세 프로바이더 설정 모두에 기본값을 제공합니다. `base_url`은 `http://127.0.0.1:31415/v1`, `api_key_env`는 `FREELLM_API_KEY`이며 호환성 별칭으로 `FREELLMAPI_API_KEY`도 허용되고, `model`은 `auto`입니다. 선택한 환경 변수에 사용할 수 있는 API 키가 여전히 필요하며 벤더 폴백은 없습니다. 시스템별로 남겨야 하는 값은 `oma-config.local.yaml`에 설정하거나 프로세스 수준 오버라이드에 `FREELLM_BASE_URL`과 `FREELLM_MODEL`을 사용하세요.

## 예상과 다르게 작동할 수 있는 기본값

`mcp.devtools_browsers` 키를 생략하면 현재 브라우저 항목을 그대로 둡니다. 빈 목록을 명시하면 조정할 때 브라우저 항목을 제거합니다. 브라우저 MCP 프로세스는 에이전트 세션마다 실행되므로 브라우저를 조작하는 태스크에서만 활성화하세요.

기본 Serena `bridge` 모드는 여러 에이전트가 한 프로젝트에서 작업할 때 중복 언어 서버 프로세스를 줄입니다. stdio로의 자동 폴백은 없습니다. 브리지가 유일한 경로이며, 공유 데몬이 세션 도중 죽으면 브리지가 대체 데몬을 시작하고 세션을 다시 초기화합니다. Serena를 사용할 수 없는 동안에는 코드 검색 가드가 네이티브 검색을 차단하지 않습니다. `stdio`는 프로세스를 엄격히 격리해야 할 때 명시적으로 선택하는 옵션입니다. Serena는 다음 도구 호출 때 언어 서버 자식을 자체 복구하며, 메모리 reaper는 별도 기능이므로 일반 사용에 활성화할 필요가 없습니다.

Serena 2.x는 새로운 설정에서 `trusted_project_path_patterns`를 비워 두므로, 프로젝트 수준의 `ls_specific_settings`(OMA의 Dart SDK 및 지연 분석 설정 포함)는 무시됩니다. OMA는 기본적으로 모든 프로젝트를 신뢰하며, 키가 없거나 비어 있을 때만 `trusted_project_path_patterns: ["**"]`를 씁니다. 기존 사용자 패턴은 그대로 유지됩니다. 신뢰된 프로젝트는 `activation_command`도 실행할 수 있으므로, OMA가 신뢰를 관리하지 않게 하려면 `oma-config.yaml`에서 `serena.trust_all_projects: false`를 설정하세요.

기본 텔레메트리 설정은 옵트아웃입니다. `telemetry: true`로 설정하면 다음 링크/업데이트에서 OMA의 벤더 옵트아웃 항목을 제거하여 텔레메트리에 의존하는 벤더 기능을 다시 활성화할 수 있습니다. 이 설정은 벤더 통합 변경을 제어하며, OMA가 자체 회계를 위해 작성하는 세션 비용 파일에는 영향을 주지 않습니다.

Serena의 사용 정보 전송은 이와 별개이며 기본적으로 꺼져 있습니다. OMA는 직접 시작하는 Serena와 작성하는 `stdio` MCP 항목에 `SERENA_USAGE_REPORTING=false`를 설정합니다. 전송을 유지하려면 환경 변수 또는 Serena MCP 항목의 `env` 블록에서 이 변수를 `true`로 설정하세요. 해당 항목에서는 `env` 값이 우선합니다.

## 복구 경로

| 증상 | 먼저 확인할 것 | 복구 |
|---|---|---|
| 벤더 파일이 오래됨 | `oma doctor`와 `oma link --dry-run` | `.agents/`를 원본으로 유지하면서 `oma link <vendor>`를 실행합니다. |
| 모델이 허용되지 않음 | `oma doctor --profile` | `auto`로 전환하거나 빌트인 프리셋을 사용하거나 `models:` 아래에 모델 슬러그를 정의합니다. |
| Serena 도구가 시간 초과됨 | `oma doctor`와 프로바이더 섹션 | `serena.mode: stdio`를 시도합니다. 메모리 압력이 원인이면 `oma serena reap --dry-run`으로 미리 확인합니다. |
| [지속 워크플로우](./glossary.md#persistent-workflow)가 멈추지 않음 | `.agents/state/*-state.json` | `workflow done`이라고 말하고, 워크플로우가 정리되지 않은 경우에만 상태 파일을 확인합니다. |
| 예약된 reaper가 아무 일도 하지 않음 | `oma doctor`의 Serena Reaper 섹션 | `serena_reaper.enabled: true`로 설정한 다음 `oma serena reaper enable`을 실행합니다. |
| 로컬 설정으로 시작이 깨짐 | `oma doctor`의 오류 경로 | 로컬 오버레이를 고치거나 제거합니다. |

[설치](./installation.md), [에이전트별 모델](../guide/per-agent-models.md), [OMA 설정 의미](../guide/oma-config-semantics.md)로 이어서 읽을 수 있습니다. 여기에 없는 문제는 [문제 해결](../guide/troubleshooting.md)을 참고하세요.
