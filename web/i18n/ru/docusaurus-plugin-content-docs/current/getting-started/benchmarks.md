---
title: Бенчмарки
description: Пять harness в Claude Code собрали один и тот же MVP детской 3D-платформы обучения по идентичному prompt. Проба показывает, как они работают и сколько стоят, а не какой из них лучше.
---

# Бенчмарки

Пять harness в Claude Code собрали один и тот же MVP творческой 3D-платформы обучения для детей по одному исходному prompt. Результаты оценены по рубрике из пяти осей: функциональность, соответствие спецификации, визуал, инженерное качество и эффективность.

**Это проба, а не рейтинг.** В таблице по одной сборке на harness, и новая сборка может изменить любую оценку. Даёт ли oh-my-agent лучшие результаты, чем обычный Claude Code, ещё не измерено.

> Условия запуска: `claude-opus-4-6`, effort `max`, `--max-budget-usd 20`, `--no-session-persistence`, `--setting-sources project,local`. OAuth через авторизованный CLI `claude` пользователя (без `ANTHROPIC_API_KEY`).

---

## Сравниваемые harness

| Harness | Механизм |
|---|---|
| `vanilla` | обычный Claude Code без плагина и навыка (baseline) |
| `oma` | `oh-my-agent`, подготовленный из исходников (`.agents/` + `.claude/`) |
| `omc` | `oh-my-claudecode` через `--plugin-dir` |
| `ecc` | `everything-claude-code`, установленный в `~/.claude/` |
| `superpowers` | `superpowers` через `--plugin-dir` |

---

## Оценки

| Harness | **Итого** | Func/35 | Spec/15 | Visual/20 | Eng/20 | Eff/10 |
|---|---|---|---|---|---|---|
| vanilla | 70.7 | 28.5 | 11.7 | 12 | 12.5 | 6 |
| oma | 80.6 | 32 | 13.3 | 15.3 | 15 | 5 |
| omc | 74.1 | 33.5 | 6.7 | 14.4 | 14.5 | 5 |
| ecc | 70.2 | 28.5 | 9.7 | 13 | 15 | 4 |
| superpowers | 72.9 | 30 | 9.3 | 11.6 | 14 | 8 |

### Экономика запусков

| Harness | Ходы | Длительность | Стоимость | Файлы (src) |
|---|---|---|---|---|
| vanilla | 42 | 8m 56s | $2.37 | 16 |
| oma | 31 | 15m 56s | $4.04 | 21 |
| omc | 61 | 9m 02s | $1.92 | 14 |
| ecc | 79 | 10m 20s | $3.84 | 22 |
| superpowers | 39 | 8m 13s | $1.28 | 18 |

---

## Сравнение целевых страниц

| vanilla | oma | omc | ecc | superpowers |
|---|---|---|---|---|
| ![vanilla](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/vanilla/01-landing.png) | ![oma](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/oma/01-landing.png) | ![omc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/omc/01-landing.png) | ![ecc](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/ecc/01-landing.png) | ![superpowers](https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/benchmarks/screenshots/superpowers/01-landing.png) |

Полные сравнения отдельных экранов (world builder, панель AI, галерея, состояние save→reload) находятся в [отчёте бенчмарка на GitHub](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks).

---

## Как вычисляются оси

| Ось | Вес | Основные сигналы | Инструменты |
|---|---|---|---|
| **Функциональность** | 35 | завершение сборки, запуск dev-сервера (HTTP 200 ≤45s), 5 проверок пользовательских сценариев, lint, ts-clean | `pm install/build/lint`, curl, chrome-devtools MCP, `tsc --noEmit` |
| **Спецификация** | 15 | 13 явно указанных результатов prompt, бонус за настоящий API | LLM-judge с brace-balanced JSON extractor |
| **Визуал** | 20 | анти-паттерны, удобство для детей, согласованность дизайн-системы, доступность | LLM-judge по скриншотам |
| **Инженерное качество** | 20 | охват кода, строгий TS, максимальный размер файла и глубина каталога, маркеры отложенных заглушек, отсутствие захардкоженных ключей | статический анализ (jq + grep + find) |
| **Эффективность** | 10 | число ходов, длительность по часам, стоимость на файл | JSON результата `claude -p` |

Judge спецификации и визуала запускаются для каждого harness 3 раза через `judge-multi.sh`, а оценки отдельных пунктов усредняются по раундам. Реализация находится в [`benchmarks/scoring/multiaxis/`](https://github.com/first-fluke/oh-my-agent/tree/main/benchmarks/scoring/multiaxis).

---

## Ограничения

1. **Переопределение prompt в superpowers:** оно было необходимо для запуска harness в неинтерактивном режиме (навык мозгового штурма с `<HARD-GATE>` блокирует одношаговые запуски). Результат показывает, что «superpowers может сделать после обхода шлюза», а не полностью сопоставимое сравнение.
2. **Усреднение нескольких judge по спецификации и визуалу, один запуск сценариев:** оценка сценариев требует работающего dev-сервера, поэтому выполняется один раз. Разницу в сценариях менее примерно 2 баллов считайте шумом. В выборке по одной сборке на harness, а у oma это последняя из 4: они набрали 88.0, 75.5, 77.1 и 80.0 балла и стоили $6.57, $8.19, $6.24 и $4.04. Между этими сборками навыки oma меняли, а перед последней оценкой (80.6) из заголовка первого экрана вручную убрали градиент.
3. **Нормализация стоимости:** ось эффективности использует стоимость на файл; абсолютная стоимость ($1.28–$4.04 в таблице) в оценку не входит.
4. **Баллы oma за lint начислены без проверки:** в его сборке есть скрипт `next lint` без конфигурации, поэтому lint не запускался, а оценка в таком случае даёт все 5 баллов. vanilla, ecc и superpowers получили 0, потому что их lint запустился и завершился ошибкой.

---

## Воспроизведение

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

Полный narrative каждого harness, исходные оценки и скриншоты хранятся в [`benchmarks/README.md`](https://github.com/first-fluke/oh-my-agent/blob/main/benchmarks/README.md). Этот файл создаётся `build-report.sh` из `multiaxis/*.json` каждого запуска, поэтому он всегда соответствует последним артефактам подсчёта.
