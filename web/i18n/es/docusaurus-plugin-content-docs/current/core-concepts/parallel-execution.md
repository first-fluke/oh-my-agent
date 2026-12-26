---
title: Ejecución en paralelo
description: Ejecuta varios roles de despacho de OMA en paralelo con la sintaxis actual de la CLI, archivos de tareas, modo inline, aislamiento de workspaces, resolución de modelos y proveedores, monitoreo, IDs de sesión y patrones de recuperación.
---

# Ejecución en paralelo

oh-my-agent ejecuta varios agentes especializados en paralelo. Por ejemplo, los agentes de backend, frontend y mobile pueden trabajar en partes distintas de una aplicación mientras el orquestador los coordina mediante el estado de ejecución duradero y los registros de verificación (receipts).

---

## oma agent spawn: generación de un solo agente {#agentspawn-single-agent-spawning}

### Sintaxis básica

```bash
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

### Parámetros

| Parámetro | Obligatorio | Descripción |
|-----------|-------------|-------------|
| `agent-id` | Sí | Rol de despacho canónico: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra` o `explore` |
| `prompt` | Sí | Descripción de la tarea (cadena entre comillas o ruta a un archivo de prompt) |
| `session-id` | Sí | Agrupa los agentes que trabajan en la misma funcionalidad. Formato: `YYYYMMDD-HHmmss` o cualquier cadena única. |
| `options` | No | Consulta la tabla de opciones siguiente |

### Opciones

| Flag | Corto | Descripción |
|------|-------|-------------|
| `--workspace <path>` | `-w` | Directorio de trabajo del agente. Los agentes solo modifican archivos dentro de este directorio. |
| `--vendor <vendor>` | | Sobrescribe el proveedor de CLI para esta generación (`antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok` o `pi`). |
| `--resumed-from <run-id>` | | Vincula un reintento con la ejecución anterior respaldada por evidencia. |
| `--fallback-vendors <vendors>` | | Proveedores alternativos ordenados y separados por comas cuando el principal no puede ejecutarse. |
| `--task-id <id>` | | Vincula la generación con un ID de tarea del plan de la sesión. |
| `--isolation <mode>` | | `worktree` crea un worktree de Git nuevo en el directorio temporal de worktrees de OMA. El worktree permanece, con los cambios del agente sin confirmar, para revisarlos, confirmarlos y fusionarlos o descartarlos. |
| `--read-only` | | Para un revisor: el agente no modifica ningún archivo y su respuesta se guarda como informe. |
| `--edit-only` | | Aprueba ediciones de archivos y nada más. El agente no ejecuta comandos, así que el padre ejecuta las comprobaciones. Un proveedor sin este modo rechaza el lanzamiento. |
| `--model-id <id>` | | Ejecuta en este modelo, escrito tal como lo espera la CLI destino. Sustituye el plan configurado para este lanzamiento, incluidos su esfuerzo y su ruta de proveedor. |

`--read-only`, `--edit-only` y ninguno de los dos son los tres niveles de permisos de un lanzamiento. Sin ninguno de ellos, el agente se ejecuta con el flag de aprobación automática del proveedor.

| Proveedor | `--edit-only` pasa | Efecto |
|-----------|--------------------|--------|
| Claude Code | `--disallowedTools Bash --permission-mode acceptEdits` | Las ediciones se aplican; la shell no está disponible |
| Grok | `--permission-mode acceptEdits --allow Edit --allow Write` | Las ediciones se aplican; la shell se rechaza |
| Antigravity | `--mode accept-edits` | Las ediciones se aplican; la shell se rechaza |
| Qwen Code | `--approval-mode auto-edit` | Las ediciones se aplican; la shell no está disponible. Qwen restablece el modo en una carpeta en la que no confía |
| Kiro | `--trust-tools=fs_read,fs_write` | Las ediciones se aplican; la shell se rechaza |
| Codex | `--sandbox workspace-write` | Codex no tiene una regla por herramienta: la shell se ejecuta dentro de la sandbox, las escrituras quedan en el workspace y la red está desactivada |
| pi | `--exclude-tools bash,powershell` | Se eliminan las herramientas de shell |
| Cursor, OpenCode, Kilo, Kimi | (ninguno) | Se rechaza salvo que `vendors.<id>.edit_only_flag` indique una restricción |

Las seis primeras filas se ejecutaron contra las CLI instaladas el 2026-11-16 (Claude Code 2.1.325, Grok 1.0.77, agy 1.5.9, Qwen Code 0.27.1, kiro-cli 3.2.1, Codex 0.167.1). Cursor se rechaza porque su herramienta de shell se ejecutó sin `--force`, tanto con `--sandbox enabled` como sin ella. Las reglas propias de permiso del usuario en cada proveedor siguen aplicándose además de estos flags.

### Ejemplos

```bash
# Spawn a backend agent with default vendor
oma agent spawn backend "Implement JWT authentication API with refresh tokens" session-01

# Spawn with workspace isolation
oma agent spawn backend "Auth API + DB migration" session-01 -w ./apps/api

# Override the CLI vendor for this specific spawn
oma agent spawn frontend "Build login form" session-01 --vendor claude -w ./apps/web

# Retry a run while preserving its evidence chain
oma agent spawn backend "Fix the payment gateway issue" session-01 --resumed-from run-123

# Use a prompt file instead of inline text
oma agent spawn backend ./prompts/auth-api.md session-01 -w ./apps/api

# Run inside an isolated git worktree (hypothesis spawn pattern)
oma agent spawn backend "Try a Drizzle-based rewrite" session-01 --isolation worktree

# Hand a task to a named vendor and model, with edits approved and nothing else
oma agent spawn docs ./prompts/translate-intro.md session-01 --vendor grok --model-id grok-4.7 --edit-only
```

---

## Generación paralela con procesos en segundo plano

Para ejecutar varios agentes simultáneamente, usa procesos de shell en segundo plano:

```bash
# Spawn 3 agents in parallel
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api &
oma agent spawn frontend "Build login form" session-01 -w ./apps/web &
oma agent spawn mobile "Auth screens with biometrics" session-01 -w ./apps/mobile &
wait  # Block until all agents complete
```

`&` ejecuta cada agente en segundo plano. `wait` espera hasta que terminan todos los procesos en segundo plano.

### Patrón con workspaces {#workspace-aware-pattern}

Asigna siempre workspaces separados al ejecutar agentes en paralelo para evitar conflictos de archivos:

```bash
# Full-stack parallel execution
oma agent spawn backend "JWT auth + DB migration" session-02 -w ./apps/api &
oma agent spawn frontend "Login + token refresh + dashboard" session-02 -w ./apps/web &
oma agent spawn mobile "Auth screens + offline token storage" session-02 -w ./apps/mobile &
wait

# After implementation, run QA (sequential; depends on implementation)
oma agent spawn qa "Review all implementations for security and accessibility" session-02 --read-only
```

---

## oma agent batch: una sesión por elemento de la lista {#agentbatch-worklist}

Usa un lote cuando muchos elementos tienen la misma forma, como archivos por traducir o módulos por migrar. Cada elemento termina cuando lo dice un comando, no cuando lo dice un agente.

```bash
oma agent batch <agent-id> <prompt-template> --items <file> --check "<command>" [options]
```

- `--items` es un archivo con un elemento por línea (`-` lee stdin). Se omiten las líneas en blanco y los comentarios `#`, y se descartan los duplicados.
- `--check` es un comando que sale con 0 cuando un elemento está listo. `{item}` se sustituye por el elemento en cada argumento; el comando se ejecuta sin shell.
- `<prompt-template>` es un archivo que contiene `{item}`. Cada sesión recibe la plantilla renderizada, el comando de comprobación y la salida actual de la comprobación.

El lote ejecuta primero la comprobación para cada elemento y omite los que ya pasan. Cada elemento restante recibe una sesión de agente por intento, y el padre vuelve a ejecutar la comprobación después de la sesión. Una salida limpia del agente no cuenta: solo cuenta la comprobación. Volver a ejecutar el mismo comando reanuda el lote, porque la comprobación decide qué queda.

| Flag | Descripción |
|------|-------------|
| `--vendor <vendor>` | Proveedor CLI para todos los elementos |
| `--fallback-vendors <vendors>` | Proveedores a los que cambiar, en orden, cuando el actual sigue fallando |
| `--model-id <id>` | Modelo para el proveedor principal; los proveedores de respaldo usan su propia configuración |
| `--edit-only` | Aprobar ediciones de archivos y nada más |
| `--concurrency <count>` | Sesiones simultáneas (predeterminado 3) |
| `--max-attempts <count>` | Sesiones por elemento antes de informarlo como fallido (predeterminado 2) |
| `--dry-run` | Ejecutar las comprobaciones e informar qué se lanzaría |
| `--session-id <id>`, `--workspace <path>`, `--timeout-seconds`, `--deadline` | Mismo significado que en `oma agent spawn` |

Un fallo de proveedor es un lanzamiento que sale con un código distinto de 0 o 3, lo que significa que falló la propia CLI del proveedor (cuota, autenticación, bloqueo). No consume un intento. Tras dos fallos de proveedor seguidos, el lote pasa al siguiente proveedor de respaldo; si no queda ninguno, se detiene e informa los elementos restantes como `not-run`, para no enviar el resto de la lista a un proveedor agotado.

```bash
# Fix lint errors one file per session; rerun the same command to resume
oma agent batch frontend ./prompts/fix-lint.md \
  --items ./files-with-lint-errors.txt \
  --check "bunx biome check {item}" \
  --vendor antigravity --fallback-vendors grok,claude --edit-only
```

El informe se escribe en `.agents/results/batch-<timestamp>/report.json` con una entrada por elemento: `already-passing`, `fixed`, `failed` o `not-run`. El comando sale con 1 si algún elemento es `failed` o `not-run`.

---

## Configuración multi-CLI

oh-my-agent enruta cada agente a la CLI adecuada mediante `model_preset` en `.agents/oma-config.yaml`. Elige un preset integrado para el proveedor que uses y, de forma opcional, sobrescribe agentes individuales.

### Ejemplo de configuración

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed   # mixed: Claude for coordination, Codex for implementation/explore

# Override specific agents on top of the preset
agents:
  frontend: { model: anthropic/claude-sonnet-5-6 }
  backend:  { model: openai/gpt-6.1-terra, effort: high }
```

Los presets integrados son `auto`, `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` y `mixed`. Consulta [Modelos por agente](../guide/per-agent-models.md) para obtener más información.

### Resolución del proveedor

Cuando `oma agent spawn` determina qué CLI usar:

| Prioridad | Fuente | Ejemplo |
|-----------|--------|---------|
| 1 (más alta) | Flag `--vendor` | `oma agent spawn backend "task" session-01 --vendor claude` |
| 2 | Sobrescritura `agents:` en `oma-config.yaml` | `agents: { backend: { model: openai/gpt-6.1-terra } }` |
| 3 | Valores predeterminados del agente en `model_preset` activo | búsqueda del preset para el rol del agente |

El flag `--vendor` siempre tiene prioridad. Si no se proporciona, el sistema revisa las sobrescrituras de `agents:`, después los valores predeterminados del preset y finalmente la CLI alternativa configurada. Con `model_preset: auto`, la configuración nativa del runtime actual proporciona el modelo.

---

## Dentro de Orca {#inside-orca}

Dentro de [Orca](https://github.com/stablyai/orca), oma conserva el contenido de una ejecución (roles, planes, reglas de revisión y de juez, recibos de evidencia) y Orca ejecuta los workers. Una sesión cuenta como sesión de Orca cuando su entorno tiene `ORCA_CLI_COMMAND` u `ORCA_TERMINAL_HANDLE`, que Orca define para cada agente que lanza. Ninguna clave de configuración de oma selecciona esta ruta.

| Qué | Fuera de Orca | Dentro de Orca |
|---|---|---|
| Despacho | Subagente nativo cuando el proveedor coincide; si no, `oma agent spawn` | Cada agente es un worker de Orca: `orca orchestration worker-start --agent <vendor>`, con `--model` y `--effort` cuando la configuración fija un modelo. Cualquier proveedor que Orca tenga instalado puede ejecutar un rol |
| Estado de las tareas | Archivos `task-board-*.md` y `progress-*.md` | Tareas de Orca creadas con `orca orchestration task-create --deps` |
| Espera | Notificaciones de finalización, o sondeo de `oma agent status` y de los archivos de progreso | El coordinador termina su turno; Orca lo despierta cuando un worker envía `worker_done` o hace una pregunta. Sin sondeo |
| Paradas prematuras | El hook Stop devuelve al trabajo un flujo persistente | El hook Stop no interviene, porque no puede ver los workers. Si el coordinador se detiene antes de tiempo, dile que continúe |
| Evidencia | Recibos de `oma agent begin`/`verify`/`finish` | Sin cambios. Cada worker ejecuta esos comandos por sí mismo, y el recibo registra el proveedor del worker |
| Revisores de solo lectura | `oma agent spawn --read-only` | Solo por instrucción: la especificación del worker dice "do not edit files" |
| Límites de coste y tiempo | `session.quota_cap`, `session.execution` | No se aplican. Ambos cuentan solo ejecuciones de `oma agent spawn` |
| Programaciones | `oma schedule` | `orca automations`; `oma schedule` imprime un aviso que apunta allí |

Dos cosas siguen usando `oma agent spawn` dentro de Orca: las listas de trabajo de `oma agent batch` y los agentes bajo `model_preset: free`, porque el enrutamiento de FreeLLMAPI solo existe en la ruta de spawn.

El agente lee el procedimiento de los workers desde `orca skills get orchestration` en tiempo de ejecución, así que sigue la versión de Orca instalada. La regla está en `.agents/skills/_shared/core/dispatch.md`.

---

## Métodos de generación específicos del proveedor

El mecanismo de generación varía según la IDE o CLI:

| Proveedor | Cómo se generan los agentes | Gestión del resultado |
|-----------|-----------------------------|-----------------------|
| **Claude Code** | Las tareas del mismo proveedor usan la herramienta Agent con `.claude/agents/{name}.md`; las tareas entre proveedores recurren a `oma agent spawn`. | Una notificación por agente |
| **Codex CLI** | Las tareas del mismo proveedor usan agentes personalizados nativos de `.codex/agents/{name}.toml`; las tareas entre proveedores recurren a `oma agent spawn`. | Salida JSON |
| **Antigravity CLI/IDE** | `oma agent spawn` mediante el runtime `agy`; no se requieren subagentes nativos personalizados | Registro de verificación duradero y sondeo del archivo de resultados |
| **Cursor** | Usa la integración generada de Cursor cuando está disponible; de lo contrario, `oma agent spawn`. | Sondeo del archivo de resultados |
| **OpenCode / pi** | Usa el puente de extensiones en proceso cuando se selecciona; el trabajo entre proveedores usa `oma agent spawn`. | Sondeo del archivo de resultados |
| **CLI alternativa** | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | Sondeo de resultados respaldados por evidencia |

Cuando se ejecuta dentro de Claude Code, el flujo usa directamente la herramienta `Agent`:

```text
Agent(subagent_type="backend-engineer", prompt="...", run_in_background=true)
Agent(subagent_type="frontend-engineer", prompt="...", run_in_background=true)
```

Varias llamadas a la herramienta Agent en el mismo mensaje se ejecutan realmente en paralelo, sin espera secuencial.

La misma regla de despacho se aplica entre proveedores:

1. Resuelve `target_vendor_for_agent` desde `.agents/oma-config.yaml`.
2. Si coincide con el proveedor del runtime actual, usa el archivo de agente nativo de ese proveedor.
3. Si no coincide, usa `oma agent spawn` solo para ese agente.

---

## Monitoreo de agentes

### Comprobar el estado de un agente individual

```bash
oma agent status <session-id> <agent-id>
```

Imprime `{agent-id}:{status}`, por ejemplo `backend:running`.

---

## Estrategia de ID de sesión

Los IDs de sesión agrupan a los agentes que trabajan en la misma funcionalidad. Buenas prácticas:

- **Una sesión por funcionalidad:** todos los agentes que trabajan en "autenticación de usuarios" comparten `session-auth-01`.
- **Formato:** usa IDs descriptivos: `session-auth-01`, `session-payment-v2`, `20260324-143000`.
- **Generación automática:** `/work` usa el `sid` del hook o, sin hook, un ID con formato `YYYYMMDD-HHmmss`.
- **Reutilización para iterar:** usa el mismo ID de sesión al volver a generar agentes con refinamientos.

Los IDs de sesión determinan:

- Qué archivos de memoria del ámbito de la ejecución leen y escriben (`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`, `result-{agentId}-{taskId}-{runId}-{sessionId}.md`).
- Cómo se agrupan los resultados en el informe final.

---

## Consejos para la ejecución en paralelo

### Hacer

1. **Fija primero los contratos de API.** Ejecuta `/plan` antes de generar agentes de implementación para que frontend y backend coincidan en endpoints, esquemas de solicitud/respuesta y formatos de error.

2. **Usa un ID de sesión por funcionalidad.** Así los resultados de los agentes quedan agrupados.

3. **Asigna workspaces separados.** Usa siempre `-w` para aislar a los agentes:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **Monitorea activamente.** Consulta `oma agent status` para detectar problemas pronto. Un agente que falla consume turnos si no se detecta a tiempo.

5. **Ejecuta QA después de la implementación.** Genera el agente QA secuencialmente cuando terminen todos los agentes de implementación:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01 --read-only
   ```

6. **Itera volviendo a generar agentes.** Si el resultado de un agente necesita ajustes, vuelve a generarlo con la tarea original y el contexto de la corrección. No empieces una sesión nueva.

7. **Empieza con `/oma-mode` si tienes dudas.** Elige la ruta a partir de tu objetivo. Elige `/work` cuando quieras el flujo dirigido por el PM con una sola pasada de QA sobre el resultado completo.

### No hacer

1. **No dejes que dos agentes cambien los mismos archivos.** Cada uno sobrescribe el trabajo del otro. Da a cada agente sus propios archivos, o su propio worktree: `--isolation worktree` para un solo spawn, [`oma run worktrees` y `oma run merge`](../cli-interfaces/commands.md#run-worktrees) para las tareas de un plan.

2. **No ejecutes más de 3 agentes a la vez.** Más agentes simultáneos no siempre significan resultados más rápidos. Cada agente necesita recursos de memoria y CPU. El valor predeterminado de 3 está ajustado para la mayoría de los sistemas.

3. **No omitas la planificación.** Generar agentes sin un plan provoca desalineación: por ejemplo, frontend puede implementar una forma de API distinta de la de backend.

4. **No ignores agentes fallidos.** El trabajo de un agente fallido está incompleto. Revisa su declaración de resultados estructurada o el archivo de resultados del ámbito de la ejecución para ver el motivo del fallo, corrige el prompt y vuelve a generarlo.

5. **No mezcles IDs de sesión para trabajo relacionado.** Si backend y frontend trabajan en la misma funcionalidad, deben compartir un ID de sesión para que el orquestador pueda coordinarlos.

---

## Ejemplo de extremo a extremo

Un flujo completo de ejecución en paralelo para crear una funcionalidad de autenticación de usuarios:

```bash
# Step 1: Plan the feature
# (In your AI IDE, run /plan or describe the feature)
# This creates .agents/results/plan-{sessionId}.json with task breakdown

# Step 2: Spawn implementation agents in parallel
oma agent spawn backend "Implement JWT auth API with registration, login, refresh, and logout endpoints. Use Argon2id for password hashing. Follow the API contract in .agents/results/api-contracts/" session-auth-01 -w ./apps/api &
oma agent spawn frontend "Build login and registration forms with email validation, password strength indicator, and error handling. Use the API contract for endpoint integration." session-auth-01 -w ./apps/web &
oma agent spawn mobile "Create auth screens (login, register, forgot password) with biometric login support and secure token storage." session-auth-01 -w ./apps/mobile &

# Step 3: Wait for all implementation agents
# (monitor them from a second terminal; see the block below)
wait

# Step 4: Run QA review
oma agent spawn qa "Review all auth implementations across backend, frontend, and mobile for OWASP Top 10 compliance, accessibility, and cross-domain consistency." session-auth-01 --read-only

# Step 5: If QA finds issues, re-spawn specific agents with fixes
oma agent spawn backend "Fix: QA found missing rate limiting on login endpoint and SQL injection risk in user search. Apply fixes per QA report." session-auth-01 -w ./apps/api

# Step 6: Re-run QA to verify fixes
oma agent spawn qa "Re-review backend auth after fixes." session-auth-01 --read-only
```

---

## Ver también

- [Resultados de agentes y reanudación](../guide/agent-results-and-resume.md): registros de verificación (receipts) de la ejecución, declaraciones de resultados y `oma agent resume`
- [Guía de proyectos multiagente](../guide/multi-agent-project.md)
- [Modelos por agente](../guide/per-agent-models.md)
- [El flujo de trabajo /work](./workflows.md#work)
- [Referencia de comandos de la CLI](../cli-interfaces/commands.md)
