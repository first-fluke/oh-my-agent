---
title: Структура проекта
description: "Ориентированная на читателя карта установки oh-my-agent: SSOT в .agents/, типовые ресурсы навыков, рабочие процессы, определения агентов в репозитории, состояние runtime, слои интеграции вендоров и структура исходного репозитория."
---

# Структура проекта

После установки oh-my-agent проект получает два основных дерева каталогов: `.agents/` (единый источник истины, включая хранилище координации `.agents/state/memories/`) и слои интеграции runtime (например, `.claude/`, `.cursor/`, `.codex/`).

---

## Типовое дерево каталогов {#representative-directory-tree}

Ниже подробно показаны общие ресурсы и типовые навыки предметных областей. Пропущенные навыки имеют ту же схему `SKILL.md` с необязательными `resources/`, `stack/` или каталогами, специфичными для навыка. Если создаваемый или необязательный файл отсутствует, считайте актуальное дерево `.agents/` авторитетным источником.

```text
your-project/
├── .agents/                          ← Single Source of Truth (SSOT)
│   ├── oma-config.yaml           ← Language, model_preset, providers, agent overrides
│   │
│   ├── skills/
│   │   ├── _shared/                  ← Resources used by ALL agents
│   │   │   ├── README.md
│   │   │   ├── core/
│   │   │   │   ├── execution-policy.md
│   │   │   │   ├── code-intelligence.md
│   │   │   │   ├── skill-routing.md
│   │   │   │   ├── context-loading.md
│   │   │   │   ├── clarification-protocol.md
│   │   │   │   ├── dispatch.md
│   │   │   │   ├── runtime-errors.md
│   │   │   │   ├── test-approach.md
│   │   │   │   ├── anti-ai-prose.md
│   │   │   │   ├── git-signals.md
│   │   │   │   └── api-contracts/
│   │   │   │       ├── README.md
│   │   │   │       └── template.md
│   │   │   ├── runtime/
│   │   │   │   ├── memory-protocol.md
│   │   │   │   ├── result-contract.md
│   │   │   │   └── event-spec.md
│   │   │   └── conditional/
│   │   │       ├── experiments.md
│   │   │       └── diagram-engine.md
│   │   │
│   │   ├── oma-frontend/
│   │   │   ├── SKILL.md
│   │   │   └── resources/              ← execution, stack, Angular, snippets, checks
│   │   │
│   │   ├── oma-backend/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, ORM, checklist, recovery
│   │   │   └── stack/                  ← chosen backend variant (python, node, or rust) or /stack-set output
│   │   │
│   │   ├── oma-mobile/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, tech stack index, checks
│   │   │   ├── variants/               ← platform references (Flutter, React Native, Swift, Kotlin): stack.yaml, tech-stack.md, snippets.md
│   │   │   └── stack/                  ← created by /stack-set from the detected project
│   │   │
│   │   ├── oma-db/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── document-templates.md
│   │   │       ├── anti-patterns.md
│   │   │       ├── vector-db.md
│   │   │       ├── migration-playbook.md
│   │   │       ├── query-tuning.md
│   │   │       ├── iso-controls.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-design/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── external-design-skills.md
│   │   │       ├── product-interface-review.md
│   │   │       ├── redesign-protocol.md
│   │   │       ├── design-md-spec.md
│   │   │       ├── design-tokens.md
│   │   │       ├── data-grid.md
│   │   │       ├── asset-strategy.md
│   │   │       ├── getdesign-fetcher.md
│   │   │       ├── stitch-integration.md
│   │   │       ├── checklist.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-pm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── examples.md
│   │   │       ├── iso-planning.md
│   │   │       ├── task-template.json
│   │   │       ├── tracker-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-qa/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── iso-quality.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       ├── test-smell-audit.md
│   │   │       └── test-smell-audit.py
│   │   │
│   │   ├── oma-debug/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── bug-report-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-tf-infra/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── multi-cloud-examples.md
│   │   │       ├── cost-optimization.md
│   │   │       ├── policy-testing-examples.md
│   │   │       ├── iso-42001-infra.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-dev-workflow/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── mise-basics.md
│   │   │       ├── validation-pipeline.md
│   │   │       ├── example-task-wiring.md
│   │   │       ├── release-coordination.md
│   │   │       ├── tooling-profiles.md
│   │   │       ├── affected-checks.py
│   │   │       └── troubleshooting.md
│   │   │
│   │   ├── oma-translation/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── translation-rubric.md
│   │   │       ├── anti-ai-patterns.md
│   │   │       ├── style-skills.md
│   │   │       └── lang/
│   │   │           ├── _template.md
│   │   │           ├── en.md
│   │   │           ├── ja.md
│   │   │           ├── ko.md
│   │   │           └── zh.md
│   │   │
│   │   ├── oma-orchestration/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/
│   │   │   │   └── subagent-prompt-template.md
│   │   │   └── config/
│   │   │       └── cli-config.yaml
│   │   │
│   │   ├── oma-brainstorm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       └── triz-lite.md
│   │   │
│   │   ├── oma-scm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── conventional-commits.md
│   │   │       ├── merge-risk.md
│   │   │       ├── merge-invariants.md
│   │   │       └── ...
│   │   │
│   │   └── work/                      ← One such folder for each workflow
│   │   ├── work/                      ← Workflow folder (`metadata.oma-kind: workflow`)
│   │   │   └── SKILL.md
│   │   ├── oma-mode/                  ← Persistent: autonomous mode with a judge
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   ├── ultrawork/                 ← Persistent: 5-phase quality workflow
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   └── plan/ / brainstorm/ / architecture/ / deepinit/ / review/ / ...
│   │
│   ├── workflows/                    ← Optional: user-created custom workflows (`*.md`)
│   │
│   ├── agents/                        ← Checked-in subagent definitions
│   │   ├── architecture-reviewer.md / backend-engineer.md
│   │   ├── db-engineer.md / debug-investigator.md / design-reviewer.md / docs-curator.md
│   │   ├── engineer.md / frontend-engineer.md / judge.md / mobile-engineer.md / pm-planner.md
│   │   ├── qa-reviewer.md / refactor-engineer.md
│   │   ├── research-explorer.md / tf-infra-engineer.md
│   │   └── variants/                  ← per-vendor generation settings (destination, model, tools)
│   │
│   ├── results/                       ← Plans, claims, reports, and generated artifacts
│   ├── state/                         ← Active workflow state files
│   │   ├── work-state-{sessionId}.json    ← (exists only while the workflow is active)
│   │   ├── ultrawork-state-{sessionId}.json
│   │   └── memories/                  ← Coordination memory store (canonical path)
│   │       ├── task-board-{sessionId}.md          ← Task assignments and status
│   │       ├── progress-{agentId}-{taskId}-{runId}-{sessionId}.md ← Run-scoped progress updates
│   │       ├── session-metrics.md         ← Session evidence and experiment results
│   │       ├── experiment-ledger-{sessionId}.md ← Experiment tracking (conditional)
│   │       ├── lessons-{sessionId}.md     ← Lessons from actual experiments (conditional)
│   │       ├── session-work-{sessionId}.md ← Work workflow session state
│   │       ├── session-ultrawork-{sessionId}.md ← Ultrawork workflow session state
│   │       ├── session-oma-mode-{sessionId}.md ← oma-mode session state
│   │       ├── session-cost-{sessionId}.md ← Per-session spawn cost telemetry
│   │       └── archive/
│   │           └── metrics-{date}.md      ← Archived session metrics
│   └── mcp.json                       ← MCP server configuration
│
├── .claude/                           ← IDE Integration Layer
│   ├── settings.json                  ← Hooks registration and permissions
│   ├── hooks/                         ← Only the variant's runtime-required files (see below)
│   │   └── oma-hook.sh                ← Generated wrapper: resolves oma binary, exec oma hook "$@"
│   ├── skills/                        ← Symlinks → .agents/skills/
│   │   ├── oma-frontend -> ../../.agents/skills/oma-frontend
│   │   ├── oma-backend -> ../../.agents/skills/oma-backend
│   │   └── ...
│   └── agents/                        ← Subagent definitions for Claude Code
│       ├── backend-engineer.md
│       ├── frontend-engineer.md
│       └── ...
│
└── .serena/                           ← Older projects only: the former coordination store, still read
```

---

## .agents/: источник истины {#agents-the-source-of-truth}

Это основной каталог. Здесь находится всё необходимое агентам. Для поведения агентов важен именно он; все остальные каталоги производны от него.

### oma-config.yaml {#oma-configcue-and-oma-configyaml}

**`oma-config.yaml`**: центральный файл конфигурации, содержащий:
- `language`: код языка ответов (en, ko, ja, zh, es, fr, de, pt, ru, nl, pl)
- `date_format`: строка формата временных меток (`ISO`, `US` или `EU`; по умолчанию `ISO`)
- `timezone`: идентификатор часового пояса IANA; если не указан, используется часовой пояс системы
- `model_preset`: ключ активного пресета моделей (`auto` по умолчанию или фиксированный встроенный пресет)
- `providers`: провайдеры возможностей для docs, web, code intelligence и семантической памяти
- `auto_update_cli`: фоновая проверка обновлений (по умолчанию `true`, отключение значением `false`)
- `telemetry`: согласие на телеметрию вендора (по умолчанию `false`)
- `mcp.devtools_browsers`: необязательный список браузеров; отсутствие значения сохраняет существующие записи
- `agents`: необязательные переопределения отдельных агентов (только объект `AgentSpec`)
- `models`: необязательные пользовательские slug моделей

Здесь перечислены самые распространённые ключи. Все поддерживаемые ключи, их типы и значения по умолчанию описаны в [справочнике по конфигурации](../guide/configuration-reference.md), а то, как объединяются файлы `oma-config.yaml` и локальные overlay-файлы, — в [семантике oma-config](../guide/oma-config-semantics.md).

### skills/

Здесь хранится экспертиза навыков. Здесь находятся каталоги навыков и ресурсы `_shared`; пресет `all` строится по этому актуальному дереву.

**`_shared/`**: ресурсы, используемые всеми агентами:
- `core/`: политика выполнения, правила code intelligence, маршрутизация, загрузка контекста, протокол уточнения, подход к тестированию и шаблоны API-контрактов
- `runtime/`: протокол памяти, спецификация событий и контракт результата
- `conditional/`: эксперименты и извлечённые уроки, движок диаграмм (загружается только при срабатывании)

**`oma-{skill}/`**: каталоги отдельных навыков. Каждый содержит:
- `SKILL.md`: слой 1, загружаемый при маршрутизации навыка. Идентичность, маршрутизация и основные правила.
- `resources/`: слой 2, загружаемый по требованию. Протоколы выполнения, примеры, чек-листы, playbook ошибок, технологические стеки, фрагменты и шаблоны.
- У некоторых навыков есть дополнительные подкаталоги: `stack/` (вариант backend, выбранный при установке, или справочники, созданные `/stack-set`), `variants/` (поставляемые справочники по стеку; навык, установленный без выбранного варианта, сохраняет свой каталог `variants/` и читает подходящий вариант) и скрипты или конфигурация, специфичные для навыка.

**`{workflow}/`**: Отдельная папка для каждого рабочего процесса OMA (`SKILL.md` с `disable-model-invocation: true` и `metadata.oma-kind: workflow`, плюс необязательная папка `resources/` для `oma-mode` и `ultrawork`). Поскольку `SKILL.md` это реальный файл, каждый хост, включая Codex и Antigravity, отображает рабочий процесс нативно без дубликатов. OMA не считает папки рабочих процессов навыками.

### workflows/ (необязательно, пользовательские рабочие процессы) {#workflows}

OMA поставляет встроенные рабочие процессы в `.agents/skills/{workflow}/SKILL.md`. Если вы храните пользовательские рабочие процессы проекта как отдельные Markdown-файлы в `.agents/workflows/{name}.md`, `oma link` по-прежнему связывает их с `.agents/skills/{name}/SKILL.md` и сохраняет при обновлениях и удалении.

Постоянные рабочие процессы: `oma-mode`, `work` и `ultrawork`.
К непостоянным рабочим процессам относятся `plan`, `brainstorm`, `architecture`, `deepinit`, `review`, `security`, `debug`, `design`, `scm`, `stack-set`, `convert`, `docs`, `explain`, `recap`, `schedule`, `unslop` и `video`.

### agents/

Файлы определений субагентов, используемые при запуске агентов через Agent tool (Claude Code) или CLI, а также настройки для каждого вендора в `variants/`. Каждый файл определяет:
- frontmatter: `name`, `description`, `skills` (какой навык загрузить)
- ссылку на протокол выполнения (контракт результата и run-scoped файл результата)
- сводку архитектуры
- пронумерованные предметные правила
- утверждение: «Never modify `.agents/` files»

### plan-\{sessionId\}.json

Создаётся рабочим процессом `/plan`. Содержит структурированную декомпозицию задач с назначениями агентов, приоритетами, зависимостями и критериями приёмки. Используется `/work`. Сопутствующий читаемый человеком трекер находится в `docs/plans/work/{NNN}-{name}.md` (жизненный цикл задаётся полем `Status`). Сохранённые предложения подходов и решения находятся в `docs/decisions/{NNN}-{name}.md`.

### state/

Файлы активного состояния рабочих процессов для постоянных рабочих процессов. Эти JSON-файлы существуют только во время работы постоянного рабочего процесса. Их удаление (или фраза «workflow done») отключает рабочий процесс.

Подкаталог `state/memories/` — каноническое хранилище памяти координации: состояние сессии оркестратора, доска задач, файлы прогресса и результатов агентов, метрики сессии и телеметрия стоимости. CLI разрешает этот путь первым (старые проекты используют резервный устаревший путь `.serena/memories/`). См. ниже раздел [.agents/state/memories/: состояние runtime](#agentsstatememories-runtime-state).

### results/

Файлы результатов агентов. Завершившие работу агенты создают их со статусом (completed/failed), сводкой, списком изменённых файлов и чек-листом критериев приёмки. Оркестратор читает их при сборе.

### mcp.json

Конфигурация MCP-серверов, включающая:
- определения серверов (`oma-code` и другие)
- настройки памяти: `memoryConfig.provider`, `memoryConfig.basePath`, `memoryConfig.tools` (имена инструментов read/write/edit)

---

## .claude/: интеграция с IDE {#claude-ide-integration}

Этот каталог связывает oh-my-agent с Claude Code и другими IDE.

### settings.json

Регистрирует хуки и разрешения для Claude Code. Теперь каждая запись хука события использует канонический ABI `oma hook run`:

```json
{
  "hooks": {
    "UserPromptSubmit": [
      {
        "hooks": [{
          "name": "oma-hook-UserPromptSubmit",
          "type": "command",
          "command": "\"$CLAUDE_PROJECT_DIR/.claude/hooks/oma-hook.sh\" --vendor 'claude' --event 'UserPromptSubmit'",
          "timeout": 15
        }]
      }
    ]
  }
}
```

Запись `statusLine` остаётся на прямом пути `bun` (быстрый путь отображения, не маршрутизируется через `oma hook run`).

### hooks/

Каталог `hooks/` вендора содержит **только файлы, которые что-либо выполняет или читает из этого каталога во время runtime**. Сама цепочка обработчиков (обнаружение ключевых слов, постоянный режим, внедрение навыков и т. д.) работает внутри процесса бинарного файла `oma` через `oma hook run`; файлы обработчиков `.ts` собираются в CLI во время сборки и НЕ материализуются в каталогах вендоров.

**`oma-hook.sh`**: создаваемый wrapper-скрипт, записываемый `oma link`/`oma install`/`oma update`. Через этот файл проходит каждое событие хука вендора. Порядок разрешения во время runtime: `$OMA_BIN` (явное переопределение) → `command -v oma` (PATH) → известные каталоги установки, например `$HOME/.bun/bin` и `$HOME/.local/share/mise/shims` (агенты, запущенные из GUI, получают минимальный PATH) → `exit 0` (fail-open, агент никогда не блокируется). В скрипт не записываются сведения, специфичные для машины, поэтому файл побитово одинаков для каждого разработчика и безопасен для коммита. Он передаёт `"$@"` без изменений, поэтому аргументы `--vendor`, `--event` и `--matcher` доходят до `oma hook run` неизменными.

**`hud.ts`**: рисует индикатор `[OMA]` в статусной строке с названием модели, использованием контекста (цвета: зелёный/жёлтый/красный) и состоянием активного рабочего процесса. Регистрируется непосредственно под `statusLine` (не проходит через `oma hook run`), чтобы сохранить задержку отрисовки быстрого пути.

**`filter-test-output.sh`**: Shell-фильтр, сокращающий шумный вывод запуска тестов. Встроенный обработчик test-filter переписывает распознанные Bash-команды тестов так, чтобы их вывод проходил через копию в `.agents/hooks/core/` проекта или глобальной установки (`~/.oma`), если в проекте её нет. Пакет npm opencode и мод Command Code используют свою встроенную копию.

#### Где на самом деле находится логика обработчиков {#where-the-handler-logic-actually-lives}

Исходники обработчиков — это SSOT в `.agents/hooks/core/`; они работают внутри процесса через `oma hook run`:

**`keyword-detector.ts`**: чистый обработчик (`run(input, ctx): HandlerResult | null`) для обнаружения ключевых слов. Логика:
1. Очищает ввод (удаляет блоки кода, строки в кавычках и вставленные блоки системного эха)
2. Сопоставляет очищенный ввод с триггерами `keywords`
3. Проверяет информационные паттерны в окне из 60 символов вокруг каждого совпадения и то, вызывает ли фраза рабочий процесс (`workflow-call.ts`)
4. Возвращает результат `context`, внедряющий `[OMA WORKFLOW: ...]`


**`persistent-mode.ts`**: чистый обработчик (`run()`), который проверяет активные файлы состояния в `.agents/state/` и поддерживает выполнение постоянного рабочего процесса. Вызывается внутри процесса через `oma hook run` для событий `Stop`.

**`scm-guard.ts`**: Чистый обработчик (`run()`) на `PreToolUse` (инструменты Bash/shell), который отклоняет `git add`, `git stage` и `git commit -a`, если они добавят в индекс файл с вероятными секретами. Применяет `scm.forbidden_patterns` за вычетом `scm.allowed_exceptions` из `.agents/oma-config.yaml` (встроенные значения по умолчанию при их отсутствии); `*.env.schema` (Varlock) всегда разрешён. Выполняется перед `test-filter` в цепочке для claude, codex, cursor, grok, kimi, kiro и qwen, а также в мосте opencode (`tool.execute.before` выбрасывает ошибку для блокировки) и мосте pi (`tool_call` возвращает `{ block: true, reason }`); команда с префиксом `OMA_SCM_ALLOW_SECRETS=1` обходит защиту после явного одобрения пользователя. Широкое добавление (`git add -A`, `git add .`, `git add <folder>`) не блокируется само по себе за широту, потому что это правило зависит от согласия пользователя, которое хук не видит. Защита спрашивает Git, какие новые или изменённые файлы попадут в индекс, и блокирует только при совпадении. Поиск, `echo` или сообщение коммита, которые лишь цитируют такую команду, не затрагиваются. Тот же обработчик отклоняет `git commit`, пока в сессии ещё работает субагент, потому что pre-commit-хук, делающий stash неиндексированных изменений, может сбросить правки, которые субагент сейчас записывает. Активные субагенты приходят из хуков `SubagentStart` / `SubagentStop` хоста (Claude Code, Codex, Copilot) и записываются по одному файлу в `.agents/state/open-subagents/`; запуск без остановки истекает через два часа, а два вида агентов игнорируются: встроенные только для чтения `Explore` и `Plan`, а в Claude Code субагент сессии, чьё определение убирает `Write`, `Edit`, `NotebookEdit` и `Agent` (ревьюеры). Коммит с префиксом `OMA_SCM_ALLOW_BUSY=1` обходит проверку после подтверждения пользователя, что агенты не редактируют дерево.

**`code-intelligence-guard.ts`**: Чистый обработчик (`run()`) на `PreToolUse`, механически обеспечивающий правило «Code Search». Пока `providers.code_intelligence` разрешается в `oma-code`, `gortex` или `serena`, а `providers.code_intelligence_guard` не равен `off`, он отклоняет нативные инструменты поиска (`Grep`, `Glob` в Claude Code) и команды оболочки, которые только ищут по проекту (`rg`, `ag`, `ack`, `fd`, `grep -r`, `find -name`/`-path`, `git grep`), указывая в причине отказа инструмент провайдера (для `oma-code`: `code_search`, `code_files` или `code_symbols`). Когда команда выполняет и другую работу, например `npm test && grep -rn total src`, отказ привёл бы к потере этой работы. Поэтому команда выполняется, а агент получает короткую подсказку с именем инструмента для следующего поиска. Чтение файла считается другой работой; `cd`, `echo` или `| head` нет. Защита разбирает всю командную строку вместе с циклами, группами, `$(…)` и `bash -c '…'`. Нерекурсивный `grep` (фильтры конвейера, отдельные файлы), `rg` как фильтр конвейера, поиск только в явно названных файлах, поиск с выводом в другую программу или файл (`| xargs sed -i`, `> list.txt`), `find` без предиката имени и чтение файлов никогда не затрагиваются. Регистрируется сразу после `scm-guard` для claude, codex, cursor, grok, kimi, kiro и qwen; установщик объединяет матчеры цепочки, поэтому запись `PreToolUse` для Claude становится `Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell`.

**`role-guard.ts`**: чистый обработчик (`run()`) события `PreToolUse`, который удерживает субагента в пределах его роли на хостах, называющих роль в событии (Claude Code и Codex). Он запрещает `qa-reviewer`, `design-reviewer`, `judge` и `research-explorer` менять проект, а любой роли, которую определяет установка, — менять `.agents/`. `.agents/results/`, `.agents/state/`, папка заметок из `.agents/mcp.json` и файлы вне проекта остаются доступными. Там, где `.agents/` — исходный код, а не результат установки (в `_version.json` нет `mode`), его можно менять. Обработчик читает пути инструментов правки и `apply_patch`; файл, который пишет shell-команда, он не видит. `role_guard.enabled: false` отключает его.

**`triggers.json`**: сопоставление ключевых слов с рабочими процессами, статически встроенное в бинарный файл `oma` во время сборки (источник: `.agents/hooks/core/triggers.json`). Определяет:
- `workflows`: соответствие имени процесса объекту `{ persistent: boolean, keywords: { language: [...] } }`. `keywords` — имена, которые запускают рабочий процесс.
- `informationalPatterns`: фразы, указывающие на вопрос (исключаются из автоматического обнаружения)

Разделы языков в `keywords` и `informationalPatterns` следуют такому соглашению:
- `*`: универсальный/английский.
- `en`: функционально эквивалентен `*`.
- `ko`/`ja`/`zh`/и т. д.: языкоспецифичные формулировки.

Все разделы загружаются всегда; настройка `language` в `.agents/oma-config.yaml` управляет только языком ответов. Границы слов зависят от самого ключевого слова: ASCII-ключевые слова совпадают только как целые слова, а ключевые слова с не-ASCII текстом совпадают как подстроки.

#### Отладка цепочки обработчиков изолированно {#debugging-a-handler-chain-in-isolation}

Любую цепочку обработчиков можно запустить на настоящем payload, не запуская живую сессию агента:

```bash
# Inspect what keyword-detector injects for a given prompt
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a pre_tool block (Bash tool)
echo '{"tool_name":"Bash","tool_input":{"command":"rm -rf /"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event Stop
```

`oma hook run` всегда завершается с кодом 0 (fail-open). Пустой stdout означает, что цепочка ничего не сделала для этого события. Когда обработчик срабатывает, в stdout записывается JSON диалекта вендора (или обычный текст для prompt Kiro).

#### Обновление установок старше oma 8.43.0 {#migration-from-pre-019-installs}

Установки старше oma 8.43.0 со старыми записями `bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"` автоматически мигрируют при следующем запуске `oma install`, `oma update` или `oma link`. Установщик заменяет группы по маркерам: заменяются только группы хуков, управляемые OMA (определяемые по шаблонам `name`/`command`); добавленные вами группы сохраняются в исходном порядке. Путь `statusLine`/hud не меняется. Встроенный bridge pi не затрагивается. Реализацию маршрутизатора см. в `apps/cli/commands/hook/command.ts`, а логику материализации для вендоров — в `apps/cli/platform/hooks-composer/`.

### skills/

Символические ссылки на каждый навык и доступный рабочий процесс в `.agents/skills/`. Claude Code читает только эту папку; `.agents/` остаётся единым источником истины. Большинство других инструментов сами читают `.agents/skills/` и не нуждаются в такой папке.

### agents/

Определения субагентов в формате инструмента Agent для Claude Code, созданные из `.agents/agents/`. Они ссылаются на файлы навыков.

---

## .agents/state/memories/: состояние runtime {#agentsstatememories-runtime-state}

Здесь агенты записывают прогресс во время сессий оркестрации. Это каноническое хранилище памяти координации: CLI разрешает его первым и использует устаревший путь `.serena/memories/` для проектов, созданных до переноса. Файлы сессии и доски задач содержат ID сессии; файлы прогресса и результатов — ID агента, задачи, запуска и сессии.

| Файл | Владелец | Назначение |
|------|-------|---------|
| `task-board-{sessionId}.md` | Orchestrator | Назначения задач: агент, задача, приоритет, статус, зависимости |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | Этот запуск | Запись, когда что-то изменилось: готовая часть, препятствие, другой подход |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | Этот запуск | Итог: статус завершения, сводка, изменённые файлы, критерии приёмки |
| `session-metrics.md` | Orchestrator | Существенные коррекции и доказательства экспериментов |
| `experiment-ledger-{sessionId}.md` | Orchestrator/QA | Строки доказательств для фактических экспериментов |
| `lessons-{sessionId}.md` | Orchestrator | Уроки, подтверждённые доказательствами экспериментов (условно) |
| `session-work-{sessionId}.md` | Work workflow | Состояние рабочей сессии |
| `session-ultrawork-{sessionId}.md` | Ultrawork workflow | Отслеживание фаз Ultrawork |
| `session-oma-mode-{sessionId}.md` | oma-mode workflow | Критерии, записи итераций и результаты judge для одного запуска |
| `session-cost-{sessionId}.md` | System | Телеметрия стоимости каждого запуска |
| `archive/metrics-{date}.md` | System | Архивные метрики сессий (хранятся 30 дней) |

Пути файлов памяти и имена инструментов настраиваются в `.agents/mcp.json` через `memoryConfig`.

---

## Структура исходного репозитория oh-my-agent {#oh-my-agent-source-repository-structure}

Если вы разрабатываете сам oh-my-agent, а не только используете его, репозиторий является монорепозиторием:

```text
oh-my-agent/
├── .agents/              ← EDITABLE in source repo (this IS the source)
├── apps/cli/             ← CLI tool source (TypeScript, run with bun)
│   ├── cli.ts / bin/     ← CLI entry points
│   ├── commands/         ← User-facing command families
│   ├── platform/         ← Agent, vendor, skill, hook, and emit adapters
│   ├── state/ / io/      ← Run receipts, sessions, runtime dispatch
│   ├── vendors/ / utils/ / types/ / dashboard/
│   └── package.json
├── cli/                  ← Public installer URLs
│   ├── install.sh        ← Bootstrap installer (macOS, Linux)
│   └── install.ps1       ← Bootstrap installer (Windows)
├── apps/web/             ← Documentation site (Docusaurus)
│   ├── docs/             ← English documentation pages (base locale)
│   └── i18n/             ← Translated documentation pages
├── apps/update-action/   ← GitHub Action for automated skill updates
├── packages/hook-core/   ← Hook adapters and handler loading
├── packages/config/      ← Domain presets
├── packages/providers/   ← Provider selector choices
├── packages/vendors/     ← OpenCode family metadata
├── action/action.yml     ← Public GitHub Action entry point
├── benchmarks/           ← Benchmark harness and results
├── integrations/         ← dsh, grok-bot, and orca integrations
├── docs/                 ← Translated READMEs and specifications
├── plugin.json / skills/ / mcp.json / com.firstfluke.oma/
│                         ← Agent Plugins package generated from .agents/ by `oma emit` (do not edit)
├── generated/            ← `oma emit` output: agent-skills/, agents-md/ (do not edit)
├── .claude-plugin/       ← Claude Code plugin marketplace generated by `oma emit`
├── .claude/              ← IDE integration
├── AGENTS.md / CLAUDE.md ← Project instructions for agents
└── package.json          ← Root workspace config
```

В исходном репозитории изменения `.agents/` разрешены (это исключение SSOT для самого исходного репозитория). Правила `.agents/` о запрете изменения этого каталога относятся к проектам-потребителям, а не к репозиторию oh-my-agent.

Команды разработки (запускаются из корня репозитория):
- `bun run test`: тесты CLI (vitest)
- `bun run lint`: lint рабочих пространств CLI и web
- `bun run build`: сборка CLI
- `bun run typecheck`: проверка типов CLI и web
- Коммиты должны соответствовать формату conventional commit (проверяется commitlint)

---

## См. также {#see-also}

- [Рабочие процессы](./workflows.md): назначение каждого рабочего процесса в `.agents/skills/`
- [Параллельное выполнение](./parallel-execution.md): как создаются run-scoped файлы памяти
- [Глобальная установка](../guide/global-install.md): проектный и глобальный режимы
- [Справочник по конфигурации](../guide/configuration-reference.md)
- [Семантика oma-config](../guide/oma-config-semantics.md)
- [Устранение неполадок](../guide/troubleshooting.md)
- [Глоссарий](../getting-started/glossary.md)
