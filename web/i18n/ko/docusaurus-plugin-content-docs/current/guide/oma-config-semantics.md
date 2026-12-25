---
title: "가이드: oma-config.yaml 시맨틱"
sidebar_label: 설정 로딩 규칙
description: OMA가 글로벌 및 프로젝트 YAML 설정을 읽고 로컬 설정을 적용하는 순서.
---

## 개요

OMA는 `$OMA_HOME/.agents/`(기본값 `~/.oma/.agents/`)에서 글로벌 기본값을 읽은 뒤,
작업 디렉토리에서 상위로 올라가며 찾은 가장 가까운 프로젝트 `.agents/`를 그 위에 overlay합니다.
각 범위(scope)는 다음 계층을 가질 수 있습니다.

- **공유 설정**: `oma-config.yaml`.
- **로컬 설정**: `oma-config.local.yaml`.

프로젝트의 공유 설정과 로컬 설정은 글로벌 설정을 오버라이드합니다. 서로 다른 상위
프로젝트 root는 절대 병합하지 않으며, 비어 있는 가장 가까운 `.agents/`도 프로젝트
경계로 취급합니다. 글로벌 기본값은 프로젝트 식별을 바꾸지 않습니다. 지원 키와 기본값은
[설정 레퍼런스](/docs/guide/configuration-reference)를 참고하세요.

## 해석 흐름

OMA는 글로벌 범위와 가장 가까운 프로젝트 범위에 같은 단계를 실행한 뒤 두 결과를 병합합니다.

```mermaid
flowchart TD
  global["Global shared YAML"] --> globalLocal["Global local YAML"]
  globalLocal --> project["Nearest project shared YAML"]
  project --> projectLocal["Project local YAML"]
  projectLocal --> envPreset["OMA_MODEL_PRESET"]
  envPreset --> effective(["Effective configuration"])
```

프로젝트 `.agents/`를 찾지 못했거나, 상위로 올라가다 글로벌 `.agents/` 디렉토리 자체에 도달하면 글로벌 결과만 사용합니다.

## 우선순위 표 {#precedence-table}

뒤쪽 행이 우선합니다. 일반 map은 재귀적으로 병합하고, 배열·스칼라·`null`은 앞선 값을 대체합니다.

| 순서 | 계층 | 규칙 |
|:-----:|-------|------|
| 1 | 글로벌 `oma-config.yaml` | OMA는 공유 설정을 `.agents/oma-config.yaml`에서 읽습니다. |
| 2 | 글로벌 `oma-config.local.yaml` | 로컬 파일이 잘못되면 설정 로딩이 중단됩니다. |
| 3 | 프로젝트 `oma-config.yaml` | 작업 디렉토리 또는 그 상위에서 가장 가까운 프로젝트 `.agents/`입니다. |
| 4 | 프로젝트 `oma-config.local.yaml` | 로컬 파일이 잘못되면 설정 로딩이 중단됩니다. |
| 5 | `OMA_MODEL_PRESET` | 비어 있지 않은 값이 해당 프로세스의 `model_preset`을 대체합니다. 빈 값은 오류입니다. |

:::tip[어떤 파일을 편집해야 하나요?]
OMA는 공유 설정을 `.agents/oma-config.yaml`에서 읽습니다. 각 범위에서 `oma-config.local.yaml`의 값이 `oma-config.yaml`의 같은 키보다 우선합니다. `oma doctor --profile`은 불러온 파일을 **Configuration sources** 아래에 나열합니다.
:::

프로젝트 로컬 오버라이드에는 변경한 말단 키만 local 파일에 넣으세요. 예를 들어 로컬 모델 선택을 공유 파일에서 분리할 수 있습니다.

```yaml
# .agents/oma-config.local.yaml
model_preset: claude
agents:
  backend:
    model: anthropic/claude-sonnet-5-6
```

가장 가까운 `.agents/` 디렉토리를 선택하려면 프로젝트에서 명령을 실행하세요. 잘못된 local 파일은 오류를 표시하고 중단하므로, 다시 시도하기 전에 수정하거나 제거해야 합니다.

## 설정 확인하기

```bash
oma doctor --profile                           # loaded files, resolved preset, per-role model and CLI
```

기존 CUE 설정을 옮기려면 `oma update`를 실행하세요. OMA는 원본을 백업하고, `cue`를 사용할 수 있으면 수정된 설정을 변환합니다. 변환에 실패하면 기존 파일을 보존합니다. 이 경우 값을 해당 공유 또는 로컬 YAML 파일로 옮기세요.

| 증상 또는 메시지 | 원인 | 해결 |
|--------------------|-------|-----|
| `OMA_MODEL_PRESET must be non-empty` | 변수가 export되었지만 비어 있음 | `unset OMA_MODEL_PRESET` |
| `Unknown model_preset "..."` | 오타, 또는 제거된 `custom_presets` 키에 정의한 이름 | 오류 메시지에 나온 프리셋 이름을 사용 |
| `Legacy preset name "..." is no longer valid` | `claude-only`처럼 이름 변경 전의 키 | 메시지 안내대로 이름을 바꾸거나 `oma update` 실행 |
| `[model-registry] User inline model "..." failed validation` | 불완전하거나 잘못된 `models:` 항목 | [모델 slug 인라인 지정](/docs/guide/per-agent-models#inlining-model-slugs) 참고 |

## 기본값

| 키 | 기본값 | 적용 시점 |
|-----|---------|--------------|
| `auto_update_cli` | `true` | 두 파일 모두 없거나 키가 누락된 경우 |
| `serena.mode` | `bridge` | 두 파일 모두 없거나 키가 누락된 경우 |
| `serena.auto_update` | `true` | 두 파일 모두 없거나 키가 누락된 경우 |
| `telemetry` | `false` | 두 파일 모두 없거나 키가 누락된 경우 |
| `vendor_auto_update` | 지정 없음 | 두 파일 모두 없거나 키가 누락된 경우이며, 이때는 벤더의 업데이트 설정을 그대로 둡니다 |
| `language` | `en` | 두 파일 모두 없거나 키가 누락된 경우 |
| `model_preset` | 필수 | 배포된 프로젝트 템플릿은 `auto`를 사용하며 schema는 비어 있지 않은 값을 요구합니다. |
| `translation_voice` | `balanced` | 두 파일 모두 없거나 키가 누락된 경우 |
| `timezone` | 시스템 timezone | 두 파일 모두 없거나 키가 누락된 경우 |

## 읽기 순서의 근거

사용자 전체 기본값은 `~/.oma/.agents/oma-config.yaml`(`OMA_HOME`을 설정했다면 `<OMA_HOME>/.agents/oma-config.yaml`)에서
편집하세요. 프로젝트의 공유·로컬 파일은 관련 없는 상위 프로젝트를 상속하지 않으면서
그 기본값을 오버라이드합니다. 프로젝트에서 시맨틱 메모리를 `none`으로 선택하면
글로벌 AgentMemory 선택을 오버라이드합니다.

## 참고 사항 {#notes}

- `oma-config.yaml`의 `language`는 에이전트 응답 언어를 제어합니다. 설치는 대화형 모드와 무인 모드 모두에서 저장된 값을 유지합니다. 새 설치는 `LC_ALL`, `LC_MESSAGES`, `LANG` 순으로 읽고, 하나도 없으면 런타임 로케일로 폴백합니다. 지역, 문자 체계, 인코딩 접미사는 지원하는 기본 언어로 대응하고, 지원하지 않는 로케일과 `C`, `POSIX`는 `en`을 씁니다. 언어를 묻는 프롬프트는 없습니다. 설치와 업데이트 경고 메시지는 시스템 로케일(`$LANG`)을 사용합니다.
- `auto_update_cli`는 글로벌 기본값보다 프로젝트 오버라이드를 먼저 사용하며, 어느 범위에서도 설정하지 않으면 기본적으로 활성화됩니다.
- `telemetry`(기본값 `false`)는 각 벤더 자체의 opt-out으로 연결되며, `oma install` / `oma update` / `oma link`가 값을 씁니다. Claude는 `DISABLE_TELEMETRY`와 `CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY`, Gemini와 Qwen은 `privacy.usageStatisticsEnabled`, Codex는 `analytics.enabled`와 `feedback.enabled`, Grok은 `[features] telemetry`, Antigravity(agy)는 `~/.gemini/antigravity-cli/settings.json`의 `enableTelemetry`를 씁니다. `telemetry: true`로 두면 해당 벤더에 대한 oma의 opt-out을 제거해 다시 수집에 동의합니다.
- `vendor_auto_update`는 기본적으로 지정하지 않으며, 이때 oma는 각 벤더의 업데이트 설정을 그대로 둡니다. `false`면 `oma install` / `oma update` / `oma link`가 벤더 자체의 업데이트 opt-out을 씁니다. 프로젝트 설정에는 Claude `env.DISABLE_AUTOUPDATER`, Codex `check_for_update_on_startup`, Qwen `general.enableAutoUpdate`를 씁니다. 각 CLI의 사용자 설정에는 그 CLI가 설정 디렉터리를 만든 뒤에 Grok `[cli] auto_update`, Kiro `app.disableAutoupdates`, opencode `update`, Kilo `autoupdate`, Kimi `[upgrade] auto_install`, Copilot `autoUpdate`를 씁니다. `true`는 oma가 쓴 opt-out을 지웁니다. Antigravity, Cursor, pi, Command Code, ZCode, Hermes는 설정 파일로 끄는 방법이 없어 변경하지 않습니다.
- `diagram`은 폐기되어 무시됩니다. 이제 `archify`와 `stack-diagram`은 CLI 래퍼나 설정 섹션 없이 upstream 에이전트 스킬로 바로 해석됩니다. [다이어그램 엔진](/docs/guide/diagram-engine)을 참고하세요.
- `video.hyperframes.check_interval_min`은 실행별 HyperFrames 툴체인(`oma video compose`, `oma update`)의 최신 버전 확인 빈도를 제한합니다. heygen-com/hyperframes 스킬은 skills-CLI로 설치합니다. `oma-config.yaml`이나 local YAML 오버레이에서 설정하세요.
- `market`(`path|python|save_dir`)은 `oma market`이 쓰는 설치된 `last30days` 엔진을 설정합니다. `managed|channel|check_interval_min`은 더 이상 쓰이지 않으며 무시됩니다. [Market Research](/docs/guide/market-research)를 참고하세요.
- 타입이 지정된 런타임 스키마는 `providers`, `free`, `agents`, `models`, `vendors`, `session`, `docs`와 필요한 값만 담는 스킬 섹션을 다룹니다. 배포 템플릿에는 `scm`, `memory`, `serena_reaper`, `mcp`처럼 각 사용처가 소유하는 블록도 있으며, 그 하위 키는 해당 사용처가 관리합니다. 이 목록에서 키를 추론하지 말고 [설정 레퍼런스](/docs/guide/configuration-reference)와 해당 블록의 기능 가이드를 참고하세요.
- `oma-config.yaml`을 직접 편집하는 것은 안전합니다. `oma install`과 `oma update`는 정규식 수준의 필드 치환을 사용하며, 자신이 관리하지 않는 사용자 편집 키(예: 커스텀 `agents:` 오버라이드, `session.quota_cap`)는 그대로 보존합니다.
- `oma update`는 배포 템플릿에는 있지만 사용자 파일에는 없는 최상위 키를 `# Added by oma update` marker 아래에 템플릿 기본값으로 덧붙입니다. 이미 있는 키는 절대 건드리지 않으므로 기존 내용은 바이트 단위로 그대로 유지됩니다. 일부러 지운 키는 템플릿 기본값으로 다시 나타나므로, 제외하려면 키를 지우는 대신 값을 명시적으로 지정하세요.
