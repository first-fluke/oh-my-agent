---
title: 벤치마크
description: 코드 질문 883개에 대한 oma-code, Serena, Gortex의 정답, 시간, 메모리 비교와 5개 Claude Code harness MVP 빌드 시험 결과입니다.
---

# 벤치마크

5개의 Claude Code harness가 동일한 raw 프롬프트로 같은 어린이용 3D 창의 학습 플랫폼 MVP를 구축했습니다. 결과는 5가지 평가 항목(functional, spec, visual, engineering, efficiency)으로 채점했습니다.

**순위가 아니라 시험 삼아 돌려 본 결과입니다.** 표에는 harness마다 빌드가 하나씩만 들어 있고, 다시 만들면 점수가 모두 달라질 수 있습니다. oh-my-agent가 순정 Claude Code보다 나은 결과를 내는지는 아직 재지 않았습니다.

> 실행 조건: `claude-opus-4-6`, effort `max`, `--max-budget-usd 20`, `--no-session-persistence`, `--setting-sources project,local`. 사용자가 로그인한 `claude` CLI의 OAuth 사용(`ANTHROPIC_API_KEY` 미사용).

---

## 비교 대상 harness

| Harness | 동작 방식 |
|---|---|
| `vanilla` | 순정 Claude Code, 플러그인/스킬 없음 (baseline) |
| `oma` | `oh-my-agent` 소스를 프로젝트에 심음 (`.agents/` + `.claude/`) |
| `omc` | `--plugin-dir`로 불러온 `oh-my-claudecode` |
| `ecc` | `~/.claude/`에 설치된 `everything-claude-code` |
| `superpowers` | `--plugin-dir`로 불러온 `superpowers` |

---

## 점수

| Harness | **총점** | Func/35 | Spec/15 | Visual/20 | Eng/20 | Eff/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### 실행 비용 분석

| Harness | Turns | Duration | Cost | Files (src) |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |

---

## 랜딩 페이지 비교

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

화면별 전체 비교(world builder, AI 패널, 갤러리, save→reload 상태)는 [GitHub 벤치마크 리포트](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks)에 정리되어 있습니다.

---

## 평가 항목별 산정 방식

| 평가 항목 | 가중치 | 핵심 시그널 | 도구 |
|---|---|---|---|
| **Functional** | 35 | build exit, dev-server 부팅 (HTTP 200 ≤45s), 5개 user-journey 체크, lint, ts-clean | `pm install/build/lint`, curl, chrome-devtools MCP, `tsc --noEmit` |
| **Spec** | 15 | 13개 명시적 프롬프트 deliverable, real-API 보너스 | brace-balanced JSON 추출기를 사용하는 LLM judge |
| **Visual** | 20 | 안티 패턴, 어린이 친화적 UX, 디자인 시스템 일관성, 접근성 | 스크린샷 기반 LLM judge |
| **Engineering** | 20 | 코드 범위, TS strict, 최대 파일 크기 + 폴더 깊이, deferred-stub 마커, 하드코딩된 키 없음 | 정적 분석 (jq + grep + find) |
| **Efficiency** | 10 | 완료까지 turns, wall-clock duration, 파일당 비용 | `claude -p` 결과 JSON |

Spec과 visual judge는 `judge-multi.sh`를 통해 harness당 3회 실행되며, 항목별 점수는 세 라운드를 평균 냅니다. 구현체는 [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis)에 있습니다.

---

## 유의 사항

1. **superpowers 프롬프트 오버라이드**: 비대화형 모드에서 harness가 동작하기 위해 필요한 조치였습니다(해당 harness의 `<HARD-GATE>` brainstorming 스킬이 단발성 실행을 차단합니다). 결과는 "게이트를 우회한 후 superpowers가 발휘할 수 있는 성능"을 반영하며, 순수한 동일 조건 비교는 아닙니다.
2. **spec과 visual은 다중 judge 평균, journey는 단일 실행**: journey 평가는 라이브 dev server가 필요하므로 단일 실행을 유지합니다. journey 점수 차이가 약 2점 미만이면 노이즈로 보아야 합니다. 표본 크기는 harness당 빌드 1회이고, oma는 네 번 만든 것 가운데 마지막입니다. 네 빌드의 점수는 88.0, 75.5, 77.1, 80.0점, 비용은 $6.57, $8.19, $6.24, $4.04였습니다. 빌드 사이에 oma의 스킬을 고쳤고, 마지막 채점(80.6점) 전에는 첫 화면 제목의 그라디언트를 손으로 지웠습니다.
3. **비용 정규화**: efficiency 항목은 파일당 비용을 사용하며, 표에 있는 절대 비용($1.28~$4.04)은 점수에 반영되지 않습니다.
4. **oma의 lint 점수는 검사 없이 받은 점수**: oma의 빌드에는 설정 파일 없이 `next lint` 스크립트만 있어서 lint가 실행되지 않았고, 이런 경우 채점 스크립트는 5점을 모두 줍니다. vanilla, ecc, superpowers는 lint가 실제로 실행되어 실패했기 때문에 0점입니다.

---

## 재현 방법

```bash
# Run all harnesses (sequential, ~45 min, ~$15-20 in API spend)
./benchmarks/run.sh

# Multiaxis scoring per harness (5-axis, 100pt) — single judge round
for h in vanilla oma omc ecc superpowers; do
  ./benchmarks/scoring/multiaxis/score.sh \
    /tmp/oma-benchmark-<timestamp>/projects/$h \
    $h \
    /tmp/oma-benchmark-<timestamp>/results/$h.json \
    /tmp/oma-benchmark-<timestamp>/multiaxis/$h
done

# Generate the report
./benchmarks/scoring/multiaxis/build-report.sh \
  /tmp/oma-benchmark-<timestamp> \
  $(pwd)
```

harness별 전체 서술, raw 점수, 스크린샷은 [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md)에서 관리됩니다. 이 파일은 각 실행의 `multiaxis/*.json`을 바탕으로 `build-report.sh`가 생성하므로, 항상 최신 scoring 산출물과 동기화된 상태를 유지합니다.

---

## 코드 인텔리전스 (`oma-code`) {#code-intelligence-oma-code}

위 harness 시험과는 별도의 테스트입니다. 2026년 12월 27일, TypeScript 또는 JavaScript, Python, Dart로 작성된 공개 저장소 9곳에 대한 동일한 질문 883개에 세 도구(`oma-code 0.3.1`, Serena 2.1.0, Gortex 0.64.14)가 답했습니다. 세 도구 모두 이 질문들을 사전에 본 적이 없었습니다. 각 질문은 한 번씩만 물었고, 첫 번째 답변만 채점했습니다. Serena에는 Python 질문을 두 가지 설정으로 한 번씩 묻고, 더 나은 쪽을 표에 넣었습니다.

### 정답 수

| | 질문 수 | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|---:|
| TypeScript, JavaScript | 291 | 288 | 277 | 214 |
| Python | 297 | 296 | 297 | 240 |
| Dart | 295 | 290 | 295 | 265 중 223 |
| **전체** | **883** | **874** | **869** | **853 중 677** |
| Gortex가 지원하지 않는 30개 질문을 제외한 정답률 | | 98.9% | 98.4% | 79.4% |
| 에이전트가 각 종류를 묻는 빈도로 가중한 정답률 | | 99.2% | **99.97%** | 91.6% |
| 틀렸거나, 빠진 것이 있는데도 알리지 않은 답변 | | 9 | **7** | 98 |

`oma-code`는 TypeScript와 JavaScript의 참조(uses)와 정의(definitions)에서 앞서며, 이 두 항목은 모두 맞혔습니다. Serena는 Python과 Dart에서 모두 맞혔고, 에이전트가 각 종류를 묻는 빈도로 가중했을 때 앞섭니다. 전체 정답 수에서 두 도구의 차이는 우연일 수 있을 만큼 작습니다. 에이전트 호출 100회 중 89회는 텍스트 검색이며, 여기서는 두 도구 모두 전부 맞혔습니다. 파일 이름 검색이 4회, 오류 검사가 4회이며, 이 두 항목에서는 Serena만 전부 맞혔습니다. `oma-code`의 오답 9건은 파일 목록에 불필요한 파일이 함께 포함된 8건과, 프로젝트 컴파일러가 보고하지 않는 오류를 보고한 1건입니다. 파일 목록 문제는 `0.3.2`에서 고쳤습니다. 다른 폴더의 설정 때문에 생긴 그 오류는 `0.3.3`에서 고쳤습니다.

### 시간과 메모리

워밍업된 상태에서 질문 하나당 중앙값이며, 괄호 안은 100건 중 95건이 이보다 빠른 시간입니다.

| | `oma-code 0.3.1` | Serena 2.1.0 | Gortex 0.64.14 |
|---|---:|---:|---:|
| 텍스트 검색 | 15 ms (60 ms) | 144 ms (394 ms) | 23 ms (287 ms) |
| 파일 이름 검색 | 13 ms (27 ms) | 115 ms (202 ms) | 4 ms (12 ms) |
| 심볼 참조 | 38 ms (406 ms) | 234 ms (1.6 s) | 6 ms (320 ms) |
| 정의 찾기 | 21 ms (297 ms) | 140 ms (274 ms) | 16 ms (123 ms) |
| 파일 오류 검사 | 178 ms (2.2 s) | 1.7 s (5.1 s) | 377 ms (15 s) |

`oma-code`는 질문마다 새 프로세스를 실행하고 인덱스를 두지 않으며, 질문 사이에 메모리를 점유하지 않습니다. 나머지 두 도구는 인덱스를 사용하는 서버 방식입니다. 다른 저장소 3곳에서 사전 준비 없이 첫 답변을 얻기까지 Serena는 5~22초, Gortex는 16~47초가 걸렸고, `oma-code 0.3.0`은 0.1초였습니다. 모든 질문을 마친 뒤 서버들이 점유한 메모리는 0.2~2.8 GB였습니다.

### 에이전트가 직접 써 봤을 때

위 질문들은 답이 맞는지를 보여 줄 뿐, 에이전트가 그 답으로 일을 더 잘하는지는 보여 주지 않습니다. 2026년 12월 27일에 작은 시험으로 이 점을 살펴봤습니다. Claude Code와 Sonnet 5.6이 공개 프로젝트 3곳에서 과제 3개를 텍스트 검색만으로, `oma-code 0.3.1`로, Serena 2.1.0으로, Gortex 0.64.14로 각각 두 번씩 수행했습니다. 24번 모두 과제를 풀었으므로, 어느 도구가 과제를 더 많이 풀게 하는지는 이 시험으로 알 수 없습니다. AI 모델 사용료를 줄인 도구도 없었습니다. 사용료는 도구가 답하는 속도가 아니라, 과제를 푸는 동안 모델이 읽고 쓴 글의 양으로 정해집니다. 텍스트 검색만 쓸 때와 비교해 사용료는 `oma-code`가 1.12배, Serena가 1.10배, Gortex가 1.63배였습니다. `oma-code`와 Serena의 차이는 우연일 수 있습니다. Gortex는 시험에 쓴 Windows 컴퓨터에서 변경 뒤의 오류를 거의 알려 주지 못했으므로, 다른 환경에서는 결과가 다를 수 있습니다.

### 공정하지 않거나 확실하지 않은 점

- 질문 작성과 채점을 모두 저희가 직접 했습니다. 이후 버전에서도 같은 질문으로 다시 측정할 예정이라 질문을 공개하지 않았으므로, 아직 다른 사람이 이 테스트를 재현할 수 없습니다.
- Serena와 Gortex는 문서화된 여러 설정 중 가장 좋은 구성으로 실행했으며, 인덱스를 미리 준비하고 일반 사용자보다 긴 제한 시간을 주었습니다. Python 질문에서 Serena는 Pyright로 297개, `ty`로 287개를 맞혔습니다. 질문의 종류는 Serena를 도구로 쓰던 에이전트들의 호출에서 가져왔습니다.
- 참조, 정의, 오류의 정답은 이 도구들이 쓰는 것과 같은 엔진에서 나왔습니다. Serena가 쓰는 Pyright, `tsserver`, Dart analysis server가 첫 목록을 만들었고, `oma-code`에 들어 있는 TypeScript 7과 `ty`가 TypeScript와 Python 목록을 확인했습니다. 결과가 다른 곳은 저희가 코드를 직접 읽었습니다.
- `oma-code`는 앞서 진행한 같은 성격의 테스트 이후 수정된 버전입니다. 또한 `oma-code`가 지원하는 세 언어만 물었습니다. 나머지 두 도구는 훨씬 많은 언어를 지원하며, 편집, 이름 바꾸기, 호출 추적 기능도 제공합니다.
- 세 도구를 번갈아 가며 측정하지 않았고, 테스트 중 컴퓨터에서 다른 작업도 함께 돌아가고 있었습니다. 작은 시간 차이는 의미가 없습니다.

모든 질문 종류, 이전 테스트 결과, 측정 조건은 [`crates/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/crates/README.md#benchmark)에서 확인할 수 있습니다. `oma-code`가 답하는 항목과 설정 방법은 [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code)를 참고하세요.
