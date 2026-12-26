---
title: Guía de uso
sidebar_label: Uso de OMA
description: Guía de uso de OMA para elegir tareas según el lector, con ejemplos de una sola habilidad y de varios dominios, flujos de trabajo, autodetección, los paquetes de habilidades, ejecución CLI en paralelo, valores predeterminados y recuperación.
---

# Cómo usar oh-my-agent

## Inicio rápido

1. Abre tu proyecto en una IDE o CLI con IA compatible (Claude Code, Codex CLI, Cursor, Antigravity, OpenCode, Kimi, Kiro, Qwen u otro host compatible).
2. El host seleccionado puede cargar [habilidades](../getting-started/glossary.md#skill) desde `.agents/skills/`; los hooks habilitados añaden sugerencias de habilidades a partir de palabras clave en lenguaje natural e inician un [flujo](../getting-started/glossary.md#workflow) solo desde su comando slash o, en el caso de los modos persistentes, desde su nombre.
3. Describe lo que necesitas en lenguaje natural. El host o el flujo seleccionado enruta la tarea a la habilidad correspondiente.
4. Para trabajo multiagente, usa `/work`.

Las tareas de un solo dominio no requieren una sintaxis especial. Usa la [guía para elegir habilidades y flujos](/docs/core-concepts/workflows#choosing-a-skill-or-workflow) para elegir entre una habilidad individual, `/oma-mode`, `/work` y `/ultrawork`. Consulta [Inicio rápido](../getting-started/quick-start.md) para la configuración y [Valores predeterminados importantes](../getting-started/important-defaults.md) antes de cambiar proveedores.

## Elige una guía

| Tu tarea | Empieza con | Guía |
|----------|-------------|------|
| Un cambio en un dominio | Un prompt normal (enrutamiento de habilidades) | [Una sola habilidad](./single-skill.md) |
| Una funcionalidad que abarca API, UI, mobile o base de datos | `/work` | [Proyectos multiagente](./multi-agent-project.md) |
| Un bug con un mensaje de error | `/debug` junto con el error y los pasos de reproducción | [Corrección de bugs](./bug-fixing.md) |
| Auditar o reanudar resultados de agentes | `oma agent resume SESSION_ID --dry-run` | [Resultados y reanudación](./agent-results-and-resume.md) |
| Buscar o migrar documentos de OMA | `oma docs migrate --dry-run` | [Disposición de artefactos](./artifact-layout.md) |
| Algo falló | `oma doctor --json` | [Solución de problemas](./troubleshooting.md) |

---

## Ejemplo 1: tarea simple de un solo dominio

**Escribes:**
```text
Create a login form component with email and password fields, client-side validation, and accessible labels using Tailwind CSS
```

**Qué ocurre:**

1. El host enruta la solicitud a `oma-frontend` (palabras como "form", "component" y "Tailwind CSS" sirven como señales de enrutamiento).
2. La Capa 1 (`SKILL.md`) ya está cargada con la identidad del agente, las reglas principales y la lista de librerías.
3. Los recursos de la Capa 2 se cargan bajo demanda:
   - `execution-protocol.md`: el flujo de 4 pasos (Analyze, Plan, Implement, Verify).
   - `snippets.md`: patrones de formularios y validación con Zod, además de patrones de componentes existentes cuando la habilidad los proporciona.
<!-- oma-docs:ignore-start -->
4. El agente implementa:
   - Un componente React con TypeScript en `src/features/auth/components/login-form.tsx`.
   - Un esquema de validación Zod en `src/features/auth/utils/login-validation.ts`.
   - Pruebas Vitest en `src/features/auth/utils/__tests__/login-validation.test.ts`.
   - Un skeleton de carga en `src/features/auth/components/skeleton/login-form-skeleton.tsx`.
<!-- oma-docs:ignore-end -->
5. El agente ejecuta la lista de verificación: accesibilidad (etiquetas ARIA, HTML semántico y navegación por teclado), viewport mobile, rendimiento (sin CLS) y Error Boundaries.

**Resultado esperado:** Un componente React acotado con TypeScript, validación, pruebas y evidencia de accesibilidad cuando el proyecto admite esas comprobaciones. El prompt y el flujo seleccionado determinan qué archivos y comprobaciones se ejecutan realmente.

---

## Ejemplo 2: proyecto multidominio

**Escribes:**
```text
Build a TODO app with user authentication, task CRUD, and a mobile companion app
```

**Qué ocurre:**

1. La solicitud abarca frontend, backend y mobile. El agente host puede usar ese alcance para recomendar una forma de coordinación.
2. El hook de detección de palabras clave no inicia ningún flujo a partir de esta frase: solo activa `oma-mode`, `ultrawork` o `work`, y solo cuando una frase llama al modo por su nombre. No clasifica la solicitud como multidominio. Usa un comando explícito para seleccionar el flujo que quieres.

**Con `/work` (paso a paso con control del usuario):**

```text
/work Build a TODO app with user authentication, task CRUD, and a mobile app
```

3. **Paso 1, el agente PM planifica:**
   - Identifica los dominios: backend (API de auth y CRUD de tareas), frontend (login y UI de lista) y mobile (app Flutter).
   - Define contratos de API: `POST /auth/register`, `POST /auth/login`, `POST /auth/refresh`, `GET /tasks`, `POST /tasks`, `PUT /tasks/:id`, `DELETE /tasks/:id`.
   - Crea un desglose de tareas por nivel de prioridad (los niveles inferiores se ejecutan primero):
     - Nivel 1: API de auth backend, API CRUD de tareas backend.
     - Nivel 2: login/register frontend, lista de tareas frontend, pantallas auth mobile, lista de tareas mobile.
     - Nivel 3: revisión QA.
   - Guarda el resultado en `.agents/results/plan-{sessionId}.json`.

4. **Paso 2, revisar el plan:** El agente presenta el plan y continúa dentro de la autorización existente; solo pregunta cuando falta una decisión relevante o hace falta una autorización nueva.

5. **Paso 3, generar agentes por nivel de prioridad:**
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

   `--task-id` debe coincidir con el `id` de una tarea del plan de la sesión; sin él, el ID de tarea toma por defecto el ID del agente, y una sesión planificada rechaza un ID que no contiene (`Unknown plan task`). Las sesiones ad hoc sin plan pueden omitirlo.

6. **Paso 4, el agente QA revisa:**
   - Seguridad: cumplimiento de OWASP Top 10 (validación JWT, CSRF y comprobación de inyección SQL).
   - Rendimiento: comprobación de consultas N+1 y paginación.
   - Accesibilidad: WCAG 2.2 AA en todos los componentes frontend.
   - Entre dominios: alineación del contrato de API entre frontend, mobile y backend.

7. **Paso 5, iterar:** Si QA encuentra problemas CRITICAL, vuelve a generar el agente responsable con el informe QA.

---

## Ejemplo 3: corrección de bugs

**Escribes:**
```text
There's a bug. Clicking the save button shows "Cannot read property 'map' of undefined" in the task list
```

**Qué ocurre:**

1. `oma-debug` se activa automáticamente (palabras clave: "bug", "error", "Cannot read property").
2. **Paso 1, recopilar:** Se capturan el mensaje de error y el contexto.
<!-- oma-docs:ignore-start -->
3. **Paso 2, reproducir:** `code_search` encuentra la llamada a `.map()` en `src/features/tasks/components/task-list.tsx`.
<!-- oma-docs:ignore-end -->
4. **Paso 3, diagnosticar:** `code_references` sigue el flujo de datos:
   - El hook `useQuery` obtiene las tareas de la API.
   - El componente se renderiza antes de que lleguen los datos.
   - `tasks` es `undefined` durante el estado de carga.
   - Causa raíz: falta comprobar el estado de carga antes de `.map()`.
5. **Paso 4, proponer la corrección:** Presentar un cambio mínimo que añada la comprobación del estado de carga y una guarda null.
6. **Paso 5, implementar:**
   - Añadir un skeleton de carga mientras se obtienen los datos.
   - Añadir la comprobación null: `tasks?.map()` o un retorno temprano durante la carga.
   - Escribir una prueba de regresión que compruebe que el componente se renderiza cuando `tasks` es `undefined`.
7. **Paso 6, buscar patrones similares:** `code_search` busca otras llamadas `.map()` sobre arrays potencialmente undefined.
   - Encuentra 3 patrones similares en `user-list.tsx`, `comment-list.tsx` y `notification-list.tsx`.
   - Aplica de forma proactiva el mismo patrón de corrección.
8. **Paso 7, documentar:** El informe del bug se escribe en `.agents/results/bugs/` con la causa raíz, la corrección y la prevención.

---

## Ejemplo 4: sistema de diseño

**Escribes:**
```text
/design Define a dark, premium visual system for my B2B SaaS analytics product. English and Korean, WCAG AA.
```

**Qué ocurre:**

1. **Cargar la habilidad:** El flujo lee la habilidad `oma-design` y su protocolo de ejecución. La habilidad es responsable de la selección del proveedor de diseño y del contrato de diseño del proyecto.
2. **Establecer el alcance y el contexto:** La solicitud se clasifica como un documento de sistema de diseño. El flujo lee el `DESIGN.md` existente, `.design-context.md` cuando existe, el material de marca, los idiomas admitidos y la UI afectada, y busca librerías de UI, archivos de tema y tokens existentes. En un producto existente, primero establece Preserve u Overhaul. Solo pregunta por una decisión que cambia sustancialmente el resultado y que ni la solicitud ni el código responden; este prompt ya indica los idiomas, el público y el objetivo de accesibilidad, así que no sigue ningún cuestionario.
3. **Seleccionar la guía y reunir referencias:** Se selecciona una habilidad de diseño externa para la operación: Interface Design para un dashboard o una UI de producto SaaS, Taste para el resto de la dirección de arte web nueva, Impeccable para la crítica o el pulido de una UI existente. Una semilla de proveedor solicitada, una operación de Stitch, la guía de recursos visuales o las reglas de data grid solo se cargan cuando la tarea lo requiere.
4. **Decidir la dirección:** La guía seleccionada se aplica a la evidencia del proyecto. Solo se presentan direcciones alternativas cuando una decisión pendiente afecta sustancialmente al resultado; una dirección que ya elegiste se reutiliza. Toda dirección se mantiene dentro de la marca, la cobertura de fuentes CJK para el coreano, el stack de implementación existente, el comportamiento responsive desde el viewport más pequeño admitido y WCAG AA.
5. **Producir el artefacto:** `DESIGN.md` se crea o se actualiza: los tokens de diseño en el front matter (formato DESIGN.md de Google), después sus secciones y la Agent Prompt Guide. Los tokens asignan los roles semánticos al sistema de tokens y al formato de tema existentes del proyecto; no se introduce ninguna configuración paralela. No se escribe código de implementación.
6. **Verificar y hacer el handoff:** Se comprueban los elementos aplicables de la lista de verificación y se indica qué se inspeccionó. Las comprobaciones que necesitan una implementación renderizada se especifican, pero quedan sin ejecutar. El informe enumera los artefactos entregados, la ruta seleccionada, los resultados de la verificación y los límites restantes, y después entrega la implementación a `oma-frontend` (web) u `oma-mobile` (nativo).

---

## Ejemplo 5: ejecución paralela mediante CLI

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

# After implementation, run QA
oma agent spawn qa "Review notification feature across all platforms" session-notif-01 --read-only

# Check session statistics after completion
oma stats get
```

Si el runtime actual coincide con el proveedor objetivo en `.agents/oma-config.yaml`, los flujos deben preferir subagentes nativos:

- Claude Code -> `.claude/agents/*.md`.
- Codex CLI -> `.codex/agents/*.toml`.
- Qwen Code -> `.qwen/agents/*.md`, seleccionado mediante el `subagent_type` de la herramienta Agent.
- Antigravity CLI/IDE -> `invoke_subagent` (con `define_subagent` cuando hace falta) para el modelo de la sesión; `oma agent spawn ... --vendor antigravity --model-id <model>` (sobre `agy acp`) al fijar un modelo o despachar entre proveedores

Las tareas entre proveedores y `model_preset: free` usan `oma agent spawn`. El despacho nativo sigue necesitando el [ciclo de vida de resultados](./agent-results-and-resume.md) para registrar la evidencia de verificación.

---

## Ejemplo 6: ultrawork para máxima calidad

**Escribes:**
```text
/ultrawork Build a payment processing module with Stripe integration
```

**Qué ocurre (5 fases y hasta 10 revisiones aisladas):**

**Fase 1, PLAN (el plan en esta sesión, sus revisiones a cargo de un nuevo revisor QA):**
- Crear el plan con desglose de tareas, contratos de API y dependencias.
- Revisión de integridad (¿están asignados todos los requisitos?).
- Revisión de simplicidad (enfoque MVP, sin complejidad innecesaria).
- PLAN_GATE: plan documentado, suposiciones enumeradas y alcance autorizado.

**Fase 2, IMPL (agentes de desarrollo generados):**
- El agente backend implementa la integración con Stripe (webhooks, idempotencia y manejo de errores).
- El agente frontend crea el flujo de checkout y la UI de estado del pago.
- Registrar una línea base solo cuando se necesita una comparación de medición definida.
- IMPL_GATE: pasan las comprobaciones y pruebas aplicables que no emiten archivos, solo se modifican los archivos planificados; las comprobaciones de build solo se ejecutan cuando se solicitan explícitamente.

**Fase 3, VERIFY (siempre, un nuevo revisor QA):**
- Revisión de alineación (¿la implementación coincide con el plan?).
- Revisión de seguridad (OWASP, npm audit y buenas prácticas de seguridad de Stripe).
- Revisión de regresiones (sin regresiones nuevas).
- VERIFY_GATE: cero CRITICAL, cero HIGH, se cumplen los objetivos de medición aplicables del proyecto.

**Fase 4, REFINE (más de 50 líneas cambiadas: un nuevo revisor QA y después el agente de refactorización):**
- Revisión de reutilización (eliminar lógica duplicada).
- Revisión de consistencia (consistencia de nombres y alineación de estilo).
- Revisión de calidad (lint, tipos y cobertura).
- Agente de refactorización: dividir archivos (> 500 líneas) y funciones (> 50 líneas) grandes, comprobar cada uso de los símbolos cambiados y limpiar código muerto.
- REFINE_GATE: ninguna regresión medida sin resolver y código limpio.

**Fase 5, SHIP (un nuevo revisor QA para cada revisión):**
- Revisión de los flujos de usuario, porque cambian las pantallas de checkout (recorrido de pago de extremo a extremo).
- Revisión de la publicación, porque las claves de Stripe son secretos (gestión de secretos, scripts de migración y SHIP_GATE).
- SHIP_GATE: todas las comprobaciones pasan; reutiliza la autorización existente. Publicar o desplegar requiere autorización para esa acción.

---

## Todos los comandos de flujo

| Comando | Tipo | Qué hace | Cuándo usarlo |
|---------|------|----------|---------------|
| `/oma-mode` | Persistente | Recibe un objetivo, selecciona la ruta, la ejecuta y continúa hasta que se cumple la condición de finalización o se alcanza un límite | Cuando quieres entregar un objetivo en lugar de elegir un flujo |
| `/work` | Persistente | Flujo de equipo multiagente canónico: carga un `plan-*.json` existente o crea uno mediante el PM, despacha especialistas en paralelo, verifica las tareas y ejecuta la revisión de QA | Funcionalidades que cruzan dominios o ejecutar un plan de `/plan` |
| `/ultrawork` | Persistente | Flujo de calidad en 5 fases con hasta 10 revisiones aisladas, tantas como el cambio necesite | Entregas de máxima calidad y código crítico para producción |
| `/plan` | No persistente | Desglose dirigido por PM, contratos de API y artefactos de plan rastreados en `docs/plans/work/` (secuenciales `NNN-name.md`, campo Status para el ciclo de vida) | Antes de trabajo multiagente complejo; funcionalidades complejas con progreso y decisiones registradas |
| `/brainstorm` | No persistente | Exploración de enfoques con 2-3 propuestas y un borrador en `docs/decisions/` | Antes de comprometerse con un enfoque de implementación |
| `/deepinit` | No persistente | Escribe en AGENTS.md lo que el código no dice; otros documentos a pedido | Configurar oh-my-agent en un código existente |
| `/review` | No persistente | Pipeline QA: seguridad OWASP, rendimiento, accesibilidad y calidad de código. El alcance procede de la solicitud y, por defecto, son los cambios actuales | Antes de fusionar código o del despliegue |
| `/security` | No persistente | Escanear código fuente de la aplicación, habilidades de agentes o componentes MCP, validar hallazgos y configurar gates de seguridad mediante `oma-security`. Las pruebas de penetración de un despliegue web de prueba acotado solo se ejecutan contra una plataforma de runtime aportada por el usuario y revisada | Antes de un release o cuando un cambio necesita un escaneo o gate de seguridad |
| `/debug` | No persistente | Depuración estructurada: reproducir, diagnosticar, corregir, probar regresión y escanear | Investigar bugs y errores |
| `/design` | No persistente | Delimita una tarea de diseño, selecciona la guía de diseño aplicable y entrega hallazgos, `DESIGN.md`, una dirección de rediseño o tokens de diseño mediante `oma-design` | Definir o revisar un sistema visual, rediseños UI y auditorías de diseño |
| `/scm` | No persistente | Flujo SCM para Git (branch/merge/conflict/worktree/baseline) más Conventional Commits con detección automática de tipo/alcance y división por funcionalidad | Después de cambios o al gestionar la configuración del repositorio |
| `/stack-set` | No persistente | Detectar el stack y generar referencias backend, frontend o mobile (Swift/Kotlin/Flutter/RN) | Configurar convenciones de código específicas del lenguaje |
| `/architecture` | No persistente | Diagnóstico, comparación y registros de decisiones de arquitectura | Revisar límites o elegir una arquitectura |
| `/convert` | No persistente | Enrutar la conversión de documentos a la habilidad adecuada | Convertir fuentes PDF, HWP/HWPX u Office |
| `/docs` | No persistente | Verificación documental y propuestas de sincronización dirigidas por diff | Comprobar docs contra el código actual |
| [`/unslop`](../core-concepts/workflows.md#unslop) | No persistente | Revisar toda la página y luego ajustar el texto | Interfaces de producto, páginas de destino y borradores |
| `/explain` | No persistente | Generar un explainer HTML offline de un cambio de código o de un tema, validarlo con `oma explain validate` y abrirlo con `oma explain render --open` | Enseñar un diff, PR, branch o rango de commits, o explicar un tema |
| `/recap` | No persistente | Resumir trabajo de historiales de herramientas de IA compatibles | Recaps diarios o de períodos |
| `/schedule` | No persistente | Registrar trabajos recurrentes de agentes | Recaps nocturnos, escaneos o mantenimiento |
| `/video` | No persistente | Componer vídeos reproducibles desde guion, narración y visuales | Shorts, explainers y demos |

---

## Ejemplos de autodetección

El hook de palabras clave solo inicia los modos persistentes, y solo cuando una frase llama al modo por su nombre. Los demás flujos se inician desde su comando slash.

| Escribes | Flujo detectado | Idioma |
|----------|-----------------|--------|
| "ultrawork this refactor" | `/ultrawork` | Inglés |
| "ulw로 고쳐줘" | `/ultrawork` | Coreano |
| "Switch to work mode for this refactor." | `/work` | Inglés |
| "work 모드로 고쳐줘" | `/work` | Coreano |
| "OMA mode: fix the login bug" | `/oma-mode` | Inglés |

Frases como "plan the authentication feature", "fix the login bug", "do everything in parallel" y "don't stop until it's done" no inician ningún flujo. Tampoco lo hace una frase que solo menciona el nombre, como "Add a work mode toggle" o "Delete the oma-mode state file".

**Las consultas informativas se filtran:**

| Escribes | Resultado |
|----------|-----------|
| "what is ultrawork?" | No se activa ningún flujo (patrón informativo: "what is") |
| "explain how /plan works" | No se activa ningún flujo (patrón informativo: "explain") |
| "어떻게 사용해?" | No se activa ningún flujo (patrón informativo: "어떻게") |
| "レビューとは何ですか" | No se activa ningún flujo (patrón informativo: "とは") |

---

## Todas las habilidades: referencia rápida

El preset `all` del instalador sigue el registro activo. La tabla agrupa cada habilidad actual por su uso principal; una habilidad aún puede coordinarse con otra en una frontera.

| Habilidad | Ideal para | Salida principal |
|-----------|------------|------------------|
| **oma-academic-writing** | Redacción, revisión y auditoría académica anti-IA | Prosa orientada a publicación y revisión de afirmaciones/evidencia |
| **oma-architecture** | Límites de sistema, compromisos y ADR | Informes en `.agents/results/architecture/`; registros de decisión en `docs/decisions/` |
| **oma-backend** | APIs, auth, lógica de servidor y migraciones | Cambios y verificación de router/service/repository |
| **oma-brainstorm** | Ideas ambiguas y comparación de enfoques | Borrador de decisión en `docs/decisions/` |
| **oma-db** | Diseño de esquemas, ERD, consultas, capacidad | Documentación de esquema, migraciones y plan de recuperación |
| **oma-debug** | Reproducción de bugs y causa raíz | Corrección mínima, evidencia de regresión y búsqueda de patrones |
| **oma-security** | Escaneo de seguridad de código fuente, habilidades de agentes y MCP; pruebas de penetración solo en una plataforma de runtime aportada por el usuario y revisada | Hallazgos validados y configuración de gates de escaneo |
| **oma-design** | Sistemas visuales, `DESIGN.md`, dirección de rediseño y revisión de diseño de UI | Decisión de diseño o hallazgos, `DESIGN.md` cuando cambia el sistema y un handoff de implementación |
| **oma-dev-workflow** | CI/CD, monorepos, migraciones y releases | Configuración de flujos y comprobaciones de release |
| **oma-docs** | Referencias rotas y drift documental | Informe verify o candidatos de sync dirigidos por diff |
| **oma-explanation** | Recorridos de diffs, PRs, branches o commits; explicaciones de temas | Explainer HTML offline (Background, Intuition, Code y Quiz para un cambio) |
| **oma-frontend** | Componentes UI, formularios, páginas y estilos Angular o React | Cambios frontend y comprobaciones relevantes |
| **oma-hwp** | Conversión HWP/HWPX/HWPML y Office | Markdown con encabezados, tablas, imágenes y enlaces |
| **oma-image** | Generación de imágenes y recursos visuales | Ejecución reproducible con manifest |
| **oma-market** | Problemas, tendencias, competidores e investigación de descubrimiento | Brief de investigación conforme a LAW con marcos |
| **oma-mobile** | Trabajo Flutter, React Native, Swift iOS y Kotlin Android | Pantallas mobile, estado, integración de plataforma y pruebas |
| **oma-observability** | Traces, métricas, logs, perfiles, SLOs y forense de incidentes | Recomendación o guía de implementación de observabilidad por capas |
| **oma-orchestration** | Ejecución paralela automatizada | Planes coordinados, actualizaciones de memoria y recopilación de resultados |
| **oma-pdf** | Conversión PDF y extracción con OCR | Markdown con orden de lectura, tablas, listas e imágenes |
| **oma-pm** | Requisitos, desglose y contratos de API | `.agents/results/plan-{sessionId}.json` y task board |
| **oma-qa** | Revisión de seguridad, rendimiento, accesibilidad y calidad | Informe de hallazgos con severidad y evidencia de corrección |
| **oma-recap** | Retrospectivas de trabajo entre herramientas | Recap diario o de período en `.agents/results/recap/` |
| **oma-refactor** | Reestructuración preservando comportamiento | Cambios con caracterización y evidencia de calidad |
| **oma-scholar** | Búsqueda académica y sidecars de artículos | Operaciones validadas sobre sidecars `.knows.yaml` |
| **oma-scm** | Ramas Git, worktrees, líneas base e higiene de commits | Plan SCM o salida Conventional Commit |
| **oma-search** | Documentación externa, fuentes web, código remoto y lectura de URL conocidas | Fuentes citadas con ruta, proveedor, evidencia y limitaciones |
| **oma-skill-creation** | Crear y auditar habilidades OMA | Archivos de habilidades y resultados de `oma skill audit` |
| **oma-slide** | Decks HTML y exportaciones | HTML validado empaquetado, PDF, PNG o PPTX |
| **oma-tf-infra** | Infraestructura Terraform, IAM y policy-as-code | Módulos Terraform, planes y controles |
| **oma-translation** | Localización de UI, documentación y marketing | Contenido traducido preservando contexto |
| **oma-video** | Shorts, explainers y demos | Ejecución reproducible con recursos y manifest |
| **oma-voice** | TTS, STT y voiceovers locales | Artefactos de audio o transcripción con manifest |

---

## Conceptos clave explicados

### Divulgación progresiva

Las habilidades se cargan en dos capas para ahorrar tokens. La Capa 1 (`SKILL.md`) entra en contexto cuando el host enruta la habilidad; el inyector pasa una ruta, no el contenido. La Capa 2 (`resources/`) solo se lee cuando la tarea lo necesita. El ahorro depende de las habilidades y de la tarea, así que mídelo en lugar de suponer una cifra: el [cálculo de ahorro de tokens](../core-concepts/skills.md#token-savings-math) incluye el script y explica qué cubren sus estimaciones.

### Optimización de tokens

Además de la divulgación progresiva, oh-my-agent optimiza los tokens mediante:
- Usa `code_body` para leer el código pertinente para la tarea.
- **Carga perezosa de recursos:** carga guías de errores solo ante errores y listas de verificación solo durante la verificación.
- **Seguimiento del progreso:** los agentes registran los archivos leídos para evitar releerlos.

### Generación mediante CLI

Cuando ejecutas `oma agent spawn`, la CLI:
1. Resuelve el proveedor del rol a partir de opciones explícitas, sobrescrituras del agente, el preset de modelos y el fallback configurado.
2. Añade la política de ejecución, el contrato de resultados y lo que solo necesita ese proveedor.
3. Compone el prompt del agente con las reglas principales de SKILL.md, el protocolo de ejecución y los recursos relevantes para la tarea.
4. Genera el agente como un proceso CLI independiente.
5. La ejecución registra un registro de verificación estructurado en `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` e inyecta una ruta de declaración de resultados.
6. El agente escribe una declaración de resultados estructurada; al final, el proceso padre ejecuta las comprobaciones fijadas que el agente omitió o que están desactualizadas antes de finalizar la ejecución. Los archivos Markdown legibles de progreso y resultados son complementarios.

### Almacén de memoria del proyecto

Los agentes se coordinan mediante archivos persistentes en `.agents/state/memories/` (los proyectos antiguos recurren a `.serena/memories/`). Este directorio contiene resúmenes de sesión, task boards, progreso, lecciones y registros de experimentos. Los informes legibles `result-{agentId}-{taskId}-{runId}-{sessionId}.md` van en `.agents/results/`. Los registros de verificación y las declaraciones de resultados estructuradas de `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` siguen siendo la autoridad para las generaciones CLI, y los planes de ejecución congelados permanecen en `~/.oma/u/<profile>/projects/<project-hash>/agent-plans/`. Los agentes leen y escriben estos archivos con sus herramientas nativas; la asignación de herramientas sigue siendo configurable en `.agents/mcp.json → memoryConfig.tools`.

### Documentos e informes

Usa `docs/decisions/` para las propuestas de enfoque y los ADR, con un campo `Status` como `draft`, `accepted` o `superseded`. El diseño de UI va en `DESIGN.md`. Los planes de trabajo permanecen en `docs/plans/work/` y los contratos de API adoptados, en `docs/plans/contracts/`.

Los informes de ejecución y los borradores de contratos van en `.agents/results/`. Cuando un documento pasa a ser una referencia mantenida del proyecto, muévelo al directorio `docs/` correspondiente y deja un enlace en su ubicación anterior. Consulta [Disposición de artefactos](./artifact-layout.md) para ver la disposición completa y los comandos de migración.

### Workspaces

<!-- oma-docs:ignore-start -->
El flag `-w` de `agent spawn` aísla un agente en un directorio concreto. Esto es fundamental para ejecutar en paralelo. Sin aislamiento, dos agentes pueden modificar el mismo archivo y crear conflictos. Layout estándar: `./apps/api` (backend), `./apps/web` (frontend), `./apps/mobile` (mobile).
<!-- oma-docs:ignore-end -->

---

## Consejos

1. **Sé específico en los prompts.** "Build a TODO app with JWT auth, React frontend, Express backend, PostgreSQL" produce mejores resultados que "make an app".

2. **Usa workspaces para agentes paralelos.** Pasa siempre `-w ./path` para evitar conflictos entre agentes que trabajan a la vez.

3. **Fija los contratos de API antes de generar agentes de implementación.** Ejecuta `/plan` primero para que frontend y backend coincidan en la forma de los endpoints.

4. **Monitorea activamente.** Consulta `oma agent status` para detectar pronto los agentes que fallan, en lugar de descubrir los problemas cuando todos los agentes ya han terminado.

5. **Itera volviendo a generar agentes.** Si el resultado no es correcto, vuelve a generarlo con la tarea original y el contexto de corrección. No empieces de cero.

6. **Ajusta la coordinación a la tarea.** Empieza con una sola habilidad para un dominio; usa la [guía de selección](/docs/core-concepts/workflows#choosing-a-skill-or-workflow) cuando la tarea necesite coordinación o un proceso de calidad explícito.

7. **Usa `/brainstorm` antes de `/plan` para ideas ambiguas.** Brainstorm aclara la intención y el enfoque antes de que PM descomponga la tarea.

8. **Ejecuta `/deepinit` en códigos nuevos.** Escribe en AGENTS.md lo que los agentes no pueden leer en el código: comandos, decisiones y prohibiciones.

9. **Configura `model_preset`.** Empieza con `auto`, elige un preset fijo como `claude`, `antigravity`, `codex`, `qwen`, `cursor`, `kiro` o `mixed`, o usa `free` con su gateway local. Añade sobrescrituras `agents:` para un control fino. Consulta [Modelos por agente](./per-agent-models.md).

10. **Usa `/ultrawork` cuando quieras explícitamente su proceso completo de revisión.** El flujo de 5 fases ejecuta hasta 10 revisiones aisladas, tantas como el cambio necesite; cargar habilidades por sí solo no las ejecuta.

---

## Solución de problemas {#troubleshooting}

A continuación se muestran los problemas comunes. Para mensajes de error, fallos en los resultados de ejecución, programaciones y hooks, consulta [Solución de problemas](./troubleshooting.md).

| Problema | Causa | Solución |
|----------|-------|----------|
| Las habilidades no se detectan en la IDE | Falta `.agents/skills/` o no hay archivos `SKILL.md` | Ejecuta el instalador (`bunx oh-my-agent@latest`), comprueba los symlinks en `.claude/skills/` y reinicia la IDE |
| No se encuentra la CLI al generar | La CLI seleccionada no está instalada o no está en `PATH` | Ejecuta `which <selected-cli>` (por ejemplo, `claude`, `codex`, `agy`, `qwen` o `kiro-cli`), abre un shell nuevo o instálala según la guía de instalación |
| Los agentes producen código en conflicto | No hay aislamiento de workspaces | Usa workspaces separados: `-w ./apps/api`, `-w ./apps/web` |
| El informe QA tiene más de 50 problemas | Es normal en la primera revisión de un código grande | Atiende primero CRITICAL y HIGH; documenta MEDIUM/LOW para sprints futuros |
| Un modo persistente se inicia cuando solo mencionaste su nombre | La frase se lee como una llamada, por ejemplo porque empieza por `ultrawork` | Di "stop" para liberarlo e informa de los falsos disparos para mejorar el sistema |
| El flujo de trabajo persistente no se detiene | El archivo de estado todavía existe | Envía "stop" o "workflow done" en un mensaje aparte o elimina manualmente el archivo de estado de `.agents/state/` |
| El agente está bloqueado en una aclaración HIGH | Requisitos demasiado ambiguos | Responde las preguntas concretas del agente y vuelve a ejecutarlo |
| Las herramientas MCP no funcionan | `oma-code` no está instalado, o el host no tiene una entrada para él | Ejecuta `oma doctor` y después `oma code install` u `oma link` |
| El agente supera su presupuesto de ejecución | La tarea es demasiado compleja para una sola ejecución | Divide la tarea, usa un flujo con límites explícitos o reintenta con un contrato de aceptación más acotado |
| Se usa la CLI incorrecta | `model_preset` no está configurado o falta una sobrescritura del agente | Ejecuta `oma install` para configurar o establece `model_preset` en `oma-config.yaml`. Consulta [Modelos por agente](./per-agent-models.md). |

---

## Próximos pasos

- Un cambio en un dominio: [Una sola habilidad](./single-skill.md)
- Una funcionalidad que abarca varios dominios: [Proyectos multiagente](./multi-agent-project.md)
- Un bug con un mensaje de error: [Corrección de bugs](./bug-fixing.md)
- Auditar o reanudar resultados de agentes: [Resultados y reanudación](./agent-results-and-resume.md)
- Buscar o migrar documentos de OMA: [Disposición de artefactos](./artifact-layout.md)
- Algo falló: [Solución de problemas](./troubleshooting.md)
- Detalles de integración del proyecto: [Guía de integración](./integration.md)
- Términos usados en estas guías: [Glosario](../getting-started/glossary.md)
