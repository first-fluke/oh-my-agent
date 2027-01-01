---
title: "Руководство: Diagram Engine (archify и stack-diagram)"
sidebar_label: Диаграммы
description: "Как oh-my-agent направляет структурные диаграммы в upstream skill tt-a1i/archify (Mermaid служит текстовым SSOT и запасным вариантом), а постеры tech-stack — в Caru-ini/stack-diagram. В обоих случаях работает только skill routing, без отдельной команды oma и без config key."
---

# Diagram Engine

`/architecture` (ADR, рекомендации, review) и `/explain` (необязательный sidecar archify) могут создавать интерактивные диаграммы. Артефакт `/architecture` всегда содержит блок **Mermaid** в Markdown: это долговечный текстовый SSOT, который можно сравнивать в Git. `/explain` по умолчанию рисует inline SVG diagram.

Когда нужна интерактивная HTML-диаграмма, oh-my-agent использует два upstream agent skill по тому же шаблону, что `oma-slide` (`ppt-master`) и `oma-explanation` (`Understand-Anything`), — **без CLI `oma diagram` и без config key `diagram:`**:

- **Структурный route — [archify](https://github.com/tt-a1i/archify)** (Apache-2.0, Node ≥ 18, без runtime-зависимостей): превращает typed JSON IR в интерактивную проверенную HTML-диаграмму (dark/light theme, pan-zoom, search, tracing отношений, PNG/SVG/WebM export).
- **Stack route — [stack-diagram](https://github.com/Caru-ini/stack-diagram)** (MIT, Python 3.9+, доступ к сети для логотипов): превращает стек продуктов вендоров или топологию инфраструктуры в HTML-постер с официальными логотипами вендоров.

Mermaid никогда не удаляется: он остаётся текстовым SSOT в Markdown-артефактах. HTML-файлы обоих upstream skill — производные файлы рядом с артефактом: на них ставится ссылка, они никогда не встраиваются.

---

<a id="always-the-latest-archify--nothing-to-install"></a>
## Загрузка upstream skill {#load-the-upstream-skills}

Устанавливать ничего не нужно. Агент использует копию, установленную для вашего runtime, а для `archify` также папку, указанную в `ARCHIFY_HOME`. В остальных случаях он загружает для задачи [версию, проверенную OMA](../core-concepts/skills.md#skills-from-other-repositories). Он читает `SKILL.md` в этой папке (`$SKILL_DIR`) и запускает оттуда upstream-скрипты.

Если skills CLI отклоняет `archify` из-за своего аудита безопасности, агент спрашивает вас только тогда, когда вы сами назвали `archify`. В остальных случаях вы получаете диаграмму Mermaid.

---

## Выбор route {#route-selection}

Общий protocol находится в `.agents/skills/_shared/conditional/diagram-engine.md`:

| Признак (побеждает первое совпадение) | Route |
|---|---|
| В prompt назван `archify` | структурный (`archify`) |
| В prompt просят только Mermaid | структурный (только Mermaid) |
| В prompt назван `stack-diagram` или просят логотипы вендоров | stack |
| Большинство узлов — продукты или сервисы вендоров (AWS, Vercel, Postgres, Hono, …), и вам нужна топология стека, инфраструктуры или развёртывания | stack |
| Границы, порядок вызовов, поток данных, жизненный цикл или любая структура ADR | структурный (`archify`, если его можно разрешить, иначе Mermaid) |

---

## Структурный route (`archify` ↔ Mermaid) {#structural-route-archify--mermaid}

`/architecture` выполняет такую последовательность, когда решение меняет структуру:

1. Сначала всегда напишите Mermaid block.
2. Загрузите `archify`, как описано выше. Если он недоступен или нет Node.js ≥ 18, выдайте только Mermaid и назовите причину.
3. Прочитайте `$SKILL_DIR/SKILL.md`, соответствующую schema и один example, затем напишите `<artifact-stem>.archify.json` по смыслу топологии Mermaid.
4. Выполните `validate` → repair → `deliver` напрямую через `$SKILL_DIR/bin/archify.mjs` с `ARCHIFY_UPDATE_CHECK_DISABLED=1` (skill не ищет обновления в сети):

```bash
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" validate architecture adr-auth.archify.json --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" deliver  architecture adr-auth.archify.json adr-auth.archify.html --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" visual-check adr-auth.archify.html --json   # optional; exit 2 = no Chrome
```

5. Ограниченный repair: остановитесь, когда spec проходит проверку, когда срабатывает convergence rule archify, после 3 попыток repair / 10 минут (`/architecture`) или 2 попыток / 5 минут (`/explain`) либо когда повторяется тот же diagnostic. Semantic labels никогда не удаляются только ради прохождения.
6. Поставьте ссылку на HTML рядом с Markdown-артефактом — никогда не встраивайте его.

```mermaid
flowchart TD
  pick["Pick route in diagram-engine.md"] --> author["Author the Mermaid block"]
  author --> resolve{"archify skill resolves?"}
  resolve -->|no| mermaidOnly["Deliver Mermaid and report skip reason"]
  resolve -->|yes| spec["Author .archify.json from Mermaid using SKILL.md + schemas"]
  spec --> loop["validate and repair (bounded)"]
  loop -->|passes| deliver["deliver .archify.html"]
  loop -->|"bound or convergence reached"| keep["Keep Mermaid, leave .archify.json, report diagnostics"]
  deliver --> link["Link .archify.html from Markdown"]
```

### `/architecture` {#architecture}

Только для структурных решений (границы, зависимости, поток данных). Output рядом с Markdown-артефактом в `docs/decisions/` или `.agents/results/architecture/`:

```text
adr-notification-service.md            # Mermaid block + "Interactive:" link
adr-notification-service.archify.json  # frozen spec (kept even on failure)
adr-notification-service.archify.html  # delivered viewer
```

### `/explain` {#explain}

Необязательно: попросите об этом в prompt (`/explain 640 with archify`). Собственный contract explainer (один self-contained file, темы на CSS variables) не позволяет встроить второй полный HTML-документ. Поэтому агент разрешает upstream skill `archify` по `diagram-engine.md`, создаёт `{date}-{slug}.archify.html` (+ `.archify.json`) из главной диаграммы `flow` или `sequence` этого explainer (не более 2 попыток / 5 минут) и ставит на него обычную относительную ссылку. Отсутствующий skill или неудачный sidecar никогда не блокирует explainer.

---

## Stack-постеры (`stack-diagram`) {#stack-posters-stack-diagram}

Когда диаграмма — это tech-stack или топология инфраструктуры, узлы которой являются продуктами вендоров (AWS, Vercel, Postgres, …), и вы просите логотипы, `/architecture` выбирает **stack route**.

- Загрузка: как описано выше. Если загрузить skill не удаётся, workflow откатывается к структурному route и сообщает об этом.
- Output: `<artifact-stem>.stack.html` рядом с Markdown-артефактом, связанный в разделе Diagram как `Stack: …`. Mermaid block остаётся SSOT.
- Только HTML. Файлы PNG и draw.io из upstream и его screenshot check требуют Playwright + Chromium; oma никогда их не устанавливает и не запускает.
- Загрузка в upstream gallery (`share.py`) пропускается, если вы явно не попросите опубликовать.
- Ограничения: 2 попытки build, 5 минут в сумме; критерий приёмки — чистый запуск `build.py`.

Напишите «archify» в prompt, чтобы принудительно выбрать структурный route, или «stack-diagram» / «with logos», чтобы принудительно выбрать stack route.

---

## Режимы ошибок {#failure-modes}

| Ситуация | Результат |
|---|---|
| Upstream skill не удаётся разрешить (offline, нет `bunx`, нет Node/Python) | Выдаётся Mermaid (или основной HTML `/explain`), а причина пропуска или ошибки сообщается |
| `validate` в `archify` никогда не достигает convergence | Mermaid остаётся выданной диаграммой; последний `.archify.json` оставляется человеку; diagnostics сообщаются дословно |
| Нет Chrome для `visual-check` | Сообщается как `skipped`, никогда как pass |
| `build.py` в `stack-diagram` завершается ошибкой после 2 попыток или 5 минут | Mermaid остаётся выданной диаграммой; исходный HTML остаётся рядом; сообщается последняя ошибка |

---

## Дальнейшие шаги {#next-steps}

- [Объяснение кода](./code-explainer.md) — `/explain`, его необязательный sidecar archify и route `Understand-Anything`
- [`/architecture` workflow](../core-concepts/workflows.md#architecture) — ADR и review, содержащие Mermaid block
- archify upstream: [tt-a1i/archify](https://github.com/tt-a1i/archify)
- stack-diagram upstream: [Caru-ini/stack-diagram](https://github.com/Caru-ini/stack-diagram)
