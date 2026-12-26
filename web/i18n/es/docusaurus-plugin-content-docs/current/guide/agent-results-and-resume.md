---
title: "Guía: Resultados de agentes y reanudación"
sidebar_label: Resultados y reanudación
description: Registra el trabajo de los agentes con declaraciones verificables, entiende las recomprobaciones automáticas, restaura archivos entregados modificados y reanuda sesiones incompletas.
---

# Resultados de agentes y reanudación

OMA trata el resultado de un agente como un registro de evidencia, no solo como un código de salida de proceso. Un registro de ejecución guarda los ID de tarea y sesión, los hashes del árbol de trabajo, los recibos de comprobación, los archivos modificados, los puntos abiertos (`unresolved`), las notas (`notes`) y los hashes de los archivos entregados.

Usa este ciclo de vida directamente para agentes nativos. Los flujos de trabajo y `oma agent spawn` crean los mismos registros y dejan el paso final al proceso padre. Para las definiciones, consulta [Registro de ejecución y declaración](../getting-started/glossary.md#run-record-and-claim), [Recomprobación](../getting-started/glossary.md#recheck) y [Plan](../getting-started/glossary.md#plan) en el glosario.

## Cuando una tarea no se acepta {#when-a-task-is-not-accepted}

Ejecuta primero `oma agent resume SESSION_ID --dry-run`. No ejecuta nada, no cambia nada y devuelve un estado y un motivo para cada tarea de la sesión. Ese resultado te indica qué hacer después:

| Estado y motivo | Qué significa | Siguiente paso |
| --- | --- | --- |
| `ready`, `due: "recheck"` | Una comprobación no se ha ejecutado, un archivo o una dependencia cambió después, o solo falló en la sesión de un agente | Ejecuta `oma agent resume SESSION_ID --no-agents`. OMA ejecuta las comprobaciones y la declaración se mantiene si pasan |
| `ready`, `TASK goes first, because its last run has left FILE changed` | Otra tarea no está terminada y modificó un archivo que esta tarea entregó | Ejecuta `oma agent resume SESSION_ID`. Primero inicia un agente para esa tarea. Esta vuelve a ser válida cuando la nueva declaración nombra el archivo |
| `ready`, `due: "agent"` | El trabajo no está terminado: falla una comprobación, `unresolved` indica un punto abierto o el agente terminó con error | Corrígelo tú mismo o ejecuta `oma agent resume SESSION_ID` para iniciar un agente |
| `ready` or `blocked`, `... If something else than the files is the reason, ...` | Una comprobación falló y nada ha cambiado desde entonces. El trabajo puede estar mal, pero el motivo también puede ser una sandbox, un inicio de sesión antiguo o un servicio caído | Si no es el trabajo, resuelve el motivo y [vuelve a ejecutar la comprobación](#run-a-failed-check-again---rerun-failed): `oma agent resume SESSION_ID --no-agents --rerun-failed` |
| `blocked`, `A current contract with retry_policy=safe is required ...` | El trabajo no está terminado y OMA no puede iniciar un agente porque la política es `manual` (la predeterminada). El resto del motivo indica la causa | Corrígelo tú mismo o inicia una nueva ejecución |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | Las comprobaciones pasan, pero un archivo entregado cambió y ninguna declaración posterior lo nombra en su estado actual | [Restaura el archivo o declara su nuevo contenido](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | Las comprobaciones pasan, pero a la declaración le falta una decisión obligatoria, un campo o un archivo entregado | Inicia una nueva ejecución con una declaración corregida |
| `blocked`, `A dependency is blocked, failed or still running` | Esta tarea espera a otra | Resuelve primero esa tarea |
| `blocked`, `TASK has to be settled first, because ...` | Esa tarea modificó un archivo entregado por esta. No está terminada y OMA no puede iniciar un agente para ella | [Resuelve primero esa tarea](#files-that-several-tasks-write). Restaura el archivo solo si nadie va a continuar con ella |
| `blocked`, `Attempt limit reached` | Se agotaron los intentos del plan, así que no es posible una nueva ejecución | Corrígelo tú mismo |
| `running`, pero nadie trabaja en ella | Nadie finalizó una ejecución nativa | Finalízala con una declaración que indique `partial` o `failed` |

**Para corregirlo tú mismo**, modifica los archivos y ejecuta `oma agent resume SESSION_ID --no-agents`. OMA vuelve a ejecutar la comprobación porque un archivo cambió, y la declaración anterior se mantiene si pasa. Esto no necesita una nueva declaración, una nueva ejecución ni un intento, y funciona también con `retry_policy: "manual"`.

**Vuelve a ejecutar una comprobación fallida** cuando los archivos están bien y el motivo fue otra cosa, como una sandbox sin red o un servicio caído. Resuelve eso y luego ejecuta `oma agent resume SESSION_ID --no-agents --rerun-failed`. Esto tampoco necesita una nueva declaración, ni una nueva ejecución ni un intento adicional.

**Inicia una nueva ejecución** cuando ninguna de estas opciones basta. Una ejecución terminada conserva su declaración. Por tanto necesitas una nueva ejecución cuando un punto abierto ya se resolvió o era solo una observación (ponla en `notes` esta vez), o cuando falta una decisión obligatoria.

Solo se puede reanudar una sesión con plan. Sin plan, el motivo aparece en `unresolved` en la salida de `finish`.

## Ciclo de vida de un vistazo

| Paso | Comando | Registra | Conservar |
| --- | --- | --- | --- |
| 1. Contrato | Editar `.agents/results/plan-SESSION_ID.json` | `acceptance_criteria` y `required_checks` de la tarea | ID de sesión, ID de tarea |
| 2. Inicio | `oma agent begin AGENT TASK SESSION_ID --workspace .` | Registro de ejecución con estado `running` | `runId`, `claimPath` |
| 3. Contexto (opcional) | `oma agent context AGENT --difficulty Medium` | Nada | Contexto del prompt |
| 4. Verificación | `oma agent verify RUN_ID --required` | Un recibo por comprobación (JSON en stdout, salida de las comprobaciones en stderr) | Código de salida |
| 5. Declaración | Escribir JSON en `claimPath` | Archivo de declaración | Nada |
| 6. Finalización | `oma agent finish RUN_ID CLAIM_PATH` | La declaración, luego las comprobaciones faltantes o desactualizadas que ejecuta OMA y el estado final | `status` |
| 7. Recuperación | `oma agent resume SESSION_ID --dry-run`, `--no-agents` o sin ninguno | Nada con `--dry-run`; en caso contrario, un informe de progreso y lo decidido | Estado por tarea |

`oma agent spawn` realiza los pasos 2 y 6 por ti: el proceso padre inicia la ejecución y la finaliza cuando el hijo termina, incluida cualquier recomprobación.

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

Una declaración también puede informar `partial`, `blocked` o `failed` directamente. `finish` nunca eleva una declaración, y un código de salida distinto de cero hace que cualquier ejecución sea `failed`. Con `--no-recheck`, una ejecución sin recibos termina en `partial`. Una ejecución con recibos termina en `failed` cuando una comprobación fijada falta, falló o es anterior a un cambio en las entradas. Un cambio fuera de las `inputs` declaradas la deja en `completed`, con el mensaje `Nobody has checked this`.

## Iniciar una ejecución nativa {#start-a-native-run}

Define primero la tarea, sus `acceptance_criteria` y sus `required_checks` en `.agents/results/plan-SESSION_ID.json`:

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

Reemplaza la tarea, el criterio y la comprobación por el contrato de aceptación real del proyecto. El campo opcional `inputs` limita el cálculo de hashes a archivos o carpetas relativos al proyecto. Incluye todo lo que leen las comprobaciones, también pruebas, configuración y archivos de dependencias. Si no estás seguro, omite `inputs`; entonces cuenta todo el árbol. Lo que Git ignora dentro de una carpeta declarada no cuenta (como `__pycache__`), salvo que Git ignore todo lo que hay en ella. Declara explícitamente un archivo o carpeta ignorado cuando una comprobación dependa de él.

Desde la raíz del proyecto, inicia la ejecución:

```bash
oma agent begin docs docs demo-1 --workspace .
```

El comando imprime JSON con un UUID `runId` generado y `claimPath`:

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

`begin` crea el registro de ejecución en `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` y guarda una instantánea del contrato de la tarea. Si una ejecución anterior ya trabajó en la misma tarea, `begin` indica en stderr qué dejó pendiente.

## Cargar contexto y ejecutar la tarea

Carga las referencias seleccionadas por el grafo antes de editar:

```bash
oma agent context docs --difficulty Medium
```

La dificultad debe ser `Simple`, `Medium` o `Complex`. Si no existe contexto basado en grafo, corrige la definición de la tarea o sigue la ruta nativa de búsqueda documentada del proyecto; no fabriques un recibo.

Ejecuta la tarea en el espacio de trabajo registrado por `begin`. Mantén fijo el plan de la sesión mientras la ejecución esté activa. Si cambian los criterios de aceptación o las comprobaciones obligatorias, actualiza el plan con un nuevo ID de sesión e inicia una nueva ejecución.

## Registrar la verificación

Ejecuta todas las comprobaciones fijadas al contrato de aceptación:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify` imprime solo JSON en stdout: un array de recibos para `--required` y `--affected`, y un único recibo para `-- <command>`. Lo que imprimen las comprobaciones va a stderr, así que `oma agent verify RUN_ID --required | jq` funciona.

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
    "alone": true,
    "place": "claude"
  }
]
```

`place` indica el agente en cuya sesión se ejecutó la comprobación, junto con las señales de su sandbox, por ejemplo `codex (CODEX_SANDBOX_NETWORK_DISABLED)`. El recibo de una comprobación que ejecutas en tu propia terminal no tiene `place`.

También puedes registrar cualquier comando individual:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

Cuenta para un criterio solo si su comando y carpeta coinciden con una comprobación fijada. Otro comando que falle en los archivos actuales hace que OMA rechace la declaración, aunque pasen todas las comprobaciones fijadas.

Usa `--affected PATH...` solo cuando el grafo tenga una selección completa de pruebas para esas rutas. Las comprobaciones se ejecutan en serie por ejecución. Un código de salida distinto de cero es una comprobación fallida. Si un archivo cambia durante una comprobación o después, OMA vuelve a ejecutarla antes de aceptar la declaración.

## Escribir y finalizar la declaración

Para tareas que toman una decisión de arquitectura, API o migración de la que depende trabajo posterior, declara `required_decisions` en la tarea antes del despacho:

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

Omite este campo cuando la tarea siga una decisión existente. Lista los temas sugeridos con `oma state decisions list --agent db-engineer --json`.

Escribe el archivo de declaración:

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status` es `completed`, `partial`, `blocked` o `failed`.
- `changedFiles` enumera cada archivo que modificaste, moviste o eliminaste. OMA guarda sus hashes para saber más tarde qué ejecución respalda [un archivo que escriben varias tareas](#files-that-several-tasks-write).
- `unresolved` enumera lo que aún le falta a la tarea, como un criterio no cumplido o una duda sobre tu propio trabajo. Cualquier entrada en `unresolved` bloquea la declaración, así que declara `partial` cuando algo quede abierto.
- `notes` enumera lo demás que una persona debería saber, como un fallo previo en `main` o un cambio que no hiciste tú. Las notas no bloquean nada; `finish`, `resume` y `spawn` las muestran.
- Si una comprobación obligatoria no pudo ejecutarse, o solo falló por el lugar donde trabajas (sin red, una herramienta ausente, sin inicio de sesión), declara `completed` e indícalo en `notes`. OMA ejecuta la comprobación por sí mismo. Si `finish` se ejecuta en la misma sandbox, la comprobación también falla allí y la ejecución termina en `failed` por ahora. La siguiente decisión [en otro lugar](#run-a-failed-check-again---rerun-failed) la ejecuta una vez más. Una comprobación que falla por el trabajo no es un caso así.
- `artifacts` enumera archivos regulares con su ruta desde la raíz del proyecto. `finish` guarda una copia de cada archivo entregado de hasta 10 MB junto a los registros de ejecución.
- Usa `verificationSkipped` solo para una revisión no ejecutable; nunca anula una comprobación fallida.

Incluye las decisiones sustantivas en el array opcional `decisions`:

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

Una decisión obligatoria faltante mantiene el resultado en `partial` aunque las comprobaciones pasen. Las decisiones de otra tarea o de otro intento no cuentan.

Finaliza una ejecución nativa tras escribir la declaración:

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

Puedes usar `claimPath` de `begin` u otro nombre de archivo escrito durante la ejecución. `finish` rechaza dos tipos de archivos y deja la ejecución abierta:

- un archivo escrito antes de que comenzara la ejecución, y
- el `claimPath` de otra ejecución.

`finish` registra primero la declaración y después ejecuta las comprobaciones fijadas que falten o estén desactualizadas. Si un límite de tiempo interrumpe `finish`, la declaración queda registrada y el siguiente `oma agent resume` continúa desde ahí. Mientras OMA ejecuta esas comprobaciones, `oma agent status` informa `running`. Cuando otra ejecución trabaja en la misma carpeta, `finish` deja los cambios fuera de `inputs` al siguiente `resume`. Entonces una ejecución puede terminar en `completed` y `resume` seguir respondiendo `ready`.

`finish` imprime el registro de ejecución con `checksRun`, el número de comprobaciones que OMA ejecutó por sí mismo, y `changed`, los archivos que cambiaron desde las comprobaciones de la declaración. El recibo de esa comprobación incluye `"recheck": true`. `recheck` en el registro indica cuándo OMA aceptó la declaración, qué había quedado pendiente y qué archivos habían cambiado:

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

`finish` sale con código `0` solo cuando la ejecución termina en `completed`.

`finish` rechaza finalizar una ejecución gestionada iniciada con `oma agent spawn`; el proceso padre es su propietario.

## Comportamiento en spawn y en ejecuciones nativas

`oma agent spawn` crea una ejecución, inyecta la identidad de ejecución y las instrucciones de declaración en el prompt del hijo, captura el código de salida del hijo y ejecuta las comprobaciones fijadas faltantes o desactualizadas cuando el hijo termina. Un hijo de solo lectura termina su último mensaje con una línea `OMA_RESULT_JSON: {...}`; el padre la persiste y guarda el resto como informe en `.agents/results/`. Cuando un agente lanzado falla, el final de su salida queda en `RUN_ID.output.txt` junto al registro de ejecución.

Los informes legibles en `.agents/results/` y las notas en `.agents/state/memories/` ayudan a seguir el progreso. El registro de ejecución en `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` es la evidencia usada para reutilizar y reanudar. En una sesión de Codex iniciada por ti, consulta [Permisos de Codex](./codex-permissions.md) para que los agentes puedan escribir en `.agents/`.

## Inspeccionar y reanudar una sesión

Primero inspecciona qué haría OMA sin ejecutar nada:

```bash
oma agent resume demo-1 --dry-run
```

Cada tarea se clasifica como `reused`, `ready`, `running` o `blocked`. Después de ejecutar algo, `resume` también responde `completed` (aceptada ahora mismo) y `failed` (el nuevo agente tampoco aportó evidencia válida). En una tarea `ready`, `due` indica si espera un `recheck` o un `agent`:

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
  claim -->|yes| stale{"Pinned check missing, failed only at another place, or a file or a dependency changed since it ran?"}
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

Reglas clave durante `resume`:

- **Las recomprobaciones no necesitan `retry_policy: "safe"` ni consumen intentos.** Una comprobación compartida por varias tareas se ejecuta una vez por estado de archivos.
- **Qué activa una recomprobación:** una comprobación fijada no se ha ejecutado, solo falló en otro lugar, cambió una entrada declarada, cambió otro archivo del árbol de trabajo o una tarea padre tiene un nuevo resultado de agente. Un padre que pasó su propia recomprobación cuenta como vigente. Los archivos que escribe OMA no cuentan, ni tampoco lo que las comprobaciones reescriben en cada ejecución, como un informe.
- **Ronda final de comprobación:** tras terminar el último agente, OMA ejecuta una ronda más de recomprobaciones para tareas cuyos archivos cambiaron y luego vuelve a inspeccionar sin ejecutar comprobaciones. Solo queda `blocked` una tarea que siga fallando, cuyos archivos sigan cambiando o cuyo archivo entregado haya cambiado sin una declaración posterior que lo nombre.
- **Archivos que escriben varias tareas:** un archivo entregado, como un changelog, no cuenta como cambiado cuando una declaración posterior aceptada lo nombra en su estado actual. Si una tarea sin terminar lo dejó cambiado, esa tarea va primero. Consulta [más abajo](#files-that-several-tasks-write).
- **La repetición automática de agentes** requiere `retry_policy: "safe"`, un prompt y un agente repetibles e intentos restantes. La política predeterminada es `manual`. `max_attempts` del plan es `3` por defecto, incluido el intento original; `--max-attempts` puede reducirlo, no aumentarlo.
- **Código de salida:** `resume` sale con `0` solo cuando todas las tareas se aceptan. `--dry-run` siempre sale con `0`.

### Recomprobar sin iniciar agentes (`--no-agents`)

Para comprobar por la mañana si el trabajo de la noche sigue vigente, ejecuta:

```bash
oma agent resume demo-1 --no-agents
```

`--no-agents` ejecuta todas las recomprobaciones pendientes y decide sobre cada tarea, incluso si pasó el límite de tiempo de la sesión, sin iniciar ningún agente:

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

Para ejecutar también las tareas `ready` (`due: "agent"`) en orden de dependencias:

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

OMA escribe un informe de progreso en `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/` y mantiene un lease de sesión para que dos coordinadores no reanuden la misma sesión a la vez. `resume` inicia un nuevo intento; no restaura una conversación de modelo interrumpida. Finaliza una ejecución nativa interrumpida con una declaración `partial` o `failed` antes de reanudar.

### Volver a ejecutar una comprobación fallida (`--rerun-failed`) {#run-a-failed-check-again---rerun-failed}

Una comprobación puede fallar aunque los archivos estén bien: la sandbox de un agente no tiene red, falta una herramienta, un inicio de sesión caducó o un servicio estaba caído. En ese caso ningún cambio de archivo ayuda.

OMA resuelve el caso más común por sí mismo. Una comprobación que falló en la sesión de un agente vuelve a ejecutarse una vez más cuando alguien decide en otro lugar: cuando ejecutas `resume` en tu terminal, por ejemplo, o cuando el padre de un agente lanzado finaliza la ejecución.

```json
{
  "taskId": "docs",
  "status": "ready",
  "reason": "A recheck is due, because net failed with exit code 1 in the session of codex (CODEX_SANDBOX_NETWORK_DISABLED). OMA runs net once more here",
  "due": "recheck",
  …
}
```

En el mismo lugar la comprobación no vuelve a ejecutarse. Un fallo fuera de cualquier agente es la última palabra en todas partes, y también lo es uno registrado por una versión anterior. Así, una comprobación que realmente falla lo hace como mucho una vez en cada lugar, y una comprobación que pasó cuenta en todas partes.

En todos los demás casos, resuelve el motivo y pide la comprobación de nuevo:

```bash
oma agent resume demo-1 --no-agents --rerun-failed
```

OMA vuelve a ejecutar entonces las comprobaciones fallidas de todas las declaraciones, sin importar dónde fallaron. La declaración se mantiene si pasan, y el registro indica que alguien lo solicitó. Añade `--dry-run` para ver primero qué comprobaciones son. Esta opción no puede combinarse con `--no-recheck`.

El nombre del lugar proviene del entorno del comando. Estas variables indican una sandbox:

| Agente | Variables |
| --- | --- |
| Codex | `CODEX_SANDBOX` (solo en macOS), `CODEX_SANDBOX_NETWORK_DISABLED` |
| Claude Code | `SANDBOX_RUNTIME` |
| Cursor | `CURSOR_SANDBOX` |
| Qwen Code | `SANDBOX` |

Sin una variable de este tipo, el interior y el exterior de una sandbox son el mismo lugar para OMA. Usa `--rerun-failed` ahí. OMA nunca acepta una declaración por su lugar.

### Omitir las recomprobaciones automáticas (`--no-recheck`)

Las recomprobaciones se ejecutan con los permisos de quien ejecuta `finish`, `resume` o `spawn`, sobre código escrito por un agente. El padre de `oma agent spawn` las ejecuta fuera del entorno aislado del agente; cuando un agente nativo llama a `finish` por sí mismo, se ejecutan dentro de su entorno aislado. Fija solo comprobaciones seguras de repetir.

Pasa `--no-recheck` a `finish`, `resume` o `spawn` cuando no quieras que OMA ejecute comprobaciones automáticamente:

```bash
oma agent resume demo-1 --no-agents --no-recheck
```

Con `--no-recheck`, solo las `inputs` declaradas deciden si la evidencia se mantiene, y el motivo nombra los archivos fuera de `inputs` que nadie comprobó:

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

## Restaurar un archivo entregado modificado {#restore-a-changed-delivered-file}

Cuando un archivo entregado (`artifacts`) difiere de lo declarado, OMA ejecuta primero las comprobaciones faltantes o anteriores a un cambio. Si alguna falla, el trabajo no está terminado y un agente o una persona debe trabajar de nuevo. Si todas pasan, `resume` marca la tarea como `blocked` con `WORKFLOW_EVIDENCE_FAILURE` y nombra el archivo junto con ambos hashes SHA-256. No inicia ningún agente para esa tarea, ni siquiera con `retry_policy: "safe"`, para que nadie sobrescriba lo que una persona acaba de cambiar. Mientras quede una comprobación pendiente, `--dry-run` muestra `ready` (`due: "recheck"`) y el motivo también nombra el archivo.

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

Inspecciona primero qué cambió sin escribir nada. El motivo contiene el comando:

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run` imprime JSON en stdout y un diff de estilo Git en stderr:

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

Luego tienes dos salidas:

1. **El contenido declarado era el correcto:** restaura el archivo byte a byte desde la copia guardada en `finish`:
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # O restaura solo archivos concretos:
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   OMA guarda una copia de lo que reemplazó e imprime su ruta en `replaced`. Tras la restauración, la declaración vuelve a ser válida (`reused`). Si otra declaración aceptada necesita el contenido actual, `restore` deja el archivo intacto y sale con `1` salvo que lo nombres explícitamente. OMA no tiene copia de archivos de más de 10 MB, de declaraciones registradas por una versión anterior ni tras eliminarlas con `oma memory gc`; `restore` lo indica y sale con `1`.
2. **El contenido nuevo es el correcto:** deja el producto y el plan como están y declara el nuevo archivo en una nueva ejecución (`begin` / `spawn` con `verify --required`, y el archivo en `artifacts`, o en `changedFiles` si desapareció). Esta ejecución puede volver a escribir el archivo. Termina en `failed` si cambia cualquier otra cosa que cubran las comprobaciones, y en `partial` si su declaración omite el archivo. Cuenta como un intento, y OMA rechaza otra ejecución de este tipo hasta que se acepte de nuevo una declaración de la tarea.

### Archivos que escriben varias tareas {#files-that-several-tasks-write}

A menudo una tarea posterior explica el cambio, por ejemplo cuando tres tareas seguidas añaden una línea a `CHANGELOG.md`. Un archivo entregado no cuenta como cambiado cuando OMA aceptó una declaración posterior que lo nombra en su estado actual, en `artifacts` o en `changedFiles`. Lo mismo vale si esa tarea movió o eliminó el archivo. La tarea anterior sigue aceptada y el motivo nombra la ejecución que respalda el archivo:

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

Las líneas desaparecidas no deciden nada. Pero revísalas cuando el motivo las mencione: la tarea posterior pudo sobrescribir el trabajo de la anterior, y una comprobación no siempre lo detecta.

Si alguien modifica el archivo después de la última de estas declaraciones, todas esas tareas quedan `blocked` y una sola decisión las resuelve todas. Cada motivo nombra la ejecución con la última versión aceptada. Restaura esa versión o declara la nueva en una nueva ejecución de cualquiera de esas tareas.

La última de estas tareas también puede estar sin terminar: su agente añadió una línea a `CHANGELOG.md` y luego la ejecución terminó en `partial` o se apagó el equipo. Nadie respalda el archivo en su estado actual, y solo la siguiente declaración de esa tarea puede hacerlo. Por eso `resume` la ejecuta primero, incluso antes que las tareas en las que se apoya, siempre que sus comprobaciones pasen. Estas esperan como `ready` (`due: "recheck"`), y su motivo nombra la tarea que va primero.

El prompt del nuevo agente nombra los archivos que la última ejecución dejó modificados, y `oma agent begin` imprime lo mismo en stderr. La nueva declaración debe nombrar esos archivos, salvo que el agente devuelva el contenido declarado. Si no hace ninguna de las dos cosas, las tareas anteriores terminan en `blocked`. También quedan `blocked` cuando OMA no puede iniciar un agente para la tarea sin terminar, por ejemplo porque es `manual`. Resuelve entonces esa tarea y volverán a ser válidas.

Un informe en `.agents/results/` pertenece solo a su ejecución, por lo que cualquier cambio allí siempre requiere una decisión.

## Ejemplos de recuperación

| Situación | Acción | Resultado esperado |
| --- | --- | --- |
| No se ejecutó una comprobación obligatoria o cambiaron las entradas | Ejecuta `oma agent finish` o `oma agent resume SESSION_ID --no-agents`. | OMA ejecuta las comprobaciones faltantes o desactualizadas. Si pasan, la declaración se mantiene sin iniciar un agente. |
| Falló una comprobación obligatoria | Antes de `finish`: corrige los archivos y vuelve a ejecutar `oma agent verify RUN_ID --required`. Después de `finish`: corrige los archivos y ejecuta `oma agent resume SESSION_ID --no-agents`. | OMA vuelve a ejecutar la comprobación porque un archivo cambió. La declaración se mantiene si pasa, sin nueva declaración ni nueva ejecución. |
| Falló una comprobación por una sandbox, un inicio de sesión antiguo o un servicio caído | Resuelve eso y luego ejecuta `oma agent resume SESSION_ID --no-agents --rerun-failed`. | OMA vuelve a ejecutar las comprobaciones fallidas sobre los mismos archivos. La declaración se mantiene si pasan, sin nueva declaración ni nueva ejecución. |
| Un archivo entregado cambió después de la declaración | Ejecuta el comando `oma agent restore` del motivo, primero con `--dry-run`, o declara el nuevo contenido en una nueva ejecución. | Restaurar vuelve a dejar la declaración en `reused`; una nueva ejecución declara el nuevo contenido. |
| El proceso murió antes de escribir una declaración | Ejecución nativa: finalízala con una declaración `partial` o `failed`. Ejecución lanzada: no hace falta hacer nada, `resume` detecta que el proceso terminó. Luego ejecuta `oma agent resume SESSION_ID --dry-run`. | Una tarea `safe` queda `ready` (`due: "agent"`); una tarea `manual` queda `blocked`. |
| Una dependencia tiene un nuevo resultado de agente | Ejecuta `oma agent resume SESSION_ID --no-agents` (o sin `--no-agents`). | Las tareas dependientes se recomprueban primero; solo se inicia un agente si falla una comprobación. |
| Cambió el contrato del plan | Inicia una nueva sesión y una nueva ejecución cuando el plan sea estable. | La nueva ejecución guarda el nuevo contrato; la evidencia anterior no se reutiliza. |
| Una tarea necesita una decisión | Regístrala como `blocked` o incluye el punto abierto en `unresolved`. | Una tarea `manual` permanece `blocked`. En una tarea `safe`, `oma agent resume` inicia un agente, así que decide primero o usa `--no-agents`. |

## Siguientes pasos

- Mensajes de error de `begin`, `verify`, `finish`, `restore` y `resume`: [Solución de problemas](./troubleshooting.md#find-your-error)
- Errores de análisis, herramientas de proveedor faltantes, programaciones y datos de evaluación obsoletos: [Solución de problemas](./troubleshooting.md)
- Definir planes con contratos de tareas: [Proyectos multiagente](./multi-agent-project.md)
