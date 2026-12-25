---
title: "Evaluación de utilidad de habilidades"
sidebar_label: Evaluación de habilidades
description: Cómo escribir fixtures de tareas de evaluación para oma skill eval, la convención del directorio .agents/eval/, los tipos de comprobador, los modos de ejecución mock/live y las soluciones a los errores comunes.
---

# Evaluación de utilidad de habilidades

`oma skill eval` mide el efecto de cargar una habilidad en los resultados de tareas del agente. `oma skill audit` responde otra pregunta: si dos habilidades son redundantes.

El diseño sigue un hallazgo de SkillLens (arXiv:2605.23899): la utilidad de una habilidad es independiente de que su descripción sea distintiva. Una habilidad distinta puede seguir siendo inútil y una que se solapa puede seguir ayudando.

---

## Cómo funciona {#how-it-works}

Para cada fixture de tarea, el comando ejecuta dos brazos:

1. **Brazo base**: envía el prompt de la tarea a un agente sin la habilidad.
2. **Brazo de tratamiento**: antepone `SKILL.md` al prompt y envía la misma tarea. Los archivos de la habilidad están en una carpeta que el prompt nombra.

Ambos brazos pueden abrir los archivos de su propia carpeta. [`--against`](#compare-two-texts) añade un tercer brazo con otro texto de la habilidad.

Cada brazo recibe una puntuación (0 = falla, 1 = pasa) mediante el comprobador de la tarea. La métrica principal es:

```text
utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)
```

Una habilidad aprueba cuando `utilityLift ≥ 5%`, cada brazo se ejecutó al menos dos veces (`--trials`) y el intervalo del 95 % de la mejora queda por encima de cero. Si falta algo de esto, se marca como advertencia; sin mejora, falla. Se necesitan al menos 5 tareas puntuables para emitir un veredicto.

---

## Inicio rápido {#a-minimal-working-fixture-set}

Para emitir un veredicto se necesitan cinco fixtures (`MIN_TASKS = 5`). Este es un conjunto mínimo para una habilidad `oma-scholar` imaginaria. Cuatro usan el juez predeterminado; `structured-output` usa un comprobador `assert` determinista.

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

Después ejecuta:

```bash
# Seed rollouts (local only — re-run after any SKILL.md edit)
oma skill eval --skill oma-scholar --live --record --yes

# Offline replay
oma skill eval --skill oma-scholar --json
```

La ejecución live muestra una vista previa antes del despacho. Con estos cinco fixtures muestra dos brazos por tarea más dos llamadas al juez por cada tarea con juez (el proveedor depende de tu configuración):

```text
Skill eval live run preview:
  skill: oma-scholar
  tasks: 5  trials: 1  spawns: 10 arm + 8 judge = 18 dispatches
  vendor/model: claude / claude-sonnet-5-6
  read-only: enforced (all spawns use readOnly: true)
  record: rollouts will be written to <project>/.agents/eval/oma-scholar/_rollouts/
```

Una sola ejecución por tarea da como máximo `[WARN]`. Añade `--trials 3` para un veredicto que pueda aprobar.

Lee el resultado según las indicaciones de [Leer el informe](#reading-the-report).

---

## Convención `.agents/eval/<skill>/` {#the-agentsevalskill-convention}

Coloca los fixtures de tareas bajo `.agents/eval/<skill>/`. Esta ruta está dentro de `.agents/`, pero fuera del propio directorio de la habilidad, por lo que sobrevive a `oma update` sin sobrescribir evaluaciones escritas por el usuario.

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

Los archivos cuyo nombre empieza por `_` se omiten al cargar los fixtures. El subdirectorio `_rollouts/` contiene las salidas registradas de ejecuciones anteriores con `--live --record`.

---

## Esquema del fixture de tarea {#task-fixture-schema}

Cada fixture es un archivo YAML con los campos siguientes:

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

| Campo | Obligatorio | Descripción |
|:------|:---------|:-----------|
| `id` | Sí | Identificador único de la tarea (se usa en nombres de rollouts e informes) |
| `skill` | Sí | Habilidad evaluada (coincide con el nombre del directorio padre) |
| `domain` | Sí | Etiqueta de dominio que se usa para agrupar y para seleccionar las tareas vecinas de transferencia negativa |
| `prompt` | Sí | Prompt de tarea que se envía a ambos brazos |
| `project` | No | Carpeta con un proyecto pequeño que ambos brazos modifican (consulta [command](#command)) |
| `replace_in_skill` | No | Palabras de la habilidad, cada una con otra inventada que la sustituye durante la ejecución. Para nombres que los modelos saben de memoria por un repositorio público: solo un agente que ha leído la habilidad puede dar el nombre inventado. |
| `checker` | No | Cómo puntuar la salida del brazo. Si se omite, el valor predeterminado es `{ type: judge }`. |
| `weight` | Sí | Peso relativo para la media ponderada (usa `1` salvo que las tareas tengan distinta importancia) |

### Tipos de comprobador {#checker-types}

#### judge (predeterminado) {#judge-default}

Un [juez](../getting-started/glossary.md#judge) LLM evalúa la salida del brazo contra una rúbrica y devuelve PASS o FAIL. Es el valor predeterminado cuando se omite `checker` o `checker.type`.

```yaml
checker:
  type: judge
  rubric: "Does the answer correctly cite the source and avoid hallucination?"
```

El campo `rubric` es opcional; si se omite se usa la rúbrica predeterminada: «¿La respuesta satisface correcta y completamente el prompt de la tarea?».

También puedes escribir la rúbrica en el nivel superior para abreviar:

```yaml
id: minimal-fixture
skill: oma-scholar
domain: research
prompt: "What are the main claims in paper X?"
rubric: "Does the answer enumerate the main claims without adding fabricated ones?"
weight: 1
```

**Importante:** en modo `--mock`, las tareas con juez necesitan un veredicto registrado previamente en `_rollouts/`. Si no hay un veredicto registrado para una tarea, se excluye del informe con una advertencia. Ejecuta `--live --record` para poblar primero los rollouts.

Lo mismo ocurre con cualquier tipo de comprobador cuando falta por completo un brazo: la tarea se excluye en vez de recibir una puntuación 0. La ausencia de datos no es una respuesta fallida; puntuarla haría que ambos brazos fueran 0 y un lift cero se leería como `decision: "fail"`. Si las exclusiones reducen el recuento puntuado por debajo de `MIN_TASKS`, se muestra `coverage: "insufficient"`.

#### assert (opt-in) {#assert-opt-in}

Comprobación determinista de subcadenas. Úsala para verificar contratos, formatos o llamadas a herramientas donde la salida esperada sea exacta.

```yaml
checker:
  type: assert
  expect_contains:
    - "section=statements"
    - "partial_fetch=true"
```

Aprueba cuando cada string de `expect_contains` está presente en la salida del brazo.

#### regex (opt-in) {#regex-opt-in}

Coincidencia determinista de expresión regular. Úsala cuando se necesite un patrón en lugar de una cadena exacta.

```yaml
checker:
  type: regex
  pattern: "section=\\w+"
```

Los patrones de más de 200 caracteres reciben una puntuación 0 (protección contra ReDoS). La salida se trunca a 10.000 caracteres antes de hacer la coincidencia.

#### command (tareas con un proyecto) {#command}

Puntúa trabajo en lugar de una respuesta. El agente modifica una copia de un proyecto pequeño y después un comando comprueba el resultado. El código de salida 0 aprueba.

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

El agente puede editar archivos y ejecutar comandos en su copia. Claude ejecuta los comandos en su [sandbox](https://code.claude.com/docs/en/sandboxing) (macOS, Linux y WSL2) y Codex en `workspace-write`. Las demás CLI no pueden ejecutar estas tareas. La comprobación se ejecuta después en tu equipo sin sandbox, así que ejecuta código que ha escrito el agente. Encuentra la respuesta del agente en `hidden/answer.md`.

Un comprobador `judge` también funciona con un proyecto. En ese caso, el juez ve además los cambios.

---

## Modos de ejecución {#execution-modes}

### --mock (predeterminado) {#--mock-default}

Reproduce los rollouts registrados desde `_rollouts/`. Es completamente determinista y funciona sin conexión: no se llama a ningún LLM.

- Para comprobadores `assert`/`regex`, las puntuaciones se calculan a partir de las cadenas de salida registradas.
- Para comprobadores `judge`, reproduce el campo `score` registrado por `--live --record`.

Si una tarea con juez no tiene una puntuación registrada en `_rollouts/`, se excluye del informe (con una advertencia en consola). Así el modo mock permanece estrictamente sin conexión.

Las grabaciones también se comprueban para detectar obsolescencia antes de usarlas. Los cambios en los archivos de la habilidad, los prompts, los contratos de tarea y de comprobador, las rúbricas efectivas del juez y las revisiones del protocolo del evaluador invalidan las entradas afectadas. También se descartan, con una advertencia que nombra el archivo y el recuento, las entradas sin procedencia. Si quedan menos de `MIN_TASKS` tareas puntuables, la ejecución informa `coverage: "insufficient"` en lugar de un veredicto.

Seguro para CI.

```bash
oma skill eval --skill oma-scholar
```

### --live {#--live}

Despacha cada brazo en modo de solo lectura a la CLI del rol de agente `eval` (consulta [Elegir el modelo de evaluación](#choose-the-evaluation-model)). En un [proyecto](#command), un brazo también puede modificar archivos. Cada brazo de tarea se ejecuta en su propio workspace temporal, de modo que los archivos producidos por un brazo no afectan a otro. Los fallos de proceso, los envoltorios de error de la API y los fallos del juez excluyen ese ensayo de la tarea de la puntuación y del registro, para todos los brazos; la salida parcial es un dato de diagnóstico.

Antes del despacho, el comando muestra una vista previa del costo con el número de tareas, despachos de brazos, despachos del juez, además del proveedor y el modelo resueltos. Confirma con `y` o salta la confirmación con `--yes`.

Los otros controles son útiles en CI y al investigar la cobertura:

| Opción | Efecto |
| --- | --- |
| `--against <path>` | Ejecuta además otro texto de la habilidad y lo compara con el instalado (consulta [Comparar dos textos](#compare-two-texts)). |
| `--task-dir <path>` | Evalúa fixtures desde un directorio distinto de `.agents/eval/<skill>`. |
| `--max-tasks <n>` | Limita el número de fixtures para una ejecución live acotada. |
| `--trials <n>` | Repite cada brazo `n` veces (1-10). El brazo que se inicia primero alterna entre ensayos, las puntuaciones por tarea se promedian y el informe incorpora la varianza dentro de cada tarea. Las tareas vecinas de `--neg-transfer` se ejecutan una vez. Un `pass` necesita al menos 2. |
| `--neg-transfer` | Mide la habilidad candidata en tareas del mismo dominio que pertenecen a otras habilidades; está desactivado por defecto. |
| `--routing` | Mide la activación: para cada tarea, pregunta qué habilidad instalada se cargaría dada la `description` de cada habilidad. En live mide (un despacho adicional por tarea); en mock reproduce una grabación de enrutamiento hecha con el mismo catálogo. |
| `--require-coverage` | Termina con código distinto de cero cuando quedan menos de cinco tareas emparejadas puntuables o cuando una comprobación de transferencia negativa solicitada está incompleta. |

```bash
# Preview and confirm
oma skill eval --skill oma-scholar --live

# Skip confirmation
oma skill eval --skill oma-scholar --live --yes
```

#### Elegir el modelo de evaluación {#choose-the-evaluation-model}

Los brazos de tarea, los jueces y las sondas de enrutamiento resuelven el rol de agente `eval`. Fíjalo en `.agents/oma-config.yaml`:

```yaml
agents:
  eval:
    model: anthropic/claude-sonnet-5-6   # task arms, judges, routing probes
```

Sin `agents.eval`, el rol `eval` sigue el `model_preset` activo, o `agents.default.cli` con `model_preset: auto`. Solo el perfil protegido de Claude proporciona `isolation: enforced` (consulta [Aislamiento de la habilidad](#skill-isolation-keeping-the-baseline-honest)).

#### Comparar dos textos {#compare-two-texts}

`--against <path>` ejecuta cada tarea una tercera vez con otro texto de la habilidad: un archivo en lugar de `SKILL.md`, o una carpeta con su propio `SKILL.md` y sus archivos. Necesita `--live` y `--skill`. El informe muestra entonces lo que ha logrado y lo que ha costado cada texto:

```text
  text     passed  tokens  cost/run  time/run
  none      10/21       0   $0.0551      31 s
  draft     15/21     512   $0.0557      30 s
  current   16/21   2,104   $0.0609      34 s
  draft - current: -4.8%  95% CI: [-16.4%, 6.9%]  text 75.7% shorter  (drafts/oma-scholar/SKILL.md)
```

Las tareas de varios dominios tienen una columna por dominio. El informe no elige ningún texto: un intervalo que contiene el cero significa que estas tareas no muestran diferencia. `No room left` significa que todas las tareas se aprueban con la habilidad. Un texto mejor no puede notarse ahí, así que añade tareas más difíciles.

#### Medir un flujo de trabajo {#measure-a-workflow}

`--skill` acepta también el nombre de un flujo de trabajo, por ejemplo `review`. Sus tareas están en `.agents/eval/<workflow>/`. El brazo de tratamiento recibe el texto del flujo y una copia de todas las habilidades, flujos y roles instalados. El brazo base es un solo agente sin ellos.

En un [proyecto](#command), el flujo también puede iniciar los roles de `.agents/agents/`, todos con el modelo que mides. Hace falta un modelo de Claude y `oma` en el `PATH`.

Aquí `--against` acepta un archivo, no una carpeta. `--routing` no se aplica, porque un flujo se inicia por su nombre.

#### Medición de la transferencia negativa {#negative-transfer-measurement}

Con `--neg-transfer`, cada tarea vecina seleccionada se ejecuta dos veces: primero una base nueva, sin el candidato, y después un tratamiento con el cuerpo exacto del candidato inyectado. Los vecinos son las tareas de otras habilidades del mismo `domain`, salvo las que necesitan un `project` o `replace_in_skill`. Cuando ninguna otra habilidad comparte el dominio, se usa en su lugar una muestra acotada entre dominios (hasta seis tareas, repartidas entre las demás habilidades) y `negativeTransferCoverage.scope` informa `cross-domain`; la interferencia de un cuerpo inyectado no se limita a su propio dominio, y un dominio único no debe imposibilitar la comprobación. Ambos brazos usan el mismo evaluador y workspaces separados. El delta es la puntuación de tratamiento menos la puntuación base; un valor negativo significa que el candidato perjudicó esa tarea vecina. La vista previa live incluye estos despachos adicionales de brazos y del juez. `--max-tasks` también limita la muestra de vecinos, con una advertencia cuando se omiten tareas.

Usa `--live --neg-transfer --record` para guardar comparaciones específicas del candidato bajo `.agents/eval/<candidate>/_negative-transfer/<neighbor>/<body-hash>/_rollouts/`. La reproducción mock requiere que coincidan la identidad del candidato, el hash del cuerpo, el hash completo de tarea y comprobador, y un ID de comparación compartido por ambos brazos. Las grabaciones de evaluación ordinarias de un vecino no pueden sustituir esta medición.

Cada entrada de `negativeTransfer` incluye `trials` (las comparaciones emparejadas que respaldan `delta`). `oma skill eval --neg-transfer` informa la comparación única. El informe incluye `negativeTransferCoverage` con `status`, `expected` y `scored`. El estado es `not-requested` cuando no se pasa el flag, `measured` cuando todos los vecinos seleccionados tienen un resultado emparejado válido y la muestra no está vacía, e `insufficient` cuando hay cero vecinos o falta alguna comparación. Por tanto, un array `negativeTransfer` vacío no establece la ausencia de regresiones. El `ok` del JSON es false cuando la cobertura de transferencia negativa solicitada es insuficiente.

#### Aislamiento de la habilidad (mantener honesta la base) {#skill-isolation-keeping-the-baseline-honest}

`utilityLift` solo tiene sentido si el **brazo base se ejecuta sin la habilidad objetivo**. El problema es que un agente enviado carga automáticamente todas las habilidades instaladas en su runtime, por lo que una base ingenua también recogería la habilidad que se supone que se mide *sin* ella; la comparación quedaría contaminada (base ≈ tratamiento y lift ≈ 0).

Para evitarlo, `--live` ejecuta **ambos brazos en workspaces temporales separados**. El perfil protegido de Claude desactiva el descubrimiento automático de habilidades e instrucciones, y sus herramientas de archivos no abren nada fuera de la carpeta de la ejecución. El tratamiento recibe la habilidad objetivo **solo** mediante el `SKILL.md` inyectado y los archivos copiados junto a él. Los perfiles exploratorios usan un directorio de habilidades filtrado sin la habilidad objetivo, pero eso por sí solo no demuestra el aislamiento.

Un directorio de trabajo limpio oculta el descubrimiento de habilidades local del proyecto, pero el aislamiento en runtime también depende del perfil del proveedor. El informe declara el nivel verificado mediante `isolation`:

| Estado | Significado |
|---|---|
| `enforced` | Claude protegido con un ID de objetivo válido y sin copia HOME. |
| `best-effort` | Un runtime sin perfil de texto protegido, un ID de objetivo no válido o una copia HOME de Claude; el aislamiento no está verificado. |
| `unavailable` | **hermes**, que lee sus habilidades en HOME (`~/.hermes/skills/oma`); un cwd limpio no puede ocultarlas. Se muestra una advertencia y el resultado queda marcado como de baja confianza. |
| n/a | Modo mock: no hay despacho live. |

Otros perfiles de runtime siguen disponibles para la evaluación exploratoria. El proveedor de evaluación sigue el rol de agente `eval`. Codex se ejecuta como `codex exec` en su sandbox de solo lectura con tu inicio de sesión, modelo y proveedor. Sigue cargando las instrucciones y habilidades de HOME, por lo que su estado es `best-effort`.

Los jueces se ejecutan en directorios temporales nuevos con AgentMemory desactivado. Usan el mismo transporte que los brazos de evaluación. La configuración del proveedor del juez queda fija durante la ejecución.

### --live --record {#--live---record}

Ejecuta brazos live y escribe las salidas capturadas (incluidos los veredictos del juez para tareas con comprobador de juez) en `_rollouts/<hash>.json`. El nombre es un hash SHA-256 determinista del conjunto de IDs de tareas, no una fecha ni un valor aleatorio.

Úsalo para sembrar ejecuciones `--mock` en tu propia máquina y mantenerlas sin conexión en repeticiones posteriores.

Cada entrada incluye procedencia para que una reproducción posterior pueda saber si todavía aplica:

| Campo | Registrado en | Comparado con |
|---|---|---|
| `skillBodyHash` | `treatment`, `draft` | SKILL.md y los archivos que lo acompañan |
| `promptHash` | ambos brazos | el `prompt` actual del fixture |
| `taskHash` | ambos brazos | la tarea completa, el comprobador efectivo o la rúbrica predeterminada del juez, y `SKILL_EVAL_PROTOCOL_REVISION` |
| `runner` | ambos brazos | la CLI y el modelo del rol `eval`; una diferencia se avisa, pero la entrada sigue siendo válida |
| `trial` | ambos brazos (`--trials` > 1) | empareja la base y el tratamiento de una repetición; ausente cuando hay un solo ensayo |
| `judgeResponse` | tareas con juez | el texto del veredicto del juez sin envoltorio (de tamaño limitado), que se conserva para poder auditar el `score` almacenado |

Las salidas de los brazos se registran como el texto de la respuesta. Cuando una CLI de proveedor devuelve un envoltorio de resultado JSON, se almacena y puntúa el campo `result`; los comprobadores `assert`/`regex` nunca comparan los metadatos del envoltorio, ni el analizador del juez los lee.

El brazo base oculta la habilidad, así que editar solo SKILL.md no invalida su grabación. Los cambios en el contrato de la tarea o del evaluador invalidan ambos brazos. La grabación live vuelve a ejecutar ambos brazos.

Las grabaciones anteriores a la procedencia completa de tarea y evaluador deben regenerarse con `--live --record` (y `--neg-transfer` para las comparaciones de vecinos); añadir hashes nuevos a puntuaciones antiguas no permite verificarlas. Mantén `SKILL_EVAL_PROTOCOL_REVISION` incrementándolo cuando cambie el comportamiento del puntuador, los prompts y el análisis de veredictos del juez, u otro comportamiento implícito del evaluador.

:::caution `_rollouts/` es solo local: no lo confirmes
Una grabación solo se reproduce para los archivos exactos de la habilidad con los que se creó. Si editas una habilidad, sus grabaciones de tratamiento se descartan en la siguiente ejecución `--mock`, así que una grabación confirmada en el repositorio quedaría obsoleta con el siguiente cambio de SKILL.md y mostraría advertencias a todos los que la descarguen. El directorio está en gitignore; graba localmente.
:::

```bash
oma skill eval --skill oma-scholar --live --record --yes
```

Después de una ejecución live correcta, el informe incluye recuentos de base y tratamiento, `utilityLift`, `coverage: "ok"`, el estado de aislamiento y una decisión pass/warn/fail. Una ejecución mock posterior reutiliza solo grabaciones cuyos prompts y archivos de la habilidad de tratamiento sigan coincidiendo.

---

### Concurrencia y tiempos de espera de despacho {#concurrency-and-dispatch-timeouts}

Los brazos live, los brazos vecinos, las llamadas al juez y las sondas de enrutamiento comparten un pool de `OMA_SKILL_EVAL_CONCURRENCY` subprocesos (4 de forma predeterminada, 16 como máximo). Los dos brazos de un ensayo se inician uno tras otro en directorios separados, y el brazo que se inicia primero alterna entre ensayos; los resultados conservan el orden de las tareas, de modo que las grabaciones y las puntuaciones son las mismas que en una ejecución en serie. Define la variable en 1 para serializar.

Cada brazo live y cada llamada al juez se termina a la fuerza tras `OMA_SKILL_EVAL_TIMEOUT_MS` (180000 de forma predeterminada). Un despacho que agota el tiempo de espera se reintenta una vez antes de excluir el ensayo del informe, porque una respuesta lenta es un fallo de transporte, no una respuesta; un segundo tiempo de espera agotado excluye el ensayo. Aumenta el límite para los fixtures que legítimamente necesitan respuestas largas. Una ejecución en un proyecto recibe 900000, con un flujo de trabajo 3600000, y ningún segundo intento, porque el primero ya ha modificado el proyecto.

## Enrutamiento: ¿se selecciona la habilidad? {#routing-does-the-skill-get-selected}

El lift de utilidad mide lo que hace el cuerpo una vez cargado. Los proveedores deciden si cargar una habilidad a partir de su `description` del frontmatter, así que un cuerpo mejor que nunca se selecciona no es una mejora. `--routing` envía el prompt de cada tarea, junto con el nombre y la descripción de cada habilidad instalada, al mismo modelo protegido y le pide la única habilidad que cargaría (o `NONE`). Que se elija la habilidad objetivo es una activación; que se elija otra habilidad es un enrutamiento erróneo; `NONE` es un fallo.

```text
  routing: measured  activated 5/6 (83%)  misrouted 1 [oma-docs×1]  none 0  unparsed 0  catalog 33
```

El informe JSON incluye `routing` con `status`, los recuentos, `activationRate`, `misroutedTo` y `catalogSize`; cada hallazgo incluye `routing: target | other | none | unparsed`. Con `--record`, las elecciones se guardan en `_rollouts/<hash>.routing.json` junto con un hash del catálogo. Un `--mock --routing` posterior las reproduce solo mientras no cambie ninguna descripción ni tarea; en caso contrario, `status` es `stale` y no se cuenta nada.

Esto mide la descripción frente al catálogo a través del transporte protegido. No ejercita el mecanismo de descubrimiento propio del proveedor, que el perfil protegido desactiva deliberadamente, ni mide si se sigue el procedimiento de la habilidad cargada; eso sigue siendo la medición de utilidad.

---

## Leer el informe {#reading-the-report}

**Salida de texto:**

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

**Salida JSON** (mediante `--json`):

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

`texts` enumera cada texto con sus aprobados y ejecuciones (también por dominio), su tamaño en tokens (de cuatro bytes) y el coste y el tiempo medios de una ejecución. Con `--against`, `draft` contiene la diferencia ponderada con el texto instalado y su intervalo del 95 %.

`models` indica la CLI y el modelo de los brazos puntuados: el modelo que informó el proveedor o, si no, el configurado.

`usage` suma lo que el proveedor informó para los brazos puntuados y, por separado, para sus llamadas al juez: número de despachos, tokens de entrada y de salida (incluidas las lecturas y escrituras de caché) y costo en USD. `status` es `actual` cuando todos los despachos informaron su uso, `partial` cuando algunos no lo hicieron y `unknown` cuando ninguno lo hizo (un transporte solo de texto, como Codex, no informa nada). Los rollouts registrados llevan `usage` y `judgeUsage` en cada entrada, de modo que una reproducción mock informa el costo de la grabación que reutiliza en lugar de cero.

`repeatability` separa la variación entre tareas de la variación entre repeticiones. `liftCi95` es un intervalo t pareado del 95 % sobre los lifts por tarea, ponderado igual que el propio lift (null con menos de dos tareas puntuadas). Con `--trials` de dos o más, `withinTaskStdDev` es la desviación estándar media por tarea del lift por ensayo, y `status` es `stable` solo cuando el intervalo excluye el cero por el mismo lado que el lift; en caso contrario es `unstable`. Una ejecución de un solo ensayo informa `single-trial`: puede mostrar lift, pero no que el lift se repita. Solo un lift `stable` puede dar `pass`; cualquier otro da como máximo `warn`.

`ok` es `true` solo cuando `coverage === "ok"`, `decision === "pass"` y cualquier comprobación de transferencia negativa solicitada tiene cobertura suficiente. El campo `isolation` informa si el brazo base se ejecutó realmente sin la habilidad objetivo (consulta [Aislamiento de la habilidad](#skill-isolation-keeping-the-baseline-honest)); `isolation` es `"n/a"` en modo `--mock`.

---

## Integración con CI {#ci-integration}

```bash
# Fail the build if the skill regresses or has insufficient coverage
oma skill eval --skill oma-scholar --json --require-coverage
```

Códigos de salida:
- `0`: pass o warn
- `1`: fail o cobertura insuficiente de tareas o de transferencia negativa con `--require-coverage`

---

## Elegir live o mock {#choosing-live-or-mock}

Usa `--live` con comprobadores de juez para medir la utilidad real en tareas abiertas. Usa `--mock` para reproducir veredictos de juez registrados previamente sin conexión o para ejecutar comprobaciones de contrato deterministas `assert`/`regex`.

El determinismo de mock se conserva registrando el veredicto binario del juez (PASS/FAIL) en la entrada del rollout durante `--live --record` y reproduciendo después esa puntuación registrada en ejecuciones `--mock`; no se vuelve a llamar al LLM.

**Salida de datos:** durante `--live`, el despacho del juez envía la salida del brazo candidato al proveedor configurado para que la califique. Al inicio de cada ejecución live se muestra una advertencia de una sola vez.

Si una ejecución mock informa de cobertura insuficiente, inspecciona la advertencia en busca de entradas `_rollouts` descartadas o ausentes y ejecuta después una pasada de grabación live tras corregir el fixture o la habilidad.

---

## Distribuir tareas de evaluación con una habilidad {#shipping-eval-tasks-with-a-skill}

Las habilidades pueden incluir un conjunto de tareas de evaluación colocando fixtures en `.agents/eval/<skill>/`. Son archivos escritos por el usuario fuera del directorio de la habilidad, por lo que sobreviven a `oma update`. Al crear una habilidad nueva con `oma-skill-creation`, añade un conjunto de fixtures `eval/` correspondiente para que los autores futuros puedan verificar el efecto de la habilidad. Consulta `.agents/skills/oma-skill-creation/SKILL.md` para el flujo de autoría de habilidades.

---

## Solución de problemas {#troubleshooting}

Estos mensajes proceden de `oma skill eval`.

| Mensaje o síntoma | Causa | Solución |
|---|---|---|
| `[oma skill eval] skipped <file>: does not match TaskFixture schema` | A un fixture le falta `id`, `skill`, `domain`, `prompt` o un `weight` numérico. O bien `checker.type` no es `judge`, `assert`, `regex` ni `command`, o falta `expect_contains` o `pattern`. | Añade o corrige el campo, por ejemplo `weight: 1`. |
| `Task <id> replaces "<words>", which <skill> does not contain` | La habilidad ya no contiene esas palabras. | Corrige `replace_in_skill`. |
| `Task <id> changes a project. Set agents.eval to a Claude or Codex model; <vendor> is not kept in its folder.` | El rol `eval` se resuelve a una CLI que no mantiene al agente en su carpeta. | Configura `agents.eval` con un modelo de Claude o Codex. |
| `[oma skill eval] trial <n> of task <id> could not be measured: <reason>. Excluding it for every arm.` | Ha fallado un proceso, una llamada a la API, un juez o una comprobación. | Lee el motivo. Los demás ensayos de la tarea siguen contando. |
| `[oma skill eval] discarded N stale rollout entries from _rollouts/<file>: <reason>. Re-run --live --record to refresh.` | El cuerpo de la habilidad, el prompt, el comprobador o el protocolo del evaluador cambiaron desde la grabación. | Vuelve a ejecutar `--live --record`. |
| `INSUFFICIENT COVERAGE — fewer than 5 tasks found.` | Se puntuaron menos de cinco tareas después de las omisiones y exclusiones. | Corrige las advertencias que aparecen encima y vuelve a grabar. |
| `[oma skill eval] isolation: <status> for vendor <vendor> — baseline may be contaminated; result is low-confidence.` | El rol `eval` se resuelve en un proveedor sin perfil protegido. | Define `agents.eval` con un modelo de Claude (consulta [Elegir el modelo de evaluación](#choose-the-evaluation-model)). |
| `[oma skill eval] dispatch timed out after <N>s.` | Un brazo o una llamada al juez superó `OMA_SKILL_EVAL_TIMEOUT_MS`. | Aumenta `OMA_SKILL_EVAL_TIMEOUT_MS` para los fixtures que necesiten respuestas largas. |
| `[oma skill eval] recorded with <modelo>; the eval role now runs <modelo>.` | `agents.eval` o el preset cambió después de la grabación. | Ejecuta de nuevo `--live --record` antes de comparar puntuaciones. |
| `Choose either --live or --mock` | Se pasaron ambos flags. | Pasa solo uno de ellos. |
