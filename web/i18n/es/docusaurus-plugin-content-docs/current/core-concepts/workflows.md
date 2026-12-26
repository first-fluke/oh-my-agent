---
title: Flujos de trabajo
description: Referencia completa de los flujos de trabajo de oh-my-agent, incluidos los comandos slash, los modos persistente y no persistente, las palabras clave de activación multilingües, las fases y los pasos, los archivos que se leen y escriben, la autodetección mediante triggers.json y keyword-detector.ts, el filtrado de patrones informativos y la gestión del estado del modo persistente.
---

# Flujos de trabajo

Los flujos de trabajo son procesos estructurados de varios pasos que se inician mediante comandos slash; los modos persistentes también se inician cuando una solicitud en texto plano los nombra. Definen cómo colaboran los agentes en las tareas, desde utilidades de una sola fase hasta puertas de calidad complejas de 5 fases.

Algunos flujos de trabajo son [persistentes](../getting-started/glossary.md#persistent-workflow): mantienen el estado y no se pueden interrumpir accidentalmente. La tabla los marca.

## Flujos de trabajo de un vistazo

| Flujo | Úsalo para | Persistente |
|---|---|---|
| [`/oma-mode`](#oma-mode) | Modo autónomo: planteas un objetivo y él elige la ruta, la ejecuta y continúa hasta que se cumple el objetivo | Sí |
| [`/work`](#work) | Una construcción multidominio en una sola ejecución: carga un plan o hace que el PM escriba uno, implementación en paralelo con comprobaciones por tarea, revisión de QA y bucle de corrección | Sí |
| [`/ultrawork`](#ultrawork) | El flujo de calidad de 5 fases con hasta 10 revisiones aisladas, tantas como el cambio necesite | Sí |
| [`/plan`](#plan) | Desglose de tareas del PM con dependencias y contratos de API | No |
| [`/brainstorm`](#brainstorm) | Ideación centrada en el diseño antes de planificar | No |
| [`/architecture`](#architecture) | Decisiones de arquitectura, revisiones y ADRs | No |
| [`/deepinit`](#deepinit) | Escribir AGENTS.md para un código base existente; otros documentos del harness a pedido | No |
| [`/review`](#review) | Revisión QA: seguridad, rendimiento, accesibilidad y calidad de código | No |
| [`/security`](#security) | Escaneos de seguridad de código fuente, habilidades de agentes y componentes MCP; validación de hallazgos; puertas de CI | No |
| [`/debug`](#debug) | Diagnóstico y corrección de bugs con una prueba de regresión | No |
| [`/design`](#design) | Hallazgos de diseño, DESIGN.md, dirección de rediseño o tokens de diseño | No |
| [`/scm`](#scm) | Operaciones de Git y Conventional Commits | No |
| [`/convert`](#convert) | Convertir documentos y contenido multimedia entre formatos | No |
| [`/docs`](#docs) | Detección de desviaciones en la documentación y sincronización | No |
| [`/recap`](#recap) | Resumen del trabajo diario o de un periodo en varias herramientas de IA | No |
| [`/stack-set`](#stack-set) | Referencias específicas del stack para una habilidad de dominio | No |
| [`/video`](#video) | Generación de MP4 mediante la habilidad `oma-video` | No |
| [`/schedule`](#schedule) | Trabajos de agentes recurrentes y programados por tiempo | No |
| [`/unslop`](#unslop) | Revisar o reescribir textos de interfaz, de páginas de destino o borradores | No |
| [`/explain`](#explain) | Una explicación HTML interactiva de un cambio de código o de un tema | No |

La tabla muestra la forma que usa la mayoría de los hosts. Kimi Code y Pi usan `/skill:work`, OpenCode usa `@work` y ZCode usa `$work`. En Codex, nombra el flujo de trabajo en tu mensaje: «Ejecuta el flujo de trabajo work». Consulta cada host en [Capacidades de los proveedores](../guide/vendor-capabilities.md).

---

## Elegir una habilidad o un flujo de trabajo {#choosing-a-skill-or-workflow}

Elige según la coordinación y la verificación que necesite la tarea. Si ya has seleccionado un flujo, síguelo; continúa un flujo activo salvo que lo canceles o cambies explícitamente. Para una tarea nueva sin un flujo seleccionado, usa esta guía:

| Necesidad de la tarea | Elige | Ejemplo |
|-----------------------|-------|---------|
| Un solo dominio sin coordinación entre agentes | [Habilidad individual](/docs/guide/single-skill) | Añadir un endpoint de API y probar su validación |
| Un objetivo que quieres llevar hasta el final sin elegir un flujo | `/oma-mode` | Añadir inicio de sesión a esta aplicación y seguir hasta que pasen las comprobaciones |
| Varios dominios, planificados, implementados y revisados en una sola ejecución | `/work` | Coordinar un cambio de API con sus clientes web y mobile |
| Un proceso completo de calidad solicitado explícitamente | `/ultrawork` | Ejecutar las revisiones completas de planificación, implementación, verificación, refinamiento y preparación para la publicación |

`/work` ejecuta tareas independientes en paralelo. Carga un plan utilizable o hace que el PM cree uno mediante `/plan` cuando no existe, así que no necesitas ejecutar `/plan` antes. Congela ese plan en el primer despacho, verifica cada tarea por separado, revisa el resultado con QA y envía los hallazgos CRITICAL y HIGH a un bucle de corrección; una tarea que se queda sin intentos se informa como partial o failed. Si tienes dudas, empieza con `/oma-mode`: elige entre estas rutas por ti.

Los criterios de aceptación y las pruebas también forman parte de las tareas con una sola habilidad. `/oma-mode` los registra como criterios de finalización y hace que un juez independiente vuelva a comprobar cada criterio después de cada iteración. Puede detenerse con trabajo incompleto o bloqueado cuando se aplican sus límites.

Esta tabla es una recomendación de selección, no un enrutador automático de flujos. El agente host puede recomendar un enfoque adecuado; recomendar o explicar un flujo no lo inicia. Un comando slash lo selecciona explícitamente. Cuando el hook de detección de palabras clave está habilitado, las coincidencias con palabras clave o patrones configurados también pueden activar un flujo, sujeto a sus filtros de consultas informativas. El detector no clasifica la cantidad de dominios, no comprueba si el plan está listo ni aplica la tabla como algoritmo de prioridades.

La revisión del plan reutiliza la autorización ya concedida para la tarea. Los agentes solo preguntan si falta una decisión relevante o si una acción queda fuera de ese alcance. Una revisión de preparación para la publicación no autoriza por sí misma a publicar o desplegar.

---

## Flujos de trabajo persistentes {#persistent-workflows}

Los flujos de trabajo persistentes continúan ejecutándose hasta que todas las tareas terminan. Mantienen el estado en `.agents/state/`, y el hook Stop devuelve al agente al trabajo cuando intenta detenerse antes de tiempo.

El modo persistente solo se inicia con una **invocación explícita**: el comando slash del flujo (`/ultrawork`, o una forma con namespace como `/oma:ultrawork`), o una frase que llama al flujo por su propio nombre: `"oma-mode"`, `"ultrawork"`/`"ulw"`, `"work mode"`/`"work workflow"` (también `"work 모드"`, `"oma 모드"`, `"울트라워크"`). Una frase que solo menciona el nombre ("Add a work mode toggle", "Delete the oma-mode state file") no inicia nada, y ninguna otra frase tampoco.

### /oma-mode

**Descripción:** Modo autónomo. Planteas un objetivo; él selecciona la ruta, la ejecuta sin preguntar qué flujo usar y continúa hasta que un juez independiente aprueba todos los criterios de finalización o se alcanza un límite.

**Persistente:** Sí. Archivo de estado: `.agents/state/oma-mode-state-{sessionId}.json`.

**Palabras clave de activación:**
| Idioma | Palabras clave |
|--------|----------------|
| Explícita (persistente) | "oma-mode", "oma mode", "oma 모드" |

**Pasos:**
1. **Paso 1, Leer el objetivo:** Identifica el resultado, cualquier elección o límite explícito y la condición de finalización, escrita como criterios de finalización que llevan cada uno una verificación que un juez pueda ejecutar (la comprobación que indicaste o, si no, comprobaciones derivadas del comportamiento que describiste). Los criterios quedan fijados antes de que se ejecute la primera ruta.
2. **Paso 2, Seleccionar la ruta:** Gana la primera fila que coincide: un flujo o una habilidad nombrados; una respuesta de solo lectura para una pregunta; `/debug` para un comportamiento incorrecto; `/review` para una revisión; `/plan` para solo un plan; otro flujo al que corresponde el resultado; `/ultrawork` solo cuando se solicita explícitamente; **Open-ended** (`open-ended-protocol.md`) para un cambio grande, de alta incertidumbre o transversal cuyas incógnitas impiden un plan fiable por adelantado (primero las incógnitas más arriesgadas, primero el arnés de verificación, unidades atómicas integrables); `/work` para un cambio para el que la solicitud pide un equipo o una ejecución en paralelo, o que un solo agente no puede terminar: demasiado grande para su contexto, o que necesita responsables separados que trabajen en paralelo; un único responsable para cualquier otro cambio: el subagente especialista cuyo rol tiene todas las habilidades responsables; si no, `engineer`; y esta sesión para un cambio que la solicitud describe por completo o cuando no se puede lanzar un subagente. Cuando `/work` no está disponible, el cambio va a la habilidad responsable.
3. **Paso 3, Declarar y registrar:** Imprime una línea `Route:` y registra la selección como decisión de enrutamiento. No espera confirmación.
4. **Paso 4, Ejecutar:** Sigue sin cambios el flujo, la secuencia open-ended o la habilidad seleccionados. Vuelve a enrutar con una nueva línea `Route:` cuando el trabajo resulta pertenecer a otra fila. Cada paso o unidad de la ruta se copia por su nombre en la lista de tareas y se marca como hecho, o como omitido con su motivo.
5. **Paso 5, Juzgar y continuar:** Un juez lanzado por separado con contexto nuevo ejecuta la verificación de cada criterio y registra PASS, FAIL, REGRESSED o BLOCKED. Si todos son PASS, la ejecución termina; un criterio FAIL o REGRESSED inicia la siguiente iteración solo sobre el trabajo restante. La ejecución se detiene tras 5 iteraciones (`oma verify judge` rechaza una posterior), o cuando una ruta alcanza su propio presupuesto de intentos, su límite de coste o su fecha límite; el modo nunca inicia otra ruta para sortear ese límite. Tras cada juicio, `oma verify judge` comprueba los artefactos: el informe debe estar vinculado a un recibo de ejecución `judge` finalizado cuya evidencia siga coincidiendo con el workspace, o el fallback inline debe constar registrado. Una iteración que no supera la comprobación no cuenta como juzgada.
6. **Paso 6, Informe:** Rutas seguidas, cambios, estado final de cada criterio con la evidencia del juez y lo que queda pendiente, revisado según `anti-ai-prose.md` para mantener una prosa directa y sin relleno. Después, el modo finaliza el modo persistente para que la sesión pueda detenerse. El informe incluye cada advertencia de una ejecución final de `oma verify judge`, incluida la de un juez que comparte proveedor y modelo con el implementador.

**Cuándo usar:** Cuando quieres entregar un objetivo en lugar de elegir un flujo. En hosts con un bucle nativo `/goal` (como Claude Code y Codex CLI), puedes gestionar los reintentos externos con `/goal` fijando como condición de parada que el informe del juez de `/oma-mode` apruebe todos los criterios. La publicación, el despliegue, las acciones destructivas, el gasto por encima de un presupuesto indicado y los builds siguen necesitando tu autorización.

---

### /work

**Descripción:** El flujo de equipo para el trabajo multidominio. Carga un plan utilizable o hace que el PM cree uno, despacha especialistas por nivel de prioridad, verifica cada tarea, ejecuta la revisión de QA e itera sobre los hallazgos.

**Persistente:** Sí. Archivo de estado: `.agents/state/work-state-{sessionId}.json`.

**Palabras clave de activación:**
| Idioma | Palabras clave |
|--------|----------------|
| Explícita (persistente) | "work mode", "work workflow", "work 모드", "work 워크플로우" |

La palabra `"work"` por sí sola no es un activador: es vocabulario normal ("Does this work on Windows?"). `"step by step"` y sus traducciones tampoco inician este flujo.

**Pasos:**
1. **Paso 0, ¿Hace falta un equipo?** Si un solo agente puede terminar el cambio y no pediste un equipo, lo hace la habilidad o el rol responsable. No se crean sesión, plan ni notas.
2. **Paso 1, Plan:** Fija el único [ID de sesión](../guide/multi-agent-project.md#session-id-strategy) de la ejecución: el de quien llama, el de una ejecución interrumpida, el `sid` del hook o uno nuevo. Toma `.agents/results/plan-{sessionId}.json`, y otro plan solo si lo nombraste o si su objetivo es el de esta solicitud. Si no, crea uno mediante `/plan`. Cada tarea necesita un agente, un nivel de prioridad, sus dependencias y criterios de aceptación. El plan se muestra; solo se pregunta por decisiones o permisos que falten.
3. **Paso 2, Iniciar:** Elige las referencias de habilidades de cada tarea, registra las tareas en `task-board-{sessionId}.md` o como Orca Tasks e inicia toda tarea cuyas dependencias estén terminadas: como worker de Orca dentro de Orca, como subagente nativo cuando esta sesión puede iniciar uno para la CLI del rol y, si no, con `oma agent spawn`.
4. **Paso 3, Esperar:** Espera el mensaje de que un agente ha terminado. Solo cuando el host no envía ninguno, consulta `oma agent status` a intervalos crecientes.
5. **Paso 4, Comprobar:** Para cada tarea terminada: su receipt con las comprobaciones obligatorias del plan, `oma verify agent` para el alcance, los secretos y las comprobaciones del rol, y los contratos de API que comparte.
6. **Paso 5, Fusionar:** `oma run merge` fusiona el trabajo de worktrees separados en el orden de las dependencias y lo comprueba una vez en conjunto. Como esto escribe commits en tu rama, se te pregunta una vez, antes del primer worktree. El siguiente nivel parte de ese commit.
7. **Paso 6, Revisar:** Un agente de QA revisa el resultado fusionado: seguridad (OWASP), rendimiento, accesibilidad y calidad del código. `WARNING` significa que solo hay hallazgos MEDIUM y cuenta como aprobado; los hallazgos van al informe.
8. **Paso 7, Corregir:** Registra una decisión para cada hallazgo CRITICAL y HIGH y envía la corrección al responsable del código. Una tarea tiene 3 intentos en total (o `max_attempts`) y un cambio, 2 rondas de revisión. `session.quota_cap` cuenta solo las ejecuciones de `oma agent spawn`, no los workers de Orca.
9. **Paso 8, Informe:** Actualiza el seguimiento en `docs/plans/work/`, verifica opcionalmente la documentación (`docs.auto_verify`) y enumera lo completado, lo parcial y lo fallido.

```mermaid
flowchart TD
  T{"Step 0: can one agent finish it?"} -->|yes| SOLO(["Owning skill or role; no session, plan, or notes"])
  T -->|no| P["Step 1: take the plan of this request, or create it with /plan"]
  P --> D["Step 2: start every task whose dependencies are done; Orca worker, native subagent, or oma agent spawn --task-id"]
  D --> W["Step 3: wait for the message of each agent"]
  W --> C{"Step 4: receipt, oma verify agent, API contracts"}
  C -->|pass| M["Step 5: merge the worktrees of the tier, check once"]
  M -->|"tasks left"| D
  M -->|"no task left"| Q{"Step 6: one QA review of the merged result"}
  Q -->|"PASS or WARNING"| R(["Step 8: update the tracker, final report"])
  Q -->|"FAIL: CRITICAL or HIGH"| L{"Step 7: attempt and review round left?"}
  C -->|fail| L
  L -->|"yes: fix the cause, or try two hypotheses"| D
  L -->|no| STOP(["keep the results; report partial or failed"])
```

**Dentro de Orca:** cuando la sesión se ejecuta en [Orca](https://github.com/stablyai/orca) (el entorno tiene `ORCA_CLI_COMMAND` u `ORCA_TERMINAL_HANDLE`), cada agente es un worker de Orca iniciado con `orca orchestration worker-start --agent <vendor>`, en cualquier proveedor que Orca tenga instalado. Cada worker registra su propio recibo de `oma agent begin`/`verify`/`finish`, y los workers de QA son de solo lectura por instrucción. Consulta [Ejecución en paralelo](./parallel-execution.md#inside-orca).

**Archivos leídos:** `.agents/results/plan-{sessionId}.json`, `.agents/oma-config.yaml`, archivos de progreso y resultados de ámbito de ejecución y registros de verificación estructurados de ejecución.
**Archivos escritos:** estado de sesión y task board de ámbito de ejecución en el almacén de memoria configurado, registros de verificación y declaraciones de resultados estructuradas y el informe final.

**Cuándo usar:** Funcionalidades que abarcan varios dominios, o ejecutar un plan que `/plan` ya escribió: planifica cuando hace falta, construye en paralelo, verifica cada tarea y revisa el resultado en una sola ejecución.

---

### /ultrawork

**Descripción:** Flujo centrado en la calidad: `/work` más un máximo de diez revisiones aisladas, tantas como el cambio necesite. Tiene 5 fases. Cada fase tiene una puerta que debe pasar antes de continuar.

**Persistente:** Sí. Archivo de estado: `.agents/state/ultrawork-state-{sessionId}.json`.

**Palabras clave de activación:**
| Idioma | Palabras clave |
|--------|----------------|
| Explícita (persistente) | "ultrawork", "ulw", "울트라워크" |

**Fases y revisiones:**

| Fase | Revisiones | Cuándo corresponde |
|---|---|---|
| **PLAN** | Integridad, simplicidad | El plan tiene más de una tarea para el trabajo |
| **IMPL** | Ninguna; los agentes de desarrollo trabajan en paralelo | – |
| **VERIFY** | Alineación, seguridad (OWASP), regresiones | Siempre |
| **REFINE** | Reutilización, consistencia, calidad (lint, tipos, cobertura); después, el agente de refactorización limpia el código | Más de 50 líneas cambiadas |
| **SHIP** | Flujos de usuario | El cambio afecta a pantallas, rutas o textos que ve el usuario |
| **SHIP** | Publicación | El cambio afecta a migraciones, secretos o al despliegue |

Un subagente revisor propio, con contexto nuevo, hace las revisiones de una fila ([revisión entre contextos](../getting-started/glossary.md#cross-context-review-ccr)). `.agents/results/reviews-{sessionId}.json` indica para cada fila si corresponde y por qué. El agente PM no revisa su propio plan inline. Los revisores no ejecutan comprobaciones. Antes de cada fase, la sesión ejecuta una vez lo que necesitan (pruebas y auditoría; después, lint, tipos y cobertura) y les entrega la salida. Antes de SHIP_GATE, `oma verify reviews` comprueba que cada revisión necesaria tenga una ejecución propia terminada.

**Definiciones de las puertas:**
- **PLAN_GATE:** Plan documentado, suposiciones enumeradas, alternativas consideradas, sobreingeniería descartada y alcance autorizado.
- **IMPL_GATE:** Pasan las comprobaciones y pruebas aplicables que no emiten archivos, solo se modifican los archivos planificados y se registra la evidencia de línea base de los experimentos reales. Las comprobaciones de build solo se ejecutan cuando se solicitan explícitamente.
- **VERIFY_GATE:** La implementación coincide con los requisitos, cero CRITICAL, cero HIGH, sin regresiones y se cumplen los objetivos de medición aplicables del proyecto.
- **REFINE_GATE:** Se siguen las reglas de mantenibilidad del proyecto, se capturaron oportunidades de integración, se verificaron efectos secundarios, se limpió el código y no queda ninguna regresión sin resolver.
- **SHIP_GATE:** Pasan las comprobaciones de calidad, se verifica UX, se resuelven los problemas relacionados, se completa la lista de preparación para el despliegue y se cumplen los objetivos de medición aplicables del proyecto con evidencia actual. Reutiliza la autorización existente; publicar o desplegar requiere autorización para esa acción.

**Comportamiento ante el fallo de una puerta:**
- Vuelve al paso correspondiente y corrige la causa: un reintento con los hallazgos si la causa se conoce, o dos hipótesis distintas en paralelo si no se conoce.
- Límites: tras un fallo de PLAN, el plan solo puede cambiar antes del primer despacho de tareas (después es inmutable). En cada fase, una tarea tiene 3 intentos en total (o `max_attempts`) y un cambio, 2 rondas de revisión. `session.quota_cap` cuenta solo las ejecuciones de `oma agent spawn`. Al llegar a un límite, el flujo se detiene, conserva los resultados e informa `partial` con las comprobaciones que siguen fallando.

```mermaid
flowchart TD
  S1["Write the plan JSON, cleanup included"] --> PR["plan review, when due: completeness, simplicity"]
  PR --> PG{"PLAN_GATE"}
  PG -->|"fail, before first dispatch"| S1
  PG -->|pass| S4["Implementation agents in parallel, then decide which reviews are due"]
  S4 --> IG{"IMPL_GATE"}
  IG -->|"fail: only the failed tasks"| S4
  IG -->|pass| VR["verify review, always: alignment, safety, regression"]
  VR --> VG{"VERIFY_GATE"}
  VG -->|"fail: root-cause fix"| S4
  VG -->|pass| RF["refine review, when due: reuse, consistency, quality; then the Refactor Agent"]
  RF --> RG{"REFINE_GATE"}
  RG -->|"fail: re-spawn Refactor Agent"| RF
  RG -->|"pass, or not due"| SR["flow and release reviews, when due"]
  SR --> SG{"SHIP_GATE"}
  SG -->|"fail: back to the phase of the fault"| S4
  SG -->|pass| DONE(["Final results; optional oma docs verify"])
  PG & IG & VG & RG & SG -->|"attempts or review rounds used up"| STOP(["Stop: keep the results, report partial"])
```

**Mejoras condicionales:** comparaciones de métricas definidas, decisiones y evidencia de experimentos, exploración de hipótesis con presupuesto y lecciones respaldadas por causas reutilizables.

**Cuándo usar:** Un proceso completo de revisión antes de decidir si el resultado está listo para publicar. El flujo registra comprobaciones y hallazgos; no toma por ti la decisión de preparación para producción.

---

## Flujos de trabajo no persistentes

### /plan

**Descripción:** Desglose de tareas dirigido por PM. Analiza requisitos, selecciona el stack tecnológico, descompone tareas priorizadas con dependencias y define contratos de API.

**Palabras clave de activación:** Ninguna. Inícialo con `/plan`. El hook de palabras clave no abre este flujo desde una frase.

**Pasos:** Recopilar requisitos -> Analizar viabilidad técnica (análisis de código con MCP) -> Evaluar complejidad (Simple/Medium/Complex) -> Definir contratos de API (si cruza fronteras) -> Descomponer en tareas -> Mostrar el plan -> Guardar artefactos del plan (JSON legible por máquina y tracker Markdown legible por humanos para Medium/Complex).

**Salida:** `.agents/results/plan-{sessionId}.json` y, para Medium/Complex, `docs/plans/work/{NNN}-{name}.md` con tabla de tareas, registro de decisiones y notas de progreso. El ciclo de vida se sigue mediante el campo `Status` de la cabecera Markdown (`Active` -> `Completed`); los planes no se mueven entre carpetas. Los enfoques seleccionados mediante `/brainstorm` se guardan en `docs/decisions/{NNN}-{name}.md`.

**Ejecución:** Inline (sin generar subagentes). Lo consume `/work`, que actualiza el tracker una vez, al final de la ejecución.

---

### /brainstorm

**Descripción:** Ideación orientada al diseño. Explora la intención, aclara restricciones, propone enfoques y produce un documento de diseño aprobado antes de planificar.

**Palabras clave de activación:** Ninguna. Inícialo con `/brainstorm`. El hook de palabras clave no abre este flujo desde una frase.

**Pasos:** Explorar el contexto del proyecto (análisis MCP) -> Hacer preguntas de aclaración (una por vez) -> Proponer 2-3 enfoques con compromisos -> Presentar el diseño sección por sección (con aprobación del usuario en cada paso) -> Ronda de revisión a ciegas -> Guardar el enfoque seleccionado en `docs/decisions/{NNN}-{name}.md` y actualizar `docs/decisions/index.md` -> Transición: sugerir `/plan`.

**Reglas:** No implementar ni planificar antes de aprobar el diseño. No producir código. YAGNI.

---

### /architecture

**Descripción:** Flujo de arquitectura de software que diagnostica problemas de arquitectura, selecciona el método de análisis correcto (enrutamiento diagnóstico / design-twice / ATAM / CBAM / ADR), compara opciones, sintetiza aportes de las partes interesadas y produce una recomendación, revisión o ADR.

**Palabras clave de activación:** Ninguna. Inícialo con `/architecture`. El hook de palabras clave no abre este flujo desde una frase.

**Pasos:** Enmarcar la decisión (arquitectura nueva / revisión / análisis de compromisos / priorización de inversiones / redacción de ADR) -> Seleccionar metodología mediante enrutamiento diagnóstico -> Analizar la arquitectura actual con `oma-code` (`code_symbols`, `code_definition`, `code_references`) -> Sintetizar los aportes de las partes interesadas (solo cuando el alcance transversal lo justifique) -> Producir la recomendación con suposiciones, compromisos, riesgos y pasos de validación explícitos -> Pasar a `/plan` cuando se requiera implementación.

**Reglas:** No escribas código de implementación ni planes de tareas en este flujo. Pasa a `/plan` después de decidir la arquitectura. Usa herramientas MCP durante todo el flujo; no las sustituyas por lecturas de archivos sin procesar o grep.

**Cuándo usar:** Decisiones de arquitectura del sistema, límites de módulos/servicios/propiedad, priorización de refactorizaciones, redacción de ADR e investigación de problemas arquitectónicos (amplificación de cambios, dependencias ocultas y APIs incómodas).

---

### /deepinit

**Descripción:** Escribe el AGENTS.md que necesita un código existente: comandos, decisiones con sus motivos y lo que está prohibido. Otros documentos, como ARCHITECTURE.md o una base de conocimiento en `docs/`, se escriben cuando los pides.

**Palabras clave de activación:** Ninguna. Inícialo con `/deepinit`. El hook de palabras clave no abre este flujo desde una frase.

**Pasos:** Preparación -> Buscar lo que el código no dice (comandos, decisiones y sus motivos, patrones prohibidos, diferencias con lo habitual del framework) -> Escribir AGENTS.md (menos de 100 líneas) -> Escribir los otros documentos que pidas (ARCHITECTURE.md, AGENTS.md de frontera, `docs/`) -> Comprobar e informar (sin enlaces muertos, límites de líneas).

**Salida:** AGENTS.md. A pedido: ARCHITECTURE.md, archivos AGENTS.md para los paquetes del monorepo y documentos en `docs/` como decisiones, planes y CODE-REVIEW.md.

---

### /review

**Descripción:** Pipeline completo de revisión QA. Auditoría de seguridad (OWASP Top 10), análisis de rendimiento, comprobación de accesibilidad (WCAG 2.2 AA) y revisión de calidad de código.

**Palabras clave de activación:** Ninguna. Inícialo con `/review`. El hook de palabras clave no abre este flujo desde una frase.

**Pasos:** Identificar el alcance -> Comprobaciones de seguridad automatizadas (`npm audit`, `bandit` o el equivalente del stack) -> Revisión de seguridad manual (OWASP Top 10) -> Análisis de rendimiento -> Revisión de accesibilidad (WCAG 2.2 AA) -> Revisión de calidad de código -> Escribir el informe QA en `.agents/results/result-review-{sessionId}.md`.

**Alcance:** El alcance procede de la solicitud: archivos concretos, una rama de funcionalidad, una PR o todo el proyecto. Una PR o rama se compara mediante diff con su rama base. Si no se indica alcance, el flujo revisa los cambios actuales sin confirmar y los de la rama e indica esa suposición; solo pregunta cuando no hay nada a lo que acotar.

**Bucle opcional de corrección y verificación** (con `--fix`): después del informe QA, genera agentes de dominio para corregir problemas CRITICAL/HIGH, vuelve a ejecutar QA, con 2 rondas de revisión como máximo.

**Delegación:** Para alcances grandes, delega la revisión en un subagente QA generado.

---

### /security

**Descripción:** Ejecuta la habilidad `oma-security` para código fuente, habilidades de agentes o componentes MCP. El flujo selecciona el motor adecuado, registra su cobertura y sus evidencias, valida los hallazgos y aplica una puerta de CI configurada. Una prueba de penetración de un despliegue web de prueba acotado solo se ejecuta ante una solicitud explícita de ARTEX, contra una plataforma ARTEX aportada por el usuario y que haya sido revisada.

**Punto de entrada:** `/security`. El hook de palabras clave no abre este flujo desde una frase. Dentro del flujo, el objetivo y la intención deciden cómo se comprueba. Un escaneo de repositorio selecciona solo código fuente; los escaneos de habilidades, MCP y runtime no se añaden por implicación.

**Objetivos y motores:**

| Objetivo | Motor |
|----------|-------|
| Código fuente | Por defecto el agente lee el código; Cloudflare `security-audit`, Vercel Deepsec o Cisco AI Deep SAST cuando el usuario nombra uno o acepta el coste |
| Paquete de habilidades de agente | Cisco Skill Scanner |
| Componente o servidor MCP | Cisco MCP Scanner |
| Despliegue web de prueba (prueba de penetración en runtime) | Ninguno por defecto. ARTEX solo bajo solicitud explícita, sobre una plataforma ARTEX revisada y aportada por el usuario, dentro del objetivo y el alcance de ejecución autorizados |

Las pruebas de runtime no tienen un motor incluido: la habilidad no instala, compila ni despliega una plataforma ARTEX. Sin una solicitud explícita de ARTEX, un despliegue web de prueba concreto y una plataforma revisada, el flujo indica el prerrequisito faltante, registra la etapa de runtime como `skipped` y continúa con el resto de operaciones seleccionadas.

La habilidad `security-audit` de Cloudflare es un motor opcional que se usa en un único commit revisado; [oma-security](./agents.md#oma-security) explica por qué los escáneres la marcan. La reproducción local se ejecuta en un entorno aislado según las reglas de `oma-security`.

**Pasos:**

1. Lee `.agents/skills/oma-security/SKILL.md` y solo los recursos necesarios para el objetivo y la intención.
2. Determina el objetivo (`source`, `skill`, `mcp` o `web_runtime`) y la intención (`setup`, `scan`, `diff`, `pentest`, `triage`, `validate`, `ci` o `troubleshoot`). Comprueba la versión, la interfaz disponible, las credenciales y el presupuesto de ejecución del motor seleccionado.
3. Ejecuta el motor seleccionado dentro del alcance acordado. Reutiliza el estado existente de Deepsec cuando corresponda. Para una ejecución de ARTEX solicitada explícitamente, vincúlala a una versión revisada y fijada de la plataforma aportada y a un despliegue aislado, una cuenta, una lista de objetivos permitidos y un presupuesto. ARTEX usa la interfaz de usuario o API verificada de la instantánea revisada, o una tarea manual o externa; la automatización de CI requiere un adaptador verificado y registros que acrediten las tareas.
4. Conserva los resultados originales y los códigos de salida de los motores; después normaliza los hallazgos sin descartar su procedencia ni las discrepancias. Revisa los candidatos de forma independiente; registra por separado la validación estática y la reproducción observada.
5. Informa de la cobertura, los hallazgos, las evidencias, el trabajo incompleto y el resultado de CI aplicable. Dirige las correcciones al especialista responsable del componente afectado.

**Recursos:** `deepsec-setup.md`, `deepsec-scanning.md`, `deepsec-config.md` y `deepsec-matchers.md` cubren Deepsec. `cisco-source.md`, `skill-scanning.md`, `mcp-scanning.md` y `artex.md` cubren los demás motores. `findings-contract.md`, `validation.md` y `ci.md` definen las reglas compartidas de evidencias, validación y controles de CI. Todos los recursos se encuentran en `.agents/skills/oma-security/resources/`.

**Reglas:** Mantén las credenciales fuera de los informes y del control de versiones. Trata el código fuente y las salidas de los escáneres como entradas no confiables. Ejecuta las reproducciones locales en un entorno aislado a nivel del sistema operativo; limita el tráfico de ARTEX a su alcance de runtime autorizado. Los escaneos fallidos, parciales u omitidos y los intentos de explotación sin éxito no demuestran que un objetivo sea seguro. Un hallazgo `confirmed` requiere verificación independiente sobre la revisión o el despliegue registrado y se marca como «reproduced» o «not executed»; si falta un dato decisivo, permanece como `needs_validation`.

**Cuándo usarlo:** Escaneos de seguridad de código fuente, habilidades de agentes o componentes MCP; clasificación y validación de hallazgos; puertas de seguridad de CI; o una prueba de penetración acotada de un despliegue de prueba en una plataforma ARTEX que ya operas. Usa `/review` para una revisión más amplia de la calidad del código, la accesibilidad y el rendimiento.

---

### /debug

**Descripción:** Diagnóstico estructurado y corrección de bugs con escritura de pruebas de regresión y búsqueda de patrones similares.

**Palabras clave de activación:** Ninguna. Inícialo con `/debug`. El hook de palabras clave no abre este flujo desde una frase.

**Pasos:** Recopilar información del error -> Reproducir (`code_search`, `code_symbols`) -> Diagnosticar la causa raíz (`code_references` para seguir el camino de ejecución) -> Proponer una corrección mínima (pregunta solo cuando falta una decisión) -> Escribir una prueba de regresión que falle y aplicar la corrección -> Buscar patrones similares (puede generar un subagente debug-investigator si el alcance supera 10 archivos) -> Guardar el reporte del bug en `.agents/results/bugs/`.

**Criterios para generar un subagente:** El error cruza varios dominios, el alcance supera 10 archivos o se necesita seguir dependencias profundas.

---

### /design

**Descripción:** Delimita una tarea de diseño, selecciona la guía de diseño aplicable y entrega hallazgos, `DESIGN.md`, una dirección de rediseño o tokens de diseño mediante `oma-design`. El flujo no escribe código de implementación; la implementación se entrega a `oma-frontend` o `oma-mobile`. Se ejecuta inline (sin generar subagentes).

**Palabras clave de activación:** Ninguna. Inícialo con `/design`. El hook de palabras clave no abre este flujo desde una frase.

**Pasos:**

1. **Cargar la habilidad:** Lee `.agents/skills/oma-design/SKILL.md` y `resources/execution-protocol.md`. La habilidad es responsable de la selección del proveedor de diseño, del contrato de diseño del proyecto y de la evidencia de entrega; el flujo secuencia sus operaciones y no añade reglas visuales propias.
2. **Establecer el alcance y el contexto:** Clasifica el resultado solicitado: hallazgos (una auditoría), un documento de sistema de diseño, una dirección de rediseño o tokens. Lee la solicitud, el `DESIGN.md` existente, `.design-context.md` cuando existe, el material de marca, los idiomas admitidos y la UI afectada. Para un sitio o una aplicación existentes, carga `redesign-protocol.md` y establece Preserve u Overhaul antes de proponer cambios. El flujo solo pregunta por una decisión que cambia sustancialmente el resultado y que ni la solicitud, ni los artefactos ni el código base responden. `.design-context.md` solo se crea o actualiza cuando un análisis exploratorio sustantivo fundamentó la decisión.
3. **Seleccionar la guía y reunir referencias:** Selecciona un proveedor de diseño para la operación mediante `external-design-skills.md` (Interface Design, Taste o Impeccable). Una tarea solo de documentación o de contrato de tokens permanece local. Los insumos opcionales se cargan solo cuando la tarea los requiere: una semilla de proveedor solicitada (`getdesign-fetcher.md`), una operación de Stitch solicitada (`stitch-integration.md`), imágenes y placeholders (`asset-strategy.md`) o una superficie construida en torno a una tabla o cuadrícula de datos (`data-grid.md`). Una integración no disponible se informa como límite de evidencia, no se sustituye silenciosamente.
4. **Decidir la dirección:** Aplica la guía seleccionada a la evidencia del proyecto. Solo se presentan direcciones alternativas cuando una decisión pendiente afecta sustancialmente al resultado; una dirección y una autorización existentes bastan cuando ya lo resuelven.
5. **Producir el artefacto:** Un sistema de diseño crea o actualiza `DESIGN.md` según `design-md-spec.md`: los tokens de diseño en el front matter (formato DESIGN.md de Google), después sus secciones y la Agent Prompt Guide. Los tokens siguen `design-tokens.md` y asignan roles semánticos al sistema de tokens y formato de tema existentes del proyecto. Una auditoría devuelve hallazgos con la ubicación inspeccionada, la evidencia, el efecto y la recomendación, sin editar nada.
6. **Verificar y hacer el handoff:** Ejecuta las comprobaciones aplicables de `checklist.md` e indica qué se inspeccionó. Informa de los artefactos entregados, la ruta seleccionada y su procedencia, los resultados de la verificación y los límites restantes, y después entrega la implementación a `oma-frontend` (web) u `oma-mobile` (nativo).

**Restricciones:** Toda dirección se mantiene dentro de la marca del proyecto, la cobertura de fuentes CJK donde esos idiomas están admitidos, el stack de implementación existente, el comportamiento responsive desde el viewport más pequeño admitido y WCAG AA salvo que el proyecto fije un objetivo más estricto. Las comprobaciones que requieren una implementación renderizada se especifican, pero quedan sin ejecutar en el trabajo solo documental.

---

### /scm

**Descripción:** Genera Conventional Commits con división automática por funcionalidad.

**Palabras clave de activación:** Ninguna (excluido de la autodetección).

**Pasos:** Analizar cambios (git status, git diff) -> Separar funcionalidades (si hay más de 5 archivos con alcance o tipo distinto) -> Determinar tipo (feat/fix/refactor/docs/test/chore/style/perf) -> Determinar alcance (módulo modificado) -> Escribir descripción (imperativo, < 72 caracteres) -> Ejecutar el commit inmediatamente (sin pedir confirmación).

**Reglas:** Nunca uses `git add -A`. Nunca hagas commit de secretos. Usa HEREDOC para mensajes multilínea. Añade un trailer de coautor solo cuando la configuración efectiva `scm.co_author` lo habilite y proporcione ambos valores.

---

### /convert

**Descripción:** Convierte un archivo de un formato a otro y enruta por categoría de medio. Los **documentos** (PDF mediante `opendataloader-pdf`/`oma-pdf`; HWP/HWPX/HWPML/DOCX/XLSX/PPTX mediante `kordoc`/`oma-hwp`) se extraen a Markdown. Los archivos de **imagen**, **vídeo** y **audio** se transcodifican al formato de destino con `ffmpeg` (ya disponible para `oma-video`).

**Palabras clave de activación:** Ninguna (se invoca explícitamente con una ruta de archivo).

**Pasos:** Validar la entrada y enrutar por categoría (documento `.pdf`/`.hwp*`/`.docx`/`.xlsx`/`.pptx`; imagen `.jpg`/`.png`/`.webp`/…; vídeo `.mp4`/`.mov`/…; audio `.mp3`/`.wav`/…) -> Resolver el formato de destino (documento por defecto = Markdown; medio = `--to` explícito) -> Convertir (PDF: `uvx opendataloader-pdf`, PDF escaneado con kordoc u OCR híbrido; HWP/Office: `bunx kordoc@latest --table-format gfm`; medios: `ffmpeg`) -> Verificar (leer Markdown / `ffprobe` de medios) -> Informar el formato origen→destino y las decisiones de calidad o códec.

**Reglas:** Enruta por categoría: nunca ejecutes un convertidor de documentos sobre un medio ni viceversa. La salida se ubica por defecto en el mismo directorio del archivo de entrada. Informa las decisiones de calidad o códec de los medios (la transcodificación no es sin pérdidas). No omitas pasos. El idioma de respuesta sigue `.agents/oma-config.yaml`.

**Cuándo usar:** Convertir documentos PDF, de la familia HWP u Office a Markdown para ingesta LLM/RAG, o transcodificar imágenes (jpg→webp/png), vídeo (mov→mp4, mp4→gif) y audio (wav→mp3) entre formatos.

---

### /docs

**Descripción:** Detecta drift y sincroniza documentación mediante `oma-docs`. El modo verify encuentra referencias rotas en todo el Markdown del repositorio (glob predeterminado `**/*.{md,mdx}`); el modo sync propone parches por documento para la documentación afectada por un diff de Git. El modo `i18n` enumera traducciones obsoletas o ausentes, y el modo `lint` revisa el estilo de la documentación traducida. Se ejecuta inline (sin generar subagentes); todos los proveedores invocan directamente `oma docs`.

**Palabras clave de activación:** Ninguna. Inícialo con `/docs`. El hook de palabras clave no abre este flujo desde una frase.

**Pasos:** Detectar el modo (`verify` por defecto; `sync` si el prompt menciona sync o proporciona un rango de diff; `i18n` para traducciones obsoletas o ausentes; `lint` para el estilo de la documentación traducida) -> Preflight (`command -v oma`; para sync confirma un diff utilizable y recurre a `HEAD~1..HEAD`) -> Verify: `oma docs verify --json` (salida `0` limpia, `1` con referencias rotas), Sync: `oma docs sync --json` contra el rango, i18n: `oma docs i18n --json` o lint: `oma docs lint --json` -> Sintetizar hallazgos conforme al contrato del host LLM (verify: agrupar por CRITICAL/HIGH/MEDIUM/LOW con correcciones concretas; sync: redactar parches unified-diff mínimos) -> Decidir primero sobre cada parche sync: una petición de actualizar la documentación cubre los parches de su alcance; para los demás y para las decisiones abiertas, preguntar (`[y] apply [n] skip [d] show diff [s] show full proposal`) -> Registrar una sola decisión para toda la ejecución, aplicar los parches y regenerar el índice una vez mediante `oma docs verify --json` -> Informar del modo, recuentos por tipo y punteros a `docs/generated/doc-refs.json` / `url-drift.json`.

**Reglas:** Aplica un parche sync solo si la petición lo cubre o el usuario lo aprueba. Los modos `i18n` y `lint` solo informan: las traducciones las corrige `oma-translation`, y solo cuando los cambios están autorizados. Nunca modifiques `.agents/` (protección SSOT). Si falta `oma docs`, muestra una indicación de instalación y termina; no recurras a grep manual.

**Archivos leídos:** Markdown objetivo (`**/*.{md,mdx}` o el glob solicitado), `git diff` para los `changedFiles` de sync.
**Archivos escritos:** `docs/generated/doc-refs.json` (siempre lo regenera verify), `docs/generated/url-drift.json` (cuando se ejecuta la comprobación de URLs), parches de documentación aprobados (en sync).

**Cuándo usar:** Comprobar si la documentación sigue coincidiendo con el código actual (rutas de archivos, comandos CLI, claves de configuración, variables de entorno) o proponer parches después de un cambio de código.

---

### /recap

**Descripción:** Recapitulación diaria o de período mediante `oma-recap`. Resuelve una fecha o ventana a partir del lenguaje natural, invoca `oma recap --json` sobre historiales de varias herramientas de IA (Grok, Claude, Codex, Qwen, Cursor y Antigravity), delega el análisis de temas y el formato Markdown a la habilidad y comunica un TL;DR junto con la ruta guardada. Se ejecuta inline (sin generar subagentes); todos los proveedores invocan directamente `oma recap`.

**Palabras clave de activación:** Ninguna. Inícialo con `/recap`. El hook de palabras clave no abre este flujo desde una frase.

**Pasos:** Detectar el modo y resolver la ventana (`daily` por defecto con hoy; `period` para un periodo natural como "this week" o uno móvil como "지난 7일") -> Extraer un filtro `--tool` solo cuando el usuario nombre herramientas explícitamente (`grok, claude, codex, qwen, cursor, antigravity`) -> Ejecutar `oma recap --json` (daily: `--date YYYY-MM-DD`; periodo natural o rango de fechas: `--since` / `--until`; periodo móvil: `--window 7d` / `30d`) -> Sintetizar y guardar según el contrato de la habilidad (umbral temático de 15 minutos, plantilla diaria o de varios días) -> Informar un TL;DR de 3 viñetas y la ruta de guardado.

**Reglas:** Nunca modifiques `.agents/` (protección SSOT). Nunca traduzcas automáticamente términos técnicos (nombres de proyecto, nombres de herramientas, flags CLI) en el recap guardado. No inventes un recap si no hay fuentes.

**Archivos leídos:** Historiales de conversaciones de herramientas de IA (mediante `oma recap`).
**Archivos escritos:** `.agents/results/recap/{date}.md` o `.agents/results/recap/{start}~{end}.md`.

**Cuándo usar:** Resumir el trabajo realizado en herramientas de IA durante un día o un período (semana/mes), opcionalmente filtrado por herramientas concretas.

---

### /stack-set

**Descripción:** Detecta automáticamente el stack tecnológico del proyecto y genera referencias específicas del lenguaje para la habilidad de dominio resuelta. Los manifiestos de backend enrutan a `oma-backend`; los stacks mobile (Swift/iOS mediante `Package.swift`/`.xcodeproj`, Kotlin/Android mediante `settings.gradle.kts`, Flutter mediante `pubspec.yaml`, React Native mediante `package.json` + react-native) enrutan a `oma-mobile`; los manifiestos de frontend (Angular, Next.js, React, Vue, Svelte) enrutan a `oma-frontend`. Si se detecta más de un dominio y la solicitud no nombra ninguno, el flujo pregunta cuál configurar.

**Palabras clave de activación:** Ninguna (excluido de la autodetección).

<!-- oma-docs:ignore-start -->
**Pasos:** Detectar (`oma stack detect --json` lee los manifiestos de cada carpeta) -> Presentar (mostrar cada parte y preguntar solo por lo que no está claro) -> Generar (`stack/stack.yaml`, `stack/tech-stack.md`, `stack/snippets.md` con 8 patrones obligatorios y, para backend, `stack/api-template.*`; un stack mobile guarda su snippet de servicio de API o repositorio en `stack/snippets.md`) -> Verificar.
<!-- oma-docs:ignore-end -->

**Salida:** Archivos en el directorio `stack/` de la habilidad de dominio resuelta (por ejemplo, `.agents/skills/oma-backend/stack/` o `.agents/skills/oma-mobile/stack/`). No modifica `SKILL.md` ni `resources/`.

---

### /video

**Descripción:** Ejecuta de principio a fin la habilidad `oma-video`: brief → guion → narración → visuales → subtítulos → render-spec → compositor HyperFrames gestionado (o MoneyPrinterTurbo). El flujo crea un directorio de ejecución reproducible y emite un `.mp4` real solo después de que el compositor y las comprobaciones de `ffprobe` pasan. La configuración de proveedores permite fallbacks sin clave; si falla un compositor o la toolchain, la ejecución sigue fallando. Se ejecuta inline (sin generar subagentes).

**Palabras clave de activación:** Ninguna. Inícialo con `/video`. El hook de palabras clave no abre este flujo desde una frase.

**Pasos:**
1. **Resolver el brief y el modo:** Elige `shorts` (9:16), `explainer` (16:9) o `demo` (una grabación de pantalla humana proporcionada con `--capture`); aplica los valores por defecto del modo, que los flags pueden sobrescribir.
2. **Componer el guion:** El agente escribe las escenas y la narración y las pasa con `--script <path>`. Sin ese archivo, la CLI arma un esquema determinista a partir del brief. No llama a ningún LLM.
3. **Sintetizar recursos:** Narración mediante `oma-voice`, visuales mediante `oma-image` por defecto, alineación de subtítulos sin clave y, para `demo`, la grabación humana ingerida. Un frame de `oma-slide` solo se usa en una escena cuyo `visual.ref` nombra un directorio de presentación existente; los visuales de stock (Pexels) se alcanzan con `--visual stock` cuando su clave está configurada. `--source web --url` añade solo contexto de URL; la CLI no abre ni graba un navegador. Cada proveedor recurre a un fallback determinista.
4. **Crear el render-spec:** Escribe `render-spec.json` (la frontera de determinismo) y los recursos en el directorio de ejecución.
5. **Renderizar:** Genera el proyecto HyperFrames gestionado (o MoneyPrinterTurbo) como subproceso. Un fallo normal del compositor o de la toolchain hace fallar la ejecución; el placeholder determinista solo está disponible mediante la ruta explícita de mock/test (`OMA_VIDEO_MOCK=1`). Una ejecución `demo` necesita `--polish` para pasar la captura por la composición `Demo`, donde se enmascara la información personal; sin ello, el MP4 de salida es la captura en bruto sin enmascarar.

**Salida:** Un directorio de ejecución en `.agents/results/videos/{timestamp}-{shortid}-{mode}/` con `script.json`, `render-spec.json`, `timing.json`, `captions.{srt,vtt}`, `audio/`, `visuals/`, `{composition}.mp4` y `manifest.json`. Consulta la [guía de generación de vídeo](../guide/video-generation.md).

---

### /schedule

**Descripción:** Registra y gestiona trabajos de agentes basados en tiempo mediante los comandos `oma schedule <action>`. Los trabajos viven en un registro global (`~/.oma/schedule/`) y se ejecutan mediante el planificador nativo del sistema (launchd en macOS, temporizadores de usuario systemd en Linux, schtasks en Windows o crontab como fallback POSIX); cada ejecución vuelve a entrar en el harness mediante `oma agent spawn`.

**Palabras clave de activación:** Ninguna (flujo invocado con slash para trabajos temporizados `oma schedule <action>`).

**Pasos:** Resolver la intención (add / list / remove / sync) -> Analizar la programación (`--cron` explícito o lenguaje natural mediante `--every`) -> Registrar con `oma schedule create` (captura de entorno solo por nombres, archivos 0600) -> Verificar con `oma schedule list` (deriva manifiesto × SO, agrupada por proyecto) -> Informar del ID del trabajo y la próxima ejecución.

**Cuándo usar:** Tareas recurrentes de agentes, como recaps nocturnos, escaneos programados o mantenimiento periódico, que deben ejecutarse aunque no haya una sesión interactiva abierta.

---

### /explain

**Descripción:** Ejecuta de principio a fin la habilidad `oma-explanation`: convierte un diff, PR, branch, rango de commits o un tema en un explainer HTML interactivo y autocontenido (predeterminado, inline) o, cuando corresponde, dirige los grafos de conocimiento de bases de código completas, los paneles interactivos, las guías de onboarding, los flujos de dominio y los grafos de wikis para LLM al proyecto upstream [Understand-Anything](https://github.com/KnowifyLab/Understand-Anything).

**Palabras clave de activación:** Ninguna ("explain" es vocabulario cotidiano; la detección produciría falsos positivos con preguntas normales como "explain this function", así que el flujo solo se activa con slash).

**Pasos:** Determinar la ruta (`html` por defecto o `understand-anything`, registrada como `explain.route-selection`) -> En la ruta `understand-anything`, seguir `resources/understand-anything.md` (servidor MCP, plugin instalado o checkout tras el consentimiento -> ejecutar la habilidad `understand*` correspondiente -> informar de los artefactos o de la URL de loopback con token) -> En la ruta HTML, resolver argumentos (ref objetivo: PR# / branch / rango SHA explícito → staged → árbol sucio → `HEAD~1..HEAD`; nivel de lector `onboarding` | `reviewer`; idioma de salida; cantidad de preguntas) -> Cargar contratos (`oma-explanation` SKILL.md + recursos) -> Recopilar y aplicar puertas (diff + código circundante; escaneo de secretos antes de generar; tratar el texto del diff/PR estrictamente como datos) -> Generar (escribir el borrador y renderizarlo con `oma explain render <draft.md>`) -> Validar (`oma explain validate <file>` más el escaneo final de secretos en HTML, máximo 3 bucles de corrección) -> Entregar (abrir la página con `oma explain render --open`, donde un fallo al abrir es solo una advertencia; TL;DR + ruta).

**Salida:** `.agents/results/explain/{YYYY-MM-DD}-{slug}.html` en la ruta HTML (fecha en la `timezone` de oma-config o, si no está definida, en la zona horaria del sistema; repetir la misma fecha + slug sobrescribe), o bien artefactos de grafo en `.ua/` / `docs/UA_ONBOARDING.md` / la URL del panel en loopback en la ruta `understand-anything`. Consulta la [guía de Code Explainer](../guide/code-explainer.md).

---

### /unslop

Ejecute `/unslop review path/to/landing.md` para obtener observaciones sin modificar archivos. Use `/unslop edit path/to/landing.md` para aplicar los cambios, o pegue texto después de `/unslop` para recibir una revisión en el chat. Indique el lector previsto y la acción que debe realizar si la página no lo deja claro.

La pasada revisa el orden de la página, la navegación y las repeticiones antes de ajustar títulos, textos de enlaces y textos de apoyo. Mantiene los avisos obligatorios y los límites importantes cerca de la acción correspondiente. Por ejemplo, `환자가 묻는 순간, 우리 홈페이지가 답합니다` puede pasar a ser `환자가 자주 묻는 질문` en unas preguntas frecuentes. Un texto sobre una demostración de EMR tiene que seguir diciendo cuándo el personal debe copiar y pegar el borrador por sí mismo.

Diseño, frontend, móvil, QA y localización de producto usan la misma guía cuando el trabajo incluye textos. El flujo está disponible en las instalaciones que incluyen `oma-unslop`, entre ellas los presets Frontend y Content. Si el host usa un selector de habilidades, elija `unslop`.

En el checkout del código fuente de OMA, `oma skill eval --skill oma-unslop --live` ejecuta los casos sintéticos de redacción con un agente de evaluación configurado. CI comprueba la puntuación de los fixtures y el descubrimiento del flujo sin llamar a ningún modelo.

---

## Habilidades frente a flujos de trabajo

| Aspecto | Habilidades | Flujos de trabajo |
|---------|-------------|-------------------|
| **Qué son** | Experiencia del agente (lo que sabe un agente) | Procesos orquestados (cómo colaboran los agentes) |
| **Ubicación** | `.agents/skills/oma-{name}/` | `.agents/skills/{name}/SKILL.md` (`metadata.oma-kind: workflow`) |
| **Activación** | El host empareja el nombre de la habilidad y, en la mayoría de los hosts, la descripción; el inyector de habilidades puede añadir sugerencias | Comando slash. `oma-mode`, `ultrawork` y `work` también se inician cuando una frase llama al modo por su nombre |
| **Alcance** | Ejecución de un solo dominio | Varios pasos, a menudo con varios agentes |
| **Ejemplos** | "Build a React component" | "Plan the feature -> build -> review -> commit" |

---

## Autodetección: cómo funciona

### El sistema de hooks

oh-my-agent usa un hook `UserPromptSubmit` que se ejecuta antes de procesar cada mensaje del usuario. La configuración del proveedor registra una única entrada `<hookDir>/oma-hook.sh --vendor <v> --event <e>` que enruta a `oma hook run`, donde la cadena de handlers se ejecuta en proceso. La cadena consta de:

1. **`triggers.json`** (`.agents/hooks/core/triggers.json`, integrado en el binario `oma`): la tabla `workflows` enruta por palabras clave solo `oma-mode`, `ultrawork` y `work`, y únicamente mediante el nombre explícito de cada modo. Las sugerencias por palabras clave para habilidades residen en el mismo archivo.

2. **`keyword-detector.ts`** (`.agents/hooks/core/keyword-detector.ts`): lógica TypeScript que busca esos nombres en la entrada del usuario e inyecta el contexto de activación del flujo. A su lado, `workflow-call.ts` distingue la llamada a un modo de la simple mención de su nombre.

3. **`persistent-mode.ts`** (`.agents/hooks/core/persistent-mode.ts`): se ejecuta en `Stop` e impone la ejecución de flujos de trabajo persistentes: mientras hay un archivo de estado activo, devuelve al agente al trabajo.

### Flujo de detección

1. El usuario escribe un prompt.
2. El hook comprueba si el prompt empieza con un `/command` (si es así, omite la inyección de palabras clave; el comando carga el flujo). Un comando slash persistente sigue escribiendo el archivo de estado de ese modo.
3. El hook sanea la entrada (quita bloques de código, cadenas entre comillas y bloques pegados de eco del sistema) y después busca en las listas de palabras clave de `workflows` dentro de `.agents/hooks/core/triggers.json`. Esas listas solo contienen los nombres explícitos de `oma-mode`, `ultrawork` y `work`.
4. Si encuentra una coincidencia, comprueba si la entrada coincide con patrones informativos.
5. Si es informativa (por ejemplo, "what is ultrawork?"), la filtra (no activa flujos).
6. Si la frase llama al modo ("use ultrawork for this", "work 모드로 고쳐줘"), inyecta `[OMA WORKFLOW: {workflow-name}]` e indica al agente que inicie ese flujo de inmediato. Una frase que solo menciona el nombre ("ultrawork is slow", "Add a work mode toggle") no activa nada. Cuando se llama a varios nombres, gana el más largo y después el que aparece antes.
7. La misma llamada escribe el archivo de estado del modo persistente. Nombrar el modo dentro de una pregunta breve sigue iniciándolo (`ultrawork로 해줄래?`). Una pregunta sobre el modo (`What is ultrawork?`) no lo inicia.
8. El agente lee la etiqueta inyectada y carga el archivo correspondiente desde `.agents/skills/{name}/SKILL.md`.

### Convención de secciones de idioma

`.agents/hooks/core/triggers.json` usa una estructura por idioma para `keywords` e `informationalPatterns`:

| Sección | Comportamiento |
|---------|----------------|
| `*` | Universal. Se usa para contenido en inglés (lingua franca) y tokens realmente transversales, como el nombre de flujo `"ultrawork"`. |
| `en` | Inglés. Funcionalmente equivale a `*`. |
| `ko`, `ja`, `zh`, `es`, `fr`, `de`, `pt`, `ru`, `nl`, `pl` | Formulación específica del idioma. |

Todas las secciones se cargan siempre: los usuarios escriben el prompt en el idioma en el que piensan, y el ajuste `language` de `.agents/oma-config.yaml` solo controla el idioma de las respuestas. Una palabra clave escrita en un idioma solo puede coincidir con un prompt que contenga ese script, por lo que combinar todas las secciones no puede provocar activaciones con prompts no relacionados.

Los límites de palabra dependen únicamente de la propia palabra clave, nunca de `language`: las palabras clave ASCII solo coinciden como palabras completas (así, `"work"` no coincide con `"network"`, y `"ulw"` no coincide con un identificador más largo), mientras que las que contienen texto no ASCII coinciden como subcadenas porque las partículas del CJK se unen directamente a la palabra (`"디버그해줘"`). Si una palabra clave así empieza por una palabra ASCII, ese lado conserva su límite: `"work 모드"` no se encuentra en `"network 모드"`.

### Filtrado de patrones informativos

La sección `informationalPatterns` de `.agents/hooks/core/triggers.json` define frases que indican preguntas en vez de comandos. Se comprueban en una ventana de 60 caracteres alrededor de cada posible coincidencia del flujo:

| Sección | Ejemplos de patrones |
|---------|----------------------|
| `*` (inglés universal) | "what is", "what are", "how to", "how does", "how do", "should we", "should i", "could we", "would you", "what if", "what about", "why build", "false positive", "trigger when", "auto-trigger" |
| `ko` | "뭐야", "무엇", "어떻게", "설명해", "알려줘", "트리거", "발동", "메타", "왜 만들", "어떻게 만들", "어떨까", "한다면", "할까요" |
| `ja` | "とは", "って何", "どうやって", "説明して" |
| `zh` | "是什么", "什么是", "怎么", "解释" |

Si la entrada coincide tanto con un nombre explícito de modo como con un patrón informativo, el patrón informativo tiene prioridad y no se activa ningún flujo. Esto bloquea prompts como:
- `"what is ultrawork?"`: `what is` en `*` bloquea la palabra clave `ultrawork`.
- `"ultrawork 트리거 해주면 되나요?"`: `트리거` en `ko` bloquea la palabra clave `ultrawork`.

### Flujos de trabajo que el hook de palabras clave no abre

Todo flujo distinto de `oma-mode`, `ultrawork` y `work` se inicia desde su comando slash. El archivo de procedimiento está en `.agents/skills/{name}/SKILL.md` (con `disable-model-invocation: true` y `metadata.oma-kind: workflow`). `/explain` permanece solo por slash porque `"explain"` es vocabulario cotidiano. Las sugerencias por palabras clave para habilidades en el mismo archivo van aparte y siguen inyectando el contexto de la habilidad.

---

## Mecánica del modo persistente {#persistent-mode-mechanics}

### Archivos de estado

Los flujos persistentes (oma-mode, ultrawork, work) crean archivos de estado en `.agents/state/` cuando se invocan explícitamente (consulta [Flujos de trabajo persistentes](#persistent-workflows)):

```text
.agents/state/
├── oma-mode-state-{sessionId}.json
├── ultrawork-state-{sessionId}.json
└── work-state-{sessionId}.json
```

`{sessionId}` es el ID de sesión del host, de modo que las sesiones concurrentes no comparten archivo. Un archivo registra el nombre del flujo, el ID de sesión, la hora de activación, la última actividad y el recuento de refuerzos, además del contrato de objetivo después de `oma goal set`. El progreso de las fases se guarda en archivos de memoria como `session-ultrawork-*.md`, no aquí.

### Refuerzo

Mientras un flujo persistente está activo, el hook `persistent-mode.ts` bloquea una parada y responde con `[OMA PERSISTENT MODE: {workflow-name}]`: volver a leer el flujo y continuar en el primer paso que no tiene resultado. Tras 5 bloqueos sin un mensaje tuyo, deja que la sesión se detenga y registra el flujo como fallido.

No bloquea ni cuenta mientras la sesión espera: sus subagentes o comandos en segundo plano siguen en marcha, se ha programado un aviso único para despertarse, le has pedido que espere, o se ejecuta [dentro de Orca](./parallel-execution.md#inside-orca), donde los workers son sesiones propias.

### Contrato de objetivo (puerta de parada y presupuesto opcionales)

`oma goal set` asocia un contrato mecánico de finalización con un flujo persistente activo:

- `--gate typecheck|test|lint`: el hook Stop solo permite terminar la sesión cuando pasa el script de `package.json` indicado (se ejecuta como un array de argumentos, sin shell; los comandos libres se rechazan por diseño). Si falla, bloquea con la cola de salida; los fallos y los timeouts cuentan para el límite de refuerzo, de modo que una puerta roja no puede bloquear para siempre. Una puerta que pasa termina el flujo esté donde esté, así que fíjala cerca del final. `/work` y `/ultrawork` lo hacen en su último paso, con `typecheck` o `lint`, si el proyecto tiene ese script y pasa.
- `--budget-minutes <n>`: presupuesto de tiempo de pared desde la activación. Al superarlo, se desactiva el flujo y permite una parada parcial honesta, registrada en el historial de eventos de la sesión.
- `--end partial|failed --reason <text>`: termina una ejecución que un límite o la falta de un permiso detuvo antes de completarse. La siguiente parada termina el flujo sin ejecutar ninguna puerta y lo registra como fallido, con el motivo. `/work` y `/ultrawork` lo hacen en su último paso.

Antes de que una puerta superada o `--end` termine el flujo, el hook pregunta una vez por las decisiones que la ejecución no ha registrado, como el veredicto de una ronda de revisión. Los recibos de ejecución indican cuáles hacían falta. Lo que siga faltando en la siguiente parada queda en el registro de eventos de la sesión como `decision.missing`.

Sin contrato, el modo persistente se comporta como se describió arriba: el contrato es opcional. Consulta `goal set` en la [referencia de comandos CLI](../cli-interfaces/commands.md#goal-set).

### Desactivación

Para desactivar un flujo persistente, el usuario envía "stop", "cancel", "workflow done" o lo mismo en cualquier idioma soportado, solo o seguido de un último paso ("stop and commit"). "Stop the dev server" pide otra cosa y deja el flujo activo. "Wait", "hold on" o "pause" solo lo detiene hasta el siguiente mensaje. La desactivación:
1. Elimina el archivo de estado de `.agents/state/`.
2. Permite que la sesión vuelva a detenerse.
3. Devuelve la operación al funcionamiento normal.

El flujo también puede terminar de forma natural cuando se completan todos los pasos y pasa la puerta final. Si se configura una puerta mediante `goal set`, superar esa puerta desactiva el flujo automáticamente.

---

## Secuencias habituales de flujos

| Objetivo | Secuencia |
|----------|-----------|
| Funcionalidad de un solo dominio | Describe la tarea → habilidad correspondiente → implementación → verificación focalizada |
| Un objetivo entregado de principio a fin | `/oma-mode` → seleccionar la ruta → continuar hasta que se cumple la condición de finalización → informe |
| Proyecto multidominio complejo | `/work` → el PM planifica → revisión dentro del alcance autorizado → se generan los agentes → QA revisa → corrección de problemas → informe |
| Ejecutar un plan cerrado | `/plan` → desglose de tareas → `/work` → resolver dependencias → generar tareas independientes → verificar cada tarea → informe |
| Entrega de máxima calidad | `/ultrawork` → PLAN (plan + 2 revisiones) → IMPL → VERIFY (3 revisiones) → REFINE (3 revisiones + limpieza) → SHIP (2 revisiones); solo se ejecutan las revisiones que el cambio necesita |
| Investigación de bugs | `/debug` → reproducir → causa raíz → corrección mínima → prueba de regresión → búsqueda de patrones similares |
| Pipeline de diseño a implementación | `/brainstorm` → documento de diseño → `/plan` → desglose de tareas → `/work` → implementación en paralelo → `/review` → `/scm` |
| Configuración de un código base nuevo | `/deepinit` → AGENTS.md |

---

## Ver también

- [Ejecución en paralelo](./parallel-execution.md): `oma agent spawn` y monitoreo
- [Estructura del proyecto](./project-structure.md): dónde viven los archivos de estado y de memoria de los flujos
- [`oma goal set`](../cli-interfaces/commands.md#goal-set): puerta de parada y presupuesto para flujos persistentes
- [Guía de proyectos multiagente](../guide/multi-agent-project.md)
- [Solución de problemas](../guide/troubleshooting.md)
- [Glosario](../getting-started/glossary.md)
