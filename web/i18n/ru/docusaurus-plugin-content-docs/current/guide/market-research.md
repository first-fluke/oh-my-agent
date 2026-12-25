---
title: "Руководство: исследование рынка (engine last30days)"
sidebar_label: Исследование рынка
description: Как skill oma-market проводит исследование сигналов сообществ через upstream engine mvanhorn/last30days, установленный как skill через skills CLI, — раздел market config, oma market resolve / update / run, gate detect-trap, сопоставление intent с framework и режимы ошибок.
---

# Исследование рынка

`oma-market` собирает данные о проблемах, трендах, отношении к конкурентам и новых возможностях за последние N дней по реальным показателям вовлечённости в сообществах: Reddit (upvotes и лучшие comments), X, YouTube transcripts, TikTok, Instagram, Hacker News, Polymarket, GitHub, arXiv, Techmeme, Digg, LinkedIn, StockTwits, Bluesky, web и другие.

Исследование выполняется через upstream engine [**last30days**](https://github.com/mvanhorn/last30days-skill) (MIT, Python 3.12+). oh-my-agent не форкает его: engine устанавливается как навык агента через [skills CLI](https://github.com/vercel-labs/skills), а oh-my-agent проверяет каждый запуск и добавляет сверху слой стратегических framework. Частота релизов, число звёзд и покрытие провайдеров принадлежат upstream-проекту и могут меняться.

---

## Быстрый старт

Попросите agent обычным языком. Фразы вроде «исследование рынка», «pain points», «анализ конкурентов», «voice of customer» или «выявление трендов» активируют skill `oma-market`:

```text
Найди главные проблемы, на которые разработчики жалуются в VS Code remote containers за последние 30 дней.
Сравни настроения сообщества о Cursor и Windsurf за последние 90 дней, frameworks swot,5f.
```

| Чем управлять | Эффект |
|---|---|
| «A vs B» или `--vs B` | Intent competitor: upstream comparison flow + SWOT + Porter's 5F |
| `--days 7`, `30`, `90` или `180` | Окно исследования |
| `--intent pain`, `trend`, `competitor` или `discovery` | Переопределяет автоматическую классификацию intent |
| `--frameworks none` или список вроде `swot,5f,pestel` | Отключает разделы framework или выбирает их |

Результат — один отчёт в `.agents/results/market/{topic-slug}-{YYYYMMDD}.md`. Его первая строка — badge engine (`🌐 last30days · <topic> · <window> · v<version>`), за ней следуют написанная engine сводка со ссылками в тексте, разделы framework и footer engine со списком пропущенных источников.

| Работают без key | Требуют upstream setup wizard (key или cookies) |
|---|---|
| Reddit, Hacker News, GitHub, Polymarket, web; arXiv, Techmeme и Digg после установки их вспомогательных CLI (это делает мастер настройки) | X, YouTube transcripts, TikTok, Instagram и другие источники с key; пропущенные источники перечислены в footer |

---

## Установка engine (нужен Python 3.12+) {#always-the-latest-engine--nothing-to-install}

```bash
oma market update   # asks, then installs the version that OMA has reviewed, or moves an installed one to it
```

```bash
# Illustrative output; the version, install path, and Python version vary.
oma market resolve
# engine:   last30days
# reason:   last30days 3.21.1 via home:~/.agents/skills
# root:     ~/.agents/skills/last30days
# skill:    ~/.agents/skills/last30days/SKILL.md
# version:  3.21.1
# python:   python3.14 (3.14.7, PATH)
# save_dir: <workspace>/.agents/results/market/raw
```

- `resolve` читает только установленные каталоги навыков и никогда не обращается к сети. Если ничего не установлено, статус не равен ok и выводится `oma market update`.
- `oma market update` спрашивает перед установкой, потому что engine — программа другого автора. Под агентом и с `--json` ответить некому: команда ничего не устанавливает и сообщает об этом. Тогда агент спрашивает вас и запускает `oma market update --yes`.
- `oma update` не трогает engine. После него запустите `oma market update`: новый релиз OMA может принести [более новую проверенную версию](../core-concepts/skills.md#skills-from-other-repositories).
- Python: `LAST30DAYS_PYTHON` → `market.python` → `python3.14`, `python3.13`, `python3.12`, `python3`, `python` в PATH (версия должна быть ≥ 3.12) → `uv python find '>=3.12'`. Если interpreter не найден, статус `resolve` не равен ok и печатается подсказка по установке; skill останавливается, а не скатывается к исследованию одним web search.
- Конфигурация engine и API key хранятся в `~/.config/last30days/` (их записывает upstream setup wizard с вашего согласия), поэтому переживают обновления engine.

Порядок разрешения (побеждает первое совпадение): `market.path` → `LAST30DAYS_HOME` → установленные каталоги навыков (`.agents|.claude|.codex|.cursor|.qwen|.kiro|.gemini|.copilot/skills/last30days` в проекте, затем под `~`, затем `~/.config/agents/skills/last30days` и plugin cache Claude Code). Установка через plugin Claude Code обновляется командой `/plugin`, а не через `oma market update`.

```bash
oma market run -- --help     # the engine's own flags (without `--`, oma prints its own help)
```

В более ранних релизах своя копия лежала в `~/.cache/oma-market/`. Она больше не читается; её можно удалить.

---

## Конфигурация

```yaml
market:
  path: null                      # explicit engine dir (pin)
  python: null                    # interpreter override
  save_dir: .agents/results/market/raw
```

`managed`, `channel` и `check_interval_min` устарели: они по-прежнему проходят валидацию, но игнорируются, а `resolve` выводит предупреждение, пока они заданы.

---

## Как работает запуск

```mermaid
flowchart TD
  trap["oma market detect-trap"] -->|"exit 2: refused"| reframe["Show the reframe; engine not run"]
  trap -->|ok| resolve["oma market resolve --json"]
  resolve -->|"ok: false"| stopNode["Stop with the update or Python hint"]
  resolve -->|"ok: true"| contract["Read the engine SKILL.md"]
  contract --> run["oma market run (same args as upstream)"]
  run --> synth["Synthesize per OUTPUT CONTRACT + frameworks"]
  synth --> check["Write the brief, then self-check the written file"]
```

1. `oma market detect-trap "<topic>"` — отклоняет темы-ловушки по ключевым словам и темы демографического шопинга (exit 2) и предлагает переформулировку. Пустая тема или тема длиннее 200 символов завершается с exit 4.
2. `oma market resolve --json` — engine и Python; останавливается при `ok: false`.
3. Agent полностью читает `SKILL.md` разрешённого engine и следует ему: setup wizard при первом запуске, разрешение handle / subreddit / hashtag до исследования (если доступен WebSearch), планирование query, precondition gate.
4. `oma market run "<topic>" <flags> --emit=compact` — те же аргументы, что и upstream-вызов `python3 scripts/last30days.py`; `--save-dir` добавляется из `market.save_dir`.
5. Синтез следует upstream OUTPUT CONTRACT (badge в первой строке, прозаический шаблон engine, его нумерованные LAWs), затем oma добавляет разделы framework между основным текстом engine и footer engine, ссылаясь только на clusters engine:

| Intent | Формирование запроса к engine | Framework |
|---|---|---|
| pain | тема в форме жалобы, `--days 30`, `--deep` при малом объёме данных | SWOT |
| trend | `--days 7/30/90/180`; «что сейчас в топе» выполняется как discovery | SWOT |
| competitor | `"A vs B"` → upstream comparison flow | SWOT + Porter's 5F |
| discovery | `--discover`, затем дополнительные `--drill` | SWOT + PESTEL |

6. Запишите `.agents/results/market/{topic-slug}-{YYYYMMDD}.md`, затем выполните self-check по записанному файлу; при необходимости исправьте и проверьте повторно до выдачи brief.

---

## Режимы ошибок

| Ситуация | Результат |
|---|---|
| Тема отклонена detect-trap | Показывается переформулировка; engine не запускается. `--force` — только после явного повторного подтверждения пользователя |
| Engine не установлен | `ok: false`; агент спрашивает вас, затем запускает `oma market update --yes` (устанавливает его через skills CLI) |
| Нет Python 3.12+ | `ok: false` с подсказкой по установке (brew / apt / `uv python install 3.12`) или задайте `LAST30DAYS_PYTHON` / `market.python`; замены одним web search нет |
| `oma market update` не удался | Показывается ошибка skills CLI; уже существующая установка продолжает работать |
| Источники без key | Пропускаются внутри engine и перечисляются в footer; включите их через upstream setup wizard |

---

## Дальнейшие шаги

- [Workflow для контента и исследований](./content-and-research.md) — выбор подходящей возможности для других задач исследования и работы с документами
- [Навыки из других репозиториев](../core-concepts/skills.md#skills-from-other-repositories) — какую версию внешнего навыка вы получаете
- [Семантика oma-config.yaml](./oma-config-semantics.md) — как объединяется раздел `market:`
- [CLI Commands: market](../cli-interfaces/commands.md#market) — полный список опций
- Upstream: [mvanhorn/last30days-skill](https://github.com/mvanhorn/last30days-skill)
