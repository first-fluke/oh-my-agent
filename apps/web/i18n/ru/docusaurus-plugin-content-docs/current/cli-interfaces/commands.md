---
title: "Команды CLI"
description: "Полный справочник всех команд CLI oh-my-agent: синтаксис, параметры и примеры, организованные по категориям."
---

# Команды CLI

После глобальной установки (`bun install --global oh-my-agent`) используйте `oma` или `oh-my-agent`. Для однократного запуска без установки выполните `npx oh-my-agent`.

Переменной окружения `OH_MY_AG_OUTPUT_FORMAT` можно задать значение `json`, чтобы JSON стал форматом вывода по умолчанию в командах, использующих общие параметры `--json` / `--output`. Явно указанный `--output text` по-прежнему имеет приоритет.

Если команда завершается ошибкой `Unknown command`, `Unexpected argument` или `Removed option`, см. раздел [Удалённые написания](#aliases) на этой странице; о проблемах установки, хуков и runtime рассказывает страница [Устранение неполадок](../guide/troubleshooting.md).

## Начните с задачи

Выбирайте минимальную команду, которая отвечает на ваш вопрос. Каждая команда ниже выводит путь или отчёт, который можно изучить, прежде чем переходить к следующему шагу.

| Задача | Начать здесь | Ожидаемый результат |
|:-----|:-----------|:----------------|
| Установить или восстановить проект | `oma install`, затем `oma doctor` | Установленные ресурсы и отчёт о состоянии; если вопрос в разрешении моделей, используйте `oma doctor --profile`. |
| Найти команду или параметр изнутри агента | `oma describe` или `oma describe "image generate"` | JSON с описанием аргументов, параметров и вложенных команд. |
| Сгенерировать изображение | `oma image generate "<prompt>" --output json` | Пути к изображениям и манифест в `.agents/results/images/`. |
| Спланировать или отрендерить видео | `oma video generate "<brief>" --dry-run` | Каталог запуска с артефактами планирования; запускайте compose и render только после того, как composition написана. |
| Озвучить текст или расшифровать аудио | `oma voice say "<text>" --profile <name>` или `oma voice transcribe <file>` | WAV-файл или транскрипт в Markdown, каждый с manifest, в `.agents/results/voice/`. |
| Создать интерактивное объяснение кода | `/explain` | Проверенный автономный HTML-артефакт в `.agents/results/explain/`. |
| Проверить HTML-объяснение | `oma explain validate <file>` | Детерминированная проверка автономного HTML-файла. |
| Исследовать сигналы сообщества | `oma market detect-trap "<topic>"` | Результат предварительной проверки; переходите к `oma market resolve --output json` и запуску upstream, только если проверка пройдена. |
| Преобразовать или изучить статью | `oma scholar search "<query>"` | Результаты поиска из Knows, OpenAlex или Semantic Scholar; sidecar можно получить через `oma scholar get`. |
| Собрать презентацию | `oma slide create --output-dir <dir>` | Рабочий каталог, который можно наполнять, проверять, собирать в bundle и экспортировать. |
| Проверить расхождения документации | `oma docs verify --json` | Структурированный отчёт о битых ссылках и заново сгенерированный индекс ссылок. |
| Запланировать повторяющийся запуск агента | `oma schedule create backend "<task>" --every 2h --dry-run` | Итоговое cron-выражение; ничего не регистрируется, пока вы не запустите команду повторно без `--dry-run`. |
| Проверить качество навыков | `oma skill lint` или `oma skill audit` | Офлайн-отчёты; прежде чем запускать команду, которая вызывает модели, прочитайте раздел [Выбор команды для навыков](#choosing-a-skill-command). |

Канонические имена ниже берутся из `oma describe`. Принимаются только эти пути, разделённые пробелами: старые написания вроде `slide new`, `slide viewer`, `image list-vendors`, `video list-providers`, формы с двоеточием вроде `agent:spawn`, а также короткие имена `viz`, `s` и `img` завершаются ошибкой `Unknown command` или `Unexpected argument`. См. [Алиасы и удалённые написания](#aliases).

## Текущий набор команд

Точную грамматику аргументов смотрите в `--help` каждого семейства или в `oma describe <path>`; [Опции CLI](./options.md) содержит полную матрицу флагов реестра.

| Семейство | Зарегистрированные пути |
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

Другие процессы OMA вызывают несколько внутренних точек входа (`hook script`, `hook cli-update`, `schedule inspect`). Они по-прежнему работают, но скрыты из справки и `oma describe`; вручную они вам не понадобятся.

Когда команда передаёт оставшиеся аргументы другому инструменту, реестр намеренно оставляет её параметры открытыми. Это относится к `market run` и `profile run`; перед изменяющей или сетевой операцией прочитайте справку разрешённого upstream-инструмента.

---

## Настройка и установка

### install

`oma` без аргументов запускает интерактивный установщик runtime. `oma install` — явная форма команды; она принимает пресет навыков и параметры выбора провайдеров. Чтобы временно загрузить инструкции для одной задачи, см. страницу [Выбор настройки](../getting-started/choose-setup.md).

```bash
oma
oma install
oma install --preset frontend --yes
oma install --web-search native --code-intelligence gortex --semantic-memory agentmemory
oma install --code-intelligence serena
```

| Параметр | Допустимые значения |
|:-------|:----------------|
| `--preset <name>` | Ролевой пресет установки (`all`, `engineer`, `researcher` или `marketing`) либо устаревший пресет только для навыков (`frontend`, `research`, `fullstack` и другие [именованные пресеты навыков](../getting-started/installation.md#presets)). Выбор отдельных навыков (Custom) доступен в интерактивном меню. |
| `--web-search <provider>` | `native`, `brave` |
| `--code-intelligence <provider>` | `oma-code`, `gortex`, `serena` |
| `--semantic-memory <provider>` | `agentmemory`, `honcho`, `none` |
| `--honcho-url <url>` | Origin API Honcho (по умолчанию для нового подключения: `http://127.0.0.1:8000`) |
| `--honcho-workspace <id>` | ID рабочего пространства Honcho (по умолчанию для нового подключения: `oma`) |

Если `--web-search`, `--code-intelligence` и `--semantic-memory` не указаны, сохраняется ранее выбранный провайдер. `--honcho-url` и `--honcho-workspace` настраивают новое подключение к Honcho, если выбран этот провайдер. Корневой флаг `-y, --yes` пропускает запросы и использует значения по умолчанию; `--global` выбирает `$OMA_HOME/.agents/` (по умолчанию `~/.oma/.agents/`). Установка в проект остаётся в `<cwd>/.agents/`, даже если задан `OMA_HOME`.

`--preset` имеет приоритет над интерактивным запросом пресета и над значением `all`, которое используется по умолчанию при установке без участия пользователя. Неизвестные имена, пустые значения и `custom` отклоняются до начала установки. Ролевой набор задаёт начальный список навыков, выбор браузерного MCP DevTools и провайдера code-intelligence и сохраняется на верхнем уровне как `preset:` в `.agents/oma-config.yaml`; каждое заданное значение можно изменить на соответствующем шаге. Устаревшее имя только для навыков выбирает лишь содержимое навыков. Ни один из уровней не фильтрует общие файлы, определения рабочих процессов и агентов или hooks, и оба сохраняют остальные установленные навыки. Поэтому [зависимости рабочих процессов](../getting-started/installation.md#workflows-that-need-skills-outside-a-preset) могут отличаться от выбранного набора.

**Что делает команда:**
1. Выполняет миграции, которые не требуют выбора поставщика.
2. В интерактивном режиме обнаруживает другие инструменты агентов и спрашивает, удалить ли их (по умолчанию: оставить). При `--yes`, `OMA_YES` и установке в CI они сохраняются; `oma update` удаление не предлагает.
3. Использует `--preset`, если он указан; иначе в интерактивном режиме сначала запрашивает пресет установки (его начальные навыки можно скорректировать или заменить через выбор Custom) и повторно использует сохранённый `preset:` при переустановке без участия пользователя. Новая установка без участия пользователя и без `--preset` устанавливает все навыки.
4. Если выбран backend, запрашивает вариант языка (Python, Node.js, Rust, Other).
5. Спрашивает, какие CLI-инструменты настроить.
6. Загружает последний tarball из реестра.
7. Устанавливает общие ресурсы, рабочие процессы, конфигурации и выбранные навыки.
8. Устанавливает адаптации для выбранных вендоров. Об изменениях на уровне проекта и HOME см. раздел [о действиях установщика](../getting-started/installation.md#what-the-installer-also-does-by-default).
9. Создаёт символические ссылки CLI.
10. Предлагает рекомендуемую **глобальную** конфигурацию git (применяется только после подтверждения):
    - `rerere.enabled=true` — повторное использование разрешений merge-конфликтов при работе нескольких агентов
    - `init.defaultBranch=main` — единая ветка по умолчанию для новых репозиториев
    - Полностью пропускается при `--yes` / в CI (вместо этого выводятся подсказки для ручного исправления)
11. Предлагает настроить MCP, где это применимо.
12. Предлагает поставить звезду на GitHub, если `gh` аутентифицирован.

Итоговая сводка перечисляет выбранные навыки и проверяет манифесты навыков, на которые есть ссылки, по фактически присутствующим файлам, включая сохранённые навыки и условные ветви. Она сообщает об отсутствующих или нечитаемых ссылках на навыки в рабочих процессах и агентах и указывает команду doctor для этого корня установки. Это статическое покрытие манифестов; содержимое ресурсов, инструменты, провайдеры и выполнение не проверяются.

**Пример:**
```bash
cd /path/to/my-project
oma install --preset frontend
# Confirm the remaining runtime and provider choices
```

### doctor

Проверка установок CLI, конфигураций MCP и состояния навыков.

```text
oma doctor [--json] [--output <format>] [--profile]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--json` | Вывод в формате JSON. Команда завершается с кодом `1`, если счётчик `issues` в отчёте больше нуля. |
| `--output <format>` | Формат вывода (`text` или `json`) |
| `--profile` | Показывает матрицу состояния профилей: для каждого агента — итоговый slug модели, CLI и статус аутентификации с учётом активного `model_preset` и переопределений `agents:`. См. [Модели по агентам](../guide/per-agent-models.md). |

**Что проверяется:**
- Установленные CLI: `claude`, `codex`, `qwen`, `agy`, `grok`, `kiro-cli`, `kimi` и `pi` (версия и путь). Отсутствующий CLI считается проблемой, только если он указан в `vendors:` в `oma-config.yaml`.
- Статус аутентификации каждого CLI.
- Конфигурация MCP каждого установленного CLI: первый файл, который читает хост и в котором указан сервер, сначала проекта, затем пользователя.
- Установленные навыки: какие навыки есть и в каком они состоянии.
- Каталог хранилища памяти: наличие `.agents/state/memories/` и число файлов (в старых проектах используется устаревший путь `.serena/memories/`).
- Маркеры двойной установки (проектной и глобальной) и связанные предупреждения.
- Рекомендуемая **глобальная** конфигурация git (`gitRecommended` в JSON):
  - `rerere.enabled=true`
  - `init.defaultBranch=main`
  - Каждое несоответствие учитывается в общем числе проблем (`issues` в JSON)
- Файл контекста вендора проекта (блок OMA в `AGENTS.md`, если установлен Codex, Qwen или Claude Code ≥ 2.1.277).
- Состояние AgentMemory и state/hooks, языки, для которых отвечает `oma-code`, и связанные счётчики проблем.
- Навыки и рабочие процессы вендоров, указанных в `vendors` (`hostSkills` в JSON): чего не хватает в папке, которую читает каждый из них. Для большинства это `.agents/skills`, для Claude Code, Hermes и Kiro — собственная папка. Каждая неполная папка учитывается в общем числе проблем, а `oma link` её дополняет.
- Старые записи в папках вендоров: ссылки и файлы, которые создал oma, для выбранного вендора или нет. Записи, чей рабочий процесс или навык больше не существует в `.agents/` (`danglingWrappers` в JSON), открывают отсутствующий файл, и каждая учитывается в общем числе проблем. Записи, которые показывают навык или рабочий процесс второй раз (`secondEntries` в JSON), — только уведомление. `oma link` удаляет и те и другие.
- Ссылки, которые Git записал как текстовые файлы (`linkTexts` в JSON), что происходит в Windows без режима разработчика: вендор ничего там не находит, а OMA оставляет файл как есть. Отчёт называет их и команды, которые помогут; см. [Устранение неполадок](../guide/troubleshooting.md#find-your-error). Все вместе они считаются одной проблемой.
- Снятые с поставки навыки (`retiredSkills` в JSON): навыки, установленные oma, которые этот релиз больше не поставляет. Они сохраняются, потому что по данным на диске нельзя понять, меняли ли вы их, а отчёт выводит команду для удаления каждого. Это уведомление, оно не считается проблемой.
- Навыки, перечисленные дважды (`pluginDuplicates` в JSON): плагин oh-my-agent в Claude Code или Codex включён, а `oma install` установил те же навыки в проект или пользователю. Отчёт называет эти навыки и объясняет, как отключить плагин для этого проекта. Ничего не отключается, и это не считается проблемой.
- Отчёты в Codex (`codexReports` в JSON): проект использует Codex, но в вашей конфигурации Codex папки `.agents/results` и `.agents/state` доступны только для чтения. Отчёт называет страницу с настройкой, [Разрешения Codex](../guide/codex-permissions.md). Это не считается проблемой.

**Автоисправление:** если обнаружены отсутствующие навыки, `doctor` предлагает интерактивно их установить. Если рекомендуемая конфигурация git отсутствует или неверна, он предлагает те же глобальные исправления с подтверждением, что и install/update. Без терминала, а также при `CI=true` или `OMA_YES=1` он ничего не спрашивает и сообщает об этих проблемах вместе с командой для исправления каждой из них.

**Примеры:**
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

Обновляет навыки до последней версии из реестра.

```text
oma update [-f, --force] [--with-new-skills] [--ci] [-y, --yes] [--all] [--vendor <vendors>] [--preset <name>]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `-f, --force` | Перезаписывает изменённые пользователем файлы конфигурации (`oma-config.yaml`, `mcp.json`) |
| `--with-new-skills` | Устанавливает навыки, появившиеся в этом релизе; без флага решение зависит от сохранённого пресета установки (`all` добавляет новые навыки, кураторские ролевые наборы — нет), иначе обновляются только уже установленные навыки. |
| `--ci` | Неинтерактивный режим CI (без запросов, вывод обычным текстом) |
| `-y, --yes` | Пропускает запросы. Набор вендоров не меняется: обновляются только существующие каталоги вендоров, если не указан `--all` или `--vendor`. |
| `--allow-downgrade` | Заменяет более новые установленные ресурсы выпуском этого более старого CLI. Без флага `oma update` сначала обновляет CLI и останавливается либо завершается с ошибкой и командой для запуска, не записывая ресурсы (в интерактивном режиме может спросить подтверждение). |
| `--all` | Создаёт или обновляет всех поддерживаемых вендоров уровня проекта. |
| `--vendor <vendors>` | Создаёт или обновляет указанных вендоров. Принимает список через запятую, например `claude,qwen`. |
| `--preset <name>` | Пресет установки для повторного применения и сохранения (`all`, `engineer`, `researcher` или `marketing`). Без него сохранённый `preset:` определяет политику для новых навыков. Также принимается как `oma update mcp --preset <name>`, повторно применяя начальный выбор браузера из набора. |

**Что делает команда:**
1. Берёт версию запущенного CLI как релиз для установки (`bunx oh-my-agent@25.9.0 update` устанавливает 25.9.0).
2. Сравнивает её с локальной версией в `.agents/skills/_version.json`.
3. Если версия актуальна, завершает работу.
4. Загружает ресурс `agent-skills.tar.gz` этого релиза и проверяет его контрольную сумму перед распаковкой. Релиз без этого ресурса останавливает запуск.
5. Сохраняет изменённые пользователем файлы (если не указан `--force`).
6. Копирует новые файлы поверх `.agents/`.
7. Восстанавливает сохранённые файлы.
8. Обновляет адаптации вендоров и символические ссылки. По умолчанию затрагиваются только каталоги вендоров, которые уже есть в проекте. На этом же шаге удаляются обёртки oma, чей рабочий процесс или навык больше не существует в `.agents/`, во всех каталогах вендоров, включая невыбранных вендоров и снятый с поддержки каталог `.gemini/`. Эта очистка выполняется и тогда, когда установка уже актуальна.
9. Предлагает рекомендуемую **глобальную** конфигурацию git (с тем же подтверждением, что и install: `rerere.enabled`, `init.defaultBranch`). Пропускается при `--yes` / `--ci` и без терминала.

**Примеры:**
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

У `oma update mcp` есть собственные параметры `--yes`, `--ci`, `--all`, `--vendor <vendors>` и `--preset <name>`. Команда выбирает поддерживаемые браузерные MCP-серверы (Aside, Chrome DevTools или Firefox DevTools) либо ego lite CLI для выбранных вендоров уровня проекта. Команда также синхронизирует запись MCP для `providers.code_intelligence`.

### uninstall

Предварительно просматривает или удаляет файлы OMA из выбранного корня установки:

```bash
oma uninstall --dry-run
oma uninstall --yes
```

`--dry-run` показывает, что будет удалено, не изменяя файлы. `--yes` пропускает запрос подтверждения. Команда сохраняет `oma-config.yaml`, `mcp.json`, а также написанные вами навыки, агентов, рабочие процессы и правила.

В папках хостов она удаляет хуки, плагины, сгенерированных агентов и правила OMA, записи MCP, запускающие `oma`, и блок OMA в `AGENTS.md`. Ваши собственные записи в тех же файлах остаются; в предварительном просмотре такие файлы помечаются символом `~`. Другие настройки, добавленные OMA — такие как разрешения, `env`, браузерные MCP-серверы, строки в `.gitignore` и `.githooks/` — также остаются.

Служба AgentMemory, `oma-code` и таймеры, настроенные более старыми версиями для Serena, обслуживают все проекты на машине, поэтому их удаляет только `oma uninstall --global`.

Если в предварительном просмотре есть файл, который вам ещё нужен, остановитесь и сохраните вывод dry-run для проверки.

### link

Заново генерирует нативные файлы вендоров из источника истины `.agents/` без переустановки.

```text
oma link [vendors...] [--dry-run] [--global]
```

`--dry-run` показывает, что будет записано, не изменяя файлы.

**Примеры:**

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

Без `--global` link работает с `<cwd>/.agents/`, с ним — с `~/.oma/.agents/` (или `$OMA_HOME/.agents/`). `OMA_HOME` не меняет цель в проекте. См. [Глобальная установка](../guide/global-install.md).

**Что делает команда:**
1. Пересобирает нативные файлы агентов для вендоров из `.agents/agents/`
2. Обновляет хуки и локальные настройки выбранных вендоров
3. Заново генерирует блок интеграции `AGENTS.md` для каждого настроенного вендора, включая Claude Code. `CLAUDE.md` и `GEMINI.md` никогда не создаются и не получают блок OMA. Claude Code ≥ 2.1.277 читает `AGENTS.md` нативно, но игнорирует его всякий раз, когда существует `CLAUDE.md`, поэтому при наличии пользовательского `CLAUDE.md` link добавляет одну строку импорта `@AGENTS.md`; `oma update` также удаляет устаревший блок OMA из `CLAUDE.md`, как только обнаруживает эту версию или если в `vendors` нет `claude`
4. Создаёт ссылку на каждый рабочий процесс в `.agents/skills` — папке, которую читает большинство вендоров. Claude Code, Hermes и Kiro её не читают, поэтому команда помещает ссылки на навыки и рабочие процессы в их собственную папку и создаёт её, если её нет. Папка Hermes находится в вашем HOME и создаётся, только если Hermes указан в `vendors`.
5. Удаляет старые записи oma из всех каталогов вендоров, а не только у связываемых: ссылки и сгенерированные файлы, чей рабочий процесс или навык больше не существует, а если вендор сам читает `.agents/skills`, то все. Файл, который вы написали или изменили, сохраняется. Если он всё ещё ведёт к рабочему процессу, которого больше нет, имя файла указывается в уведомлении. `--dry-run` перечисляет, что было бы удалено
6. Записывает каждый сервер с адресом (`url`) из `.agents/mcp.json` в MCP-файл каждого вендора в той форме, которую этот вендор ожидает, и сообщает, где в него войти. Вендор сохраняет сервер, который у него уже есть под этим именем; Cursor и Antigravity следуют общему файлу. Сервер, который OMA скопировала в Claude Code, Cursor или Antigravity, удаляется, когда он исчезает из общего файла, если только вы не изменили его запись. Сервер, в заголовках или адресе которого есть ключ или ссылка на переменную, не передаётся другим вендорам; link называет вендоров, у которых его нет

Используйте эту команду после изменения `.agents/agents/`, `.agents/skills/`, `.agents/rules/`, `.agents/mcp.json` или определений хуков.

**Поведение моделей:**
- Нативная диспетчеризация в пределах того же вендора использует модель, заданную в сгенерированном файле агента этого вендора.
- Внешняя резервная диспетчеризация использует `default_model` каждого вендора из `.agents/skills/oma-orchestration/config/cli-config.yaml`.

**Поведение диспетчеризации:**
- Если целевой вендор совпадает с текущим runtime и этот runtime поддерживает нативных ролевых агентов, OMA использует нативную диспетчеризацию.
- В противном случае OMA переходит к `oma agent spawn`.

### Перенастройка существующей установки {#setup-workflow}

Рабочего процесса `/setup` нет. Чтобы изменить установленный проект, повторно запустите `oma install` или используйте `oma update mcp`, чтобы выбрать браузерные MCP-серверы. Итоговые модели по агентам проверяйте через `oma doctor --profile`; закреплённые модели агентов задаются в разделе `agents:` файла `.agents/oma-config.yaml` ([Модели по агентам](../guide/per-agent-models.md)).

---

## Мониторинг и метрики

### stats

Показывает метрики продуктивности.

```text
oma stats get [--json] [--output <format>]
oma stats reset [--json] [--output <format>]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--json` | Вывод в формате JSON |
| `--output <format>` | Формат вывода (`text` или `json`) |

**Отслеживаемые метрики:**
- Количество сессий
- Использованные навыки (с частотой)
- Выполненные задачи
- Общее время сессий
- Изменённые файлы, добавленные и удалённые строки
- Время последнего обновления

**Телеметрия затрат** (агрегируется по всем файлам `session-cost-*.md` в `.agents/state/memories/`):
- Записанные токены, причём фактическое нативное использование отделено от оценок по длине промпта
- Общее число запусков (spawn)
- Зарезервированные запуски и запуски с частичным покрытием нативных данных об использовании
- Оценка в USD по таблице ставок для каждого вендора; эта оценка ведётся отдельно от фактического числа токенов
- Разбивка по вендорам (токены · запуски · USD)

Оценка в USD не является точной суммой для выставления счетов. Настройте `session.quota_cap` в `.agents/oma-config.yaml`, чтобы блокировать следующий запуск, когда записанное использование токенов или число запусков достигает лимита. Если нативных данных об использовании нет, сохраняется явная оценка, а уже работающие дочерние процессы не прерываются. См. [Лимиты квоты сессии](../guide/configuration-reference.md#session-quota-caps).

Метрики хранятся в `.agents/state/metrics.json`; устаревший `.serena/metrics.json` тоже читается, если он есть. Данные собираются из статистики git и файлов памяти.

**Примеры:**
```bash
# View current metrics
oma stats get

# JSON output
oma stats get --json

# Reset all metrics
oma stats reset
```

### recap

Сводит историю разговоров AI-инструментов в сессиях Claude, Codex, Antigravity, Qwen, Cursor и Grok.

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

**Параметры:**

| Флаг | Описание | По умолчанию |
|:-----|:-----------|:--------|
| `--window <period>` | Временное окно: `1d`, `3d`, `7d`, `2w`, `30d` | `1d` |
| `--date <date>` | Конкретная дата (`YYYY-MM-DD`); имеет приоритет над `--window` | |
| `--since <date>` | Первый день периода (`YYYY-MM-DD`); не сочетается с `--window` и `--date` | |
| `--until <date>` | Последний день периода включительно (`YYYY-MM-DD`); требует `--since` | сегодня |
| `--tool <tools>` | Фильтр через запятую: `grok,claude,codex,qwen,cursor,antigravity` | все |
| `--top <n>` | Показать N самых активных проектов/тем | |
| `--sort <metric>` | Сортировка по `count` или `duration` | `count` |
| `--mermaid` | Вывод в виде диаграммы Ганта Mermaid | |
| `--graph` | Открыть интерактивный граф в браузере | |
| `--json` / `--output <format>` | Машиночитаемый вывод | `text` |

**Примеры:**

```bash
oma recap                                     # Today (1d)
oma recap --window 7d                         # Последние 7 дней
oma recap --date 2026-04-20 --tool grok,claude
oma recap --window 7d --mermaid > week.mmd
oma recap --window 30d --graph                # Interactive browser graph
oma recap --since 2026-04-13 --until 2026-04-19  # One week, both days included
```

### retro

Инженерная ретроспектива с метриками и трендами.

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

**Аргументы:**

| Аргумент | Описание | По умолчанию |
|:---------|:-----------|:--------|
| `window` | Временное окно `<n>h`, `<n>d` или `<n>w` (например, `24h`, `7d`, `2w`). Месяцы не принимаются; используйте `30d`. | Последние 7 дней |

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--json` | Вывод в формате JSON |
| `--output <format>` | Формат вывода (`text` или `json`) |
| `--compare` | Сравнить текущее окно с предыдущим окном той же длины |

**Что показывает:**
- Краткая сводка для публикации (метрики в одну строку)
- Сводная таблица (коммиты, изменённые файлы, добавленные/удалённые строки, участники)
- Тренды относительно прошлой ретроспективы (если есть предыдущий снимок)
- Рейтинг участников
- Распределение коммитов по времени (почасовая гистограмма)
- Рабочие сессии
- Разбивка коммитов по типам (feat, fix, chore и т. д.)
- Горячие точки (наиболее часто изменяемые файлы)

В частичном клоне (`git clone --filter=blob:none`) количество строк не выводится (`null` в JSON): для подсчёта Git пришлось бы скачать старое содержимое файлов.

**Примеры:**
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

## Глобальный home, сессии и локальные профили

### home migrate

Копирует глобальные определения, принадлежащие OMA, и метаданные runtime в единый home:

```bash
oma home migrate --dry-run --json
oma home migrate --json
oma schedule sync
```

`OMA_HOME` задаёт глобальный корень хранилища; по умолчанию это `~/.oma`. Определения
хранятся в его `.agents/`, расписания — в `schedule/`, а индекс имён ключей vault
— в `state/`. Хранилище профилей использует `u/`, если `OMA_STATE_HOME` явно не задаёт
другой корень профилей.

Миграция сохраняет исходное содержимое, пропускает идентичные копии, объединяет имена
ключей vault и сообщает о конфликтах в месте назначения или о данных, которые сейчас используются. Проверенные каталоги навыков,
принадлежащие OMA, можно заархивировать в `$OMA_HOME/backup/legacy-global-skills/`,
прежде чем их старые пути обнаружения станут управляемыми ссылками на перенесённые копии.
Пользовательские навыки и чужие ссылки остаются на месте. Миграция не переносит
аутентификацию вендоров, секреты OS Keychain и данные внешней памяти. Глобальные
install/update выполняют эту миграцию автоматически. Регистрация задач ОС — отдельный шаг:
если есть расписания, после миграции выполните `oma schedule sync`.

### state list

Выводит список сессий рабочих процессов OMA текущего проекта. Явный глобальный поиск
показывает сессии всех проектов в пределах выбранного локального профиля:

```bash
oma state list
oma state list --all-projects --json
oma state list --all-projects --project /path/to/project
oma state list --all-projects --search migration
```

`--all-projects` работает только на чтение. Его нельзя сочетать с активацией
или обслуживанием сессий. Обычные чтение и запись сессий остаются в пределах своего проекта.
Устаревшие сессии других репозиториев сначала нужно перенести в домашнее хранилище,
и только после этого они появятся в общем списке.

### profile

Управляет профилями локального хранилища в `~/.oma/u/<slot>/`. Слоты —
неотрицательные десятичные целые числа; они не связаны с пресетами моделей
и учётными записями входа у провайдеров.

```bash
oma profile list --json
oma profile create 1
oma profile show
eval "$(oma profile use 1 --shell zsh)"
oma profile show
oma profile run 1 -- oma state list --all-projects --json
```

`profile use` выводит команды активации для shell; их выполнение через eval задаёт `OMA_PROFILE` в
текущем shell. Запущенная сама по себе, команда не изменяет родительский shell, не влияет
на уже работающие приложения и не сохраняет отдельное значение по умолчанию только для CLI. Команды CLI
и хуки вендоров, запущенные из активированного shell, наследуют тот же профиль.
По умолчанию используется профиль `0`; хранилище следует за `OMA_HOME` (по умолчанию `~/.oma`). Явно заданный `OMA_STATE_HOME` переопределяет только хранилище профилей.
`profile run <slot> -- <command> [args...]` выбирает профиль только для этой
команды и её дочерних процессов. Благодаря разделителю параметры вроде `--help`
и `--json` остаются за дочерней командой.

---

## Управление агентами

### agent spawn

Запускает процесс субагента.

```text
oma agent spawn <agent-id> <prompt> <session-id> [--vendor <vendor>] [-w <workspace>] [--isolation <mode>]
```

**Аргументы:**

| Аргумент | Обязателен | Описание |
|:---------|:---------|:-----------|
| `agent-id` | Да | Тип агента. Одно из значений: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` |
| `prompt` | Да | Описание задачи. Может быть текстом или путём к файлу. |
| `session-id` | Да | Идентификатор сессии, например `20260324-143000` или `sid` запуска workflow |

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--vendor <vendor>` | Переопределение CLI-вендора: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi` |
| `-w, --workspace <path>` | Рабочий каталог агента. Если опция не указана или равна `.`, берётся первая существующая обычная папка этой роли, например `apps/web`, а если её нет, текущий каталог. |
| `--resumed-from <run-id>` | Связывает повторный запуск с ID предыдущего запуска. |
| `--task-id <id>` | ID задачи из плана сессии. По умолчанию — ID агента. |
| `--isolation <mode>` | Режим изоляции для отдельного запуска. Сейчас поддерживается `worktree`: создаёт новый git worktree в `${tmpdir}/oma-worktrees/{sessionId}/{agentId}` на ветке `oma/{sessionId}/{agentId}` и запускает агента там. После завершения worktree сохраняется, а изменения агента остаются незакоммиченными; выводятся команды, чтобы просмотреть их, закоммитить, выполнить merge или отбросить (автоматического merge нет). |
| `--read-only` | Для ревьюера: агент не меняет ни одного файла, а его последнее сообщение сохраняется как отчёт в `.agents/results/`. `claude`, `codex`, `grok` и `qwen` запускаются с параметрами [`agent review`](#agent-review); там же сказано, что может делать такой агент и какая версия ему нужна. `pi` запускается без инструментов редактирования и оболочки. Любому другому вендору нужен `read_only_flag` в конфигурации, без него запуск отклоняется. |
| `--fallback-vendors <vendors>` | Включает упорядоченную цепочку (через запятую) не более чем из трёх настроенных CLI-вендоров. Продолжение возможно только при распознанном сбое из-за квоты, rate limit или временной ошибки и при свежей контрольной точке safe-handoff. |
| `--no-recheck` | Пропускает запуск отсутствующих или устаревших проверок при завершении запуска. Без этой опции родительский процесс запускает их с вашими правами вне песочницы агента. |

**Порядок определения вендора:** флаг `--vendor` > переопределение `agents:` в `oma-config.yaml` > значения агента по умолчанию из активного `model_preset`.

**Определение промпта:** если аргумент prompt — путь к существующему файлу, промптом становится содержимое файла. Иначе аргумент используется как текст. Политика выполнения, контракт результата и то, что нужно только этому вендору, добавляются автоматически.

**Коды выхода:**

| Код | Значение |
|:-----|:--------|
| `0` | Запись запуска завершилась со статусом `completed`. |
| `3` | Процесс вендора завершился с кодом 0, но запуск не завершился как проверенный `completed` (например, `partial`, `blocked` или `failed`), и записано событие `blocker.raised` с кодом `spawn.incomplete-result`. Также возвращается, когда не удаётся запустить преемника из `--fallback-vendors`. Не считайте такой запуск завершённым. Выводятся причины и путь к файлу результата. |
| `130` | Прервано (Ctrl+C или SIGTERM). |
| другие | Сбой самого процесса вендора; его код выхода передаётся без изменений. |

Запись запуска и claim, от которых зависит статус `completed`, описаны в [Результаты агентов и возобновление](../guide/agent-results-and-resume.md).

**Примеры:**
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

**Переключение вендора:** у fallback-кандидатов должна быть запись вендора в
установленной конфигурации CLI. Каждая попытка использует конфигурацию модели
своего целевого вендора и проходит существующие проверки квоты сессии. Прокси `pi`
для нескольких провайдеров исключён из этой первой версии fallback между вендорами.
Дополнительные учётные данные провайдеров или платные маршруты API не создаются.

Когда переключение включено, задача получает инструкции подготовить
запись safe-handoff для конкретного запуска в `.agents/results/`. Следующая попытка читает
эту запись и проверяет рабочее пространство, прежде чем продолжить оставшуюся работу.
Исчерпание квоты без пригодной контрольной точки завершается записью
needs-review. Отмена, обычные сбои задач и завершённые запуски не порождают
новую попытку. `--read-only` не отменяет требование контрольной точки.

События сессии фиксируют причину перехода и исходного/целевого вендора; у каждой
попытки свой идентификатор запуска, а следующая попытка ссылается на предыдущую.
Это относится к подпроцессам, запущенным через `oma agent spawn`; существующий
интерактивный диалог в приложении вендора автоматически не переключается.
Без `--fallback-vendors` сохраняется обычное выполнение с одним вендором.

### agent status

Проверяет состояние одного или нескольких субагентов.

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

**Аргументы:**

| Аргумент | Обязателен | Описание |
|:---------|:---------|:-----------|
| `session-id` | Да | ID проверяемой сессии |
| `agent-ids` | Нет | Список ID агентов через пробел. Если не указан, вывода нет. |

**Параметры:**

| Флаг | Описание | По умолчанию |
|:-----|:-----------|:--------|
| `--project-root <path>` | Проект, чьи записи запусков, memories и PID-файлы проверяются | Текущий каталог |

**Значения состояния:**
- `running`, `completed`, `partial`, `blocked`, `failed`: статус последней записи запуска этого агента в сессии. `running` также отображается, пока OMA в конце `finish` и `spawn` выполняет отсутствующие или устаревшие проверки заявки. Запись `running`, процесс-исполнитель которой уже завершился, сообщается как `failed`. Короткое и длинное имя роли (`backend`, `backend-engineer`) находят одни и те же запуски.
- `stale`: запуск записан как `completed`, но его evidence больше не проходят проверку.
- `legacy-<status>`, `unverified`, `legacy-completed`: прочитано из старого файла `result-<agent>.md` или временного файла статуса, если записи запуска нет.
- `running` / `crashed` по PID-файлу: процесс работает или уже завершился.
- `not-found`: не найдено ни записи запуска, ни файла результата, ни файла статуса, ни PID-файла.

**Формат вывода:** одна строка на агента: `{agent-id}:{status}`

**Примеры:**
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

Запускает ревью кода через внешний AI CLI (codex, claude, qwen или grok).

```text
oma agent review [--vendor <vendor>] [-p <prompt>] [-w <path>] [--no-uncommitted]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--vendor <vendor>` | Используемый CLI-вендор: `codex`, `claude`, `qwen` или `grok`. Если вендор из конфигурации не поддерживается, используется `codex`. |
| `-p, --prompt <prompt>` | Собственный промпт для ревью. Если не указан, используется стандартный промпт ревью кода. |
| `-w, --workspace <path>` | Путь для ревью. По умолчанию — текущий рабочий каталог. |
| `--no-uncommitted` | Проверяет только закоммиченные изменения: коммиты, которых нет в ветке по умолчанию, а если таких нет, последний коммит. |

**Что делает команда:**
- Выполняется в новой сессии или в той, что указана через `--session-id`.
- Для `codex`: использует нативную подкоманду `codex review`.
- Для `claude`, `qwen` и `grok`: формирует запрос на ревью на основе промпта и вызывает CLI с этим промптом.
- По умолчанию проверяет незакоммиченные изменения в рабочем каталоге, включая файлы, которые Git ещё не отслеживает.
- С `--no-uncommitted` проверяет коммиты, сделанные после ответвления от ветки по умолчанию (`origin/HEAD`, иначе `main` или `master`). Если таких нет, например в ветке по умолчанию после push, проверяет последний коммит. Незакоммиченные изменения не учитываются.

**Что может ревьюер:**

Ревью не меняет ни одного файла. Каждый CLI запускается в самом узком режиме, в котором он ещё читает весь репозиторий и без подтверждения выполняет `git diff`, `git show`, `git log` и `git status`. `auto_approve_flag` вендора никогда не используется. Более ранняя версия, чем в таблице, отклоняется с ошибкой.

| Вендор | Начиная с версии | Что не даёт записывать |
|:-----|:-----|:-----------|
| `codex` | 0.163.0 | Песочница только для чтения, какими бы ни были настройки Codex. Приложения и плагины отключены. |
| `claude` | 2.1.323 | Инструментов редактирования нет. Команды выполняются в песочнице Claude Code, где репозиторий доступен только для чтения, а сеть закрыта. |
| `qwen` | 0.21.5 | Режим планирования без инструментов редактирования, в котором выполняются только читающие команды. |
| `grok` | 1.0.114 | Песочница только для чтения. Инструментов редактирования нет. Это версия из npm, которую Grok из установщика выводит как `public`. |

- Ревьюеру доступны только инструменты MCP из `oma-code`, которые работают в режиме чтения. При выборе `gortex` или `serena` ревьюер ищет с помощью `rg`, `grep` и `find`.
- В Linux песочнице `claude` нужны `bubblewrap` и `socat`, а песочнице `grok` нужен `bubblewrap`. Без `bubblewrap` Grok не запускается. Claude Code сообщает, что песочница отключена, и тогда выполняет только читающие команды и те, что разрешены настройками пользователя.
- В Windows у `claude` и `grok` такой песочницы нет: команда, разрешённая настройками пользователя, по-прежнему может изменить файлы. OMA сообщает об этом в начале ревью.
- Остаются два пробела. Claude Code выполняет команду вне песочницы, если настройки пользователя называют её в `sandbox.excludedCommands` и правило её разрешает. В Linux команда Grok по-прежнему может изменить права доступа к файлу.
- Grok прекращает ревью на первой команде, требующей подтверждения, например на команде, которая пишет в файл через `>`. Тогда OMA сообщает, что ревью неполное, и завершается с кодом 1.

**Примеры:**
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

Прикрепляет контракт цели к активному постоянному рабочему процессу (oma-mode, ultrawork, work). Контракт механически обеспечивается хуком Stop режима persistent-mode — завершение перестаёт зависеть от суждения модели.

```text
oma goal set [--workflow <name>] [--session-id <id>] [--gate <keyword>] [--budget-minutes <n>] [--end <status> --reason <text>] [--description <text>]
```

Передайте хотя бы один из параметров `--gate`, `--budget-minutes`, `--end` или `--description`; иначе команда завершится ошибкой `Nothing to set`. См. [Постоянный рабочий процесс](../getting-started/glossary.md#persistent-workflow) и [Stop gate](../getting-started/glossary.md#stop-gate) в глоссарии.

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--gate <keyword>` | Детерминированный stop gate: `typecheck`, `test` или `lint`. Соответствует одноимённому скрипту package.json, который запускается как массив argv без shell. Пока gate задан, хук Stop позволяет завершить рабочий процесс **только после успешного выполнения этого скрипта**; при неудаче он блокирует остановку и показывает конец вывода, чтобы агент знал, что исправить. Произвольные команды отклоняются: значение gate хранится в файле состояния, доступном агенту для записи, поэтому выполнение произвольных строк из него обходило бы уровень разрешений. |
| `--budget-minutes <n>` | Бюджет реального времени, отсчитываемый от активации рабочего процесса. При превышении хук Stop деактивирует рабочий процесс и разрешает честную частичную остановку (машинный вердикт, записывается как `gate.failed` с `gate: "budget"` в журнал событий сессии). |
| `--end <status>`, `--reason <text>` | Завершает незаконченный запуск как `partial` или `failed` и указывает, что его прервало. Следующая остановка завершает рабочий процесс без запуска gate, в том числе внутри Orca, и записывает его как неудачный с этой причиной. Законченный запуск подтверждается через `--gate`. |
| `--description <text>` | Описание цели для человека. Только для информации. |
| `--workflow <name>` | Целевой рабочий процесс, если активно несколько постоянных рабочих процессов. |
| `--session-id <id>` | Запуск, к которому это относится: ID его сессии или суффикс ID сессии вендора в имени файла состояния. Нужен с `--end` и если активно несколько постоянных рабочих процессов. |

**Примечания о поведении:**
- Gate пройден → рабочий процесс деактивируется, генерируется `gate.passed`, остановка разрешается.
- На каждый запуск gate отводится 25 секунд (`OMA_GATE_TIMEOUT_MS` может только уменьшить это значение). Провал gate и таймаут учитываются в лимите повторных напоминаний (5), поэтому постоянно красный gate не может блокировать остановку бесконечно. Выбирайте `--gate test`, только если скрипт `test` гарантированно укладывается в этот бюджет.
- Пока сессия ждёт своих субагентов или фоновые команды, а [внутри Orca](../core-concepts/parallel-execution.md#inside-orca) — всегда, остановка разрешена и gate не запускается. `--budget-minutes` продолжает действовать.
- Прежде чем пройденный gate или `--end` завершит рабочий процесс, хук Stop один раз спрашивает об обязательных решениях, которые запуск не записал. Тот же список показывает [`state verify`](#state).
- Без контракта цели постоянный режим работает как прежде (только напоминающие промпты) — контракт полностью опционален.

**Примеры:**
```bash
# Near the end of /ultrawork: the session may end only when typecheck passes
oma goal set --gate typecheck

# Bound an autonomous run: stop honestly after 2 hours even if incomplete
oma goal set --workflow ultrawork --budget-minutes 120

# A limit ended the run before it was complete
oma goal set --session-id 20261225-101500 --end partial --reason "no review round is left"
```

### goal cycle

Сообщает, можно ли провести ревью ещё раз. На изменение даётся два раунда ревью, и исправлению нужен второй. Ответ берётся из квитанций запусков этого ревью: никому не нужно считать, а сам вопрос ничего не меняет. `/work`, `/ultrawork` и `/review` спрашивают, прежде чем отдать находку на исправление.

```text
oma goal cycle --session-id <id> --task-id <id> [--max <n>]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--session-id <id>` | Сессия, в которой выполняется ревью; для `/ultrawork` и `/review` это `{sessionId}-reviews`. Обязателен. |
| `--task-id <id>` | ID задачи ревью. Обязателен. |
| `--max <n>` | Сколько раундов ревью может быть у изменения. По умолчанию: `2`. |

**Примечания о поведении:**
- Каждый завершённый запуск ревью — это раунд. Прерванный запуск раундом не считается, но после 3 попыток (или `max_attempts` из плана) раундов тоже не остаётся.
- Новая сессия, продолжающая план (`lineage_id`), не начинает счёт заново.

**Коды выхода:** `0` — можно начать ещё один раунд; `3` — раундов не осталось; `1` — ответа нет, например потому, что в плане нет такой задачи.

**Пример:**
```bash
oma goal cycle --session-id 20261225-101500-reviews --task-id verify
# Review round 2/2 may start: 1 finished, 1 of 3 attempts used.
```

### run worktrees

Даёт каждой задаче плана свою папку и свою ветку, чтобы агенты могли работать одновременно и не трогать файлы друг друга. Папку получает каждая задача, которую можно начать сейчас. Запускайте команду снова после каждого `oma run merge`.

```text
oma run worktrees --session-id <id> [--task-id <ids...>]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--session-id <id>` | Сессия плана `.agents/results/plan-{sessionId}.json`. Обязателен. |
| `--task-id <ids...>` | Только эти задачи, в том числе если их работа уже слита и требует исправления. |

**Примечания о поведении:**
- Папка лежит рядом с репозиторием, `{repository}-{sessionId}-{taskId}`, на ветке `oma/{sessionId}/{taskId}`, и начинается с последнего коммита вашей ветки. Незакоммиченных изменений в ней нет; команда их перечисляет.
- В ней есть план и всё, что Git игнорирует в `docs/plans/` и `.agents/results/api-contracts/`, но нет установленных пакетов и файла `.env`.
- Роли `qa`, `design`, `judge` и `explore` не меняют файлы и папку не получают. Неудавшаяся задача сохраняет свою папку для следующей попытки.

### run merge

Коммитит то, что завершённые задачи оставили в своих папках, сливает их в вашу текущую ветку в порядке зависимостей и запускает проверки плана на результате.

```text
oma run merge --session-id <id> [--yes]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--session-id <id>` | Сессия плана. Обязателен. |
| `-y, --yes` | Создаёт коммиты без вопроса. Агент может передать этот параметр, только если вы согласились. Без него команда показывает, что она сделала бы, и спрашивает; без терминала она ничего не меняет и завершается с кодом `1`. |

**Примечания о поведении:**
- Worktree, созданные `oma agent spawn --isolation worktree`, Claude Code или Orca, тоже сливаются: запуск задачи показывает, где она работала.
- Название задачи становится сообщением коммита. Коммиты создаются от вашего имени в Git, проходят через Git-хуки проекта и `scm.merge_invariants`, а строку соавтора получают, только если её требует `scm.co_author`. Push не выполняется.
- Команда останавливается до первого коммита и называет файлы, если ваши собственные изменения не закоммичены, если новый файл есть с обеих сторон или если задача оставила вероятный секрет либо файл вне своего `scope`.
- Конфликт остаётся открытым в вашей папке. Разрешите его, закоммитьте и запустите команду снова: она продолжит с оставшихся задач. Или отмените слияние через `git merge --abort`.
- Отчёты, планы и контракты, написанные агентами, копируются в проект. После слияния папка, созданная `oma run worktrees`, удаляется, кроме случая, когда игнорируемый файл есть только в ней.

**Коды выхода:** `0` — вся завершённая работа слита и все проверки проходят; `1` — что-то осталось открытым, например незавершённая задача, конфликт или неудавшаяся проверка.

**Пример:**
```bash
oma run worktrees --session-id 20261225-101500
# task-1  backend   created  /projects/shop-20261225-101500-task-1  on oma/20261225-101500/task-1
# task-2  frontend  waits for task-1
oma agent spawn backend "Build the login API" 20261225-101500 --task-id task-1 -w ../shop-20261225-101500-task-1
oma run merge --session-id 20261225-101500
```

---

## Агенты по расписанию {#scheduled-agents}

### Жизненный цикл расписания

Запланированная задача проходит через команды ниже. Каждый запуск инициирует планировщик ОС, а не работающий процесс `oma`.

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

| Этап | Чем запускается | Что происходит | Где фиксируется |
|:------|:-------------|:-------------|:------------|
| Предпросмотр | `schedule create ... --dry-run` | Вычисляет cron-выражение и выводит примечание об округлении `--every`, если оно было | только stdout |
| Регистрация | `schedule create` | Записывает файл `--env`, если он запрошен, регистрирует задачу ОС, затем записывает элемент манифеста | Планировщик ОС; `~/.oma/schedule/schedules.json`; `~/.oma/schedule/env/<id>` |
| Срабатывание | Планировщик ОС | Запускает `oma schedule run <id>`; повторяющаяся задача, превысившая возраст `--expires-after`, удаляется вместо запуска | — |
| Выполнение | `schedule run` | Запускает `oma agent spawn` для задачи с таймаутом 1 час | `~/.oma/schedule/runs/<id>/` |
| Фиксация | `schedule run` | Обновляет `lastFiredAt`; задача `--once` удаляется только после запуска с кодом выхода 0 | манифест |
| Проверка и исправление | `schedule list`, `schedule sync` | Сравнивает манифест с планировщиком ОС и устраняет расхождения | — |
| Удаление | `schedule delete <id>` | Удаляет задачу из манифеста и планировщика ОС | — |

`~/.oma` — значение `OMA_HOME` по умолчанию. О симптомах вроде задачи, которая никогда не срабатывает, см. [Устранение неполадок](../guide/troubleshooting.md).

### schedule create

Регистрирует запланированную задачу агента. Требуется ровно один из флагов `--cron` или `--every`.

```text
oma schedule create <agent-id> <prompt> (--cron <expr> | --every <phrase>) [--vendor <vendor>] [-w <path>] [--once] [--expires-after <duration>] [--env <KEY1,KEY2>] [--dry-run] [--accept-rounded]
```

**Аргументы:**

| Аргумент | Обязателен | Описание |
|:---------|:---------|:-----------|
| `agent-id` | Да | ID агента, передаваемый в `oma agent spawn` в момент срабатывания, например `backend`, `frontend`, `qa` или алиас файла агента вроде `qa-reviewer`. Он не проверяется, пока задача не сработает. |
| `prompt` | Да | Описание задачи, передаваемое агенту в момент срабатывания |

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--cron "<expr>"` | Cron-выражение из 5 полей (например, `"0 9 * * *"`). Несовместим с `--every`. |
| `--every "<phrase>"` | Интервал на естественном языке: `5m`, `2h`, `1d`, `every 20m`, `every 5 minutes`. Значение, которое не является ровным шагом cron (например, `7m`), округляется, и задача **не** регистрируется, если не добавить `--accept-rounded`. Несовместим с `--cron`. |
| `--vendor <vendor>` | Переопределение CLI-вендора, передаваемое в `oma agent spawn`: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`. По умолчанию определяется автоматически. |
| `-w, --workspace <path>` | Рабочая директория агента. По умолчанию — текущий каталог на момент регистрации. |
| `--once` | Одноразовый режим: срабатывает один раз, затем удаляется после успешного запуска. |
| `--expires-after <duration>` | Удаляет повторяющуюся задачу при первом срабатывании после указанного возраста. Указывайте целое число дней с единицей `d`, например `30d`; `0` означает «никогда». Число без единицы, например `30`, и значения вроде `12h` или `2w` отклоняются. |
| `--env <KEY1,KEY2>` | Сохраняет указанные переменные окружения в `~/.oma/schedule/env/<id>` (0600) для подстановки при запуске. Сохраняются только перечисленные ключи, а не всё окружение целиком. |
| `--dry-run` | Выводит итоговый cron и примечание об округлении, не создавая задачу ОС, элемент манифеста или файл env. |
| `--accept-rounded` | Регистрирует интервал, округлённый `--every`, после просмотра предпросмотра. |

**Что делает команда:**
1. Разбирает и проверяет cron-выражение (или преобразует фразу `--every` в cron). С `--dry-run` на этом останавливается.
2. С `--env` записывает перечисленные переменные в `~/.oma/schedule/env/<id>`.
3. Регистрирует задачу в планировщике ОС: launchd в macOS; в Linux — таймер systemd `--user` или пользовательский crontab, если systemd недоступен; Task Scheduler (`schtasks`) в Windows; crontab в других POSIX-системах. Задача ОС вызывает `oma schedule run <id>` с настроенным интервалом.
4. Записывает задачу в `~/.oma/schedule/schedules.json` (глобальный манифест, права 0600).

**Примеры:**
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

Предпросмотр для `--every 7m` выводит:

```text
Preview: requested interval resolves to */6 * * * *
Note: Requested every 7m -- 7 is not a divisor of 60; rounded to every 6m (*/6 * * * *).
Preview only: no OS job, manifest entry, or env file was written.
```

Полное пошаговое описание — в руководстве [Агенты по расписанию](../guide/scheduled-agents.md).

### schedule list

Перечисляет запланированные задачи всех проектов с группировкой по проектам и состоянием drift относительно ОС.

```text
oma schedule list [--json] [--output <format>]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--json` | Вывод в формате JSON |
| `--output <format>` | Формат вывода (`text` или `json`) |

**Состояния drift:**

| Состояние | Значение | Исправление |
|:------|:--------|:-------|
| `synced` | Элемент манифеста и задача ОС согласованы | — |
| `stale` | Регистрация в ОС вызывает команду, которую текущий CLI больше не принимает | `oma schedule sync` (`oma update` тоже это делает) |
| `missing-in-os` | У элемента манифеста нет задачи ОС | `oma schedule sync` |
| `orphan-in-os` | В ОС есть задача, которой нет в манифесте | `oma schedule sync --prune` |

**Примеры:**
```bash
oma schedule list
oma schedule list --json | jq '.jobs[] | select(.drift != "synced")'
```

### schedule delete

Удаляет запланированную задачу из манифеста и планировщика ОС.

```text
oma schedule delete <id>
```

**Аргументы:**

| Аргумент | Обязателен | Описание |
|:---------|:---------|:-----------|
| `id` | Да | ID задачи из `schedule list` (формат: `sch_`, за которым следуют 12 символов из `a-z` и `2-7`) |

**Пример:**
```bash
oma schedule delete sch_k7d2mq4xa3pz
```

### schedule run

Выполняет запланированную задачу по идентификатору. Это точка входа, которую планировщик ОС вызывает в момент срабатывания. Обычно вручную не запускается, но подходит для отладки задачи.

```text
oma schedule run <id>
```

**Что делает команда:**
1. Ищет `<id>` в манифесте (если не найден, завершается с ненулевым кодом).
2. Удаляет повторяющуюся задачу, возраст которой превысил `--expires-after`, вместо того чтобы запускать её.
3. Загружает сохранённые переменные окружения из `~/.oma/schedule/env/<id>` и подставляет их.
4. Вызывает `oma agent spawn <agentId> <prompt> schedule-<id>-<epoch-ms> [--vendor <vendor>] --workspace <workspace>` с таймаутом 1 час. `--vendor` передаётся, только если он задан у задачи.
5. Записывает результат в `~/.oma/schedule/runs/<id>/<timestamp>.md`.
6. Обновляет `lastFiredAt` в манифесте. Задача `--once` удаляется только после запуска с кодом выхода 0; неудачная одноразовая задача снова сработает в следующее подходящее время.
7. При истечении аутентификации явно завершается ошибкой: выходит с ненулевым кодом и выводит `re-auth required: <vendor>` в stderr. Другие сбои тоже дают ненулевой код выхода. Никогда не завершается молча успехом.

**Пример:**
```bash
# Invoke manually to debug a job
oma schedule run sch_k7d2mq4xa3pz
```

### schedule sync

Повторно синхронизирует манифест с планировщиком ОС. Устраняет расхождения после миграции системы или сброса планировщика ОС.

```text
oma schedule sync [--prune]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--prune` | Также удаляет задачи ОС, которых нет в манифесте (orphan-in-os). Без `--prune` такие задачи только перечисляются, но не удаляются. |

**Примеры:**
```bash
# Repair missing-in-os jobs
oma schedule sync

# Repair missing-in-os AND remove orphans
oma schedule sync --prune
```

---

## Управление памятью

### memory init

Инициализирует схему хранилища памяти координации.

```text
oma memory init [--json] [--output <format>] [--force]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--json` | Вывод в формате JSON |
| `--output <format>` | Формат вывода (`text` или `json`) |
| `--force` | Перезаписывает пустые или существующие файлы схемы |

**Что делает команда:** создаёт структуру каталога `.agents/state/memories/` с начальными файлами схемы, которые агенты и рабочие процессы используют для чтения и записи состояния координации.

**Примеры:**
```bash
# Initialize memory
oma memory init

# Force overwrite existing schema
oma memory init --force
```

---

## Интеграция и утилиты

### auth status

Проверяет состояние аутентификации всех поддерживаемых CLI.

```text
oma auth status [--json] [--output <format>]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--json` | Вывод в формате JSON |
| `--output <format>` | Формат вывода (`text` или `json`) |

**Проверяет:** GitHub CLI (`gh`), Claude CLI, Codex CLI, Command Code, Cursor CLI, Qwen CLI, Antigravity CLI (`agy`), Grok, Kimi Code CLI, Kiro CLI, pi и OpenCode CLI. `--json` выводит одно булево значение на ключ, например `{ "github": true, "claude": true, "codex": false, ... }`.

**Примеры:**
```bash
oma auth status
oma auth status --json
```

### stack detect

Перечисляет по manifests части проекта: backend, frontend и mobile. Команда только читает: файлы, которые Git отслеживает или не игнорирует, без папок зависимостей и сборки. С неё начинается `/stack-set`.

```text
oma stack detect [dir] [--json] [--output <format>]
```

Без `dir` читается корень проекта. У каждой части есть `path`, `language`, `framework`, `skill` (чей `stack/` её описывает), `from` (файлы, по которым получен ответ) и `details` (версии и библиотеки). Папка без однозначного ответа попадает в `unsure` с причиной, например когда рядом лежат `package.json` и `pyproject.toml`.

**Пример:**
```bash
oma stack detect --json
```

### verify

Проверяет результат субагента по ожидаемым критериям.

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

**Аргументы `verify agent`:**

| Аргумент | Обязателен | Описание |
|:---------|:---------|:-----------|
| `agent-type` | Да | Роль: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` или полное имя агента (`db-engineer`) |

**Параметры:**

| Флаг | Описание | По умолчанию |
|:-----|:-----------|:--------|
| `-w, --workspace <path>` | Путь к проверяемому рабочему пространству | Текущий каталог |
| `--session-id <id>` | Выбирает план сессии и отчёты | |
| `--task-id <id>` | Выбирает scope и отчёт одной задачи; требует ID сессии или запуска | |
| `--run-id <id>` | Выбирает отчёт конкретного запуска; сессия и задача определяются по его локальной квитанции | |
| `--json` | Вывод в формате JSON | |
| `--output <format>` | Формат вывода (`text` или `json`) | |

**Что делает команда:** запускает настроенные проверки для указанного типа агента, включая тесты, статический анализ и соблюдение scope. Проверки кода рабочего пространства по-прежнему анализируют рабочее пространство, даже если выбрана задача или запуск.

Если подходят несколько планов сессий или квитанций запусков, проверка завершается ошибкой и просит явно указать идентификатор, а не выбирает файл по имени. Новый запуск без отчёта не может повторно использовать отчёт предыдущего запуска. `--run-id` сверяет агента и рабочее пространство из квитанции, прежде чем использовать её сессию и задачу. Если локальной квитанции нет, укажите все три ID. Устаревшие отчёты TDD без scope принимаются только с устаревшим планом `.agents/plan.json`.

`verify judge` — это гейт judge для `/oma-mode`. Он только читает артефакты и завершается с кодом `0`, когда `.agents/results/result-judge-{sessionId}-iter{N}.md` привязан по хешу содержимого к завершённой квитанции запуска `judge` (или `qa-reviewer`) в сессии `{sessionId}-judge`, отпечаток рабочего дерева которой по-прежнему совпадает, либо когда в файле сессии записано `judge-inline-fallback at iteration {N}`. Он проверяет последнюю итерацию, если `--iteration` не указывает конкретную, а иначе завершается с кодом `1` с указанием причины и способа исправления — в том числе для любой итерации после пятой (лимита `/oma-mode`) — и добавляет событие `gate.failed` в активную сессию, если не указан флаг `--no-emit`. Каждая строка `warning:` не блокирует: одна сообщает о встроенном judge, другая — о judge, который использует того же вендора и модель, что и исполнитель.

`verify reviews` — это проверка ревью в `/ultrawork`. Команда читает `.agents/results/reviews-{sessionId}.json`, где записано, какие ревью нужны, и квитанции запусков. Она завершается с `0`, только если у каждого нужного ревью (`plan`, `verify`, `refine`, `flow`, `release`) есть завершённый запуск `qa-reviewer` с этим id задачи в сессии `{sessionId}-reviews`. `verify` нужно всегда, у каждого ревью должна быть запись с причиной, а учитывается самый новый запуск ревью. Квитанция не называет агента, поэтому агент, который сам начинает и завершает несколько запусков, не обнаруживается. При неудаче в активную сессию добавляется событие `gate.failed`, если не указан `--no-emit`.

Зарегистрированный путь — `verify agent`; старое написание на верхнем уровне `oma verify <agent-type>` отклоняется с ошибкой `Unexpected argument`.

**Общие проверки для всех типов агентов:**
- **Scope Check**: читает scope задач из `.agents/results/plan-{sessionId}.json` в корне проекта, в том числе когда `--workspace` — это подпапка или отдельный worktree. Завершается ошибкой на файле из `git diff` или новом неотслеживаемом файле вне scope агента. Файлы другой задачи того же плана, новые файлы, появившиеся до плана, и собственные файлы OMA не считаются.
- **TDD Evidence**: требует, чтобы выбранный отчёт каждой применимой задачи содержал её точный ID задачи и собственные непустые записи `red:` и `green:`. Отчёты из другой сессии или повторной попытки не могут заменить выбранный отчёт.
- **Hardcoded Secrets**: ищет в файлах `.py`, `.ts`, `.tsx`, `.js`, `.dart` шаблоны вроде `password = "..."`, `api_key = "..."` (тестовые и примерные файлы исключаются). Читаются только файлы, которые Git отслеживает или не игнорирует.
- **Test Smells**: разбирает тестовые файлы, изменённые в рабочем дереве относительно `HEAD` (и неотслеживаемые), и завершается ошибкой на тестах, которые проходят при любом поведении кода. Ничего не выполняется. JS/TS (`*.test.*`, `*.spec.*`, `__tests__/`) разбираются через `oxc-parser`: нет утверждения (`JS001`), сфокусированный тест (`JS002`), пропущенный тест (`JS003`), повторяющийся заголовок (`JS004`), повторяющийся хук (`JS005`), не дождавшийся промис (`JS006`), тавтологическое утверждение (`JS007`). Python (`test_*.py`, `*_test.py`) разбирается через `ast` из стандартной библиотеки с помощью `uv run --no-project python` с откатом на `python3`: нет утверждения (`TS001`), утверждения только внутри `if`/`for`/`while`/`except` (`TS002`), проглоченное исключение (`TS003`), безусловный пропуск или нестрогий `xfail` (`TS004`), тавтология (`TS005`). Тест, который проверяет только отсутствие сбоя, указывает это в заголовке или комментарии (`smoke`, `does not throw`); любой другой намеренный случай помечается комментарием `test-smell: ignore[CODE] <reason>` в указанной строке или строкой выше. Пропускается, если тестовые файлы не менялись; предупреждает, если изменённый тестовый файл не удалось разобрать. `--json` перечисляет каждую находку в `details`.
- **TODO/FIXME Comments**: подсчитывает комментарии `TODO`, `FIXME`, `HACK`, `XXX` (если они есть, выдаёт предупреждение).

**Проверки для конкретных агентов:**

<!-- Stack manifests in this table are optional outputs of /stack-set, not shipped files. -->
<!-- oma-docs:ignore-start -->
| Тип агента | Дополнительные проверки |
|:-----------|:-----------------|
| `backend` | Проверка синтаксиса, поиск возможных SQL-инъекций (для Python — правилом `S608` линтера ruff через `uvx`, в остальных случаях — текстовыми паттернами) и тесты — всё по командам `verify` из `.agents/skills/oma-backend/stack/stack.yaml` (его создаёт `/stack-set`). Пропускаются, если этого файла нет |
| `frontend` | Проверка синтаксиса и тесты по командам `verify` из `.agents/skills/oma-frontend/stack/stack.yaml` (или `.agents/skills/angular-developer/stack/stack.yaml`, если этот навык установлен); без этого файла — компиляция TypeScript (`tsc --noEmit`) и тесты фронтенда (`vitest`). Всегда: обнаружение inline-стилей (`style={{`, только предупреждение), использование типа `any` (ошибка, если > 3) |
| `mobile` | Проверка синтаксиса и тесты по командам `verify` из `.agents/skills/oma-mobile/stack/stack.yaml`; без этого файла — анализ Flutter/Dart (`flutter analyze` или `dart analyze`) и тесты Flutter (`flutter test`) |
| `engineer` | Проверки `backend`, `frontend` и `mobile` для каждой области, которую затрагивает изменение: области, чьи навыки называет задача из плана (`oma-backend`, `oma-frontend`, `oma-mobile`), а без плана или такого названия — части из `oma stack detect`, в которых лежат изменённые файлы. Каждая проверка называет свою область, а область без изменённых файлов пропускается |
| `qa` | Ошибка, если для сессии нет отчёта QA (`.agents/results/result-qa-*.md`) или в нём не указан вердикт (`PASS`, `WARNING`, `FAIL`, `NOT_ASSESSED`) |
| `debug` | Запускает тесты Python или тесты фронтенда в зависимости от определённого типа проекта |
| `pm` | Проверяет, что `.agents/results/plan-{sessionId}.json` существует и содержит корректный JSON |
| `refactor` | Предупреждает, если ранее существовавший файл тестов изменён или удалён |
| `db` | Ошибка, если у новой миграции Alembic, Prisma Migrate, SQLx или sea-orm-migration нет ни пути отката, ни комментария `irreversible: <reason>` |
| `docs` | Ошибка при неработающих ссылках в документах, изменённых этой задачей, так, как их находит `oma docs verify` |
| `tf-infra` | `terraform fmt -check` для изменённых файлов и `terraform validate` для их модулей; пропускается, если нет terraform или не выполнен `terraform init` |
| `architecture` | Предупреждает об изменённых файлах вне `docs/decisions/` и `.agents/results/` |
| остальные роли | Только общие проверки |
<!-- oma-docs:ignore-end -->

`stack.yaml` читается из workspace, а если его там нет — из корня проекта. Команды из него выполняются в папке, где лежит этот `.agents/`, или в `verify.cwd` внутри неё, например в одной части монорепозитория.

Проверки для `engineer`, `refactor`, `db`, `docs`, `tf-infra` и `architecture` смотрят на то, что эта роль изменила с момента составления плана, включая коммиты, а без плана — на незакоммиченное. Файлы из области другой задачи остаются за этой задачей.

**Формат вывода:**
Каждая проверка сообщает `PASS`, `FAIL`, `WARN` или `SKIP` с подробным сообщением. Общий результат — `ok: true`, только если ни одна проверка не провалилась.

**Примеры:**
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

Передаёт событие хука вендора через единую точку входа хуков oma. Это канонический ABI, который вызывает сгенерированная обёртка `oma-hook.sh` каждого вендора. Команду также можно вызывать напрямую, чтобы изолированно отлаживать или тестировать цепочки обработчиков.

```text
oma hook run --vendor <v> --event <nativeEvent> [--matcher <tool>]
```

**Параметры:**

| Флаг | Обязателен | Описание |
|:-----|:---------|:-----------|
| `--vendor <v>` | Да | Идентификатор вендора. Одно из значений: `antigravity`, `claude`, `codex`, `commandcode`, `cursor`, `grok`, `kimi`, `kiro` или `qwen`. |
| `--event <e>` | Да | Нативное имя события хука, как оно зарегистрировано в настройках вендора (например, `UserPromptSubmit`, `PreToolUse`, `Stop`) |
| `--matcher <m>` | Нет | Необязательное имя инструмента / matcher, передаваемое из регистрации хука (например, `Bash`) |
| `--raw` | Нет | Выводит результат обработчиков в JSON. Используется внутрипроцессными мостами; `--vendor` тогда принимает также `pi`, `opencode` и `kilo` |

**Контракт stdin / stdout:**
- **stdin**: нативный JSON payload вендора (тот же объект, который вендор передаёт процессам хуков).
- **stdout**: JSON в диалекте вендора (или обычный текст для промптов kiro), когда срабатывает обработчик; пусто, если ни один обработчик ничего не вывел.
- **код выхода**: всегда `0` (fail-open — ошибки пишутся в stderr, и агент никогда не блокируется).

**Поток данных во время выполнения:**

```mermaid
flowchart TD
  fire["Vendor fires oma-hook.sh --vendor claude --event UserPromptSubmit"] --> stdin["stdin: vendor JSON payload with prompt, cwd, sessionId"]
  stdin --> resolve["Resolve the handler chain from the route table built into the CLI (source: .agents/hooks/variants/claude.json)"]
  resolve --> run["Run in-process: keyword-detector, state-boundary, skill-injector, code-intelligence-primer"]
  run --> merge["Merge results: context concatenates; pre_tool last mutate wins; stop any block wins"]
  merge --> emit["Emit vendor dialect JSON on stdout"]
  emit --> exit["Exit 0"]
```

**Изолированная отладка цепочек обработчиков:**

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

Пустой stdout означает, что для этого события цепочка ничего не сделала. Имя события, которое не зарегистрировано в таблице маршрутов вендора (например, `BeforeTool` для `antigravity`), запускает пустую цепочку и ничего не выводит. JSON-объект в stdout — это диалект вендора, который получила бы сессия агента.

**Примечания об области:**
- Записи `statusLine`/hud не маршрутизируются через `oma hook run` (отображение на горячем пути по-прежнему идёт напрямую через `bun`).
- Если событие зарегистрировано и проектной, и глобальной установкой, глобальная в `oma hook run` ничего не делает; его обрабатывают хуки проекта.

Реализация маршрутизатора находится в `apps/cli/commands/hook/command.ts`, а матрица совместимости по вендорам — в `apps/cli/commands/hook/probe/`.

**Примеры:**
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

`oma hook script --vendor <v> --script <name>` запускает один установленный обработчик хука через адаптер памяти CLI.

---

### hook probe

Проверяет совместимость хуков вендоров и выводит матрицу покрытия.

```text
oma hook probe [--vendor <list>] [--output <fmt>] [--hooks-dir <dir>]
```

**Параметры:**

| Флаг | Описание | По умолчанию |
|:-----|:-----------|:--------|
| `--vendor <list>` | Проверяемые вендоры через запятую | `claude,codex,cursor,grok,kimi,kiro,qwen,antigravity` |
| `--output <fmt>` | Формат вывода: `text`, `md` или `json` | `text` |
| `--hooks-dir <dir>` | Переопределяет каталог `.agents/hooks/core` | Определяется автоматически |

**Что проверяется:** для каждого вендора проверяет, есть ли основные скрипты хуков (`keyword-detector`, `persistent-mode` и т. д.) и правильно ли JSON варианта сопоставляет события с цепочками обработчиков. Код выхода `1`, если хотя бы один вендор сообщает статус `failed`.

**Примеры:**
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

Управляет API-ключами и другими секретами в системном хранилище ключей (macOS Keychain, Linux Secret Service или Windows Credential Manager) на базе `@napi-rs/keyring`. Значения никогда не попадают в историю shell или файлы окружения; в `~/.oma/state/vault-index.json` отслеживаются только имена ключей, поэтому `oma vault list` может перечислить их, не раскрывая секретных значений.

```text
oma vault store <name> [--value <value>]
oma vault get <name>
oma vault list [--json]
oma vault delete <name>
```

**Подкоманды:**

| Подкоманда | Описание |
|:------------|:-----------|
| `store <name>` | Запрашивает секретное значение (скрытый ввод) и записывает его под именем `name` в хранилище ключей ОС. `--value <value>` принимает значение прямо в команде для неинтерактивного использования (оно будет видно в истории shell; лучше использовать запрос). |
| `get <name>` | Выводит сохранённое значение в stdout без оформления, чтобы его можно было использовать в shell: `export ANTHROPIC_API_KEY=$(oma vault get anthropic)`. Если ключа нет, завершается с кодом `2`. |
| `list` | Перечисляет имена сохранённых ключей с отметками времени `createdAt`. Значения никогда не отображаются. |
| `delete <name>` | Удаляет секрет из хранилища ключей и индекса. Старое написание `vault rm` отклоняется. |

**Правила имён ключей:** от 1 до 64 символов из `[A-Za-z0-9._-]`. Примеры: `anthropic`, `openai-prod`, `github_pat`, `sentry.dsn`.

**Нативная зависимость:** нативный модуль `@napi-rs/keyring` загружается лениво; если загрузить его не удаётся (например, в headless Linux без `libsecret` или `gnome-keyring`), команда выводит явную ошибку с подсказкой по установке, а не переключается молча на запасной вариант.

**Примеры:**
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

Удаляет осиротевшие процессы субагентов и временные файлы.

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--dry-run` | Показывает, что будет очищено, без внесения изменений |
| `--json` | Вывод в формате JSON |
| `--output <format>` | Формат вывода (`text` или `json`) |

**Что очищается:**
- Осиротевшие файлы `subagent-*.pid` во временном каталоге ОС (`os.tmpdir()`: обычно `/tmp` в Linux, `$TMPDIR` в macOS, `%TEMP%` в Windows).
- Осиротевшие файлы `subagent-*.log` в том же каталоге.

**Примеры:**
```bash
# Preview what would be cleaned
oma cleanup --dry-run

# Clean up
oma cleanup

# JSON output for automation
oma cleanup --json
```

### code

Подготавливает `oma-code` — программу, которая отвечает на вопросы агентов о коде, — и проверяет с её помощью пакет Dart.

```text
oma code install
oma code check [--project <path>] [--dart-sdk <path>] [--timeout <duration>] [--staged]
```

**Подкоманды:**

| Команда | Описание |
|:--------|:-----------|
| `code install` | Загружает `oma-code` для этой версии OMA в `$OMA_HOME/tools/oma-code/` (по умолчанию `~/.oma/tools/oma-code/`) и сверяет его SHA-256. `oma install` и `oma update` делают то же самое. |
| `code check` | Анализирует пакет Dart с помощью Dart SDK проекта, например в Git-хуке. `--project` по умолчанию — `apps/mobile`; `--timeout` (по умолчанию `60s`) применяется к каждому вопросу; `--staged` отклоняет входные данные, которые отличаются от индекса Git. |

На что `oma-code` умеет отвечать и для каких языков: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).

### code hotspots

Ранжирует файлы с кодом, которые часто меняются и сложны: это первые кандидаты на рефакторинг.

```text
oma code hotspots [path] [--limit <n>] [--json] [--output <format>]
```

**Аргументы:**

| Аргумент | Описание | По умолчанию |
|:---------|:-----------|:--------|
| `path` | Папка, файлы которой ранжируются | Текущий каталог |

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--limit <n>` | Количество выводимых файлов (по умолчанию: `30`) |
| `--json` | Вывод в формате JSON |
| `--output <format>` | Формат вывода (`text` или `json`) |

**Что показывает:** для каждого файла `changes` (коммиты за последний год), `complexity` (суммарная цикломатическая сложность всех его функций) и `score` (их произведение), начиная с наибольшего. Измеряются 300 файлов с кодом, которые менялись чаще всего.

Нужен [lizard](https://github.com/terryyin/lizard): `uv tool install lizard` или `pip install lizard`.

**Пример:**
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

Показывает структуру проекта как граф зависимостей.

```text
oma visualize [--focus <node-or-path>] [--affected <paths...>] [--json] [--output <format>]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--focus <node-or-path>` | Выбирает только ссылки, которые требуются узлу или пути (транзитивно) |
| `--affected <paths...>` | Находит определения, рабочие процессы и проверки, затронутые изменениями в этих путях |
| `--json` | Вывод в формате JSON |
| `--output <format>` | Формат вывода (`text` или `json`) |

**Что делает команда:** анализирует структуру проекта и строит граф зависимостей, показывающий связи между навыками, агентами, рабочими процессами и общими ресурсами.

**Примеры:**
```bash
oma visualize
oma visualize --json
```

### search

Механические примитивы поиска: fetch, метаданные, RSS, медиа, код и оценка доверия. Большинство подкоманд выводят JSON в stdout (в отформатированном виде с `--pretty`); `rss google` выводит URL.

```text
oma search <subcommand> ...
```

**Подкоманды:**

| Подкоманда | Назначение |
|:-----------|:--------|
| `fetch <url>` | Загружает URL через конвейер стратегий с автоматической эскалацией (api → probe → impersonate → browser → archive) |
| `api fetch <url>` | Загружает через подходящий обработчик API платформы (первая стратегия, которую пробует `fetch`) |
| `api search <query>` | Параллельный поиск по ключевым словам на платформах, которые его поддерживают (`--platforms <list>`) |
| `meta <url>` | Извлекает метаданные OGP / JSON-LD / Schema.org |
| `rss fetch <url>` | Находит и разбирает ленту RSS / Atom |
| `rss google <query>` | Строит URL ленты RSS Google News для запроса (`--locale`, по умолчанию `en-US`) |
| `web <query>` | Ищет через выбранного веб-провайдера (`--provider`, `--limit`, `--timeout`) |
| `providers` | Перечисляет зарегистрированных провайдеров без сетевого запроса |
| `media <url>` | Извлекает метаданные медиа через `yt-dlp` (1858 сайтов) |
| `archive <url>` | Загружает через запасные варианты AMP / archive.today / Wayback |
| `trust <domain>` | Определяет уровень / оценку доверия для домена |
| `code <query>` | Ищет код через `gh` (GitHub) или `glab` (GitLab) |
| `doctor` | Проверяет зависимости (Chrome, `python3` + `curl_cffi`, `yt-dlp`, `gh`) |

**Общие параметры подкоманд с URL или запросом:**

| Флаг | Описание | По умолчанию |
|:-----|:-----------|:--------|
| `--timeout <duration>` | Таймаут для каждой стратегии, например `15s` (не принимается `trust` и `code`) | `15s` (`30s` для `media`) |
| `--locale <value>` | Заголовок `Accept-Language` | `en-US,en;q=0.9` |
| `--pretty` | Форматированный вывод JSON | `false` |

**Дополнительно для `fetch`:**

| Флаг | Описание |
|:-----|:-----------|
| `--only <strategies>` | Запускаемые стратегии через запятую (`api,probe,impersonate,browser,archive`) |
| `--skip <strategies>` | Пропускаемые стратегии через запятую |
| `--include-archive` | Добавляет стратегию archive как последний запасной вариант |

**Дополнительно для `media`:**

| Флаг | Описание |
|:-----|:-----------|
| `--subs` | Записывает субтитры |
| `--sub-lang <list>` | Языки субтитров через запятую (по умолчанию: `en`) |
| `--format <spec>` | Спецификация формата yt-dlp |

**Дополнительно для `code`:**

| Флаг | Описание | По умолчанию |
|:-----|:-----------|:--------|
| `--host <github\|gitlab>` | Хост | `github` |
| `--language <lang>` | Фильтр по языку | |
| `--repo <owner/repo>` | Ограничить поиск репозиторием | |
| `--limit <n>` | Максимум результатов | `20` |

**Коды выхода:** `0` — успех, `1` — ошибка, `2` — заблокировано, `3` — не найдено, `4` — неверный ввод, `5` — требуется аутентификация, `6` — таймаут.

**Примеры:**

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

Реестр также предоставляет эти явные вспомогательные команды для обнаружения:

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

`search` выводит JSON даже без `--json` (кроме `rss google`, который выводит URL). `--pretty` меняет только представление и не меняет схему результата. `search web` принимает `--provider`, `--limit`, `--timeout`, `--json` и `--pretty`. Если стратегия заблокирована или отсутствует зависимость, сверьтесь с кодами выхода выше и повторно запустите `oma search doctor`, прежде чем менять стратегии.

### image

Генерация изображений через AI у вендора, в который выполнен вход, или у нескольких для сравнения.

```text
oma image <subcommand> ...
```

**Подкоманды:**

| Подкоманда | Назначение |
|:-----------|:--------|
| `generate <prompt...>` | Генерирует изображения через `codex` (ваш тариф ChatGPT), `antigravity` (CLI `agy`, бесплатно при входе в Gemini Code Assist) или `pollinations` (API-ключ, оплата с баланса pollen) |
| `edit <picture> <change...>` | Меняет одну деталь на картинке через `codex` или `antigravity`; оригинал остаётся как есть |
| `doctor` | Показывает по каждому провайдеру, готов ли он, что умеет и сколько стоит одно изображение |
| `vendor list` | Перечисляет зарегистрированных вендоров и поддерживаемые модели |

**Параметры `image generate`:**

| Флаг | Описание | По умолчанию |
|:-----|:-----------|:--------|
| `--vendor <name>` | `auto` (первый готовый вендор) \| `codex` \| `antigravity` \| `pollinations` \| `all` (сравнение) | `image.default_vendor`, иначе `auto` |
| `--size <size>` | Любой `WxH` со сторонами, кратными 16, в диапазоне 16–3840 и с соотношением сторон от 1:3 до 3:1; также допускается `auto`. | `1024x1024` |
| `--quality <level>` | `low` \| `medium` \| `high` \| `auto` | `auto` |
| `-n, --count <n>` | Количество изображений (1..5) | `1` |
| `--output-dir <path>` | Каталог вывода | `.agents/results/images/{timestamp}-{shortid}/` (суффикс `-compare` при `--vendor all`) |
| `--allow-external-output` | Разрешает пути вывода вне `$PWD` | `false` |
| `--model <name>` | Модель вендора `pollinations`; `codex` и `antigravity` выбирают свою модель сами. | `flux` |
| `--timeout <duration>` | Таймаут на одно изображение | `180s` |
| `-r, --reference <path>` | Референсные изображения; флаг можно повторять или перечислять значения через запятую. `codex` принимает до 5, `antigravity` — до 3, `pollinations` — ни одного. Каждое — PNG/JPEG/GIF/WebP не более 5 МБ (проверка по magic bytes). | |
| `-y, --yes` | Пропускает подтверждение стоимости | `false` |
| `--no-prompt-in-manifest` | Сохраняет SHA256 промпта вместо исходного текста | `false` |
| `--dry-run` | Выводит план и оценку стоимости без выполнения | `false` |
| `--output <format>` | Формат вывода CLI: `text` \| `json` | `text` |

Каждый запуск записывает рядом со сгенерированными изображениями `manifest.json` с вендором, моделью, промптом (или его хешем), размером, качеством и стоимостью. Существующий не заменяется: в папке, где он уже есть, записывается `manifest-2.json`, `manifest-3.json` и так далее, а путь выводится.

**Опции `image edit`:** `--vendor auto|codex|antigravity` (`auto` берёт `codex`, затем `antigravity`), `--output-dir`, `--allow-external-output`, `--timeout`, `-y`, `--no-prompt-in-manifest`, `--dry-run` и `--output`, как у `generate`. Результат сохраняется как `<name>-edit.<ext>` без замены файлов; `pollinations` и `--vendor all` отклоняются с кодом выхода 4. Вендор перерисовывает всю картинку и выбирает размер и формат; см. [Изменение картинки](../guide/image-generation.md#editing-a-picture).

**Примеры:**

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

# Изменить одну деталь на картинке; cup.png остаётся, out/cup-edit.png — новый
oma image edit cup.png "make only the background light gray" --output-dir out

# Per-vendor doctor check
oma image doctor --output json
```

### video

Планирует, создаёт и рендерит короткие, поясняющие и демонстрационные видео. `generate` создаёт brief, сценарий, спецификацию рендеринга и манифест запуска; чтобы отрендерить настоящий MP4, нужны composition и работающий compositor.

```text
oma video generate "three ways to reduce build times" --mode shorts --dry-run --output json
oma video generate "product walkthrough" --mode demo --polish --capture ./capture.mp4 --output json
oma video doctor --output json
oma video provider list --output json
oma video compose <runDir> --output json
oma video render <runDir> --output json
```

`generate` принимает `--mode shorts|explainer|demo`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor hyperframes|mpt`, `--capture`, `--source file|web`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout` и `--capture-stop duration:<seconds>|selector:<css>`. Для demo нужна запись, которую вы передаёте через `--capture`; по умолчанию действует `--source file`, а `--source web --url <url>` лишь добавляет URL как контекст (CLI не открывает браузер и не записывает его). `--polish` направляет захват через composition `Demo`, где маскируются персональные данные; без него итоговый MP4 остаётся исходным, немаскированным захватом. `--visual stock` выбирает провайдера Pexels, если задан его ключ, а визуалу-слайду нужно, чтобы `visual.ref` в скрипте указывал на существующий каталог презентации. `--output-dir` задаёт корневой каталог запуска, `--allow-external-output` разрешает путь вне `$PWD`, `--max-usd` задаёт потолок стоимости, `-y, --yes` пропускает подтверждение стоимости, `--seed` стабилизирует входные данные планирования, `--timeout` ограничивает каждый вызов провайдеров визуальных материалов и музыки, `--script` подставляет `script.json`, написанный агентом, а `--no-brief-in-manifest` сохраняет хеш brief вместо его текста. `--dry-run` останавливается после планирования. `--output text|json` управляет форматом конверта вывода CLI. `--force` создаёт все изображения заново; без этого флага изображения более раннего запуска сохраняются, если в запросе ничего не изменилось.

`doctor` проверяет закэшированную toolchain HyperFrames/MPT и принимает `--install`, `--upgrade`, `--install-mpt` и `--install-strudel`. `provider list` сообщает о доступности провайдеров и состоянии ключей. `compose` создаёт или обновляет composition запуска и выводит контракт авторинга; `render` выполняет lint, рендеринг и проверку результата. Отсутствие compositor, composition или зависимостей toolchain считается ошибкой. Путь `OMA_VIDEO_MOCK=1`, предназначенный только для тестов, — единственный режим с placeholder; обычный запуск никогда не подменяет MP4 текстом или крошечным файлом.

Успешный JSON-вывод содержит `runDir`, `manifestPath`, `scriptPath` и `renderSpecPath`; манифест фиксирует выбранных провайдеров, входные данные и сгенерированные ассеты. После `compose` напишите сгенерированную composition по её `AUTHORING.md`, затем снова запустите `render`. Если ключ провайдера недоступен, запустите `oma video doctor`; если запуск demo останавливается с инструкциями по записи, передайте запись через `--capture`; если рендеринг не удался, исправьте ошибки composition по диагностике, прежде чем повторять попытку.

### voice

Превращает текст в WAV-файл или аудиофайл в транскрипт с помощью локального приложения Voicebox или backend VoiceStudio (`voice.backend`).

```text
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe standup.m4a --output-file standup.md --language en
```

`say` принимает `--profile`, `--output-file`, `--language`, `--engine`, `--force` и `--no-manifest`. Без `--profile` берётся `voice.asset_profile`; `--language` и `--engine` работают только с Voicebox, и ничего не воспроизводится. `transcribe` принимает `--output-file`, `--language`, `--model` и `--force`. Без `--output-file` результат попадает в новую папку внутри `.agents/results/voice/`. Обе записывают `manifest.json` и не заменяют существующий файл без `--force`. Voicebox отказывает, если модели нет; VoiceStudio может скачать веса речевого движка при первом использовании.

### star

Добавляет oh-my-agent в избранное GitHub.

```text
oma star
```

Опций нет. Требуется установленный и аутентифицированный CLI `gh`. Ставит звезду репозиторию `first-fluke/oh-my-agent`.

**Пример:**
```bash
oma star
```

### describe

Описывает команды CLI в JSON для интроспекции runtime.

```text
oma describe [command-path]
```

**Аргументы:**

| Аргумент | Обязателен | Описание |
|:---------|:---------|:-----------|
| `command-path` | Нет | Описываемая команда. Если не указана, описывается корневая программа. |

**Что делает команда:** выводит JSON-объект с именем, описанием, аргументами, параметрами и подкомандами команды. AI-агенты используют его, чтобы узнать доступные возможности CLI. Пути пишутся через пробел, например `skill eval`; написания с двоеточием и другие удалённые формы возвращают `Unknown command`. `--json` принимается и ничего не меняет, потому что ответ всегда в формате JSON.

**Примеры:**
```bash
# Describe all commands
oma describe

# Describe a specific command
oma describe "agent spawn"

# Describe a subcommand
oma describe "agent status"
```

---

## Команды для исследований и артефактов

Эти семейства полезны, когда результатом должен стать исследовательский артефакт, презентация или отчёт. Здесь они описаны намеренно кратко; рабочий процесс и варианты восстановления объясняются в связанных руководствах.

### intel suggest

Предлагает продуктовую работу на основе сигналов рынка и репозиториев:

```bash
oma intel suggest --topic "developer onboarding" --target ./my-product --dry-run
oma intel suggest --config .agents/intel.yaml --json
```

`--config` передаёт полную конфигурацию. Для разовых запусков входные данные выбираются через `--topic`, `--target`, `--repos`, `--since` и `--last-commits`. `--output-dir` управляет локальными отчётами, а `--fixture` передаёт локальную JSON-fixture для детерминированного просмотра. `--create-issue` создаёт issues в GitHub для принятых кандидатов и требует настроенной цели и подтверждения; используйте его вместе с `--base-repo <owner/name>`, чтобы выбрать репозиторий, а `--yes` — только в уже одобренном контексте автоматизации. `--dry-run` и `--json` — безопасные способы проверки.

### market

Семейство market делегирует работу разрешённому upstream-движку `last30days`. Начните с шлюза и резолвера:

```bash
TOPIC="browser automation pain points"
oma market detect-trap "$TOPIC"
oma market resolve --output json
oma market run "$TOPIC" --days 30 --emit=compact
```

`market detect-trap` завершается с кодом 2 и предлагает переформулировку для тем-ловушек по ключевым словам и слишком широких тем; `--force` обходит этот шлюз, только когда пользователь явно хочет продолжить. `market resolve` принимает `--refresh` и `--offline`, а `market update` устанавливает версию last30days, проверенную OMA, или приводит к ней уже установленный движок. Сначала она спрашивает; без терминала или с `--json` она ничего не устанавливает без `--yes`. `market run` передаёт оставшиеся аргументы разрешённому движку на Python и добавляет `--save-dir` из `market.save_dir`, если указана тема. Прежде чем выбирать флаги upstream, прочитайте [Исследование рынка](../guide/market-research.md); вывод `--help` принадлежит управляемому движку и меняется от релиза к релизу.

### docs

Семейство docs служит для проверки расхождений документации. Команды ориентированы на отчёты; `sync` перечисляет кандидатов для основного агента и сам файлы не редактирует.

```bash
oma docs verify --json
oma docs verify --no-urls --report-file .agents/results/docs-drift.md
oma docs sync HEAD~3..HEAD --json
oma docs i18n --json --min-severity HIGH
oma docs lint --json --locales ko,ja
```

`verify` проверяет локальные ссылки и заново генерирует `docs/generated/doc-refs.json`; `--urls-sync` дожидается необязательной проверки URL через `lychee`. `sync` по умолчанию берёт staged-изменения, затем `HEAD~1..HEAD`, и выводит кандидатов `{doc, changedFiles, matchedRefs}`. `i18n` сообщает о структурных расхождениях между исходными документами и переводами, а `lint` — о стилистических проблемах переведённых документов (`cjk-em-dash`, `wrong-language`, `broken-bold`). Обе читают `web/docs` и папки Docusaurus в `web/i18n`; другие места задаёт [`docs.i18n` в `oma-config.yaml`](../guide/configuration-reference.md). Проверка, которая не нашла ни одного документа, завершается ошибкой. Ни одна из этих подкоманд не редактирует документацию автоматически.

### slide

`oma slide` работает с рабочим каталогом HTML-фрагментов слайдов 1920×1080. Минимальный рабочий сценарий:

```bash
oma slide create --output-dir .agents/results/slides/demo
# author slide-01.html and meta.json in that directory
oma slide validate --workspace .agents/results/slides/demo --output json
oma slide preview --workspace .agents/results/slides/demo
oma slide bundle --workspace .agents/results/slides/demo
```

Шлюз качества сообщает о переполнении, наложениях и проблемах с размером шрифта. Используйте `--slide <file>` для проверки одного слайда и `--report-file <path>` с JSON-выводом. Экспортируйте только после проверки:

```text
oma slide export pdf --workspace <dir> --output-file <file>
oma slide export png --workspace <dir> --output-dir <dir> --resolution 1080p
oma slide export pptx --workspace <dir> --output-file <file>
```

Экспорт в PPTX экспериментальный: текст находится в текстовых полях поверх изображения каждого слайда, а с `--pictures-only` весь текст остаётся в изображениях. `slide import pptx <file>`, `slide asset fetch-video <url>` и `slide style list|preview|get <slug>` отвечают за входные ассеты и поиск стилей. Решения по авторингу и ограничения фиксированной сцены описаны в [oma-slide](../guide/content-and-research.md#slides-and-presentations).

### scholar

Поиск статей и метаданных работ с последующей проверкой sidecar перед публикацией:

```bash
oma scholar search "vision language action" --limit 10
oma scholar resolve "Attention Is All You Need"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
```

`search` может ограничить результаты OpenAlex через `--year-min` и добавить Semantic Scholar через `--always-fallback`. `get --section` принимает `statements`, `evidence`, `relations`, `artifacts` или `citation`. `lint --lenient` понижает висячие ссылки между записями до предупреждений; `--fail-on-warning` превращает предупреждения в ошибки для CI. CLI ищет в Knows и OpenAlex одновременно, обращается к Semantic Scholar, когда в OpenAlex ничего не найдено, и показывает статью с тем же названием один раз; sidecar в upstream он не отправляет. `cite` выводит ссылку BibTeX, APA или IEEE (`--style`) для DOI или `arXiv:<id>` по записи регистратора DOI; поле, которого в записи нет, пропускается.

### explain

`/explain` — это рабочий процесс подготовки материала. CLI рендерит черновик, который пишет этот процесс, и проверяет результат:

```bash
oma explain render draft.md
oma explain render draft.md --template doc --theme card
oma explain lint draft.md
oma explain components flow
oma explain patch .agents/results/explain/2026-09-09-change.html --panel C panel.md
oma explain validate .agents/results/explain/2026-09-09-change.html
oma explain validate --input-dir .agents/results/explain --output json --report-file .agents/results/explain/report.json
```

`render` превращает черновик Markdown (файл или stdin через `-`) в одну самодостаточную HTML-страницу и сохраняет её в `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`; другой путь задаёт `--output-file`. В черновике только содержание: одна панель на каждый заголовок `## `, а внутри — блоки компонентов (`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`). Рендерер сам рассчитывает раскладку диаграмм, распределяет панели по строкам и применяет тему (`--theme blueprint|card`, `--mode auto|light|dark`). `--style off|warn|strict` задаёт строгость проверки текста; в режиме `strict` рендер завершается ошибкой при любом предупреждении. `components [name]` выводит синтаксис компонента. `patch` заменяет одну панель, используя черновик, встроенный в страницу. `render --template sheet|doc` выбирает между сеткой панелей и одной колонкой с оглавлением. `lint` проверяет только текст черновика, не выполняя рендер.

Передайте файл или `--input-dir`, но не то и другое одновременно. Проверка охватывает контракт автономного HTML и сообщает об ошибках в машиночитаемом виде; точность самого объяснения она не оценивает. См. [Объяснение кода](../guide/code-explainer.md).

## Просмотр состояния, моделей и памяти

Следующие семейства дают доступ к долговечному состоянию рабочих процессов и диагностике моделей и провайдеров. Для действий, связанных с очисткой, предпочитайте `--dry-run`, а если результат будет обрабатывать другая программа — `--json`.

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

`state verify --workflow <name>` перечисляет решения, которые запуск `work`, `ultrawork` или `oma-mode` должен был записать и не записал; какие были нужны, видно по его квитанциям. С `--checkpoint` и `--instance` команда проверяет одно решение любого рабочего процесса; контрольные точки рабочего процесса перечисляет `state decisions list <workflow>`. `state summary [session-id]` экспортирует сводку сессии в хранилище координации.

`state emit` записывает одно событие [L1](../getting-started/glossary.md#l1-and-l2-memory) с явной категорией и метаданными сессии. Решение, которого требует рабочий процесс, команда отклоняет без `instanceId`: это поле говорит, чего оно касается. `state migrate` переносит устаревшие сессии в выбранный профиль. `state repair` исправляет повреждённые файлы состояния. `state decisions list` и `state inject-log list|get` показывают обязательные решения и записи аудита инъекций. `state trajectory` объединяет события L1 сессии с транскриптами сессий вендоров, в которых она выполнялась. Получается единый журнал по ходам: промпты, ответы модели, вызовы инструментов, длительность и расход токенов; `--open` открывает его в веб-дашборде по адресу `/trajectory`. Транскрипты читаются из хранилища сессий каждого вендора: Claude Code, Codex, Antigravity, Grok, Qwen Code, Kiro, pi, Command Code, Kimi, DeepSeek Harness и Cursor. Учитываются `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `KIMI_SHARE_DIR` и `DSH_HOME`. Kiro записывает время только для промптов, а Cursor не записывает ни время, ни результаты инструментов, поэтому транскрипт Cursor показывается целиком, без обрезки по сессии. Для вендора без читаемого транскрипта отображаются только события L1. `state activate`, `state archive` и `state purge` — явные действия; старые булевы флаги действий отклоняются. Архивируйте или удаляйте данные только после просмотра результата dry-run, потому что эти команды изменяют локальное состояние.

### model

```bash
oma model check --json
oma model check --owner openai --fail-on-drift
oma model probe openai/gpt-5 --timeout 30s --json
oma model propose --owner anthropic --json
```

`model check` сравнивает реестр с актуальными списками вендоров и может проверить новых кандидатов. `model probe` проверяет один slug через CLI его вендора. `model propose` выводит патч `models:` для `oma-config`; используйте `--write`, только если действительно хотите изменить конфигурацию. Доступность вендора и квоты могут приводить к сбою проверок, даже если запись в реестре корректна.

### Команды агента с доказательствами

Нативные запуски агентов используют последовательность шагов, подкреплённую evidence:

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

- `agent context`: загружает контекст, выбранный по графу для роли.
- `agent begin`: начинает запуск, выводит сгенерированный ID запуска и `claimPath`, и предупреждает, если в этом checkout нет плана сессии.
- `agent verify`: выполняет закреплённые проверки (`--required`), сужает их с помощью `--affected` или запускает команду после `--`. В stdout выводятся только квитанции JSON; вывод проверок идёт в stderr.
- `agent finish`: записывает заявку и перед принятием решения запускает отсутствующие или устаревшие проверки. Отклоняет файл, записанный до `begin`, или `claimPath` другого запуска, оставляя запуск открытым.
- `agent resume`: с `--dry-run` классифицирует каждую задачу как `reused`, `ready` (с `due`: `recheck` или `agent`), `running` или `blocked`. С `--no-agents` выполняет необходимые повторные проверки и принимает решение без запуска агентов. `--rerun-failed` также повторно запускает не прошедшие проверки, хотя ни один файл не изменился. `--max-attempts <n>` (по умолчанию `3`) ограничивает число повторных запусков агента, разрешённых планом.
- `agent restore <run-id> [files...]`: восстанавливает доставленные файлы побайтово из копии, сохранённой при `finish`, сохраняя копию заменённого содержимого. `--dry-run` выводит JSON в stdout и diff в stderr без записи. Файл, текущее содержимое которого требуется другой принятой заявке, остаётся нетронутым, если вы не укажете его явно.

Передайте `--no-recheck` в `agent finish`, `agent resume` или `agent spawn`, чтобы пропустить автоматические проверки. Иначе они выполняются с правами вызывающего: вне песочницы агента для `spawn` и внутри неё, когда нативный агент сам вызывает `finish`. `agent verify`, `agent finish`, `agent restore` и `agent resume` принимают `--project-root <path>` для работы с другим проектом.

Структура плана и claim описана в [Результаты агентов и возобновление](../guide/agent-results-and-resume.md). Эти команды предназначены для контракта выполнения OMA; для обычной пользовательской работы вместо них можно использовать `agent spawn` или `agent review`.

### memory

```bash
oma memory status --json
oma memory keys --kind connection --dry-run --json
oma memory init --json
oma memory setup --port 3111 --dry-run --json
oma memory import --source claude --since 7d --dry-run --json
oma memory gc --scope sessions --keep 20 --dry-run --json
```

`memory gc --scope` принимает `all` (по умолчанию), `sessions` или `serena`. `--max-age <duration>` требует единицы измерения, например `50d`; `0` отключает очистку по возрасту. При очистке сессий `memory gc` также удаляет копии доставленных файлов и снимки рабочего дерева, на которые ссылаются только запуски удалённых сессий (`prunedRunFiles` в JSON); сами записи запусков сохраняются.

`memory keys` настраивает учётные данные для подключения к Honcho или для embeddings; `--dry-run` показывает места назначения, не читая и не записывая ключи. `memory setup` подготавливает endpoint AgentMemory и при необходимости может выполнить `--install` или `--start`. `memory daemon` и `memory service` управляют локальным процессом или интеграцией со службой ОС. `memory maintain backup|prune|vacuum`, `memory retry drain`, `memory upgrade` и `memory gc` — действия по обслуживанию; изучите их JSON-вывод или результат dry-run, прежде чем применять их. Резервная копия включает `~/.agentmemory`, а если AgentMemory хранит данные в другой папке, то и эту папку как `data-dir/`.

[Перенос работы между устройствами](https://github.com/first-fluke/oh-my-agent/blob/main/docs/memory-hub.md) по умолчанию отключён. Храните учётные данные каждого устройства вне репозитория. `oma memory hub scope --namespace <id>` показывает будущую привязку к текущей рабочей копии, конкретной ветке и значению `OMA_HANDOFF_WORK`, если оно задано. На узле шлюза запустите `oma memory hub serve` за частным HTTPS-прокси в сети tailnet. Шлюз принимает подключения только на петлевом интерфейсе. Перед запуском CLI другого поставщика выполните `oma memory hub sync`, чтобы обменяться сводками без конфиденциальных данных и сохранить их в локальном кеше для справки.

## Управление навыками

### Выбор команды для навыков {#choosing-a-skill-command}

Начинайте с офлайн-команд. Команды, отмеченные как **live**, вызывают модели через настроенные CLI вендоров, что расходует квоту или деньги; большинство из них показывают оценку стоимости и запрашивают подтверждение, если не передан `--yes`.

| Цель | Команда | Вызовы моделей | Что записывает | Предварительное условие |
|:-----|:--------|:------------|:-------|:-------------|
| Проверить пересечение описаний навыков | `oma skill audit` | Нет | Ничего | Установленные навыки |
| Проверить авторинг SKILL.md | `oma skill lint [--skill <id>]` | Нет | Ничего | Установленные навыки |
| Воспроизвести записанные вердикты полезности | `oma skill eval --skill <id>` (mock, по умолчанию) | Нет | Ничего | Fixtures задач в `.agents/eval/<id>/` с записанными `_rollouts/`; для решения нужно не менее 5 задач, пригодных для оценки |
| Измерить полезность навыка | `oma skill eval --skill <id> --live [--record]` | **Live**: ветви baseline и treatment для каждой задачи (повторяются при `--trials`) плюс вызовы judge | `_rollouts/` только с `--record` | Fixtures задач |

О результатах «no coverage» или «insufficient» см. [Устранение неполадок](../guide/troubleshooting.md).

### skill audit {#skills-audit}

Проверяет установленные навыки на пересекающиеся описания, чрезмерную общность («чёрные дыры») и деградацию маршрутизации из-за размера библиотеки.

```text
oma skill audit [--json] [--output <format>]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--json` | Вывод в формате JSON для CI/CD |
| `--output <format>` | Формат вывода (`text` или `json`) |

**Что проверяется:**
- **Попарное сходство описаний**: косинусное сходство TF-IDF для каждой пары установленных навыков. Предупреждение при ≥ 60%, ошибка при ≥ 75%.
- **Обнаружение «чёрных дыр»**: отмечает навык, среднее сходство которого со всеми остальными — положительный выброс (≥ mean + 1.5 × stddev), что указывает на слишком общее описание, способное перехватывать маршрутизацию.
- **Деградация из-за размера библиотеки**: предупреждает, если установлено более 60 навыков (точность маршрутизации логарифмически снижается по мере роста библиотеки).
- **Проверка фокуса**: предупреждает, когда навык разрастается в набор — более 20 справочных документов (файлы `.md`, кроме `SKILL.md`, без учёта vendored-деревьев) или тело `SKILL.md` длиннее 25 000 символов. Сфокусированные навыки работают лучше наборов (SkillsBench, arXiv:2602.12670); решение — разделять, а не удалять.

**Коды выхода:** `0` — все находки в диапазоне предупреждений или находок нет; `1` — хотя бы одна пара в диапазоне ошибок.

**Примеры:**
```bash
oma skill audit
oma skill audit --json | jq '.findings'
```

### skill lint {#skills-lint}

Обнаруживает проблемы авторинга отдельных навыков: дефекты качества внутри одного `SKILL.md`, в отличие от `skill audit`, который проверяет связи *между* навыками. Основано на таксономии skill smells из arXiv:2607.01456 (более 99% реальных файлов SKILL.md содержат хотя бы одну такую проблему).

```text
oma skill lint [--skill <id>] [--json] [--output <format>]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--skill <id>` | Проверить один навык |
| `--json` | Вывод в формате JSON для CI/CD |
| `--output <format>` | Формат вывода (`text` или `json`) |

**Проблемы:**

| Сигнал | Серьёзность | Значение |
|:------|:---------|:--------|
| `missing-name` | fail | поле frontmatter `name` отсутствует или пустое |
| `missing-description` | fail | поле frontmatter `description` отсутствует или пустое — от него зависит маршрутизация |
| `weak-description` | warn | описание короче 40 символов — слишком скудное для маршрутизации |
| `body-too-long` | warn | тело SKILL.md длиннее 500 строк — перенесите детали в `resources/` с постепенным раскрытием |
| `template-placeholder` | warn | оставшийся текст `{Placeholder}` вне фрагментов кода |
| `broken-reference` | fail | ссылка на несуществующий файл в `resources/`, `config/`, `scripts/` или `assets/` |
| `verbose-description` | warn | описание длиннее 350 символов — оставьте в нём триггеры и исключения маршрутизации, а детали работы перенесите в справочные материалы |
| `malformed-frontmatter` | fail | SKILL.md не начинается с корректного отображения YAML frontmatter |
| `invalid-directory`, `missing-skill-file`, `unreadable-skill-file` | fail | навык, выбранный через `--skill`, не является каталогом, не содержит SKILL.md или не может быть прочитан |

**Коды выхода:** `0` — нет проблем уровня fail; `1` — есть хотя бы одна проблема уровня fail.

**Примеры:**
```bash
oma skill lint
oma skill lint --skill oma-scholar
oma skill lint --json | jq '.smells'
```

### skill eval {#skills-eval}

Измеряет полезность навыка: действительно ли загрузка навыка улучшает результаты на отложенных задачах? Это аналог `skill audit` с точки зрения *полезности* (тот измеряет пересечение границ описаний). Если `audit` спрашивает «не дублируют ли друг друга два навыка?», то `eval` спрашивает «помогает ли этот навык?»

```text
oma skill eval [--skill <id>] [--mock | --live] [--record] [--yes]
               [--against <path>]
               [--task-dir <path>] [--max-tasks <n>] [--trials <n>]
               [--neg-transfer] [--routing] [--require-coverage]
               [--json] [--output <format>]
```

**Параметры:**

| Флаг | Описание |
|:-----|:-----------|
| `--skill <id>` | Оцениваемый навык или рабочий процесс (простое имя без разделителей пути). По умолчанию — `_all`. |
| `--mock` | Воспроизводит записанные rollouts из `_rollouts/` (по умолчанию; детерминированно, без вызовов LLM). Безопасно для CI. |
| `--live` | Реальный запуск агентов — для каждой задачи выполняет две ветви (baseline и treatment) через внутреннюю диспетчеризацию. Показывает предварительную оценку стоимости и запрашивает подтверждение, если не указан `--yes`. |
| `--against <path>` | Дополнительно запускает другой `SKILL.md` или папку с ним и сравнивает тексты. Нужны `--live` и `--skill`. |
| `--record` | Записывает полученные live rollouts (включая вердикты judge) в `_rollouts/` для последующего воспроизведения с `--mock`. Имеет смысл только с `--live`. |
| `--yes` | Пропускает запрос подтверждения после оценки стоимости. Имеет смысл только с `--live`. |
| `--task-dir <path>` | Переопределяет каталог fixture задач (должен находиться внутри корня рабочего пространства). По умолчанию: `.agents/eval/<skill>/`. |
| `--max-tasks <n>` | Ограничивает число оцениваемых задач (применяется в детерминированном порядке сортировки). |
| `--trials <n>` | Повторяет каждую ветвь n раз в чередующемся порядке (1–10; только с `--live`). |
| `--neg-transfer` | Дополнительно отбирает соседние задачи из той же области, чтобы обнаружить отрицательный перенос (по умолчанию выключено). |
| `--routing` | Измеряет активацию: какой установленный навык модель загрузила бы для каждой задачи (`--live` измеряет; mock воспроизводит запись). |
| `--require-coverage` | Завершается с ненулевым кодом, если найдено меньше 5 задач (предотвращает ложно зелёный результат в CI). |
| `--json` | Вывод в формате JSON для CI/CD |
| `--output <format>` | Формат вывода (`text` или `json`) |

**Как это работает:**

Для каждой fixture задачи в `.agents/eval/<skill>/`:
1. **Ветвь baseline** — промпт задачи отправляется без загруженного навыка.
2. **Ветвь treatment** — `SKILL.md` добавляется в начало промпта, затем промпт отправляется. Файлы skill лежат в папке, которую называет prompt.
3. Каждая ветвь оценивается своим чекером (по умолчанию judge; assert или regex — для детерминированных проверок по выбору; command — для задач, которые меняют проект).
4. `utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)`.

**Решения:**

| Решение | Условие |
|:---------|:---------|
| `pass` | `utilityLift ≥ 5%` не менее чем при 2 trial, и 95%-й интервал выше нуля |
| `warn` | `utilityLift > 0%`, но недостаточно для `pass` |
| `fail` | `utilityLift ≤ 0%` (код выхода 1) |
| `insufficient` | Меньше 5 задач, пригодных для оценки (код выхода 1 только с `--require-coverage`) |

**Рекомендуемый режим:** используйте `--live` с judge-чекерами, чтобы измерить реальную полезность навыка. Используйте `--mock`, чтобы воспроизводить записанные вердикты judge офлайн или запускать детерминированные контрактные проверки `assert`/`regex`.

**Выбор режима:** режим определяется только флагами. Запуск становится live, только если передан `--live`; по умолчанию выполняется воспроизведение mock. Никакая переменная окружения это не переопределяет, поэтому не добавляйте `--live` в команды CI.

**Коды выхода:** `0` — pass или warn; `1` — fail или insufficient при `--require-coverage`.

**Примеры:**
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

Формат fixture в `.agents/eval/` и типы чекеров описаны в руководстве [Оценка полезности навыка](../guide/skill-eval.md).

---

### help

Показывает справочную информацию.

```text
oma help
```

Выводит полный текст справки со всеми доступными командами.

### version

Показывает номер версии.

```text
oma version
```

Выводит текущую версию CLI и завершает работу.

---

## Устранение неполадок {#troubleshooting}

| Симптом | Причина | Решение |
|:--------|:------|:----|
| `Unknown command: ... Use oma --help.` | Короткий алиас (`viz`, `s`, `img`), написание с двоеточием (`agent:spawn`, `memory:init`) или форма во множественном числе `skills audit` / `lint` / `eval` | Используйте канонический путь из раздела [Алиасы и удалённые написания](#aliases) |
| `Unexpected argument for oma <path>. Use oma <replacement>.` | Переименованная подкоманда, например `vault rm`, `search api <url>` или `verify backend` | `vault delete`, `search api fetch <url>`, `verify agent backend` |
| `Removed option -r. Use --project-root.` (а также `--root`, `--session`, `--timeout-minutes`, `--max-age-days`) | Параметр был переименован | Используйте написание, которое выводит сообщение: `--project-root`, `--session-id`, `--timeout`, `--expires-after` или `--max-age` |
| `Invalid duration: 30. Include a unit, e.g. 30s or 2m.` | Параметр длительности, например `--expires-after` или `--max-age`, получил число без единицы измерения | Добавьте единицу, например `30d` |
| `Interval was rounded. Review with --dry-run, then re-run with --accept-rounded to register it.` | Значение `--every` не является ровным шагом cron | Проверьте предпросмотр с `--dry-run`, затем добавьте `--accept-rounded` или используйте `--cron` |
| `Nothing to set: pass at least one of --gate, --budget-minutes, --end, --description` | `oma goal set` запущен без контракта | Добавьте `--gate`, `--budget-minutes`, `--end` или `--description` |

О проблемах установки, вендоров, хуков и расписаний см. руководство [Устранение неполадок](../guide/troubleshooting.md).

---

## Переменные окружения

| Переменная | Описание | Используют |
|:---------|:-----------|:--------|
| `OH_MY_AG_OUTPUT_FORMAT` | Значение `json` делает JSON форматом вывода по умолчанию; явно указанный `--output text` имеет приоритет | Команды, использующие общие параметры `--json` / `--output` |
| `MEMORIES_DIR` | Переопределяет путь к каталогу memories | `agent status` |
| `OMA_GATE_TIMEOUT_MS` | Уменьшает 25-секундный бюджет stop gate, заданного через `oma goal set --gate` | хук Stop режима persistent-mode |

У `oma skill eval` нет переменной окружения для выбора режима; запуск становится live только с `--live`.

---

## Алиасы и удалённые написания {#aliases}

`oma` — единственный алиас: это короткое имя исполняемого файла для `oh-my-agent`, и оба устанавливаются вместе с пакетом.

Старые написания отклоняются с ошибкой `Unknown command`, `Unexpected argument` или `Removed option`. Используйте каноническую форму:

| Старое написание | Используйте |
|:-------------|:----|
| `viz`, `s`, `img`, `vid`, `sl` | `visualize`, `search`, `image`, `video`, `slide` |
| Формы с двоеточием, например `agent:spawn`, `memory:init`, `schedule:add` | `agent spawn`, `memory init`, `schedule create` |
| `skills audit`, `skills lint`, `skills eval` | `skill audit`, `skill lint`, `skill eval` |
| `verify <agent-type>` | `verify agent <agent-type>` |
| `vault rm` | `vault delete` |
| `recap --tool gemini`, `memory import --source gemini` | Замены нет: чтение истории Gemini CLI удалено; у Antigravity своё чтение (`--tool antigravity`) |
| `bridge <url>`, `OMA_BRIDGE_URL` | Укажите URL прямо в MCP-клиенте |
| `serena check`, `serena setup` | `code check`, `code install` |
| `oma-dart-check` | `oma code check` |
| `search api <url>`, `search api:search`, `search rss <url>`, `search rss:google` | `search api fetch <url>`, `search api search`, `search rss fetch <url>`, `search rss google` |
| `slide new`, `slide viewer`, `image list-vendors`, `video list-providers` | `slide create`, `slide preview`, `image vendor list`, `video provider list` |
| `-r`, `--root` | `--project-root` |
| `--session` | `--session-id` |
| `--timeout-minutes <n>` | `--timeout <duration>` |
| `--max-age-days <n>` | `--expires-after <duration>` (`schedule create`) или `--max-age <duration>` (`memory gc`) |

То, что старые версии записали в планировщики, файлы MCP и Git-хуки, продолжает работать: `schedule:run`, `bridge`, `serena check`, `serena reap` и `serena daemon:gc` по-прежнему разрешаются.
