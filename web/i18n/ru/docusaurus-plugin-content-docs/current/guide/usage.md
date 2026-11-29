---
title: Руководство по использованию
sidebar_label: Использование OMA
description: "Руководство по OMA: выбор задачи с учётом читателя, примеры одного навыка и нескольких доменов, рабочие процессы, автодетекция, все 32 пакета навыков, параллельное выполнение через CLI, дашборды, defaults и восстановление."
---

# Как использовать oh-my-agent

## Быстрый старт

1. Откройте проект в выбранной IDE или CLI с поддержкой AI (Claude Code, Codex CLI, Cursor, Antigravity, OpenCode, Kimi, Kiro, Qwen или другом поддерживаемом host)
2. Выбранный host загружает [навыки](../getting-started/glossary.md#skill) из `.agents/skills/`; включённые hooks добавляют подсказки навыков по ключевым словам естественного языка и запускают [рабочий процесс](../getting-started/glossary.md#workflow) только по его slash-команде либо, для пяти постоянных режимов, по его имени
3. Опишите желаемый результат естественным языком. Host или выбранный workflow направит задачу в подходящий skill
4. Для работы нескольких агентов используйте `/work` или `/orchestrate`

Для задачи одного домена специальный синтаксис не нужен. Используйте [руководство выбора навыка и рабочего процесса](/docs/core-concepts/workflows#choosing-a-skill-or-workflow), чтобы выбрать один skill, `/oma-mode`, `/work`, `/ultrawork`, `/ralph` или `/orchestrate`. Для установки см. [Быстрый старт](../getting-started/quick-start.md), а перед сменой провайдеров — [Важные defaults](../getting-started/important-defaults.md).

## Выбор руководства

| Ваша задача | С чего начать | Руководство |
|-----------|------------|-------|
| Одно изменение в одном домене | Обычный prompt (маршрутизация навыков) | [Один навык](./single-skill.md) |
| Фича, затрагивающая API, UI, mobile или базу данных | `/work` (пошагово) или `/orchestrate` (автоматически) | [Мультиагентные проекты](./multi-agent-project.md) |
| Баг с сообщением об ошибке | `/debug` вместе с ошибкой и шагами воспроизведения | [Исправление ошибок](./bug-fixing.md) |
| Наблюдение за агентами во время работы | `oma dashboard terminal` | [Мониторинг через дашборд](./dashboard-monitoring.md) |
| Аудит или возобновление результатов агентов | `oma agent resume SESSION_ID --dry-run` | [Результаты и возобновление](./agent-results-and-resume.md) |
| Поиск или перенос документов OMA | `oma docs migrate --dry-run` | [Структура артефактов](./artifact-layout.md) |
| Что-то сломалось | `oma doctor --json` | [Устранение неполадок](./troubleshooting.md) |

---

## Пример 1: простая задача одного домена

**Вы вводите:**
```text
Create a login form component with email and password fields, client-side validation, and accessible labels using Tailwind CSS
```

**Что происходит:**

1. Host направляет запрос в `oma-frontend` (ключевые слова вроде "form", "component" и "Tailwind CSS" служат routing signals)
2. Слой 1 (`SKILL.md`) уже загружен: identity агента, core rules и список библиотек
3. Ресурсы Слоя 2 загружаются по требованию:
   - `execution-protocol.md`: 4-шаговый workflow (Analyze, Plan, Implement, Verify)
   - `snippets.md`: паттерны формы и валидации Zod, а также существующие component patterns, если skill их предоставляет
<!-- oma-docs:ignore-start -->
4. Агент реализует:
   - React component с TypeScript в `src/features/auth/components/login-form.tsx`
   - Zod validation schema в `src/features/auth/utils/login-validation.ts`
   - Vitest tests в `src/features/auth/utils/__tests__/login-validation.test.ts`
   - Loading skeleton в `src/features/auth/components/skeleton/login-form-skeleton.tsx`
<!-- oma-docs:ignore-end -->
5. Агент запускает checklist: accessibility (ARIA labels, semantic HTML, keyboard nav), mobile viewport, performance (no CLS), error boundaries

**Ожидаемый результат:** scoped React component с TypeScript, валидацией, тестами и evidence доступности, если проект поддерживает такие проверки. Prompt и выбранный workflow определяют, какие файлы и проверки действительно выполняются.

---

## Пример 2: проект из нескольких доменов

**Вы вводите:**
```text
Build a TODO app with user authentication, task CRUD, and a mobile companion app
```

**Что происходит:**

1. Запрос охватывает frontend, backend и mobile. Host agent может использовать этот scope, чтобы предложить способ координации.
2. Keyword-detection hook не запускает workflow по этому предложению: он активирует только `orchestrate`, `ultrawork`, `work` или `ralph`, и только когда промпт называет режим. Он не классифицирует запрос как multi-domain. Используйте явную command, чтобы выбрать нужный workflow.

**Использование `/work` (пошагово, под контролем пользователя):**

```text
/work Build a TODO app with user authentication, task CRUD, and a mobile app
```

3. **Шаг 1, PM Agent планирует:**
   - Определяет домены: backend (auth API, task CRUD), frontend (login, task list UI), mobile (Flutter app)
   - Определяет API contracts: `POST /auth/register`, `POST /auth/login`, `POST /auth/refresh`, `GET /tasks`, `POST /tasks`, `PUT /tasks/:id`, `DELETE /tasks/:id`
   - Создаёт task breakdown по уровням приоритета (сначала выполняются младшие уровни):
     - Tier 1: Backend auth API, Backend task CRUD API
     - Tier 2: формы входа и регистрации во frontend, список задач во frontend, экраны авторизации в mobile, список задач в mobile
     - Tier 3: QA review
   - Сохраняет результат в `.agents/results/plan-{sessionId}.json`

4. **Шаг 2, ревью плана:** агент показывает план и продолжает в пределах уже полученного разрешения, запрашивая только существенное недостающее решение или новое разрешение.

5. **Шаг 3, запуск агентов по уровням приоритета:**
   ```bash
   # Tier 1 (parallel). Task IDs come from .agents/results/plan-session-todo-01.json
   oma agent spawn backend "JWT auth API + task CRUD endpoints" session-todo-01 --task-id api-auth -w ./apps/api &
   oma agent spawn db "User and task schema design" session-todo-01 --task-id db-schema &
   wait

   # Tier 2 (parallel, after tier 1 completes)
   oma agent spawn frontend "Login, register, task list UI" session-todo-01 --task-id web-ui -w ./apps/web &
   oma agent spawn mobile "Auth and task screens" session-todo-01 --task-id mobile-ui -w ./apps/mobile &
   wait
   ```

   `--task-id` должен совпадать с `id` задачи в плане сессии; без него ID задачи по умолчанию равен ID агента, а сессия с планом отклоняет ID, которого в плане нет (`Unknown plan task`). В ad-hoc сессиях без плана его можно не указывать.

6. **Шаг 4, QA Agent выполняет ревью:**
   - Security: соответствие OWASP Top 10 (JWT validation, CSRF, SQL injection check)
   - Performance: проверка N+1 query и pagination
   - Accessibility: WCAG 2.2 AA для всех frontend components
   - Cross-domain: соответствие API contract между frontend, mobile и backend

7. **Шаг 5, итерация:** если QA находит CRITICAL issues, повторно запустите ответственного агента с QA report.

---

## Пример 3: исправление бага

**Вы вводите:**
```text
There's a bug. Clicking the save button shows "Cannot read property 'map' of undefined" in the task list
```

**Что происходит:**

В Serena вызовите `initial_instructions`, чтобы получить идентификатор сеанса, и передайте его в `serena_repl`.

1. `oma-debug` активируется автоматически (keywords: "bug", "error", "Cannot read property")
2. **Шаг 1, сбор:** сообщение об ошибке и контекст сохраняются
<!-- oma-docs:ignore-start -->
3. **Шаг 2, воспроизведение:** В Serena REPL `s.fs.search_for_pattern` находит вызов `.map()` в `src/features/tasks/components/task-list.tsx`
<!-- oma-docs:ignore-end -->
4. **Шаг 3, диагностика:** `s.lsp.find_referencing_symbols` отслеживает поток данных:
   - hook `useQuery` получает tasks из API
   - Component отображается до поступления данных
   - Во время loading state `tasks` имеет значение `undefined`
   - Корневая причина: перед `.map()` нет проверки loading state
5. **Шаг 4, предложение исправления:** показать минимальное изменение с loading state check и null guard
6. **Шаг 5, реализация:**
   - добавить loading skeleton во время получения данных
   - добавить null check: `tasks?.map()` или ранний возврат в loading state
   - написать regression test, проверяющий корректный рендер component при `tasks === undefined`
7. **Шаг 6, поиск похожих паттернов:** `s.fs.search_for_pattern` ищет другие вызовы `.map()` для потенциально undefined arrays
   - находит 3 похожих паттерна в `user-list.tsx`, `comment-list.tsx`, `notification-list.tsx`
   - применяет тот же fix pattern заранее
8. **Шаг 7, документирование:** bug report записывается в память с root cause, fix и prevention

---

## Пример 4: дизайн-система

**Вы вводите:**
```text
/design Define a dark, premium visual system for my B2B SaaS analytics product. English and Korean, WCAG AA.
```

**Что происходит:**

1. **Загрузить навык:** workflow читает навык `oma-design` и его execution protocol. За выбор поставщика и дизайн-контракт проекта отвечает навык.
2. **Установить рамки и контекст:** запрос классифицируется как документ дизайн-системы. Workflow читает существующий `DESIGN.md`, `.design-context.md` (если он есть), материалы бренда, поддерживаемые языки и затронутый UI, а также ищет существующие UI-библиотеки, файлы тем и tokens. Для существующего продукта сначала определяется Preserve или Overhaul. Workflow спрашивает только о выборе, который существенно меняет результат и на который не отвечают запрос и codebase; этот промпт уже задаёт языки, аудиторию и целевой уровень accessibility, поэтому опрос не запускается.
3. **Выбрать рекомендации и собрать референсы:** для операции выбирается один внешний дизайн-навык: Interface Design для dashboard или UI SaaS-продукта, Taste для другого нового web art direction, Impeccable для критики или полировки существующего UI. Запрошенная отправная точка вендора, операция Stitch, рекомендации по assets или правила для data-grid загружаются только тогда, когда этого требует задача.
4. **Определить направление:** выбранные рекомендации применяются к доказательствам из проекта. Альтернативные направления представляются, только когда нерешённый выбор существенно влияет на результат; уже выбранное вами направление используется повторно. Каждое направление остаётся в рамках бренда, покрытия шрифтами CJK для корейского языка, существующего стека реализации, адаптивного поведения начиная с наименьшего поддерживаемого вьюпорта и WCAG AA.
5. **Создать артефакт:** `DESIGN.md` создаётся или обновляется со всеми девятью разделами, включая раздел 9 (Agent Prompt Guide). Tokens сопоставляют семантические роли с существующей системой токенов и форматом тем проекта; параллельная конфигурация не вводится. Код реализации не пишется.
6. **Проверить и передать:** проверяются применимые пункты чек-листа и называется всё, что было проверено. Проверки, которым нужна отрендеренная реализация, описываются, но не запускаются. Отчёт перечисляет выданные артефакты, выбранный маршрут, результаты верификации и оставшиеся ограничения, после чего передаёт реализацию `oma-frontend` (веб) или `oma-mobile` (нативные приложения).

---

## Пример 5: параллельное выполнение через CLI

```bash
# Single agent for a simple task
oma agent spawn frontend "Add dark mode toggle to the header" session-ui-01

# Three agents in parallel for a full-stack feature
oma agent spawn backend "Implement notification API with WebSocket support" session-notif-01 -w ./apps/api &
oma agent spawn frontend "Build notification center with real-time updates" session-notif-01 -w ./apps/web &
oma agent spawn mobile "Add push notification screens and in-app notification list" session-notif-01 -w ./apps/mobile &
wait

# After editing .agents/agents/ or workflows, regenerate vendor-native files
oma link claude codex antigravity

# Monitor while agents work (separate terminal)
oma dashboard terminal        # Terminal UI with live table
oma dashboard web             # Web UI; prints http://127.0.0.1:9847/

# After implementation, run QA
oma agent spawn qa "Review notification feature across all platforms" session-notif-01

# Check session statistics after completion
oma stats get
```

Если текущий runtime совпадает с target vendor в `.agents/oma-config.yaml`, workflow должен предпочесть native subagents:

- Claude Code -> `.claude/agents/*.md`
- Codex CLI -> `.codex/agents/*.toml`
- Qwen Code -> `.qwen/agents/*.md`, выбирается через `subagent_type` Agent tool
- Antigravity CLI/IDE -> `oma agent spawn` через `agy`

Для cross-vendor tasks и `model_preset: free` используется `oma agent spawn`. Native dispatch по-прежнему требует, чтобы [жизненный цикл результата](./agent-results-and-resume.md) фиксировал доказательства верификации.

---

## Пример 6: ultrawork для максимального качества

**Вы вводите:**
```text
/ultrawork Build a payment processing module with Stripe integration
```

**Что происходит (5 phases, 17 steps, 12 изолированных review steps):**

**Phase 1, PLAN (Steps 1-4, PM Agent inline):**
- Step 1: создать план с task breakdown, API contracts и dependencies
- Step 2: Plan Review (проверка полноты; сопоставлены ли все требования?)
- Step 3: Meta Review (самопроверка достаточности ревью)
- Step 4: Over-Engineering Review (фокус MVP, без лишней сложности)
- PLAN_GATE: план задокументирован, допущения перечислены, scope разрешён

**Phase 2, IMPL (Step 5, Dev Agents spawned):**
- Backend agent реализует Stripe integration (webhooks, idempotency, error handling)
- Frontend agent создаёт checkout flow и payment status UI
- Step 5.2: записать baseline, только если нужно определённое сравнение измерений
- IMPL_GATE: применимые non-emitting checks и tests проходят, изменены только запланированные файлы; build checks запускаются только по явному запросу

**Phase 3, VERIFY (Steps 6-8, QA Agent spawned):**
- Step 6: Alignment Review (соответствует ли implementation плану?)
- Step 7: Security/Bug Review (OWASP, npm audit, Stripe security best practices)
- Step 8: Improvement/Regression Review (нет новых regressions)
- VERIFY_GATE: Zero CRITICAL, zero HIGH, применимые целевые показатели измерений проекта достигнуты

**Phase 4, REFINE (Steps 9-13, Refactor Agent spawned):**
- Step 9: разделить большие files (> 500 lines) и functions (> 50 lines)
- Step 10: Integration/Reuse Review (устранить duplicate logic)
- Step 11: Side Effect Review (проследить cascade impact через `s.lsp.find_referencing_symbols`)
- Step 12: Full Change Review (consistency имён, alignment стиля)
- Step 13: удалить dead code
- REFINE_GATE: нет нерешённой измеренной регрессии, код очищен

**Phase 5, SHIP (Steps 14-17, QA Agent spawned):**
- Step 14: Code Quality Review (lint, types, coverage)
- Step 15: UX Flow Verification (end-to-end payment user journey)
- Step 16: Related Issues Review (финальная проверка cascade impact)
- Step 17: Deployment Readiness (secrets management, migration scripts, rollback plan)
- SHIP_GATE: все проверки проходят; используется уже полученное разрешение. Публикация или deploy требуют разрешения на это действие.

---

## Все команды workflow

| Команда | Тип | Что делает | Когда использовать |
|---------|------|-------------|-------------|
| `/oma-mode` | Persistent | Принимает цель, выбирает маршрут, выполняет его и продолжает, пока не выполнится условие завершения или не сработает лимит | Когда вы хотите передать цель, а не выбирать workflow |
| `/orchestrate` | Persistent | Загружает или создаёт план, затем делегирует параллельное выполнение с мониторингом и проверкой | Независимые задачи для автоматической параллельной координации |
| `/work` | Persistent | План PM, параллельная реализация и один проход QA по всему результату в пределах разрешённого scope | Фичи нескольких доменов, когда нужен процесс под руководством PM |
| `/ultrawork` | Persistent | 5-фазный workflow качества, 17 шагов и 12 изолированных review checkpoints | Доставка максимального качества и production-critical code |
| `/plan` | Non-persistent | PM task breakdown, API contracts и tracked plan artifacts в `docs/plans/work/` (последовательные `NNN-name.md`, поле Status для lifecycle) | Перед сложной multi-agent работой и feature с журналом решений |
| `/brainstorm` | Non-persistent | Design-first ideation с 2–3 предложениями подходов | Перед выбором подхода реализации |
| `/deepinit` | Non-persistent | Инициализация проекта (AGENTS.md, ARCHITECTURE.md, docs/) | Настройка oh-my-agent в существующей кодовой базе |
| `/review` | Non-persistent | QA pipeline: OWASP security, performance, accessibility, code quality. Scope берётся из запроса и по умолчанию равен текущим изменениям | Перед merge кода и pre-deployment review |
| `/security` | Non-persistent | Сканирует исходный код приложений, навыки агентов или MCP-компоненты, проверяет findings и настраивает security gates через `oma-security`. Тесты на проникновение для ограниченного по scope тестового веб-развёртывания запускаются только против проверенной runtime-платформы, предоставленной пользователем | Перед релизом или когда изменению нужен security scan или gate |
| `/debug` | Non-persistent | Structured debugging: reproduce, diagnose, fix, regression test, scan | Исследование bugs и errors |
| `/design` | Non-persistent | Определяет рамки дизайн-задачи, выбирает применимые дизайн-рекомендации и выдаёт находки, `DESIGN.md`, направление редизайна или дизайн-токены через `oma-design` | Определение или ревью визуальной системы, UI-редизайн, дизайн-аудит |
| `/scm` | Non-persistent | SCM workflow для Git (branch/merge/conflict/worktree/baseline) и Conventional Commit с автоопределением type/scope и splitting features | После code changes или при задачах repository configuration management |
| `/stack-set` | Non-persistent | Автоопределение tech stack и генерация backend, frontend или mobile (Swift/Kotlin/Flutter/RN) references | Настройка language-specific coding conventions |
| `/architecture` | Non-persistent | Диагностика архитектуры, сравнение вариантов и decision records | Ревью границ или выбор архитектуры |
| `/convert` | Non-persistent | Направляет conversion документа в нужный skill | Конвертация HWP/HWPX или PDF |
| `/docs` | Non-persistent | Проверка документации и diff-targeted sync proposals | Сверка docs с текущей кодовой базой |
| `/explain` | Non-persistent | Генерирует автономный HTML-объяснитель для изменения кода или темы, проверяет его через `oma explain validate` и открывает через `oma explain render --open` | Объяснение diff, PR, ветки, диапазона коммитов или темы |
| `/recap` | Non-persistent | Суммирует работу по истории поддерживаемых AI tools | Daily или period retrospectives |
| `/schedule` | Non-persistent | Регистрирует recurring agent jobs | Nightly recap, scans или housekeeping |
| `/video` | Non-persistent | Создаёт воспроизводимое видео из script, narration и visuals | Shorts, explainers и demos |
| `/ralph` | Persistent | Устаревший псевдоним `/oma-mode` | `/oma-mode` |

---

## Примеры автодетекции

oh-my-agent обнаруживает workflow keywords на 11 языках. Ниже примеры того, как естественный язык запускает workflow:

| Вы вводите | Обнаруженный workflow | Язык |
|----------|------------------|----------|
| "Orchestrate this deployment." | `/orchestrate` | English |
| "orquestar este trabajo" | `/orchestrate` | Spanish |
| "ultrawork this refactor" | `/ultrawork` | English |
| "ulw로 고쳐줘" | `/ultrawork` | Korean |
| "Switch to work mode for this refactor." | `/work` | English |
| "work workflow로 진행해줘" | `/work` | Korean |
| "ralph this task" | `/ralph` | English |
| "랄프로 끝까지 해줘" | `/ralph` | Korean |

**Информационные запросы фильтруются:**

| Вы вводите | Результат |
|----------|--------|
| "what is orchestrate?" | Workflow не запускается (informational pattern: "what is") |
| "explain how /plan works" | Workflow не запускается (informational pattern: "explain") |
| "어떻게 사용해?" | Workflow не запускается (informational pattern: "어떻게") |
| "レビューとは何ですか" | Workflow не запускается (informational pattern: "とは") |

---

## Все 32 навыка: краткий справочник

Пресет `all` установщика следует актуальному реестру. Таблица группирует каждый текущий skill по основному назначению; на границах skill всё равно может координироваться с другим skill.

| Навык | Лучше всего подходит для | Основной результат |
|-------|---------|---------------|
| **oma-academic-writing** | Academic drafting, revision и anti-AI review | Publication-oriented prose и claim/evidence revisions |
| **oma-architecture** | System boundaries, tradeoffs, ADRs | Отчёты в `.agents/results/architecture/`; записи решений в `docs/decisions/` |
| **oma-backend** | APIs, auth, server logic, migrations | Router/service/repository changes и verification |
| **oma-brainstorm** | Неоднозначные идеи и сравнение подходов | Черновик решения в `docs/decisions/` |
| **oma-db** | Schema design, ERD, query tuning, capacity planning | Schema documentation, migrations и recovery plan |
| **oma-debug** | Bug reproduction и root cause analysis | Minimal fix, regression evidence и pattern scan |
| **oma-security** | Security scanning исходного кода, agent skills и MCP; тесты на проникновение только на предоставленной и проверенной пользователем runtime-платформе | Проверенные findings и конфигурация scan gates |
| **oma-design** | Визуальные системы, `DESIGN.md`, направление редизайна, ревью UI-дизайна | Дизайн-решение или находки, `DESIGN.md` при изменении системы и передача в реализацию |
| **oma-dev-workflow** | CI/CD, monorepos, migrations, release automation | Workflow configuration и release checks |
| **oma-docs** | Broken references и documentation drift | Verify report или diff-targeted sync candidates |
| **oma-explanation** | Diff, PR, branch или commit walkthroughs; объяснение тем | Offline HTML explainer (Background, Intuition, Code и Quiz для изменения) |
| **oma-frontend** | UI components, forms, pages, Angular или React styling | Frontend changes и relevant checks |
| **oma-hwp** | HWP/HWPX/HWPML conversion | Markdown с headings, tables, images и links |
| **oma-image** | Image generation и visual assets | Reproducible image run с manifest |
| **oma-market** | Pain points, trends, competitor и discovery research | LAW-compliant research brief с frameworks |
| **oma-mobile** | Flutter, React Native, Swift iOS и Kotlin Android работа | Mobile screens, state, platform integration и tests |
| **oma-observability** | Traces, metrics, logs, profiles, SLOs, incident forensics | Layered observability recommendation или implementation guidance |
| **oma-orchestration** | Automated parallel agent execution | Coordinated plans, memory updates и result collection |
| **oma-pdf** | PDF conversion и OCR-aware extraction | Markdown с reading order, tables, lists и images |
| **oma-pm** | Requirements, task breakdown, API contracts | `.agents/results/plan-{sessionId}.json` и task board |
| **oma-qa** | Security, performance, accessibility и quality review | Findings report с severity и remediation evidence |
| **oma-recap** | Cross-tool work retrospectives | Daily или period recap в `.agents/results/recap/` |
| **oma-refactor** | Behavior-preserving restructuring | Refactor changes с characterization и quality evidence |
| **oma-scholar** | Scholarly search и paper sidecars | Validated `.knows.yaml` sidecar operations |
| **oma-scm** | Git branching, worktrees, baselines и commit hygiene | SCM plan или Conventional Commit output |
| **oma-search** | Внешняя документация, веб-источники, удалённый код и чтение известных URL | Цитируемые источники с маршрутом, провайдером, доказательствами и ограничениями |
| **oma-skill-creation** | Создание и аудит OMA skills | SSL-lite skill files и `oma skill audit` results |
| **oma-slide** | HTML presentation decks и exports | Validated bundled HTML, PDF, PNG или PPTX |
| **oma-tf-infra** | Terraform infrastructure, IAM и policy-as-code | Terraform modules, plans и controls |
| **oma-translation** | UI, documentation и marketing localization | Context-preserving translated content |
| **oma-video** | Shorts, explainers и demos | Reproducible video run с assets и manifest |
| **oma-voice** | Local TTS, STT и voiceovers | Audio или transcription artifacts с manifest |

---

## Настройка дашбордов

```bash
oma dashboard terminal   # live table in this terminal; Ctrl+C to exit
oma dashboard web        # prints http://127.0.0.1:9847/; open it in a browser
```

Обе команды следят за прогрессом в `.agents/state/memories/` и за отчётами `result-*.md` в `.agents/results/` в текущем каталоге. Передайте `--project-root <path>`, чтобы следить за другим проектом. `MEMORIES_DIR` удерживает дашборд на одном этом пользовательском каталоге. Таблица агентов содержит четыре столбца:

| Столбец | Источник |
|--------|--------|
| Agent | `task-board.md` или имена агентов, найденные в файлах памяти |
| Status | Символы в терминале: ● running (зелёный), ✓ completed (голубой), ✗ failed (красный), ○ blocked (жёлтый), ◌ pending (приглушённый) |
| Turn | `turn: N` в файле агента `progress-<agent>*.md` |
| Task | Текст задачи из task board или файла агента |

Под таблицей оба дашборда показывают последнюю активность из пяти недавно изменённых файлов памяти. Раскладки, источники данных и шаги восстановления описаны в разделе [Мониторинг через дашборд](./dashboard-monitoring.md).

---

## Ключевые понятия

### Progressive disclosure

Навыки загружаются в два слоя для экономии токенов. Слой 1 (`SKILL.md`) попадает в контекст, когда хост маршрутизирует навык, — инжектор передаёт путь, а не содержимое. Слой 2 (`resources/`) читается только тогда, когда он нужен задаче; сложность задаёт мягкий бюджет, а не список файлов. Экономия зависит от навыков и задачи, поэтому измеряйте её, а не полагайтесь на готовую цифру: в разделе [математика экономии токенов](../core-concepts/skills.md#token-savings-math) есть скрипт и объяснение того, что учитывают его оценки.

### Оптимизация токенов

Помимо progressive disclosure, oh-my-agent оптимизирует токены через:
- Читайте нужные для задачи фрагменты кода с помощью `s.lsp.find_symbol(..., include_body=True)`.
- **Lazy resource loading:** загружайте error playbooks только при ошибках, а checklists — только на проверке
- **Difficulty-based branching:** Simple-задачи пропускают анализ и используют минимальные checklists
- **Progress tracking:** агенты записывают прочитанные файлы, чтобы не читать их снова

### Запуск через CLI

При вызове `oma agent spawn` CLI:
1. Разрешает vendor роли из явных options, agent overrides, model preset и настроенного fallback
2. Внедряет vendor-specific execution protocol из `.agents/skills/_shared/runtime/execution-protocols/{vendor}.md`
3. Собирает prompt агента из core rules SKILL.md, execution protocol и task-relevant resources
4. Запускает агента как независимый CLI process
5. Запуск записывает structured receipt в `.agents/state/agent-runs/` и внедряет claim path
6. Агент пишет structured claim; человекочитаемые progress и result Markdown-файлы являются дополнительными

### Хранилище памяти проекта

Агенты координируются через durable files в `.agents/state/memories/` (старые проекты используют legacy `.serena/memories/`). В этом каталоге хранятся сводки сессий, доски задач, прогресс, уроки и записи экспериментов. Человекочитаемые отчёты `result-{agentId}-{taskId}-{runId}-{sessionId}.md` помещаются в `.agents/results/`. Structured receipts и claims в `.agents/state/agent-runs/` остаются authoritative для CLI spawns, а замороженные планы выполнения хранятся в `.agents/state/agent-plans/`. Агенты читают и записывают эти файлы нативными file tools; mapping инструментов остаётся configurable в `.agents/mcp.json → memoryConfig.tools`.

### Документы и отчёты

Используйте `docs/decisions/` для предложений подходов и ADR с полем `Status`, таким как `draft`, `accepted` или `superseded`. Дизайн UI относится к `DESIGN.md`. Планы работы хранятся в `docs/plans/work/`, а принятые API contracts — в `docs/plans/contracts/`.

Отчёты выполнения и черновики контрактов хранятся в `.agents/results/`. Когда документ становится поддерживаемым справочником проекта, перенесите его в соответствующий каталог `docs/` и оставьте ссылку на прежнем месте. Полную схему и команды миграции см. в [Структуре артефактов](./artifact-layout.md).

### Рабочие пространства

<!-- oma-docs:ignore-start -->
Флаг `-w` в `agent spawn` изолирует агента в отдельном каталоге. Это критично для параллельного выполнения. Без workspace isolation два агента могут одновременно менять один файл, создавая конфликты. Стандартная раскладка: `./apps/api` (backend), `./apps/web` (frontend), `./apps/mobile` (mobile).
<!-- oma-docs:ignore-end -->

---

## Советы

1. **Будьте конкретны в prompt.** "Build a TODO app with JWT auth, React frontend, Express backend, PostgreSQL" даст лучший результат, чем "make an app."

2. **Используйте workspace для параллельных агентов.** Всегда передавайте `-w ./path`, чтобы предотвратить конфликты файлов.

3. **Зафиксируйте API contracts до запуска реализации.** Сначала выполните `/plan`, чтобы frontend и backend согласовали формы endpoint.

4. **Мониторьте активно.** Откройте dashboard terminal, чтобы рано заметить сбои агентов, а не обнаруживать проблемы после того, как все агенты завершат работу.

5. **Итерируйте с re-spawn.** Если результат агента неверен, повторно запустите его с исходной задачей и контекстом исправления. Не начинайте с нуля.

6. **Согласуйте координацию с задачей.** Для одного домена начните с одного skill; используйте [руководство выбора](/docs/core-concepts/workflows#choosing-a-skill-or-workflow), когда нужна координация или явно запрошен quality process.

7. **Для неоднозначных идей используйте `/brainstorm` перед `/plan`.** Brainstorm уточняет intent и подход до декомпозиции PM agent.

8. **Запускайте `/deepinit` в новых codebases.** Он создаёт AGENTS.md и ARCHITECTURE.md, которые помогают агентам понять структуру проекта.

9. **Настройте `model_preset`.** Начните с `auto`, выберите фиксированный preset вроде `claude`, `antigravity`, `codex`, `qwen`, `cursor`, `kiro` или `mixed`, либо используйте `free` с локальным gateway. Добавьте переопределения `agents:` для точечного управления. См. [Модели по агентам](./per-agent-models.md).

10. **Используйте `/ultrawork`, когда явно нужен полный процесс ревью.** 5-фазный workflow выполняет 12 изолированных review steps; одна загрузка skills не запускает эти проверки.

---

## Устранение неполадок {#troubleshooting}

Ниже приведены распространённые проблемы. Сообщения об ошибках, сбои результатов запусков, расписания и hooks разобраны в разделе [Устранение неполадок](./troubleshooting.md).

| Проблема | Причина | Исправление |
|---------|------|-----|
| Навыки не обнаруживаются в IDE | Отсутствует `.agents/skills/` или нет файлов `SKILL.md` | Запустите installer (`bunx oh-my-agent@latest`), проверьте symlinks в `.claude/skills/` и перезапустите IDE |
| CLI не найден при spawn | Выбранный AI CLI не установлен или отсутствует в `PATH` | Выполните `which <selected-cli>` (например, `claude`, `codex`, `agy`, `qwen` или `kiro-cli`), откройте новый shell или установите его по руководству |
| Агенты создают конфликтующий код | Нет workspace isolation | Используйте отдельные workspaces: `-w ./apps/api`, `-w ./apps/web` |
| Dashboard показывает "No agents detected yet" | Агенты ещё не записали память, или dashboard наблюдает за другим каталогом | Дождитесь первого progress-файла; запускайте из корня проекта или передайте `--project-root <path>` |
| `oma dashboard web` завершается с "port 9847 is already in use" | Порт занят другим процессом | `DASHBOARD_PORT=8080 oma dashboard web` |
| QA report содержит 50+ issues | Для первого review большой codebase это нормально | Сначала разберите CRITICAL и HIGH; MEDIUM/LOW задокументируйте для будущих sprint |
| Постоянный режим запускается, когда вы лишь упомянули его имя | Промпт называет `oma-mode`, `orchestrate`, `ultrawork`, `work mode` или `ralph` вне вопроса и code block | Скажите «workflow done», чтобы его выключить. Сообщите о false triggers для улучшения. |
| Persistent workflow не останавливается | Файл state всё ещё существует | Скажите в чате "workflow done" или вручную удалите state file из `.agents/state/` |
| Агент заблокирован на HIGH clarification | Требования слишком неоднозначны | Дайте конкретные ответы, которые запросил агент, и запустите снова |
| MCP tools не работают | Serena не настроена или не запущена | Выполните `oma doctor` для проверки MCP config |
| Агент превышает execution budget | Задача слишком сложна для одного запуска | Разбейте задачу, используйте workflow с явными границами или повторите с более узким acceptance contract |
| Для агента выбран неправильный CLI | Не настроен `model_preset` или отсутствует agent override | Выполните `oma install` или задайте `model_preset` в `oma-config.yaml`. См. [Модели по агентам](./per-agent-models.md) |

---

## Дальнейшие шаги

- Одно изменение в одном домене: [Один навык](./single-skill.md)
- Фича, затрагивающая несколько доменов: [Мультиагентные проекты](./multi-agent-project.md)
- Баг с сообщением об ошибке: [Исправление ошибок](./bug-fixing.md)
- Наблюдение за запуском: [Мониторинг через дашборд](./dashboard-monitoring.md)
- Аудит или возобновление результатов агентов: [Результаты и возобновление](./agent-results-and-resume.md)
- Поиск или перенос документов OMA: [Структура артефактов](./artifact-layout.md)
- Что-то сломалось: [Устранение неполадок](./troubleshooting.md)
- Подробности интеграции проекта: [руководство интеграции](./integration.md)
- Термины из этих руководств: [Глоссарий](../getting-started/glossary.md)
