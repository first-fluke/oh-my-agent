---
title: Glosario
description: Definiciones breves de los términos de oh-my-agent, como habilidades, flujos de trabajo, presets, sesiones de OMA y del proveedor, el registro de eventos, la memoria L1 y L2, los jueces, las declaraciones de resultados de las ejecuciones, los planes y la SSOT, con enlaces a las páginas que explican cada uno.
---

# Glosario

## Componentes básicos

### Habilidad (skill) {#skill}

Una habilidad es un paquete de conocimiento de dominio en `.agents/skills/oma-<name>/`. Su `SKILL.md` entra en el contexto cuando se enruta la habilidad, y los archivos de `resources/` se cargan solo cuando la tarea los necesita. Una habilidad orienta cómo trabaja un agente en un dominio; no define un proceso de varios pasos. Consulta [Habilidades](../core-concepts/skills.md).

### Flujo de trabajo (workflow) {#workflow}

Un flujo de trabajo es un proceso de varios pasos definido en `.agents/skills/<name>/SKILL.md` (con `metadata.oma-kind: workflow`, o un archivo personalizado `.agents/workflows/<name>.md`). Se inicia con su comando slash, como `/plan` o `/work`; cuando el hook de detección de palabras clave está habilitado, una frase de activación que coincida también puede inyectarlo. Los flujos de trabajo coordinan una o más habilidades y agentes. Consulta [Flujos de trabajo](../core-concepts/workflows.md) y [Elegir una habilidad o un flujo de trabajo](../core-concepts/workflows.md#choosing-a-skill-or-workflow).

### Definición de agente {#agent-definition}

Una definición de agente es un archivo de subagente versionado en `.agents/agents/`, como `backend-engineer.md` o `qa-reviewer.md`. Establece la identidad del agente, las habilidades que carga (frontmatter `skills:`), una sección de protocolo de ejecución y las reglas del dominio. OMA proyecta estos archivos en formatos nativos del proveedor, como `.claude/agents/*.md` y `.codex/agents/*.toml`. La documentación también usa "agente" para un rol de despacho (`backend`, `qa`, `explore`) y para una habilidad como `oma-backend`. Consulta [Definiciones de agentes](../core-concepts/agents.md#agent-definitions).

## Presets

### Preset de habilidades {#skill-preset}

Un preset de habilidades es el conjunto de habilidades que el instalador añade a un proyecto, como `all`, `fullstack`, `backend` o `research`. Los recursos compartidos de `_shared/` se instalan con todos los presets. Un preset de habilidades no influye en qué modelo ejecuta un agente. Consulta [Presets](./installation.md#presets).

### Preset de modelos {#model-preset}

El preset de modelos es el valor de `model_preset` en `.agents/oma-config.yaml`. Decide qué proveedor y qué modelo usa cada agente. `auto`, el valor predeterminado en las instalaciones nuevas, sigue la configuración de agentes y modelos del propio runtime actual; los presets fijos como `claude`, `codex` o `mixed` los fijan. Las sobrescrituras `agents.<id>` tienen prioridad sobre el preset, excepto con `free` u otro proveedor LLM `providers.<name>`, donde el `default_model` del proveedor reemplaza los modelos fijados por agente. Consulta [Presets integrados](../guide/per-agent-models.md#built-in-presets).

## Ejecución de flujos de trabajo

### Flujo de trabajo persistente {#persistent-workflow}

Un flujo de trabajo persistente sigue ejecutándose entre turnos hasta que termina su trabajo o lo desactivas. Los flujos persistentes son `/oma-mode`, `/work` y `/ultrawork`, y solo una invocación explícita activa el modo persistente. Mientras uno está activo, el hook Stop responde a una parada prematura con `[OMA PERSISTENT MODE: ...]` y devuelve al agente al trabajo, hasta que se alcanza un límite de refuerzo. Di `workflow done` para desactivarlo. Consulta [Mecánica del modo persistente](../core-concepts/workflows.md#persistent-mode-mechanics).

### Puerta de parada {#stop-gate}

Una puerta de parada es una comprobación de finalización opcional que asocias a un flujo persistente activo con `oma goal set --gate typecheck|test|lint`. A partir de ahí, el hook Stop solo permite que el flujo termine cuando pasa el script de `package.json` con ese nombre. Los fallos de la puerta cuentan para el límite de refuerzo, de modo que una puerta que falla no puede bloquear la parada para siempre. Consulta [`goal set`](../cli-interfaces/commands.md#goal-set).

## Sesiones y estado

"Sesión" tiene dos significados en OMA: la sesión que OMA registra por sí mismo y la sesión de conversación de la CLI o el IDE de IA que usas. Distínguelas al leer archivos de estado u opciones de comandos.

### Sesión de OMA {#oma-session}

Una sesión de OMA es el trabajo que OMA registra con su propio ID de sesión, independiente de cualquier conversación del proveedor. La orquestación usa ese ID para nombrar el plan, el task board, los archivos de progreso y de resultados, y los registros de ejecución de los agentes; en la ejecución de un flujo es el `sid` que informa el hook de OMA, o sin hook un ID con el formato `YYYYMMDD-HHmmss`. El estado de los flujos usa un ID de sesión de OMA (`sid`) como clave del [registro de eventos](#event-log), que `oma state list` y `oma state get <sid>` permiten inspeccionar. Consulta [Estrategia de ID de sesión](../guide/multi-agent-project.md#session-id-strategy).

### ID de sesión del proveedor {#vendor-session-id}

Un ID de sesión del proveedor es el ID de conversación que asigna la CLI o el IDE de IA, como un ID de sesión de Claude Code o de Codex. OMA lo registra como `vendorSid` en los eventos, y los archivos de estado del modo persistente usan ese ID como clave (`.agents/state/<workflow>-state-<vendor-session-id>.json`). Cuando hay una sesión de OMA activa y llega un prompt desde otra sesión del proveedor, otro proveedor o una sesión que se acaba de compactar, un hook registra un evento `boundary` e inyecta una instantánea del estado para que el trabajo continúe en el nuevo contexto. Consulta [`state`](../cli-interfaces/commands.md#state).

```mermaid
flowchart LR
  P["Prompt at a vendor boundary"] --> H["Boundary hook"]
  H -->|"appends boundary event"| L1["Event log (L1)"]
  L1 -->|"recent events"| S["State snapshot"]
  L2["Semantic memory (L2)"] -->|"recalled facts"| S
  S -->|"injected as additional context"| C["New session context"]
```

Si la memoria semántica no está disponible, la instantánea usa solo los eventos locales.

### Registro de eventos {#event-log}

El registro de eventos es el historial de solo anexado de una sesión de OMA, guardado como `events.jsonl` en `${OMA_STATE_HOME:-~/.oma}/u/<profile>/sessions/<sid>/`. Cada línea es un evento, como `session.created`, `workflow.phase`, `gate.passed`, `decision.made` o `session.ended`. Los flujos anexan las decisiones obligatorias con `oma state emit`, y al final de un flujo persistente el hook Stop pregunta por las que faltan; lee el registro con `oma state get` u `oma state trajectory` en lugar de abrir el archivo. Consulta [`state`](../cli-interfaces/commands.md#state).

## Revisión y evidencia

### Juez {#judge}

"Juez" tiene dos significados. En `/oma-mode`, el juez es el paso posterior a cada iteración que comprueba cada criterio de finalización contra el estado real del proyecto y registra PASS, FAIL, REGRESSED o BLOCKED. Lo ejecuta un agente generado aparte con contexto nuevo, de modo que la sesión que realizó el trabajo no lo califica. En la evaluación y la optimización de habilidades, `judge` es el tipo de verificador predeterminado: un modelo califica la salida de una variante según una rúbrica y devuelve PASS o FAIL. Consulta [/oma-mode](../core-concepts/workflows.md#oma-mode) y [el verificador judge](../guide/skill-eval.md#judge-default).

### Revisión entre contextos (CCR) {#cross-context-review-ccr}

La revisión entre contextos (cross-context review) es la regla según la cual las revisiones de `/ultrawork` se ejecutan en subagentes revisores nuevos y con el contexto aislado, uno por cada grupo de revisiones. El revisor recibe solo los artefactos que revisa, referenciados por ruta (diff, archivos modificados, plan, salida de las pruebas), más la guía de su grupo; nunca ve el historial de la sesión principal ni el razonamiento del implementador. Cada revisor escribe un veredicto estructurado que recopila el coordinador de la fase. Consulta [/ultrawork](../core-concepts/workflows.md#ultrawork).

### Charter {#charter}

Un charter es un bloque de preflight fijo (`CHARTER_CHECK`) que se escribe antes de cualquier código. oh-my-agent no exige ninguno: las definiciones de agentes no piden ninguna salida de preflight fija. Los agentes siguen la política de ejecución compartida: declaran las suposiciones relevantes, preguntan solo cuando la información que falta cambia la corrección o el alcance, y pausan únicamente el trabajo que depende de la respuesta. Un subagente generado no puede preguntarte directamente, así que informa del dato que falta en un resultado `blocked` o `partial`. Consulta [Autorización y aclaración](../core-concepts/agents.md#charter-preflight-charter_check).

### Registro de ejecución y declaración de resultados (claim) {#run-record-and-claim}

Un registro de ejecución es el registro legible por máquina de un intento de un agente, guardado en el directorio de estado por proyecto del perfil, `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` (las versiones anteriores usaban `.agents/state/agent-runs/`); `oma agent begin` lo crea y toma una instantánea del contrato de la tarea. La declaración (claim) es el informe del propio agente en la ruta `.claim.json` correspondiente (u otro archivo escrito tras `begin`), con un estado `completed`, `partial`, `blocked` o `failed`, además de los archivos modificados, los puntos abiertos (`unresolved`), las notas (`notes`) y los archivos entregados (`artifacts`). Cualquier entrada en `unresolved` bloquea la declaración, mientras que `notes` aportan contexto adicional para una persona y no bloquean nada. `oma agent finish` contrasta la declaración con el contrato actual, los recibos y los hashes de los artefactos, y ejecuta primero las comprobaciones faltantes o desactualizadas (salvo que se pase `--no-recheck`) antes de degradar una declaración `completed`. Consulta [Resultados de agentes y reanudación](../guide/agent-results-and-resume.md).

### Recomprobación {#recheck}

Una recomprobación ocurre cuando OMA ejecuta por sí mismo las comprobaciones fijadas que faltan o están desactualizadas sobre los archivos actuales, en lugar de devolver una tarea terminada a un agente. `oma agent finish`, el padre de `oma agent spawn` y `oma agent resume` recomprueban antes de decidir; si las comprobaciones pasan, la declaración se mantiene y el nuevo recibo registra `"recheck": true`. Las recomprobaciones se ejecutan con los permisos de quien invoca el comando: el padre de `spawn` las ejecuta fuera del entorno aislado del agente, y un agente nativo que llama a `finish` por sí mismo las ejecuta dentro de él. Así, una comprobación que falló en la sesión de un agente vuelve a ejecutarse una vez más cuando alguien decide desde otro lugar. `oma agent resume --rerun-failed` vuelve a ejecutar todas las comprobaciones fallidas, y `--no-recheck` las omite todas. Consulta [Resultados de agentes y reanudación](../guide/agent-results-and-resume.md).

## Memoria y proveedores

### Memoria L1 y L2 {#l1-and-l2-memory}

L1 es el [registro de eventos](#event-log): estado local de los flujos, de solo anexado, que leen `oma state verify` y la instantánea de frontera. L2 es la memoria semántica, hechos recuperados que sirve el proveedor `providers.semantic_memory` seleccionado: `agentmemory` (el predeterminado), `honcho` o `none`. Las decisiones obligatorias viven en L1, así que sobreviven a los límites de sesión sin L2. "L1" y "L2" también significan otras cosas: la capa 1 y la capa 2 de una habilidad son su `SKILL.md` y su directorio `resources/` bajo demanda, y `oma docs verify` informa de "L2 references", que son las referencias a archivos, URLs, CLI, scripts, entorno y configuración que extrae de la documentación. Consulta [`memory`](../cli-interfaces/commands.md#memory) y [Memoria semántica de Honcho](../guide/configuration-reference.md#honcho-semantic-memory).

### Proveedor de capacidades {#capability-provider}

Un proveedor de capacidades es la herramienta o el servicio externo que OMA usa para una capacidad, seleccionado en `providers` dentro de `.agents/oma-config.yaml`. Las capacidades son documentación (`docs`, predeterminado `context7`), búsqueda web (`web`, predeterminado `native`), inteligencia de código (`code_intelligence`, predeterminado `oma-code`) y memoria semántica (`semantic_memory`, predeterminado `agentmemory`). Ejecuta `oma link` después de cambiar un proveedor. Consulta [Claves de nivel superior](../guide/configuration-reference.md#top-level-keys) y [Valores predeterminados importantes](./important-defaults.md).

## Planes y archivos fuente

### Plan {#plan}

Un plan es el desglose de tareas legible por máquina en `.agents/results/plan-<sessionId>.json`, que escribe `/plan` y consume `/work`; `/work` crea uno cuando no existe un plan utilizable. Cada tarea indica su agente, su workspace, sus dependencias, sus criterios de aceptación y las comprobaciones obligatorias, y los registros de ejecución toman una instantánea de este contrato. No tiene relación con la resolución de modelos por agente que muestra `oma doctor --profile`, que algunas páginas llaman plan heredado. Consulta [/plan](../core-concepts/workflows.md#plan) e [Iniciar una ejecución nativa](../guide/agent-results-and-resume.md#start-a-native-run).

### SSOT {#ssot}

La fuente única de verdad (SSOT, single source of truth) es el directorio `.agents/`: `<project>/.agents/` en una instalación de proyecto o `~/.oma/.agents/` en una instalación global. Las habilidades, los flujos de trabajo, las definiciones de agentes, las reglas y la configuración viven ahí, y `oma install`, `oma update` y `oma link` generan a partir de él los archivos nativos del proveedor (`.claude/`, `.codex/` y otros). Edita `.agents/` y ejecuta `oma link` en lugar de editar los archivos generados. Algunas páginas usan SSOT para una fuente más acotada, como el manifiesto de agentes programados. Consulta [.agents/: la fuente de verdad](../core-concepts/project-structure.md#agents-the-source-of-truth).
