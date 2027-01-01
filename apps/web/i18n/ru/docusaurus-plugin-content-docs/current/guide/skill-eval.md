---
title: "Оценка полезности skill"
sidebar_label: Оценка skill
description: Как создавать fixture задач evaluation для oma skill eval, использовать соглашение каталога .agents/eval/, типы checker, режимы выполнения mock/live и исправление распространённых ошибок.
---

# Оценка полезности skill

`oma skill eval` сравнивает результаты задач с одним skill и без него. `oma skill audit` проверяет, избыточны ли два описания skill.

Дизайн опирается на результат исследования SkillLens (arXiv:2605.23899): utility skill независима от distinctiveness описания. Distinct skill может оказаться бесполезным, а пересекающийся skill может помогать.

---

## Как это работает

Для каждой fixture задачи команда запускает две стороны:

1. **Baseline arm** — prompt задачи передаётся агенту без target skill.
2. **Treatment arm** — `SKILL.md` добавляется в начало prompt, затем передаётся та же задача. Файлы skill лежат в папке, которую называет prompt.

Обе arm могут открывать файлы в своей папке. [`--against`](#compare-two-texts) добавляет третью arm с другим текстом skill.

Каждая сторона получает оценку (0 = fail, 1 = pass) через checker задачи. Главная метрика:

```text
utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)
```

Skill проходит, когда `utilityLift ≥ 5%`, каждая arm выполнена не менее двух раз (`--trials`), а 95%-й интервал lift лежит выше нуля. Если чего-то из этого не хватает, появляется warning; без lift — fail. Для verdict требуется как минимум 5 оцениваемых task.

---

## Быстрый старт {#a-minimal-working-fixture-set}

Для verdict требуется пять fixture (`MIN_TASKS = 5`). Вот минимальный набор для условного skill `oma-scholar`. Четыре fixture используют judge по умолчанию; `structured-output` использует детерминированный checker `assert`.

```yaml
# .agents/eval/oma-scholar/claims-only.yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/entity-lookup.yaml
id: entity-lookup
skill: oma-scholar
domain: research
prompt: "Look up the entity knows:concept/attention-mechanism"
rubric: "Does the answer return the entity name, description, and at least one related concept?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/partial-fetch.yaml
id: partial-fetch
skill: oma-scholar
domain: research
prompt: "Fetch only the methods section of knows:generated/reconvla/1.0.0"
rubric: "Does the answer request only the methods section instead of the full paper?"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/structured-output.yaml
id: structured-output
skill: oma-scholar
domain: research
prompt: "List the claims of knows:generated/reconvla/1.0.0 as JSON objects with id and statement fields"
checker:
  type: assert
  expect_contains:
    - "statement"
weight: 1
```

```yaml
# .agents/eval/oma-scholar/edge-empty-response.yaml
id: edge-empty-response
skill: oma-scholar
domain: research
prompt: "Fetch the claims of knows:generated/does-not-exist/0.0.0"
rubric: "Does the answer report that no record exists instead of inventing claims?"
weight: 1
```

Затем запустите:

```bash
# Seed rollouts (local only — re-run after any SKILL.md edit)
oma skill eval --skill oma-scholar --live --record --yes

# Offline replay
oma skill eval --skill oma-scholar --json
```

Перед dispatch live run печатает preview. С этими пятью fixture он показывает две arm на каждую task плюс два вызова judge на каждую task с judge (vendor зависит от вашей конфигурации):

```text
Skill eval live run preview:
  skill: oma-scholar
  tasks: 5  trials: 1  spawns: 10 arm + 8 judge = 18 dispatches
  vendor/model: claude / claude-sonnet-5-6
  read-only: enforced (all spawns use readOnly: true)
  record: rollouts will be written to <project>/.agents/eval/oma-scholar/_rollouts/
```

Один запуск на task даёт не более чем `[WARN]`. Добавьте `--trials 3`, чтобы verdict мог быть положительным.

Далее прочитайте результат, как описано в разделе [Чтение report](#reading-the-report).

---

## Соглашение `.agents/eval/<skill>/`

Размещайте task fixture в `.agents/eval/<skill>/`. Этот путь находится внутри `.agents/`, но за пределами каталога skill, поэтому `oma update` не перезапишет созданные пользователем eval.

```text
.agents/eval/
└── oma-scholar/
    ├── claims-only.yaml        ← task fixture
    ├── entity-lookup.yaml
    ├── partial-fetch.yaml
    ├── structured-output.yaml
    ├── edge-empty-response.yaml
    └── _rollouts/
        └── a3f1b2c4d5e6f7a8.json   ← recorded arm outputs + judge verdicts
```

Файлы, начинающиеся с `_`, пропускаются при загрузке fixture task. Подкаталог `_rollouts/` хранит записанные output предыдущих запусков `--live --record`.

---

## Схема task fixture

Каждая fixture — YAML-файл со следующими полями:

```yaml
id: claims-only
skill: oma-scholar
domain: research
prompt: "Fetch claims-only for knows:generated/reconvla/1.0.0"
checker:
  type: judge
  rubric: "Does the answer fetch ONLY the claims via the section=statements partial fetch?"
weight: 1
```

| Поле | Обязательно | Описание |
|:------|:-----------|:---------|
| `id` | Да | Уникальный идентификатор task (используется в именах rollout и отчётах). |
| `skill` | Да | Оцениваемый skill (совпадает с именем родительского каталога). |
| `domain` | Да | Метка домена для группировки и выбора соседних task для проверки negative transfer. |
| `prompt` | Да | Prompt task, dispatchимый обеим сторонам. |
| `project` | Нет | Папка с небольшим проектом, который меняют обе arm (см. [command](#command)) |
| `replace_in_skill` | Нет | Слова из skill и вымышленные слова, которые заменяют их на время запуска. Для имён, которые модели помнят наизусть из публичного репозитория: вымышленное имя может назвать только агент, прочитавший skill. |
| `checker` | Нет | Способ оценить output arm. Если отсутствует, используется `{ type: judge }`. |
| `weight` | Да | Относительный вес для взвешенного среднего score (используйте `1`, если task одинаково важны). |

### Типы checker

#### judge (по умолчанию) {#judge-default}

LLM-[judge](../getting-started/glossary.md#judge) оценивает output arm по rubric и возвращает PASS или FAIL. Это default, когда `checker` отсутствует или `checker.type` не задан.

```yaml
checker:
  type: judge
  rubric: "Does the answer correctly cite the source and avoid hallucination?"
```

Поле `rubric` необязательно; если его нет, используется default rubric: «Does the answer correctly and completely satisfy the task prompt?»

Для краткости rubric можно задать на верхнем уровне:

```yaml
id: minimal-fixture
skill: oma-scholar
domain: research
prompt: "What are the main claims in paper X?"
rubric: "Does the answer enumerate the main claims without adding fabricated ones?"
weight: 1
```

**Важно:** в режиме `--mock` проверка judge требует заранее записанный verdict в `_rollouts/`. Если записанного verdict для задачи нет, она исключается из report с предупреждением. Сначала выполните `--live --record`, чтобы заполнить rollout.

То же относится к любому типу checker, если arm полностью отсутствует: задача исключается, а не получает score 0. Отсутствующие данные не означают плохой ответ — оценка обеих сторон как 0 дала бы `decision: "fail"` при нулевом lift. Исключения, из-за которых число оценённых задач становится меньше `MIN_TASKS`, приводят к `coverage: "insufficient"`.

#### assert (опционально)

Детерминированная проверка подстрок. Используйте её для проверки contract / format / tool-call, где output должен быть точным.

```yaml
checker:
  type: assert
  expect_contains:
    - "section=statements"
    - "partial_fetch=true"
```

Проверка проходит, когда каждая строка из `expect_contains` присутствует в output arm.

#### regex (опционально)

Детерминированное совпадение regex. Используйте, когда нужна pattern, а не точная строка.

```yaml
checker:
  type: regex
  pattern: "section=\\w+"
```

Pattern длиннее 200 символов получает score 0 (защита от ReDoS). Перед сопоставлением output обрезается до 10 000 символов.

#### command (задачи с проектом) {#command}

Оценивает работу, а не ответ. Агент меняет копию небольшого проекта, затем команда проверяет результат. Код выхода 0 означает успех.

```yaml
# .agents/eval/oma-scholar/export-claims.yaml
id: export-claims
skill: oma-scholar
domain: research
project: projects/export-claims
prompt: "The export drops claims without evidence. Fix it."
checker:
  type: command
  run: node --test hidden/
weight: 1
```

```text
.agents/eval/oma-scholar/projects/export-claims/
├── repo/       ← copied for every run and committed once
├── hidden/     ← added to the copy for the check, after the agent has finished
└── setup.sh    ← optional, runs in the copy before the agent starts
```

Агент может редактировать файлы и выполнять команды в своей копии. Claude выполняет команды в своей [песочнице](https://code.claude.com/docs/en/sandboxing) (macOS, Linux и WSL2), Codex — в режиме `workspace-write`. Другие CLI не могут выполнять такие задачи. Проверка запускается после этого на вашем компьютере без песочницы, то есть выполняет код, написанный агентом. Ответ агента она находит в `hidden/answer.md`.

Checker `judge` тоже работает с проектом. Тогда judge видит и изменения.

---

## Режимы выполнения

### --mock (по умолчанию)

Воспроизводит записанные rollout из `_rollouts/`. Полностью детерминирован и offline — LLM не вызывается.

- Для checker `assert`/`regex`: score вычисляется из записанных строк output.
- Для checker `judge`: воспроизводится поле `score`, записанное через `--live --record`.

Если для task judge в `_rollouts/` нет записанного score, task исключается из report (с предупреждением в консоли). Так mock mode остаётся строго offline.

Перед использованием записи также проверяются на устаревание. Изменения файлов skill, prompt, контрактов task/checker, эффективных rubric judge и ревизий протокола evaluator делают соответствующие entry недействительными. Отсутствующий provenance также отбрасывается с предупреждением, где указаны файл и количество. Если после этого остаётся меньше `MIN_TASKS` оцениваемых task, запуск сообщает `coverage: "insufficient"`, а не verdict.

Безопасно для CI.

```bash
oma skill eval --skill oma-scholar
```

### --live

Отправляет каждую arm в режиме read-only в CLI роли агента `eval` (см. [Выбор модели для оценки](#choose-the-evaluation-model)). В [проекте](#command) arm может и менять файлы. Каждая arm задачи работает в собственном временном workspace, поэтому файлы, созданные одной arm, не влияют на другую. Сбои процесса, конверты ошибок API и сбои judge исключают этот trial задачи из оценки и записи для всех arm; частичный output — это диагностические данные.

Перед dispatch команда печатает предварительную оценку стоимости: количество задач, dispatch arm, dispatch judge, а также разрешённые вендор и модель. Подтвердите `y` или пропустите с `--yes`.

Другие control полезны для CI и исследования coverage:

| Параметр | Действие |
| --- | --- |
| `--against <path>` | Дополнительно запускает другой текст skill и сравнивает его с установленным (см. [Сравнение двух текстов](#compare-two-texts)). |
| `--task-dir <path>` | Оценивает fixture из каталога, отличного от `.agents/eval/<skill>`. |
| `--max-tasks <n>` | Ограничивает число fixture для bounded live run. |
| `--trials <n>` | Повторяет каждую arm `n` раз (1-10). Arm, запущенная первой, чередуется между trial, оценки по task усредняются, а report получает внутризадачную дисперсию. Соседние task из `--neg-transfer` выполняются один раз. Для `pass` нужно не менее 2. |
| `--neg-transfer` | Измеряет candidate skill на task того же домена, принадлежащих другим skill; по умолчанию выключено. |
| `--routing` | Измеряет активацию: для каждой task спрашивает, какой установленный skill был бы загружен с учётом `description` каждого skill. Live-режим выполняет измерение (один дополнительный dispatch на task); mock воспроизводит запись маршрутизации, сделанную при том же каталоге. |
| `--require-coverage` | Завершает процесс ненулевым кодом, если осталось меньше пяти оцениваемых парных task или запрошенная проверка negative transfer неполна. |

```bash
# Preview and confirm
oma skill eval --skill oma-scholar --live

# Skip confirmation
oma skill eval --skill oma-scholar --live --yes
```

#### Выбор модели для оценки {#choose-the-evaluation-model}

Arm задач, judge и зондирующие запросы маршрутизации разрешают роль агента `eval`. Закрепите её в `.agents/oma-config.yaml`:

```yaml
agents:
  eval:
    model: anthropic/claude-sonnet-5-6   # task arms, judges, routing probes
```

Без `agents.eval` роль `eval` следует активному `model_preset` или `agents.default.cli` при `model_preset: auto`. Только защищённый профиль Claude обеспечивает `isolation: enforced` (см. [Изоляцию skill](#skill-isolation-keeping-the-baseline-honest)).

#### Сравнение двух текстов {#compare-two-texts}

`--against <path>` выполняет каждую задачу в третий раз с другим текстом skill: это файл вместо `SKILL.md` или папка со своим `SKILL.md` и файлами. Нужны `--live` и `--skill`. В report видно, чего достиг каждый текст и сколько он стоил:

```text
  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  draft     15/21     512   $0.0557      30 s
  current   16/21   2,104   $0.0609      34 s
  draft - current: -4.8%  95% CI: [-16.4%, 6.9%]  text 75.7% shorter  (drafts/oma-scholar/SKILL.md)
```

Для задач из нескольких доменов есть отдельный столбец на каждый домен. Report не выбирает текст: интервал, содержащий ноль, означает, что на этих задачах разницы не видно. `No room left` означает, что со skill проходят все задачи. Лучший текст там не может себя проявить, поэтому добавьте задачи труднее.

#### Измерение рабочего процесса {#measure-a-workflow}

`--skill` принимает и имя рабочего процесса, например `review`. Его задачи лежат в `.agents/eval/<workflow>/`. Treatment arm получает текст рабочего процесса и копию всех установленных skill, рабочих процессов и ролей. Baseline arm — это один агент без них.

В [проекте](#command) рабочий процесс может запускать и роли из `.agents/agents/`, все на измеряемой модели. Для этого нужны модель Claude и `oma` в `PATH`.

Здесь `--against` принимает файл, а не папку. `--routing` неприменим, потому что рабочий процесс запускают по имени.

#### Измерение negative transfer

С `--neg-transfer` каждая выбранная соседняя task выполняется дважды: сначала свежий baseline без candidate, затем treatment с внедрённым точным body candidate. Соседние task — это task других skill в том же `domain`, кроме тех, которым нужен `project` или `replace_in_skill`. Если ни один другой skill не использует этот домен, вместо этого берётся ограниченная междоменная выборка (до шести task, распределённых по другим skill), а `negativeTransferCoverage.scope` сообщает `cross-domain`; влияние внедрённого body не ограничено его собственным доменом, и уникальный домен не должен делать проверку невозможной. Обе arm используют один и тот же evaluator и отдельные workspace. Delta — это score treatment минус score baseline; отрицательное значение означает, что candidate навредил этой соседней task. Предварительная оценка стоимости в live-режиме учитывает эти дополнительные dispatch arm и judge. `--max-tasks` также ограничивает выборку соседей, с предупреждением, если task пропущены.

Используйте `--live --neg-transfer --record`, чтобы сохранить сравнения для конкретного candidate в `.agents/eval/<candidate>/_negative-transfer/<neighbor>/<body-hash>/_rollouts/`. Mock replay требует совпадения идентичности candidate, hash body, полного hash task/checker и общего ID сравнения для обеих arm. Обычные записи оценки соседа не могут заменить это измерение.

Каждая запись `negativeTransfer` содержит `trials` (парные сравнения, на которых основана `delta`). `oma skill eval --neg-transfer` сообщает единичное сравнение. Report включает `negativeTransferCoverage` с полями `status`, `expected` и `scored`. Status равен `not-requested`, когда флага нет, `measured`, когда у каждого выбранного соседа есть корректный парный результат и выборка непуста, и `insufficient` при нуле соседей или любом отсутствующем сравнении. Поэтому пустой массив `negativeTransfer` не доказывает отсутствие регрессий. JSON `ok` равен false, если для запрошенной проверки negative transfer coverage недостаточно.

#### Изоляция skill (чтобы baseline оставался честным) {#skill-isolation-keeping-the-baseline-honest}

`utilityLift` имеет смысл только если **baseline arm запускается без target skill**. Проблема в том, что dispatchированный agent автоматически загружает все skill, установленные в его runtime, поэтому наивный baseline всё равно подхватил бы skill, который должен измеряться без него — сравнение загрязняется (baseline ≈ treatment, lift ≈ 0).

Чтобы этого не произошло, `--live` запускает **обе стороны в отдельных временных workspace**. Защищённый профиль Claude отключает автоматическое обнаружение skill/инструкций, а его файловые инструменты ничего не открывают за пределами папки запуска. Treatment получает target **только** через внедрённый `SKILL.md` и скопированные рядом с ним файлы. Exploratory-профили используют отфильтрованный каталог skill без target, но одно это не доказывает изоляцию.

Чистый рабочий каталог скрывает локальное для проекта обнаружение skill, но изоляция runtime зависит и от профиля vendor. Report показывает проверенный уровень в поле `isolation`:

| Статус | Значение |
|---|---|
| `enforced` | Защищённый Claude с допустимым ID target и без копии в HOME. |
| `best-effort` | Runtime без защищённого текстового профиля, недопустимый ID target либо копия Claude в HOME; изоляция не проверена. |
| `unavailable` | **hermes**, который читает свои навыки в HOME (`~/.hermes/skills/oma`); чистый cwd не может их скрыть. Печатается warning, результат имеет низкую уверенность. |
| n/a | Mock mode — live dispatch отсутствует. |

Другие runtime-профили остаются доступными для exploratory-оценки. Вендор eval определяется ролью агента `eval`. Codex запускается как `codex exec` в своей sandbox только для чтения с вашим входом, моделью и провайдером. Он по-прежнему загружает инструкции и skill из HOME, поэтому его статус — `best-effort`.

Judge запускаются в свежих временных каталогах с отключённым AgentMemory. Они используют тот же transport, что и arm оценки. Конфигурация vendor judge фиксируется на время запуска.

### --live --record

Запускает live arm и записывает захваченные output (включая judge verdict для task с judge-checker) в `_rollouts/<hash>.json`. Имя файла — детерминированный SHA-256 hash набора ID task, а не дата или случайное значение.

Используйте это для подготовки `--mock` запусков на своей машине, чтобы повторные запуски оставались offline.

Каждая entry содержит provenance, поэтому последующий replay может определить, применима ли она:

| Поле | Записывается для | Сравнивается с |
|---|---|---|
| `skillBodyHash` | `treatment`, `draft` | SKILL.md и файлы рядом с ним |
| `promptHash` | обе arm | текущий `prompt` fixture |
| `taskHash` | обе arm | полная task, эффективный checker/default judge rubric и `SKILL_EVAL_PROTOCOL_REVISION` |
| `runner` | обе arm | CLI и модель роли `eval`; о различии сообщается, но запись остаётся действительной |
| `trial` | обе arm (`--trials` > 1) | связывает baseline и treatment одного повтора; отсутствует при одном trial |
| `judgeResponse` | task с judge | распакованный из конверта текст verdict judge (ограниченного размера), сохраняемый, чтобы сохранённый `score` можно было проверить |

Output arm записываются как текст ответа. Когда CLI vendor возвращает JSON-конверт результата, сохраняется и оценивается поле `result`; служебные данные конверта никогда не сопоставляются checker `assert`/`regex` и не читаются парсером judge.

Baseline arm скрывает skill, поэтому одно лишь редактирование SKILL.md не делает её запись недействительной. Изменения контракта task или evaluator делают недействительными обе arm. Live recording снова запускает обе arm.

Записи, созданные до введения полного provenance task/evaluator, необходимо пересоздать через `--live --record` (и `--neg-transfer` для сравнений соседей); добавление новых hash к старым score не позволяет их проверить. Поддерживайте `SKILL_EVAL_PROTOCOL_REVISION`, увеличивая значение при изменении поведения scorer, prompt judge/разбора verdict или другого неявного поведения evaluator.

:::caution `_rollouts/` — только локальный каталог, не коммитьте его
Recording воспроизводится только для тех же файлов skill, с которыми создан. После изменения skill treatment recording отбрасывается при следующем `--mock`, поэтому закоммиченный recording устареет при следующем изменении SKILL.md и выдаст warning всем, кто его получит. Каталог игнорируется Git; записывайте его локально.
:::

```bash
oma skill eval --skill oma-scholar --live --record --yes
```

После успешного live run report содержит оценки baseline и treatment, `utilityLift`, `coverage: "ok"`, статус isolation и решение pass/warn/fail. Последующий mock run использует только записи, у которых prompt задачи и файлы treatment skill по-прежнему совпадают.

---

### Параллелизм и timeout dispatch

Live arm, arm соседей, вызовы judge и зондирующие запросы маршрутизации используют один общий пул из `OMA_SKILL_EVAL_CONCURRENCY` подпроцессов (по умолчанию 4, не более 16). Две arm одного trial запускаются одна за другой в отдельных каталогах, причём arm, запущенная первой, чередуется между trial, а результаты сохраняют порядок task, поэтому записи и score такие же, как при последовательном запуске. Задайте для переменной значение 1, чтобы выполнять последовательно.

Каждая live arm и каждый вызов judge принудительно завершаются по истечении `OMA_SKILL_EVAL_TIMEOUT_MS` (по умолчанию 180000). Dispatch, завершившийся по timeout, повторяется один раз, прежде чем trial исключается из report, потому что один медленный ответ — это сбой transport, а не ответ; второй timeout исключает trial. Увеличьте лимит для fixture, которым действительно нужны длинные ответы. Запуск в проекте получает 900000, с рабочим процессом 3600000, и не повторяется, потому что первая попытка уже изменила проект.

## Маршрутизация: выбирается ли skill?

Utility lift измеряет, что делает body после загрузки. Vendor решают, загружать ли skill, по `description` из его frontmatter, поэтому лучший body, который никогда не выбирается, улучшением не является. `--routing` отправляет prompt каждой task вместе с именем и описанием каждого установленного skill той же защищённой модели и просит назвать единственный skill, который она загрузила бы (или `NONE`). Выбор target — активация; выбор другого skill — ошибочная маршрутизация; `NONE` — промах.

```text
  routing: measured  activated 5/6 (83%)  misrouted 1 [oma-docs×1]  none 0  unparsed 0  catalog 33
```

JSON-report содержит `routing` с полями `status`, счётчиками, `activationRate`, `misroutedTo` и `catalogSize`; каждый finding содержит `routing: target | other | none | unparsed`. С `--record` выбор сохраняется в `_rollouts/<hash>.routing.json` вместе с hash каталога. Последующий `--mock --routing` воспроизводит его, только пока каждое описание и каждая task не изменились; иначе `status` равен `stale`, и ничего не засчитывается.

Так измеряется описание относительно каталога через защищённый transport. Это не задействует собственный механизм discovery vendor, который защищённый профиль намеренно отключает, и не измеряет, соблюдается ли процедура загруженного skill; это остаётся предметом измерения utility.

---

## Чтение report {#reading-the-report}

**Текстовый вывод:**

```text
Skill utility eval  (skill: oma-scholar)
  tasks: 7
  model: claude / claude-sonnet-5-6
  isolation: enforced [claude]

  baseline: 47.6%  treatment: 76.2%
  utilityLift: 28.6%  (stddev: 21.3%)
  repeatability: stable  trials: 3  lift 95% CI: [7.3%, 49.8%]  within-task stddev: 41.2%
  usage: arms 42 dispatches, 183708 in / 29610 out, $2.4360; judge 18 dispatches, $0.4194

  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  current   16/21   2,104   $0.0609      34 s

  [PASS]
  Skill shows positive utility lift ≥ 5%.

  Per-task findings:
    claims-only: baseline=0 treatment=0.667 lift=+0.667
    entity-lookup: baseline=1 treatment=1 lift=+0.000
    ...

  Thresholds: fail ≤ 0%, warn < 5%
```

**JSON output** (через `--json`):

```json
{
  "ok": true,
  "skill": "oma-scholar",
  "taskCount": 7,
  "coverage": "ok",
  "decision": "pass",
  "baselineScore": 0.4762,
  "treatmentScore": 0.7619,
  "utilityLift": 0.2857,
  "utilityStdDev": 0.213,
  "repeatability": {
    "trials": 3,
    "liftCi95": { "lower": 0.073, "upper": 0.4985 },
    "withinTaskStdDev": 0.4124,
    "status": "stable"
  },
  "findings": [
    { "taskId": "claims-only", "baseline": 0, "treatment": 0.6667, "lift": 0.6667, "trials": 3, "liftStdDev": 0.5774, "routing": "target" }
  ],
  "texts": [
    { "text": "none", "tokens": 0, "passed": 10, "runs": 21, "domains": { "research": { "passed": 10, "runs": 21 } }, "costUsd": 0.0551, "seconds": 31 },
    { "text": "current", "tokens": 2104, "passed": 16, "runs": 21, "domains": { "research": { "passed": 16, "runs": 21 } }, "costUsd": 0.0609, "seconds": 34 }
  ],
  "models": ["claude / claude-sonnet-5-6"],
  "usage": { "status": "actual", "dispatches": 42, "inputTokens": 183708, "outputTokens": 29610, "costUsd": 2.436, "judge": { "status": "actual", "dispatches": 18, "inputTokens": 36000, "outputTokens": 90, "costUsd": 0.4194 } },
  "routing": { "status": "measured", "measured": 7, "activated": 6, "misrouted": 1, "none": 0, "unparsed": 0, "activationRate": 0.8571, "misroutedTo": { "oma-search": 1 }, "catalogSize": 33 },
  "negativeTransfer": [],
  "negativeTransferCoverage": { "status": "not-requested", "expected": 0, "scored": 0 },
  "isolation": "enforced",
  "isolationVendor": "claude"
}
```

`texts` перечисляет для каждого текста число успешных и всех запусков (также по доменам), размер в токенах (по четыре байта), среднюю стоимость и среднее время запуска. С `--against` поле `draft` содержит взвешенную разницу с установленным текстом и её 95% интервал.

`models` называет CLI и модель оцениваемых arm: модель, о которой сообщил vendor, а если он не сообщил — настроенную.

`usage` суммирует то, что vendor сообщил для оцениваемых arm и, отдельно, для их вызовов judge: число dispatch, входные и выходные token (включая чтение и запись кэша) и стоимость в USD. `status` равен `actual`, когда usage сообщил каждый dispatch, `partial` — когда не все, и `unknown` — когда ни один (текстовый transport вроде Codex ничего не сообщает). Записанные rollout содержат `usage` и `judgeUsage` для каждой entry, поэтому mock replay сообщает стоимость записи, которую использует повторно, а не ноль.

`repeatability` отделяет вариативность между task от вариативности между повторными запусками. `liftCi95` — парный 95%-й t-интервал по lift отдельных task, взвешенный так же, как сам lift (null при менее чем двух оценённых task). При `--trials` не менее двух `withinTaskStdDev` — это среднее по task стандартное отклонение lift по trial, а `status` равен `stable` только когда интервал исключает ноль со стороны lift; иначе он равен `unstable`. Запуск с одним trial сообщает `single-trial`: он может показать lift, но не может показать, что lift воспроизводится. Только `stable` lift может дать `pass`; любой другой — не более чем `warn`.

`ok` равно `true` только при `coverage === "ok"`, `decision === "pass"` и достаточном coverage для любой запрошенной проверки negative transfer. Поле `isolation` показывает, действительно ли baseline arm работал без target skill (см. [изоляцию skill](#skill-isolation-keeping-the-baseline-honest)); `isolation` в режиме `--mock` равно `"n/a"`.

---

## Интеграция с CI

```bash
# Fail the build if the skill regresses or has insufficient coverage
oma skill eval --skill oma-scholar --json --require-coverage
```

Коды выхода:
- `0` — pass или warn
- `1` — fail или недостаточное coverage task/negative-transfer с `--require-coverage`

---

## Выбор live или mock

Используйте `--live` с judge checker, чтобы измерить реальную полезность на открытых задачах. Используйте `--mock`, чтобы offline воспроизвести ранее записанные judge verdict или выполнить детерминированные contract check `assert`/`regex`.

Mock determinism сохраняется так: во время `--live --record` бинарный verdict judge (PASS/FAIL) записывается в rollout entry, а в последующих `--mock` запусках используется записанный score — LLM повторно не вызывается.

**Data egress:** во время `--live` judge dispatch передаёт output candidate arm настроенному vendor для оценки. В начале каждого live run печатается однократное предупреждение.

Если mock run сообщает недостаточное coverage, изучите warning об отброшенных или отсутствующих entry `_rollouts`, затем после исправления fixture или skill выполните live recording.

---

## Поставка eval task вместе со skill

Skill может содержать набор eval task, если fixture размещены в `.agents/eval/<skill>/`. Это созданные пользователем файлы за пределами каталога skill, поэтому они сохраняются после `oma update`. Создавая новый skill с `oma-skill-creation`, добавьте соответствующий набор fixture в `eval/`, чтобы будущие авторы могли проверить эффект skill. Workflow авторинга описан в `.agents/skills/oma-skill-creation/SKILL.md`.

---

## Устранение неполадок {#troubleshooting}

Эти сообщения выводит `oma skill eval`.

| Сообщение или симптом | Причина | Исправление |
|---|---|---|
| `[oma skill eval] skipped <file>: does not match TaskFixture schema` | В fixture отсутствует `id`, `skill`, `domain`, `prompt` или числовой `weight`. Либо `checker.type` не равен `judge`, `assert`, `regex` или `command`, либо нет `expect_contains` или `pattern`. | Добавьте или исправьте поле, например `weight: 1`. |
| `Task <id> replaces "<words>", which <skill> does not contain` | В skill больше нет этих слов. | Исправьте `replace_in_skill`. |
| `Task <id> changes a project. Set agents.eval to a Claude or Codex model; <vendor> is not kept in its folder.` | Роль `eval` указывает на CLI, которая не удерживает агента в его папке. | Укажите в `agents.eval` модель Claude или Codex. |
| `[oma skill eval] trial <n> of task <id> could not be measured: <reason>. Excluding it for every arm.` | Сбой процесса, вызова API, judge или проверки. | Прочитайте причину. Остальные trial этой задачи учитываются. |
| `[oma skill eval] discarded N stale rollout entries from _rollouts/<file>: <reason>. Re-run --live --record to refresh.` | После записи изменились body skill, prompt, checker или протокол evaluator. | Снова выполните `--live --record`. |
| `INSUFFICIENT COVERAGE — fewer than 5 tasks found.` | После пропусков и исключений оценено меньше пяти task. | Исправьте warning, напечатанные выше этого сообщения, затем снова сделайте запись. |
| `[oma skill eval] isolation: <status> for vendor <vendor> — baseline may be contaminated; result is low-confidence.` | Роль `eval` разрешается в vendor без защищённого профиля. | Задайте в `agents.eval` модель Claude (см. [Выбор модели для оценки](#choose-the-evaluation-model)). |
| `[oma skill eval] dispatch timed out after <N>s.` | Вызов arm или judge превысил `OMA_SKILL_EVAL_TIMEOUT_MS`. | Увеличьте `OMA_SKILL_EVAL_TIMEOUT_MS` для fixture, которым нужны длинные ответы. |
| `[oma skill eval] recorded with <модель>; the eval role now runs <модель>.` | `agents.eval` или preset изменились после записи. | Снова запустите `--live --record`, прежде чем сравнивать score. |
| `Choose either --live or --mock` | Переданы оба флага. | Передайте только один из них. |
