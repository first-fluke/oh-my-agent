---
title: "가이드: Codex 권한"
sidebar_label: Codex 권한
description: 직접 시작한 Codex 세션에서 에이전트가 보고서를 저장하지 못하는 이유와 이를 허용하는 설정, 그 설정으로 함께 달라지는 점을 설명합니다.
---

# 가이드: Codex 권한

에이전트는 보고서를 `.agents/results`에, 메모와 잠금을 `.agents/state`에 씁니다. Codex는 `.agents`를 읽기 전용으로 둡니다. 직접 시작한 Codex 세션에서는 사용자의 Codex 설정만 이 두 폴더를 열 수 있습니다. 이 설정은 모든 프로젝트에서 Codex의 권한을 넓히므로 oh-my-agent가 대신 쓰지 않습니다.

`oma agent spawn`처럼 oh-my-agent가 시작하는 에이전트에는 설정이 필요 없습니다. oh-my-agent가 에이전트마다 두 폴더를 엽니다.

---

## Codex가 보호하는 것

신뢰하는 프로젝트에서 에이전트는 프로젝트와 임시 폴더를 바꿀 수 있고, 명령은 네트워크를 쓸 수 없습니다. `.agents`, `.codex`, `.git`, `.aws`는 그 안의 모든 내용과 함께 읽기 전용으로 남습니다. 자세한 내용은 Codex 문서의 [Protected paths in writable roots](https://learn.chatgpt.com/docs/agent-approvals-security#protected-paths-in-writable-roots)를 참고하세요.

설정이 없을 때 에이전트가 보고서를 저장하면 다음과 같이 됩니다.

| Codex 세션 | 결과 |
|:-----------|:-----|
| 대화형 | 에이전트가 그곳의 파일을 편집하기 전에 Codex가 묻습니다. 그곳에 쓰는 셸 명령은 거부됩니다 |
| 질문 없음: `codex exec` 또는 `approval_policy = "never"` | 쓰기가 실패하고, 보고서는 에이전트의 답변에만 남습니다 |

---

## 설정

다음 줄을 `~/.codex/config.toml`에 추가합니다. `CODEX_HOME`을 설정했다면 `$CODEX_HOME/config.toml`에 추가합니다. `default_permissions`는 파일의 첫 `[table]`보다 위에 있어야 합니다.

```toml
default_permissions = "oma"

[permissions.oma]
extends = ":workspace"

[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
```

다음 세션부터 에이전트는 질문 없이 두 폴더에 씁니다. `.agents`의 나머지와 `.codex`, `.git`, `.aws`는 읽기 전용으로 남습니다. 명령은 여전히 네트워크를 쓸 수 없습니다.

이 줄은 [권한 프로필](https://learn.chatgpt.com/docs/permissions)입니다. Codex는 프로필을 베타로 표시하며, 앞으로 바뀔 수 있습니다.

---

## 이 설정으로 함께 달라지는 점

이 설정은 oh-my-agent를 쓰는 프로젝트뿐 아니라 모든 프로젝트에 적용됩니다.

- **신뢰 여부를 아직 정하지 않은 프로젝트.** 설정이 없으면 Codex는 이런 프로젝트를 읽기 전용으로 둡니다. 설정이 있으면 에이전트가 보호된 폴더를 제외한 프로젝트 전체와 임시 폴더를 바꿀 수 있습니다. 대화형 Codex는 먼저 폴더를 신뢰하는지 묻습니다. `codex exec`는 묻지 않습니다.
- **`trust_level = "untrusted"`로 표시한 프로젝트.** Codex는 여전히 모든 명령 전에 묻습니다. 허용한 명령은 이제 두 폴더에도 쓸 수 있습니다.
- **이전 샌드박스 설정.** Codex는 프로필과 이전 설정 중 하나만 사용합니다. 사용자 파일에서 `sandbox_mode`와 `[sandbox_workspace_write]`를 지우고, 직접 추가한 폴더와 네트워크 접근은 프로필로 옮기세요.

```toml
[permissions.oma.workspace_roots]
"~/shared" = true

[permissions.oma.network]
enabled = true
```

---

## 설정이 듣지 않을 때

- **프로젝트가 이전 샌드박스를 선택한 경우.** 신뢰하는 프로젝트의 `.codex/config.toml`에 `sandbox_mode`가 있으면 프로필이 꺼집니다. 명령줄의 `--sandbox`도 마찬가지입니다.
- **Linux에서 폴더가 없는 경우.** Linux의 Codex는 명령이 시작되기 전에 있는 폴더만 엽니다. `oma install`, `oma update`, `oma link`는 프로젝트에 두 폴더를 만듭니다. Git이 두 폴더를 무시하므로, 새로 클론한 뒤에는 `oma link`를 실행하세요. 전역 설치만 있다면 직접 만드세요: `mkdir -p .agents/results .agents/state`.

프로젝트가 Codex를 쓰는데 두 폴더가 열려 있지 않으면 `oma doctor`가 힌트를 보여 줍니다. 힌트는 명령의 결과를 바꾸지 않습니다.

## 함께 보기

- [Codex 훅 신뢰](./codex-hook-trust.md): Codex가 사용자에게 요구하는 또 다른 승인
- [결과 확인과 재개](./agent-results-and-resume.md): 에이전트가 두 폴더에 저장하는 내용
