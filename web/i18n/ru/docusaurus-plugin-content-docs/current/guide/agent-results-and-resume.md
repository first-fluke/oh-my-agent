---
title: "Руководство: Результаты агентов и возобновление"
sidebar_label: Результаты и возобновление
description: Фиксируйте работу агентов с помощью проверяемых заявок, разберитесь с автоматическими повторными проверками, восстанавливайте изменённые доставленные файлы и возобновляйте незавершённые сессии.
---

# Результаты агентов и возобновление

OMA рассматривает результат работы агента как запись доказательств, а не просто как код завершения процесса. Запись запуска хранит идентификаторы задачи и сессии, хеши рабочего дерева, квитанции проверок, изменённые файлы, открытые пункты (`unresolved`), заметки (`notes`) и хеши доставленных файлов.

Используйте этот жизненный цикл напрямую для нативных агентов. Рабочие процессы и `oma agent spawn` создают такие же записи и оставляют завершающий шаг родительскому процессу. Определения терминов приведены в глоссарии: [Запись запуска и заявка](../getting-started/glossary.md#run-record-and-claim), [Повторная проверка](../getting-started/glossary.md#recheck) и [План](../getting-started/glossary.md#plan).

## Когда задача не принята {#when-a-task-is-not-accepted}

Сначала выполните `oma agent resume SESSION_ID --dry-run`. Команда ничего не запускает, ничего не меняет и выводит статус и причину для каждой задачи сессии. Они подскажут следующий шаг:

| Статус и причина | Что это означает | Следующий шаг |
| --- | --- | --- |
| `ready`, `due: "recheck"` | Проверка не запускалась, либо после неё изменился файл или зависимость | Выполните `oma agent resume SESSION_ID --no-agents`. OMA запустит проверки, и заявка останется в силе, если они пройдут |
| `ready`, `due: "agent"` | Работа не завершена: проверка падает, `unresolved` содержит открытый пункт или агент завершился с ошибкой | Исправьте сами или выполните `oma agent resume SESSION_ID`, чтобы запустить агента |
| `blocked`, `A current contract with retry_policy=safe is required ...` | Работа не завершена, и OMA не может запустить агента, так как действует политика `manual` (по умолчанию). Остаток причины указывает источник проблемы | Исправьте сами или начните новый запуск |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | Проверки проходят, но доставленный файл изменился, и ни одна более поздняя заявка не указывает его в текущем виде | [Восстановите файл или заявите его новое содержимое](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | Проверки проходят, но в заявке не хватает обязательного решения, поля или доставленного файла | Начните один новый запуск с исправленной заявкой |
| `blocked`, `A dependency is blocked, failed or still running` | Эта задача ждёт другую задачу | Сначала завершите ту задачу |
| `blocked`, `TASK has to be settled first, because ...` | Та задача изменила файл, доставленный этой задачей. Она не завершена, и OMA не может запустить для неё агента | [Сначала завершите ту задачу](#files-that-several-tasks-write). Восстанавливайте файл, только если никто не будет её продолжать |
| `blocked`, `Attempt limit reached` | Лимит попыток плана исчерпан, поэтому новый запуск невозможен | Исправьте сами |
| `running`, но никто над ней не работает | Нативный запуск не был завершён | Завершите его заявкой со статусом `partial` или `failed` |

**Чтобы исправить самостоятельно**, измените файлы и выполните `oma agent resume SESSION_ID --no-agents`. OMA заново запустит проверку, поскольку файл изменился, и прежняя заявка останется в силе, если проверка пройдёт. Для этого не нужны новая заявка, новый запуск и дополнительная попытка, и это работает также при `retry_policy: "manual"`.

**Начните новый запуск**, когда правкой файлов не помочь. Завершённый запуск сохраняет свою заявку. Новый запуск нужен, когда открытый пункт уже решён или был лишь замечанием (на этот раз поместите его в `notes`), когда не хватает обязательного решения или когда проверка упала из-за внешней причины, например отсутствия сети.

Возобновить можно только сессию с планом. Без плана причина указана в поле `unresolved` вывода `finish`.

## Жизненный цикл вкратце

| Шаг | Команда | Записывает | Сохранить |
| --- | --- | --- | --- |
| 1. Контракт | Редактировать `.agents/results/plan-SESSION_ID.json` | `acceptance_criteria` и `required_checks` задачи | ID сессии, ID задачи |
| 2. Начало | `oma agent begin AGENT TASK SESSION_ID --workspace .` | Запись запуска со статусом `running` | `runId`, `claimPath` |
| 3. Контекст (необязательно) | `oma agent context AGENT --difficulty Medium` | Ничего | Контекст промпта |
| 4. Проверка | `oma agent verify RUN_ID --required` | По одной квитанции на проверку (JSON в stdout, вывод проверок в stderr) | Код завершения |
| 5. Заявка | Записать JSON в `claimPath` | Файл заявки | Ничего |
| 6. Завершение | `oma agent finish RUN_ID CLAIM_PATH` | Заявку, затем отсутствующие или устаревшие проверки, запускаемые OMA, затем итоговый статус | `status` |
| 7. Восстановление | `oma agent resume SESSION_ID --dry-run`, `--no-agents` или без обоих | Ничего при `--dry-run`; иначе отчёт о прогрессе и принятые решения | Статус по задачам |

`oma agent spawn` выполняет шаги 2 и 6 за вас: родительский процесс начинает запуск и завершает его после выхода дочернего процесса, включая повторную проверку.

```mermaid
flowchart TD
  plan["Task contract in plan-SESSION_ID.json"] --> begin["oma agent begin, or spawn"]
  begin --> running(["running"])
  running -->|"oma agent verify"| running
  running --> claim["Claim written at claimPath"]
  claim --> finish["oma agent finish, or the spawning parent"]
  finish -->|"claim says partial, open points, missing decisions, invalid claim"| partial(["partial"])
  finish -->|"claim says blocked"| blocked(["blocked"])
  finish -->|"claim says failed, non-zero exit, failed check on current files, changed contract"| failed(["failed"])
  finish -->|"claim completed, all checks passed and nothing changed"| completed(["completed"])
  finish -->|"claim completed, check missing or files changed"| recheck["OMA runs missing or outdated checks"]
  recheck -->|"all pass"| completed
  recheck -->|"a check fails"| failed
```

Заявка может напрямую указать `partial`, `blocked` или `failed`. `finish` никогда не повышает статус заявки, а ненулевой код завершения делает любой запуск `failed`. С `--no-recheck` запуск вообще без квитанций завершается как `partial`. Запуск с квитанциями завершается как `failed`, если закреплённая проверка отсутствует, упала или старше изменения входных файлов. Изменение вне объявленных `inputs` оставляет статус `completed` с сообщением `Nobody has checked this`.

## Запуск нативного выполнения {#start-a-native-run}

Сначала опишите задачу, её `acceptance_criteria` и `required_checks` в `.agents/results/plan-SESSION_ID.json`:

```json
{
  "tasks": [
    {
      "id": "docs",
      "agent": "docs",
      "task": "Review README.md and write a short report",
      "workspace": ".",
      "inputs": ["README.md"],
      "acceptance_criteria": [
        { "id": "diff-clean", "description": "README.md has no whitespace errors" }
      ],
      "required_checks": [
        { "id": "whitespace", "criteria": ["diff-clean"], "command": ["git", "diff", "--check", "--", "README.md"], "cwd": "." }
      ],
      "retry_policy": "manual"
    }
  ]
}
```

Замените задачу, критерий и проверку на реальный контракт приёмки проекта. Необязательное поле `inputs` сужает хеширование до объявленных файлов или папок относительно корня проекта. Перечислите всё, что читают проверки, включая тесты, конфигурацию и файлы зависимостей. Если не уверены, опустите `inputs` — тогда учитывается всё дерево. Файлы, игнорируемые Git внутри объявленной папки (например `__pycache__`), не учитываются, если только Git не игнорирует в ней всё. Объявите игнорируемый файл или папку явно, если проверка зависит от них.

Из корня проекта начните запуск:

```bash
oma agent begin docs docs demo-1 --workspace .
```

Команда выводит JSON со сгенерированным UUID `runId` и `claimPath`:

```json
{
  "schemaVersion": 1,
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "sequence": 1,
  "taskId": "docs",
  "sessionId": "demo-1",
  "status": "running",
  "claimPath": "…/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json",
  …
}
```

`begin` создаёт запись запуска в `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` и сохраняет снимок контракта задачи. Если более ранний запуск уже работал над той же задачей, `begin` сообщает в stderr, что тот запуск оставил незавершённым.

## Загрузка контекста и выполнение задачи

Перед редактированием загрузите ссылки, выбранные по графу:

```bash
oma agent context docs --difficulty Medium
```

Уровень сложности должен быть `Simple`, `Medium` или `Complex`. Если графового контекста нет, исправьте определение задачи или используйте документированный нативный путь поиска в проекте; не подделывайте квитанцию.

Выполняйте задачу в рабочем каталоге, записанном командой `begin`. Не меняйте план сессии, пока запуск активен. Если критерии приёмки или обязательные проверки изменились, обновите план под новым ID сессии и начните новый запуск.

## Запись проверки

Выполните все проверки, закреплённые в контракте приёмки:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify` выводит в stdout только JSON: массив квитанций для `--required` и `--affected`, одну квитанцию для `-- <command>`. Вывод самих проверок идёт в stderr, поэтому `oma agent verify RUN_ID --required | jq` работает напрямую.

```json
[
  {
    "command": ["git", "diff", "--check", "--", "README.md"],
    "cwd": "…/proj",
    "checkId": "whitespace",
    "startedAt": "2026-12-26T18:38:39.054Z",
    "finishedAt": "2026-12-26T18:38:39.500Z",
    "exitCode": 0,
    "before": "ce140e65…",
    "after": "ce140e65…",
    "tree": {
      "before": "3a3f0841…",
      "after": "3a3f0841…"
    },
    "alone": true
  }
]
```

Также можно записать любую отдельную команду:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

Она засчитывается для критерия только если её команда и каталог совпадают с закреплённой проверкой. Другая команда, упавшая на текущих файлах, заставит OMA отклонить заявку, даже если все закреплённые проверки прошли.

Используйте `--affected PATH...` только когда граф содержит полный выбор тестов для этих путей. Проверки в рамках запуска выполняются последовательно. Ненулевой код завершения означает провал проверки. Если файл изменился во время или после проверки, OMA запускает проверку снова перед принятием заявки.

## Запись и завершение заявки

Для задач, принимающих архитектурное, API- или миграционное решение, от которого зависит дальнейшая работа, объявите `required_decisions` в задаче до её запуска:

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

Опустите это поле, если задача следует существующему решению. Список предлагаемых тем выводит `oma state decisions list --agent db-engineer --json`.

Запишите файл заявки:

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status` — одно из значений `completed`, `partial`, `blocked` или `failed`.
- `changedFiles` перечисляет все файлы, которые вы изменили, переместили или удалили. OMA фиксирует их хеши, чтобы позже знать, какой запуск отвечает за [файл, который изменяют несколько задач](#files-that-several-tasks-write).
- `unresolved` перечисляет то, чего задаче всё ещё не хватает, например невыполненный критерий или сомнение в собственной работе. Любая запись в `unresolved` блокирует заявку, поэтому при открытых вопросах заявляйте `partial`.
- `notes` перечисляет всё остальное, о чём стоит знать человеку, например старую ошибку на `main` или чужое изменение. Заметки ничего не блокируют; `finish`, `resume` и `spawn` выводят их.
- Если вы не смогли запустить обязательную проверку, например без доступа к сети, заявите `completed`, укажите это в `notes` и позвольте `finish` выполнить её. Если `finish` запускается в той же ограниченной песочнице, добавьте `--no-recheck`; затем `oma agent resume SESSION_ID --no-agents`, вызванный вне песочницы, выполнит проверку.
- `artifacts` перечисляет обычные файлы по пути от корня проекта. `finish` сохраняет копию каждого доставленного файла размером до 10 МБ рядом с записями запусков.
- Используйте `verificationSkipped` только для неисполняемого ревью; оно никогда не перекрывает проваленную проверку.

Включите содержательные решения в необязательный массив `decisions`:

```json
"decisions": [
  {
    "subject": "db.migration-strategy",
    "decision": "Use an expand-and-contract migration; retain the old column for one release.",
    "rationale": "Both deployed app versions must work during the rollout; rollback switches reads to the retained column.",
    "alternatives": ["Replace the column during a maintenance window"],
    "evidence": ["docs/account-migration.md"]
  }
]
```

Отсутствие обязательного решения оставляет результат в статусе `partial`, даже если проверки прошли. Решения из другой задачи или попытки не засчитываются.

Завершите нативный запуск после записи заявки:

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

Можно использовать `claimPath` из `begin` или другое имя файла, записанного во время запуска. `finish` отклоняет два вида файлов и оставляет запуск открытым:

- файл, записанный до начала запуска, и
- `claimPath` другого запуска.

`finish` сначала записывает заявку, затем запускает отсутствующие или устаревшие закреплённые проверки. Если лимит времени прервёт `finish`, заявка останется записанной и следующий `oma agent resume` продолжит с этого места. Пока OMA выполняет эти проверки, `oma agent status` показывает `running`. Если в той же папке работает другой запуск, `finish` оставляет изменения вне `inputs` следующему `resume`. Тогда запуск может завершиться как `completed`, а `resume` всё равно ответит `ready`.

`finish` выводит запись запуска с `checksRun` (числом проверок, которые OMA запустил сам) и `changed` (файлами, изменившимися после проверок заявки). Квитанция такой проверки содержит `"recheck": true`. Объект `recheck` в записи указывает, когда OMA принял заявку, что оставалось открытым и какие файлы изменились:

```json
{
  "runId": "42b5fa40-9d97-42f7-b63a-545de559b407",
  "status": "completed",
  "checks": [
    {
      "checkId": "whitespace",
      "exitCode": 0,
      "recheck": true,
      …
    }
  ],
  "notes": ["Could not run git diff in this sandbox"],
  "recheck": {
    "at": "2026-12-26T18:09:59.900Z",
    "because": "whitespace has not run",
    "changed": [],
    "after": "ce140e65…"
  },
  "checksRun": 1,
  "changed": []
}
```

`finish` завершается с кодом `0` только когда запуск заканчивается статусом `completed`.

`finish` отказывается завершать управляемый запуск, начатый через `oma agent spawn`; им владеет родительский процесс.

## Поведение при spawn и нативных запусках

`oma agent spawn` создаёт запуск, добавляет идентификатор запуска и инструкции по заявке в промпт дочернего агента, перехватывает его код завершения и выполняет отсутствующие или устаревшие закреплённые проверки после его выхода. Агент в режиме только для чтения завершает последнее сообщение строкой `OMA_RESULT_JSON: {...}`; родитель сохраняет её, а остальную часть записывает как отчёт в `.agents/results/`. Если запущенный агент завершается ошибкой, конец его вывода сохраняется в `RUN_ID.output.txt` рядом с записью запуска.

Читаемые отчёты в `.agents/results/` и заметки в `.agents/state/memories/` помогают следить за ходом работы. Запись запуска в `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` служит доказательством для повторного использования и возобновления. Для сессии Codex, запущенной вручную, см. [Права Codex](./codex-permissions.md), чтобы агенты могли писать в `.agents/`.

## Проверка и возобновление сессии

Сначала посмотрите, что сделает OMA, ничего не запуская:

```bash
oma agent resume demo-1 --dry-run
```

Каждая задача получает статус `reused`, `ready`, `running` или `blocked`. После выполнения действий `resume` также возвращает `completed` (принята только что) и `failed` (новый агент тоже не предоставил действительных доказательств). Для задачи `ready` поле `due` показывает, ждёт ли она `recheck` или `agent`:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "ready",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "A recheck is due, because src/app.js changed after whitespace ran",
      "due": "recheck",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

```mermaid
flowchart TD
  task["Plan task and its latest run"] --> live{"Latest run still running, with a live or unknown process?"}
  live -->|yes| running(["running"])
  live -->|no| parent{"A dependency blocked, failed or running?"}
  parent -->|yes| blocked(["blocked"])
  parent -->|no| work{"Agent has run, ended without an error and left no open point, contract unchanged?"}
  work -->|no| safe{"retry_policy safe, replayable prompt and agent, attempts left?"}
  work -->|yes| claim{"Claim valid, says completed, and has the required decisions?"}
  claim -->|no| covered{"Every check passed, and nothing changed that they cover?"}
  covered -->|"yes: WORKFLOW_EVIDENCE_FAILURE"| blocked
  covered -->|no| safe
  claim -->|yes| stale{"Pinned check missing, or a file or a dependency changed since it ran?"}
  stale -->|yes| recheck["ready (due: recheck)"]
  recheck -->|"resume runs checks: one fails"| safe
  recheck -->|"resume runs checks: all pass"| files{"Every delivered file as claimed, or named as it is now by a later accepted claim?"}
  stale -->|no| passed{"Did every check pass?"}
  passed -->|no| safe
  passed -->|yes| files
  files -->|no| unfinished{"Left like that by the last run of an unfinished task?"}
  unfinished -->|"no: WORKFLOW_EVIDENCE_FAILURE"| blocked
  unfinished -->|"yes, but a person has to settle that task"| blocked
  unfinished -->|"yes, and that task can go on"| waits(["ready (due: recheck): that task goes first"])
  files -->|yes| accepted(["completed after a recheck, otherwise reused"])
  safe -->|yes| ready(["ready (due: agent)"])
  safe -->|no| blocked
```

Ключевые правила работы `resume`:

- **Повторные проверки не требуют `retry_policy: "safe"` и не расходуют попытку.** Проверка, общая для нескольких задач, выполняется один раз для одного состояния файлов.
- **Что запускает повторную проверку:** закреплённая проверка не запускалась, изменился объявленный входной файл, изменился другой файл рабочего дерева или родительская задача получила новый результат агента. Родитель, прошедший собственную повторную проверку, считается актуальным. Файлы, записываемые самим OMA, не учитываются, как и файлы, которые проверки перезаписывают при каждом запуске (например отчёт).
- **Заключительный раунд проверок:** после завершения последнего агента OMA проводит ещё один раунд повторных проверок для задач с изменёнными файлами, а затем проверяет состояние ещё раз без запуска проверок. Статус `blocked` получает только задача, которая всё ещё падает, чьи файлы продолжают меняться или чей доставленный файл изменился без более поздней заявки, указывающей его.
- **Файлы, которые изменяют несколько задач:** доставленный файл, например changelog, не считается изменённым, если более поздняя принятая заявка указывает его в текущем виде. Если его оставила изменённым незавершённая задача, та задача идёт первой. См. [ниже](#files-that-several-tasks-write).
- **Автоматический повторный запуск агента** требует `retry_policy: "safe"`, воспроизводимого промпта и агента и оставшихся попыток. Политика по умолчанию — `manual`. Параметр `max_attempts` плана по умолчанию равен `3`, включая исходную попытку; `--max-attempts` может только снизить его, но не повысить.
- **Код завершения:** `resume` возвращает `0` только если приняты все задачи. `--dry-run` всегда возвращает `0`.

### Повторная проверка без запуска агентов (`--no-agents`)

Чтобы утром проверить, остаётся ли ночная работа в силе, выполните:

```bash
oma agent resume demo-1 --no-agents
```

`--no-agents` выполняет все необходимые повторные проверки и принимает решение по каждой задаче, даже если время сессии истекло, без запуска агентов:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "completed",
      "checksRun": 1,
      "changed": ["src/app.js"],
      "notes": ["src/app.js had an unrelated warning on main"],
      "reason": "Accepted after a recheck, because src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 1,
  "ok": true
}
```

Чтобы также запустить задачи `ready` (`due: "agent"`) в порядке зависимостей:

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

OMA записывает отчёт о прогрессе в `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/` и удерживает аренду сессии, чтобы два координатора не возобновляли одну сессию одновременно. `resume` начинает новую попытку и не восстанавливает прерванный диалог модели. Перед возобновлением завершите прерванный нативный запуск заявкой `partial` или `failed`.

### Пропуск автоматических повторных проверок (`--no-recheck`)

Повторные проверки выполняются с правами того, кто запускает `finish`, `resume` или `spawn`, над кодом, написанным агентом. Родитель `oma agent spawn` запускает их вне песочницы агента; когда нативный агент сам вызывает `finish`, они выполняются внутри его песочницы. Закрепляйте только проверки, безопасные для многократного запуска.

Передайте `--no-recheck` в `finish`, `resume` или `spawn`, если не хотите, чтобы OMA автоматически запускал проверки:

```bash
oma agent resume demo-1 --no-agents --no-recheck
```

При `--no-recheck` решение принимается только по объявленным `inputs`, а причина перечисляет файлы вне `inputs`, которые никто не проверял:

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "reused",
      "checksRun": 0,
      "changed": ["src/app.js"],
      "reason": "Acceptance evidence and declared inputs remain current. Nobody has checked this: src/app.js changed after whitespace ran",
      …
    }
  ],
  "checksRun": 0,
  "ok": true
}
```

## Восстановление изменённого доставленного файла {#restore-a-changed-delivered-file}

Если доставленный файл (`artifacts`) отличается от заявленного, OMA сначала запускает проверки, которые отсутствуют или старше изменения. Если одна из них падает, работа не завершена, и агенту или человеку нужно поработать снова. Если все проверки проходят, `resume` помечает задачу как `blocked` с кодом `WORKFLOW_EVIDENCE_FAILURE` и указывает файл и оба хеша SHA-256. Агент для такой задачи не запускается даже при `retry_policy: "safe"`, чтобы никто не перезаписал ручную правку. Пока проверка ещё требуется, `--dry-run` показывает `ready` (`due: "recheck"`), и причина также называет файл.

```json
{
  "sessionId": "demo-1",
  "tasks": [
    {
      "taskId": "docs",
      "status": "blocked",
      "reason": "WORKFLOW_EVIDENCE_FAILURE: the checks of run 492b44a0-… pass on the files as they are, but a delivered file is not what was claimed: .agents/results/report.md (SHA-256 at the claim 8bab9808…, now 25b8cd14…). …",
      …
    }
  ],
  "checksRun": 0,
  "ok": false
}
```

Сначала посмотрите изменения без записи на диск. Команда указана в причине:

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run` выводит JSON в stdout и diff в стиле Git в stderr:

```json
{
  "runId": "492b44a0-e5db-47e9-b9b3-47f673a333d0",
  "files": [
    {
      "name": ".agents/results/report.md",
      "claimed": "8bab9808…",
      "found": "25b8cd14…",
      "asClaimed": false
    }
  ]
}
```

Далее есть два выхода:

1. **Заявленное содержимое было верным:** восстановите файл побайтово из копии, сохранённой при `finish`:
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # Или восстановите только отдельные файлы:
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   OMA сохраняет копию заменённого файла и выводит её путь в `replaced`. После восстановления заявка снова действует (`reused`). Если текущее содержимое нужно другой принятой заявке, `restore` не трогает файл и завершается с кодом `1`, пока вы не укажете его явно. У OMA нет копии для файла больше 10 МБ, заявки из более старого релиза или после удаления командой `oma memory gc`; `restore` сообщает об этом и завершается с кодом `1`.
2. **Новое содержимое верно:** оставьте код продукта и план без изменений и заявите новый файл в новом запуске (`begin` / `spawn` с `verify --required`, указав файл в `artifacts`, либо в `changedFiles`, если он удалён). Этот запуск может перезаписать файл. Он завершится статусом `failed`, если изменит что-либо ещё, покрытое проверками, и `partial`, если его заявка пропустит этот файл. Он засчитывается как попытка, и OMA отклоняет ещё один такой запуск, пока заявка задачи снова не будет принята.

### Файлы, которые изменяют несколько задач {#files-that-several-tasks-write}

Часто изменение вносит более поздняя задача — например, три задачи подряд дописывают по строке в `CHANGELOG.md`. Доставленный файл не считается изменённым, если OMA принял более позднюю заявку, которая указывает его в текущем виде в `artifacts` или `changedFiles`. То же действует, если та задача переместила или удалила файл. Предыдущая задача остаётся принятой, а причина указывает запуск, отвечающий за файл:

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

Исчезнувшие строки сами по себе ничего не решают. Но проверьте их, если причина их упоминает: более поздняя задача могла перезаписать работу предыдущей, а проверка не всегда это заметит.

Если кто-то изменит файл после последней из этих заявок, все эти задачи станут `blocked`, и одно решение закроет их все. Каждая причина называет запуск с последней принятой версией. Восстановите ту версию или заявите новую в новом запуске любой из этих задач.

Последняя из этих задач также может быть незавершённой: её агент дописал строку в `CHANGELOG.md`, после чего запуск закончился со статусом `partial` или компьютер выключился. Никто не отвечает за текущее состояние файла, и сделать это может только следующая заявка той задачи. Поэтому `resume` пропускает её вперёд, даже раньше задач, на которых она основана, пока их проверки проходят. Они ждут со статусом `ready` (`due: "recheck"`), и их причина называет задачу, которая идёт первой.

Промпт нового агента перечисляет файлы, оставленные изменёнными прошлым запуском, и `oma agent begin` выводит то же в stderr. Новая заявка должна указать эти файлы, если только агент не вернёт заявленное содержимое. Если не сделано ни то ни другое, предыдущие задачи завершатся как `blocked`. Они также станут `blocked`, если OMA не может запустить агента для незавершённой задачи, например при политике `manual`. Тогда завершите ту задачу, и они снова вступят в силу.

Отчёт в `.agents/results/` принадлежит только своему запуску, поэтому изменение там всегда требует решения.

## Примеры восстановления

| Ситуация | Действие | Ожидаемый результат |
| --- | --- | --- |
| Обязательная проверка не запускалась или изменились входные файлы | Выполните `oma agent finish` или `oma agent resume SESSION_ID --no-agents`. | OMA запускает отсутствующие или устаревшие проверки. Если они проходят, заявка остаётся в силе без запуска агента. |
| Обязательная проверка упала | До `finish`: исправьте файлы и снова выполните `oma agent verify RUN_ID --required`. После `finish`: исправьте файлы и выполните `oma agent resume SESSION_ID --no-agents`. | OMA запускает проверку снова, потому что файл изменился. Заявка остаётся в силе при успехе, без новой заявки и нового запуска. |
| Доставленный файл изменился после заявки | Выполните команду `oma agent restore` из причины, сначала с `--dry-run`, или заявите новое содержимое в новом запуске. | Восстановление возвращает заявке статус `reused`; новый запуск заявляет новое содержимое. |
| Процесс завершился до записи заявки | Нативный запуск: завершите его заявкой `partial` или `failed`. Запуск через `spawn`: делать ничего не нужно, `resume` видит, что процесса нет. Затем выполните `oma agent resume SESSION_ID --dry-run`. | Задача `safe` получает `ready` (`due: "agent"`); задача `manual` получает `blocked`. |
| У зависимости появился новый результат агента | Выполните `oma agent resume SESSION_ID --no-agents` (или без `--no-agents`). | Зависимые задачи сначала проверяются повторно; агент запускается только при падении проверки. |
| Изменился контракт плана | Начните новую сессию и новый запуск после стабилизации плана. | Новый запуск фиксирует новый контракт; старые доказательства не переиспользуются. |
| Задаче требуется решение | Зафиксируйте её как `blocked` или укажите открытый пункт в `unresolved`. | Задача `manual` остаётся `blocked`. Для задачи `safe` команда `oma agent resume` запустит агента, поэтому примите решение заранее или используйте `--no-agents`. |

## Следующие шаги

- Сообщения об ошибках `begin`, `verify`, `finish`, `restore` и `resume`: [Устранение неполадок](./troubleshooting.md#find-your-error)
- Ошибки разбора, отсутствующие инструменты провайдеров, расписания и устаревшие данные оценок: [Устранение неполадок](./troubleshooting.md)
- Определение планов с контрактами задач: [Мультиагентные проекты](./multi-agent-project.md)
