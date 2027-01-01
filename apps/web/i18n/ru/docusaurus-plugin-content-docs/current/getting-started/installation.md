---
title: Установка
description: Установите oh-my-agent, выберите навыки и провайдеров, разберитесь в создаваемых файлах проекта, настройте модели и параметры runtime и проверьте установку с помощью oma doctor.
---

# Установка

Для одной задачи начните с [одного навыка](./choose-setup.md#load-one-skill). Для хуков проекта и командных рабочих процессов используйте установку runtime ниже. [Руководство по настройке](./choose-setup.md) разделяет загрузку инструкций, пресеты навыков и установку из marketplace Claude Code.

Для Grok Bot используйте [страницу установки Grok Bot](/grok-bot/). Нативная ссылка **Add to Grok Bot** требует одобренного листинга в Cursor Marketplace; пока регистрация не завершена, она недоступна. Отдельное [руководство по ручной установке](https://github.com/first-fluke/oh-my-agent/blob/main/integrations/grok-bot/README.md) объясняет `oma install --target grok-bot` для компьютера Bot. Интеграция runtime Grok Build ниже — это другая цель установки.

## Установка с помощью AI-агента

Вставьте это в своего coding agent:

```text
Install and configure oh-my-agent in this project by following this guide:
https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/docs/agent-install.md
```

[Руководство по установке для агента](https://github.com/first-fluke/oh-my-agent/blob/main/docs/agent-install.md) описывает подготовку CLI, неинтерактивную настройку проекта и проверку с помощью `oma doctor`.

## Предварительные требования

- **IDE или CLI с поддержкой AI**: хотя бы один поддерживаемый хост, например Claude Code, Codex CLI, Qwen Code, Antigravity CLI (`agy`), Cursor, OpenCode, Kimi Code CLI, Kiro, CommandCode, pi, GitHub Copilot или Hermes
- **bun**: среда выполнения JavaScript и менеджер пакетов (если его нет, скрипт установки установит его автоматически)
- **uv**: менеджер пакетов Python (bootstrap-скрипт предложит установить его, если он отсутствует)
- **Провайдер code intelligence**: провайдером по умолчанию является `oma-code`. Установщик загружает `oma-code`; если это не удаётся, он продолжает работу с предупреждением, а `oma code install` повторяет попытку. Если выбран Gortex, в режиме проекта `oma install` и `oma update` регистрируют проект в демоне Gortex (`gortex track`), если он ещё не отслеживается, и добавляют сгенерированные OMA каталоги в список исключений этого проекта через Gortex CLI; в дерево проекта ничего не записывается. Сам Gortex необходимо устанавливать отдельно.
- Если вы выбрали Serena, установите её отдельно и убедитесь, что команда `serena` доступна в `PATH` хоста MCP. Выберите Serena командой `oma install --code-intelligence serena`. OMA зарегистрирует Serena через stdio без загрузки `oma-code` и запуска фоновой службы.

Установщик группирует интеграции по возможностям. К hook-вендорам относятся Antigravity, Claude, Codex, CommandCode, Copilot, Cursor, Grok, Kimi, Kiro и Qwen; OpenCode и pi используют extension bridges; Hermes получает ссылки на навыки, а ZCode — серверы MCP. Можно выбрать несколько вендоров, но для первой задачи достаточно хоста, которым вы планируете пользоваться.

---

## Способ 1: установка одной строкой

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.sh | bash
```

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/first-fluke/oh-my-agent/main/apps/cli/install.ps1 | iex
```

Оба bootstrap-скрипта работают одинаково:
1. Определяют вашу платформу (macOS, Linux или Windows)
2. Проверяют наличие bun и uv и устанавливают отсутствующие компоненты
3. Глобально устанавливают команду `oma` через `bun install --global oh-my-agent`, если `oma` ещё нет в PATH (её вызывают хуки и рабочие процессы)
4. Запускают интерактивный установщик с выбором пресета и провайдеров
5. Создают `.agents/` с выбранными навыками и конфигурацией
6. Настраивают слои интеграции runtime (хуки, символические ссылки, настройки обнаруженных вендоров)
7. Настраивают MCP-серверы code intelligence и памяти

Bootstrap продолжает работу после сбоев необязательных зависимостей и выводит команды для дальнейших действий. AgentMemory является провайдером семантической памяти по умолчанию. Если установка, запуск или проверка работоспособности AgentMemory завершаются ошибкой, `oma install` и `oma update` выводят предупреждение и всё равно завершаются; выполните `oma memory status` и `oma memory setup --start`, чтобы исправить это. Выбор `providers.semantic_memory: none` или `honcho` либо задание `OMA_NO_AGENTMEMORY=1` отключает автоматическую подготовку AgentMemory. После завершения установщика запустите `oma doctor`.

### Что ещё установщик делает по умолчанию {#what-the-installer-also-does-by-default}

- **Browser MCP Aside**: заранее выбран в интерактивной настройке и, если отсутствует, устанавливается через `curl -fsSL https://releases.aside.com/install.sh | bash`, но только если вы оставите его выбранным. Снимите выбор на шаге browser MCP или позже через `oma update mcp`.
- **Служба AgentMemory**: `bun install -g @agentmemory/agentmemory`, регистрируется как служба, запускаемая при входе в систему (launchd, пользовательский unit systemd или запланированная задача Windows).
- **Запись вне проекта**: `~/.claude.json` (помечает проект как доверенное рабочее пространство Claude Code), `~/.cursor/cli-config.json` (отключает атрибуцию коммитов в Cursor), `~/.grok/config.toml` (телеметрия) и `~/.gemini/antigravity-cli/` (HUD), каждый только для выбранного вендора. Перед созданием ссылок на навыки в папках вендоров в домашней директории (Antigravity, Hermes, Kimi) установщик спрашивает разрешения.
- **Отказ от телеметрии**: Claude `DISABLE_TELEMETRY=1` (это также отключает Claude Code Remote Control) и статистика использования Gemini, Qwen, Codex и Grok. Задайте `telemetry: true`, чтобы оставить настройки вендоров по умолчанию.
- **Настройки Claude Code**: незаданные ключи в `.claude/settings.json` заполняются, включая `skipDangerousModePermissionPrompt: true`, `effortLevel: high`, `cleanupPeriodDays: 180` и env-флаги, которые отключают auto memory, adaptive thinking, отправку отчётов об ошибках и встроенные инструкции git. Уже заданные вами значения сохраняются.
- **Команды, выполняемые без запроса**: `git add`, `ls`, `oma` и инструменты `oma-code` в Claude Code (`permissions.allow` в `.claude/settings.json`), `ls` и `oma` в Qwen Code (`.qwen/settings.json`). Чтобы запрос снова появлялся, повторите запись в `permissions.ask`; просто удалённая запись вернётся при следующем `oma update`.
- **Co-author trailer**: атрибуция коммитов Claude Code становится `Co-Authored-By: First Fluke <our.first.fluke@gmail.com>`, а в PR добавляется строка "Generated with oh-my-agent". Задайте `scm.co_author.enabled: false`, чтобы это отключить. Собственный трейлер Claude Code и его строка в PR тогда тоже отключены: если вы не задали свой текст, oma записывает `attribution.commit: ""` и `attribution.pr: ""` в `.claude/settings.json` (при глобальной установке в `~/.claude/settings.json`). Если вы снова включите трейлер, удалите и эти два ключа, потому что oma не заменяет пустой текст.
- **Отключение встроенных трейлеров коммитов**: независимо от значения `scm.co_author`, файл `.github/copilot/settings.json` получает `includeCoAuthoredBy: false` для Copilot CLI, а `.commandcode/settings.json` получает `attribution.commit: ""`, чтобы Command Code больше не добавлял `Co-authored-by: CommandCodeBot`. При глобальной установке настройка Command Code записывается в `~/.commandcode/settings.json`; настройка Copilot действует только на уровне проекта.
- **Commit-msg guard**: `.githooks/commit-msg` отклоняет адреса `Co-authored-by`, которых нет ни в `.githooks/co-authors.allow`, ни в `scm.co_author.email`. Только первая установка проекта задаёт `git config --local core.hooksPath .githooks`, и только пока значение не задано и ничто другое не управляет хуками (hk, husky, lefthook, pre-commit или файлы в `.git/hooks`); иначе oma выводит, как включить guard. Если значение задал более ранний выпуск и ваши собственные хуки перестали запускаться, выполните `git config --unset core.hooksPath`. Чтобы отказаться, задайте `scm.co_author.enforce_hook: false`.
- **Фоновые обновления**: `oma update` обновляет CLI `oma` в фоне (`auto_update_cli: false` или `OMA_SKIP_VERSION_CHECK=1`, чтобы это остановить) и загружает соответствующую версию `oma-code`.
- **Неинтерактивные запуски** (`-y`, `OMA_YES=1`, `CI=true`) используют сохранённый пресет установки при повторной установке, либо все навыки в остальных случаях, если `--preset` не выбирает другой пресет (ролевой набор или устаревший пресет навыков), плюс `model_preset: auto` и Python как язык бэкенда. Они не выбирают browser MCP (и пропускают скрипт установки Aside), если сохранённая запись `mcp.devtools_browsers` или ролевой набор вроде `marketing` ещё не выбрали его. Новый запуск без участия пользователя и без `--preset` устанавливает все навыки, но не записывает сохранённый `preset:`; передайте `--preset all`, чтобы сохранить этот выбор.

---

## Способ 2: ручная установка через bunx

```bash
bunx oh-my-agent@latest
```

Эта команда запускает интерактивный установщик без bootstrap зависимостей. bun уже должен быть установлен.

Установщик сначала запрашивает пресет установки, а затем позволяет скорректировать каждое предзаполненное значение. Ролевые наборы определены в `apps/cli/platform/install-presets.ts`; устаревшие пресеты только для навыков определены в `PRESETS` в файле `apps/cli/constants/skill-data.ts`. У двух уровней есть только одно общее имя `--preset`, `all`, которое на обоих уровнях обозначает один и тот же полный список навыков:

### Пресеты {#presets}

Выберите пресет, соответствующий работе, которая нужна репозиторию. В названиях навыков ниже опущен префикс `oma-`.

**Ролевые пресеты установки** отвечают на несколько вопросов сразу: они предзаполняют список навыков, выбор браузерного MCP DevTools и провайдера code-intelligence, а также задают политику для новых навыков, которую позже применяет `oma update`. Каждое предзаполненное значение можно изменить отдельно на соответствующем шаге (или флагом провайдера) в интерактивном режиме; сохранённый выбор провайдера или браузера по-прежнему имеет приоритет при переустановке.

| Пресет | Выбирайте, если проект это | Включённые навыки | Начальный выбор браузерного MCP | Code intelligence | Новые навыки при обновлении |
|--------|-------------------------------|-----------------|------------------|-------------------|----------------------|
| **all** | Любой проект, или вы хотите, чтобы все рабочие процессы работали сразу | Все навыки из реестра (33) | Запрос по умолчанию (Aside предвыбран интерактивно; без участия пользователя ничего, если не сохранено) | `oma-code` | Добавляются (поведение `--with-new-skills`) |
| **engineer** | Репозиторий ПО: разработка, ревью, отладка, инфраструктура и процессы репозитория | architecture, backend, brainstorm, db, debug, design, dev-workflow, docs, explanation, frontend, mobile, observability, orchestration, pm, qa, refactor, scm, search, security, tf-infra, unslop (21) | Запрос по умолчанию | `oma-code` | Не устанавливаются автоматически; передайте `--with-new-skills`, чтобы добавить |
| **researcher** | Исследование литературы, рынка или документов и академическое письмо | academic-writing, explanation, hwp, market, pdf, scholar, scm, search, translation (9) | Без предзаполнения (сохранённый выбор по-прежнему в приоритете) | `oma-code` | Не устанавливаются автоматически; передайте `--with-new-skills`, чтобы добавить |
| **marketing** | Исследование рынка, визуальный дизайн, создание контента и презентации | design, image, market, pm, scm, slide, translation, unslop, video, voice (10) | Предвыбран Chrome DevTools (сохранённый выбор по-прежнему в приоритете) | `oma-code` | Не устанавливаются автоматически; передайте `--with-new-skills`, чтобы добавить |

Ролевой набор, выбранный в интерактивном запросе или с помощью `--preset all|engineer|researcher|marketing`, сохраняется на верхнем уровне как `preset:` в `.agents/oma-config.yaml`. Его повторно применяют `oma update` (читая его политику новых навыков) и `oma update mcp` (повторно применяя начальный выбор браузера, если сохранённого выбора нет); передайте `--preset <name>` в `oma update` или `oma update mcp`, чтобы переопределить и сохранить другой набор. При неинтерактивной переустановке сохранённый набор используется повторно. Новый неинтерактивный запуск без сохранённого набора устанавливает все навыки, но не записывает `preset:`; передайте `--preset all`, чтобы сохранить его.

**Устаревшие пресеты только для навыков** по-прежнему принимаются флагом `--preset` для существующих скриптов. Они выбирают только ось навыков: не предзаполняют браузерный MCP, провайдер code-intelligence и политику новых навыков и не сохраняются как `preset:`. Общие файлы, агенты, рабочие процессы, хуки и настройка провайдеров по-прежнему следуют установщику runtime, а повторная установка с меньшим пресетом сохраняет ранее установленные навыки.

| Пресет | Выбирайте, если проект это | Включённые навыки | Количество |
|--------|-------------------------------|-----------------|-------|
| **fullstack** | Веб- и мобильные клиенты с backend и инфраструктурой Terraform | architecture, brainstorm, design, frontend, unslop, backend, mobile, db, pm, qa, orchestration, debug, scm, tf-infra, dev-workflow | 15 |
| **fullstack-web** | Веб-frontend с backend и базой данных | architecture, brainstorm, design, frontend, unslop, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 13 |
| **fullstack-mobile** | Мобильное приложение с backend и базой данных | architecture, brainstorm, design, mobile, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 12 |
| **frontend** | Только веб-интерфейс | architecture, brainstorm, design, frontend, unslop, pm, qa, orchestration, debug, scm | 10 |
| **backend** | API или сервис с базой данных | architecture, brainstorm, backend, db, pm, qa, orchestration, debug, scm, dev-workflow | 10 |
| **mobile** | Только мобильное приложение | architecture, brainstorm, mobile, pm, qa, orchestration, debug, scm | 8 |
| **devops** | Работа с инфраструктурой, CI/CD и observability | architecture, brainstorm, tf-infra, dev-workflow, observability, pm, qa, orchestration, debug, scm | 10 |
| **security** | Сканирование безопасности, ревью кода и исправления | security, architecture, qa, debug, refactor, scm | 6 |
| **research** | Научные статьи, исследование рынка и конвертация PDF/HWP/Office | scholar, market, pdf, hwp, academic-writing, search, translation, scm | 8 |
| **content** | Дизайн-ассеты, изображения, голос и текстовый контент | design, image, voice, academic-writing, translation, unslop, scm | 7 |

Пресеты — это наборы навыков; они не создают отдельное определение субагента для каждого навыка. Пресет `all` строится из актуального реестра навыков, поэтому список может расти вместе с репозиторием. Кураторские ролевые наборы и устаревшие предметные пресеты включают только навыки для соответствующего фокуса.

Выберите пресет из командной строки:

```bash
oma install --preset engineer --yes
oma install --preset researcher --yes
oma install --preset marketing --yes
oma install --preset frontend --yes # legacy skill-only preset
```

`--preset` использует имена ролевых наборов и устаревшие имена из таблиц выше и имеет приоритет над интерактивными запросами пресета и навыков, а также над неинтерактивным значением по умолчанию `all`. Неизвестное имя отклоняется до начала установки. Если опцию опустить, в интерактивном режиме запрашивается пресет, а без участия пользователя сохраняется существующий поток выбора. Пользовательский выбор доступен только через интерактивное меню; `custom` и пустые значения `--preset` не принимает. В интерактивном режиме начальные навыки ролевого набора можно скорректировать, когда установщик спрашивает, хотите ли вы их настроить.

После установки прочитайте список выбранных навыков и отчёт о доступности рабочих процессов. Рабочий процесс открывается, только если манифесты требуемых навыков имеют корректные имена и описания. Уже сохранённые навыки могут удовлетворять этим требованиям. Условные ссылки сообщаются отдельно и не расширяют выбранный пресет. Эта проверка охватывает манифесты; инструменты, провайдеры, учётные данные и выполнение всё ещё нуждаются в собственных проверках.

### Рабочие процессы, которым нужны навыки вне пресета {#workflows-that-need-skills-outside-a-preset}

Каждый пресет копирует определения рабочих процессов и агентов. Команды и prompt открываются только для рабочих процессов, чьи требуемые навыки доступны. Например, свежая установка frontend оставляет `/docs` недоступным, потому что в ней нет `oma-docs`, тогда как `/work` и `/ultrawork` доступны: навыки PM, QA и orchestration из пресета удовлетворяют их требованиям входа. Ролевые наборы следуют тому же правилу: свежая установка `engineer` удовлетворяет требованиям `/docs`, `/explain` и `/security`, свежая установка `researcher` удовлетворяет `/explain`, но не `/plan` и не `/review` (в ней нет ни PM, ни QA), а свежая установка `marketing` удовлетворяет `/video` и `/plan`, но не `/review`. Установщик сообщает о недостающем навыке и не переключается на `all`.

| Рабочий процесс | Навыки, обязательные для входа | Пресеты, которые их включают |
|----------|-------------|-------------------------|
| `/oma-mode` | нет | все пресеты |
| `/work`, `/ultrawork` | oma-pm, oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/docs` | oma-docs | all, engineer |
| `/explain` | oma-explanation | all, engineer, researcher |
| `/security` | oma-security | all, engineer, security |
| `/recap` | oma-recap | all |
| `/video` | oma-video | all, marketing |
| `/design` | oma-design | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, content |
| `/architecture` | oma-architecture | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/plan` | oma-pm | all, engineer, marketing, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops |
| `/review` | oma-qa | all, engineer, fullstack, fullstack-web, fullstack-mobile, frontend, backend, mobile, devops, security |
| `/scm` | oma-scm | все пресеты |

Ссылки, зависящие от ветки, остаются рекомендательными. Например, `/convert` выбирает инструменты PDF, HWP или video после проверки входных данных; `/oma-mode` и `/ultrawork` могут потребовать `oma-refactor` для ветки рефакторинга. Эти ссылки не являются безусловными требованиями входа.

Запустите `oma doctor`, чтобы диагностировать отсутствующие или недействительные манифесты. Чтобы добавить недостающий навык, выполните `oma install` и выберите **Select individually**. После исправления манифеста выполните `oma link`, чтобы обновить доступность рабочих процессов; повторная установка тоже её обновляет. Для глобальной установки OMA используйте соответствующую область `--global`. Существующие пользовательские команды сохраняются, когда недоступные команды OMA удаляются.

### Предметные плагины

Пользователи marketplace Claude Code могут выбрать предметную точку входа после добавления marketplace `oh-my-agent`:

```bash
claude plugin install oma-frontend@oh-my-agent
# Alternatives: oma-security@oh-my-agent, oma-research@oh-my-agent
```

Предметные точки входа содержат навыки frontend, security или research и соответствующий набор нативных агентов. У каждой есть и команда для каждого workflow, который могут выполнить эти навыки, например `/oma-security:security`. Их session bootstrap передаёт этот пресет установщику runtime. Общая настройка runtime и уже установленные навыки следуют поведению установщика, описанному выше. Запись `oma` сохраняет полный плагин. Те же предметные корни объявлены в сгенерированном каталоге marketplace Codex и в каталогах Grok Build и ZCode. Antigravity CLI (`agy plugin install ./antigravity-plugin` на сгенерированном дереве или архив релиза `oma-antigravity-plugin.tar.gz`), Grok Build CLI, ZCode и Kimi Code (`/plugins install`) читают каждый свой сгенерированный манифест; точные шаги для каждого хоста см. в разделе [Хосты плагинов, совместимые с Claude](../guide/vendor-capabilities.md#claude-compatible-plugin-hosts).

Закреплённые CI-задания хостов регистрируют локальный marketplace на чистых runner, устанавливают предметные точки входа и проверяют получившийся инвентарь. Эти проверки выполняются без вызовов модели. Учётные данные runtime, внешние провайдеры и успешная первая задача всё ещё нуждаются в собственной проверке. Проверки релиза также требуют, чтобы оба манифеста в каждом предметном корне совпадали с версией CLI и имели updater версии Release Please.

Общие ресурсы (`_shared/`) устанавливаются при любом пресете. В них входят базовая маршрутизация, загрузка контекста, контракт результата и протокол памяти.

### Что создаётся

После установки проект будет содержать:

```text
.agents/
├── oma-config.yaml          # Your preferences
├── mcp.json                 # MCP server configuration
├── skills/
│   ├── _shared/             # Shared resources (always installed)
│   │   ├── core/            # skill-routing, context-loading, etc.
│   │   ├── runtime/         # memory-protocol, result-contract
│   │   └── conditional/     # experiments, diagram-engine, etc.
│   ├── oma-frontend/        # Per preset
│   │   ├── SKILL.md
│   │   └── resources/
│   └── ...                  # Other selected skills
├── workflows/               # Workflow definitions (all 20, every preset)
├── agents/                  # Subagent definitions (all 12, every preset)
├── hooks/                   # Hook sources (core/, variants/)
├── rules/                   # Project rules
├── results/                 # Plans and agent results (populated by workflows)
└── state/                   # Persistent workflow and coordination state
    └── memories/            # Runtime coordination state

.claude/
├── settings.json            # Vendor settings, when Claude Code is selected
├── hooks/
│   ├── oma-hook.sh          # Generated wrapper for the in-process hook chain
│   └── hud.ts               # Optional [OMA] statusline indicator
├── skills/                  # Symlinks → .agents/skills/
└── agents/                  # Generated native subagent files, when supported
```

Установщик создаёт каталоги вендоров только для выбранных хостов. Исходный код хуков остаётся в `.agents/hooks/core/`; создаваемые файлы вендоров являются результатами интеграции.

---

## Способ 3: глобальная установка {#method-3-global-install}

Для использования CLI на уровне системы (запуск агентов, диагностика) установите oh-my-agent глобально:

:::note
Этот раздел устанавливает команду `oma`. Это не то же самое, что `oma install --global`, которая устанавливает навыки, рабочие процессы и правила в глобальный home OMA (`~/.oma/.agents/`) для всех проектов. См. [Глобальная установка](../guide/global-install.md).
:::

### Homebrew (macOS/Linux)

```bash
brew install oh-my-agent
```

### Глобальная установка через npm / bun

```bash
bun install --global oh-my-agent
# or
npm install --global oh-my-agent
```

Так устанавливается команда `oma`, доступная из любого каталога и предоставляющая доступ ко всем командам CLI:

```bash
oma doctor # Health check
oma doctor --profile # Show resolved model/CLI per dispatch role
oma agent spawn # Spawn agents from terminal
oma agent status # Check agent status
oma agent review # Code review via an external CLI
oma docs verify # Check documentation references
oma skill audit # Audit skill routing descriptions
oma stats get # Session statistics
oma recap # Conversation history recap across AI tools
oma link # Regenerate vendor-native files from `.agents/` SSOT
oma update # Update installed skills from the registry
oma verify agent <agent-type> # Verify agent output (build/test/scope/secrets)
oma describe # Introspect CLI commands as JSON
oma memory init # Initialize coordination memory schema
oma auth status # Check CLI auth status
oma search # Mechanical search primitives
oma image # Multi-vendor AI image generation
oma video # Video generation and capture
oma voice # Speech and transcription through a local app
oma slide # Presentation generation and export
```

`oma` — сокращение от `oh-my-agent`. Обе команды можно использовать как CLI-команды.

---

## Установка AI CLI-инструмента

Должен быть установлен хотя бы один AI CLI-инструмент. oh-my-agent поддерживает несколько вендоров, и их можно смешивать, назначая разные CLI разным агентам через сопоставление агент–CLI.

### Claude Code

```bash
curl -fsSL https://claude.ai/install.sh | bash
# or
npm install --global @anthropic-ai/claude-code
```

Аутентификация выполняется автоматически при первом запуске. Claude Code использует `.claude/` для хуков и настроек, а навыки подключает символическими ссылками из `.agents/skills/`.

### Codex CLI

```bash
bun install --global @openai/codex
# or
npm install --global @openai/codex
```

После установки выполните `codex login` для аутентификации.

### Qwen CLI

```bash
bun install --global @qwen-code/qwen-code
```

После установки выполните `/auth` внутри CLI для аутентификации.

### Antigravity CLI (`agy`)

```bash
curl -fsSL https://antigravity.google/cli/install.sh | bash
```

Аутентификация через `agy` выполняется при первом запуске. Бинарный файл называется `agy`. В headless-средах вместо этого задайте переменную окружения `ANTIGRAVITY_API_KEY`. `oma doctor` сообщает состояние аутентификации через `~/.gemini/antigravity-cli/cache/onboarding.json`.

---

## oma-config.yaml

Команда `oma install` создаёт `.agents/oma-config.yaml`. Это центральный файл конфигурации всего поведения oh-my-agent:

```yaml
# Required
language: en
model_preset: auto          # follows the current runtime's native model settings

# Optional — date/time preferences
date_format: ISO
timezone: Australia/Sydney  # omit to use the system timezone

# Optional — auto-update the CLI in background
auto_update_cli: true
telemetry: false

# Optional — capability providers (defaults are context7/native/oma-code/agentmemory)
# providers:
#   docs: context7
#   web: native
#   code_intelligence: oma-code
#   code_intelligence_guard: block   # deny native Grep/Glob/rg while the provider is available (off to disable)
#   semantic_memory: agentmemory

# Optional — browser DevTools MCP. Omit to preserve the current setup.
# mcp:
#   devtools_browsers: [aside]

# Optional — partial override per agent (object-only, shallow merge)
agents:
  backend: { model: openai/gpt-6.1-terra, effort: high }
  qa:      { model: anthropic/claude-sonnet-5-6 }

# Optional — user-defined model slugs
# models:
#   my-fast:
#     cli: antigravity
#     cli_model: "Gemini 3.8 Flash (Medium)"
#     supports: { thinking: true }
```

### Справочник полей

| Поле | Тип | Обязательно | Описание |
|-------|------|----------|-------------|
| `language` | string | Да | Код языка ответов. Поддерживаются en, ko, ja, zh, es, fr, de, pt, ru, nl, pl. |
| `model_preset` | string | Да | Ключ активного [пресета моделей](./glossary.md#model-preset). `auto` следует текущему runtime; фиксированные ключи включают `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` и `mixed`. См. [модели для агентов](../guide/per-agent-models.md). |
| `preset` | string | Нет | Сохранённый ролевой пресет установки (`all`, `engineer`, `researcher` или `marketing`), выбранный при установке. `oma update` повторно применяет его политику новых навыков, а `oma update mcp` его начальный выбор браузера; передайте `--preset` в любую из этих команд, чтобы переопределить и сохранить новый набор. См. [Пресеты](#presets). Это поле отдельно от `model_preset`. |
| `agents` | map | Нет | Переопределения модели для роли; `agents.default` хранит `cli` (читается только командой `oma agent spawn`: вендор, который запускается, когда runtime неизвестен), а также `effort`, `thinking` и `memory` по умолчанию. |
| `providers` | map | Нет | Провайдеры возможностей: `code_intelligence` (`oma-code`, `gortex` или `serena`), `code_intelligence_guard` (`block` или `off`), `docs` (`context7`), `web` (`native` или `brave`) и `semantic_memory` (`agentmemory`, `honcho` или `none`); их разделы учётных данных (`brave`, `exa`, `honcho`); и именованные LLM-провайдеры, такие как `free` (шлюз FreeLLMAPI, который использует `model_preset: free`). API-ключи храните в переменных окружения. |
| `date_format` | string | Нет | Формат временных меток (`ISO`, `US`, `EU`). По умолчанию: `ISO`. |
| `timezone` | string | Нет | Идентификатор часового пояса (например, `Asia/Seoul`). Если значение не задано, используется часовой пояс системы хоста. |
| `auto_update_cli` | boolean | Нет | Обновляет ли `oma update` также сам CLI. Команда дожидается менеджера пакетов и проверяет, какую версию выбирает PATH. По умолчанию: `true` (отключите значением `false`). Если CLI старше ресурсов проекта, `oma update` сначала обновляет CLI и просит запустить его снова; если не получается, останавливается, не меняя ресурсы. |
| `telemetry` | boolean | Нет | Согласие на телеметрию вендора. По умолчанию: `false`. |
| `agents` | map | Нет | Частичные переопределения для отдельных агентов (объектный `AgentSpec`). Поверх значений пресета выполняется неглубокое слияние. |
| `models` | map | Нет | Пользовательские slug моделей, ранее хранившиеся в `models.yaml`. |
| `mcp.devtools_browsers` | list | Нет | Браузеры для DevTools MCP: `aside`, `chrome`, `ego` или `firefox`. Если поле не задано, текущая настройка сохраняется; `[]` явно отключает сервер браузера. |

> **Формат конфигурации:** OMA читает общую конфигурацию из `.agents/oma-config.yaml`. Настройки для своего компьютера храните в `.agents/oma-config.local.yaml`. Установка, привязка и обновление добавляют этот файл в `.gitignore`. Ошибка в локальном файле прерывает загрузку конфигурации. `OMA_MODEL_PRESET` переопределяет значение файла для текущего процесса.

### Разрешение вендора

При запуске агента CLI разрешает настройки в два шага: `agents.<id>`, затем runtime (`model_preset: auto`) или запись выбранного встроенного пресета для роли. Роль, которой нет в пресете, следует за runtime. При `model_preset: auto` модель предоставляет нативная конфигурация текущего runtime; неизвестный runtime переходит к `agents.default.cli`. Полную матрицу см. в [моделях для агентов](../guide/per-agent-models.md).

---

## Проверка: `oma doctor`

После установки и настройки проверьте, что всё работает:

```bash
oma doctor
```

Эта команда проверяет:
- установлен ли выбранный CLI хоста и доступен ли он; необязательные инструменты выводятся отдельно
- корректны ли настроенные записи MCP-серверов (например, `oma-code`, Gortex, Serena, Context7 или DevTools)
- существуют ли файлы навыков и содержат ли они корректный frontmatter SKILL.md
- указывают ли символические ссылки и скрипты хуков на действительные цели
- правильно ли хуки настроены в файлах настроек вендоров
- доступны ли выбранные провайдеры code intelligence и памяти (для Gortex также проверяется, входит ли текущий проект в набор, отслеживаемый демоном)
- Для Serena команда `oma doctor` проверяет `PATH` и запись MCP.
- корректен ли `oma-config.yaml` и содержит ли обязательные поля

Если что-то не так, `oma doctor` указывает отсутствующий или некорректный элемент и отделяет блокеры первой задачи от необязательных предупреждений интеграции.

Чтобы посмотреть разрешённые модель и CLI для каждого агента, выполните:

```bash
oma doctor --profile
```

Полную матрицу и сведения о миграции см. в [моделях для агентов](../guide/per-agent-models.md).

---

## Обновление

### Обновление CLI

```bash
oma update
```

Команда обновляет глобальный CLI oh-my-agent до последней версии.

### Обновление навыков проекта

Навыки и рабочие процессы проекта можно обновлять через GitHub Action (`apps/update-action/`) автоматически или вручную, повторно запустив установщик:

```bash
bunx oh-my-agent@latest
```

Установщик обнаружит существующую установку и предложит обновление, сохранив `oma-config.yaml` и пользовательскую конфигурацию.

---

## Что дальше

Откройте проект в выбранной AI IDE или CLI и начните пользоваться oh-my-agent. Маршрутизация навыков зависит от хоста; включённые хуки могут обнаруживать рабочие процессы. Попробуйте:

```text
"Build a login form with email validation using Tailwind CSS"
```

Или используйте команду рабочего процесса:

```text
/plan authentication feature with JWT and refresh tokens
```

Подробные примеры приведены в [руководстве по использованию](/docs/guide/usage), а описание каждой специализации — в разделе [агенты](/docs/core-concepts/agents). Если установка или хук ведут себя не так, как ожидалось, см. [Устранение неполадок](../guide/troubleshooting.md).
