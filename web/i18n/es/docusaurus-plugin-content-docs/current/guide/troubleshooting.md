---
title: "Guía: Solución de problemas"
sidebar_label: Solución de problemas
description: "Diagnostica fallos de instalación, configuración, proveedores, hooks, programación, evaluación y resultados de agentes por síntoma o por el mensaje de error exacto, con comprobaciones y soluciones respaldadas por el código fuente."
---

# Solución de problemas

Comienza con un diagnóstico legible por máquina desde la raíz del proyecto o de la instalación:

```bash
oma doctor --json
```

El comando debe terminar con un JSON que identifique la instalación, el proveedor, la configuración y los hallazgos de integración. Añade `--profile` cuando el problema esté relacionado con la resolución del modelo o de un agente. Conserva el JSON al informar de un problema: contiene las rutas y comprobaciones seleccionadas sin exigir una suposición en prosa.

## Encuentra tu síntoma {#find-your-symptom}

| Síntoma | Ir a |
|---------|-------|
| OMA lee la configuración equivocada, o una actualización reemplazó tus ajustes | [La CLI o la instalación usan archivos equivocados](#the-cli-or-install-is-using-the-wrong-files) |
| `oma install` u `oma update` no puede descargar una versión | [Una instalación o actualización no puede descargar la versión](#an-install-or-update-cannot-download-the-release) |
| Una CLI o un modelo de un proveedor no se inicia | [Un proveedor no se inicia](#a-vendor-does-not-start) |
| Los hooks están instalados, pero no ocurre nada | [Los hooks están instalados, pero no se ejecutan](#hooks-are-installed-but-do-not-run) |
| Falta un trabajo programado o falló | [Falta una programación o no se ejecutó](#a-schedule-is-missing-or-did-not-run) |
| La evaluación u optimización de habilidades no informa de cobertura | [La evaluación u optimización no informa de cobertura](#evaluation-or-optimization-reports-no-coverage) |
| Una ejecución de agente no se verifica, no termina o no se reanuda | [Un resultado no puede finalizarse ni reanudarse](#a-result-cannot-finish-or-resume) |
| La CLI imprimió un mensaje de error | [Encuentra tu error](#find-your-error) |

## Encuentra tu error {#find-your-error}

La CLI imprime cada uno de los mensajes siguientes. Busca el que coincida con el inicio del mensaje.

| Mensaje | Causa | Solución |
|---------|-------|-----|
| `Unknown plan task: <id>` | El ID de tarea (de `--task-id` o, de forma predeterminada, el ID del agente) no es un `id` de tarea en `.agents/results/plan-<session>.json` | Pasa `--task-id` con un ID de tarea del plan |
| `Plan is immutable after dispatch; ...` | El plan de la sesión cambió después de su primer despacho | Restaura el plan, o guarda el plan modificado con un nuevo ID de sesión (y un nuevo `lineage_id` si definiste uno) |
| `Task acceptance contract changed before dispatch` o `Plan changed before dispatch` | Se editó el plan mientras se iniciaba una ejecución | Reintenta cuando el plan sea estable |
| `Attempt limit reached for workflow lineage and logical goal` | Se agotó el `max_attempts` del plan (3 de forma predeterminada, incluido el primer intento) | Inspecciona los intentos fallidos antes de planificar otro |
| `Cannot verify a finished run; start a new run` | `oma agent verify` se ejecutó después de que terminara la ejecución | Si solo corregiste una comprobación fallida, ejecuta `oma agent resume SESSION_ID --no-agents`. En caso contrario, inicia una nueva ejecución con `oma agent begin` |
| `Choose a command, --required, or --affected` | `oma agent verify` no recibió ningún modo de verificación, o recibió más de uno | Usa exactamente uno de `--required`, `--affected PATH...` o `-- <argv>` |
| `No complete test selection for affected paths: ...` | El grafo no tiene una selección de pruebas completa para esas rutas | Usa `--required` |
| `The spawning parent finalizes managed runs; write the claim file instead` | Se llamó a `oma agent finish` sobre una ejecución iniciada por `oma agent spawn` | Escribe la declaración (claim) en la ruta inyectada; el padre finaliza la ejecución |
| `<file> is not the claim of run <id> ...` | El archivo de declaración se escribió antes de que comenzara la ejecución o es el `claimPath` de otra ejecución; la ejecución queda abierta | Escribe la declaración en el `claimPath` de esta ejecución y vuelve a ejecutar `oma agent finish` |
| `A recheck is due, because ...` | Una comprobación fijada no se ha ejecutado, solo falló en la sesión de un agente, cambiaron archivos desde que se ejecutó o una tarea de la que esta depende tiene un nuevo resultado | Ejecuta `oma agent resume SESSION_ID --no-agents` para ejecutar las comprobaciones sin iniciar agentes, o `oma agent resume SESSION_ID` |
| `The last run is failed: <check> failed with exit code <n> ...` | Una comprobación fijada falló y nada ha cambiado desde entonces | Corrige los archivos y ejecuta `oma agent resume SESSION_ID --no-agents`. Si el motivo fue una sandbox, un inicio de sesión antiguo o un servicio caído, resuélvelo y ejecuta el mismo comando con `--rerun-failed` |
| `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed ...` | Las comprobaciones pasan, pero un archivo entregado (`artifacts`) cambió desde la declaración y ninguna declaración posterior lo nombra en su estado actual | Ejecuta el comando `oma agent restore` del motivo con `--dry-run` para ver la diferencia, luego sin `--dry-run` para restaurar el archivo declarado, o declara el nuevo contenido en una nueva ejecución |
| `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold ...` | Las comprobaciones pasan, pero a la declaración le falta una decisión obligatoria, un campo o un archivo entregado | Inicia una nueva ejecución con una declaración corregida |
| `Nobody has checked this: ...` | Había una comprobación pendiente y OMA no la ejecutó: por `--no-recheck`, porque otra ejecución seguía trabajando en la misma carpeta o porque se detuvo la recomprobación | Ejecuta `oma agent resume SESSION_ID --no-agents` cuando ninguna otra ejecución esté trabajando en la carpeta |
| `Resume requires a session plan with task contracts` | La sesión no tiene archivo de plan | La reanudación solo funciona en sesiones basadas en un plan; vuelve a generar la tarea en su lugar |
| `A resume coordinator already owns this session` | Hay otro `oma agent resume` en curso para la sesión, o su lease procede de otro host | Espera a que termine la otra reanudación; un lease que dejó un proceso muerto en el mismo host se recupera automáticamente |
| `No graph-backed context found for <agent>` | No existe contexto de grafo para ese agente | Corrige la definición de la tarea, o continúa con la ruta de búsqueda nativa documentada del proyecto |
| `Invalid DASHBOARD_PORT: ...` | `DASHBOARD_PORT` no es un entero entre 1 y 65535 | Define un puerto válido, o quita la variable para usar 9847 |
| `Removed option <old>. Use <new>.` | El comando usó una forma de opción que se eliminó | Usa la opción que indica el mensaje |
| `Unknown command: ... Use oma --help.` | La ruta del comando se eliminó o se renombró | Ejecuta `oma --help` u `oma describe` para ver las rutas actuales |
| `Git wrote <path> as a text file instead of a link ...` | Sin el modo de desarrollador, Git para Windows no crea enlaces (`core.symlinks` está desactivado). En su lugar escribe un pequeño archivo de texto con la ruta, y el proveedor no encuentra nada ahí. OMA deja el archivo como está, porque cualquier otra cosa en ese lugar se confirmaría en vez del enlace | Activa el modo de desarrollador en la configuración de Windows y ejecuta después los comandos del mensaje. El segundo comando también deshace lo que alguien haya escrito en esos archivos, así que guárdalo antes en otro lugar. Si Git dice `unable to create symlink`, el modo de desarrollador sigue desactivado: ejecuta `git config core.symlinks false` y vuelve a extraer los archivos que faltan. Si un OMA anterior añadió `@AGENTS.md` a un `CLAUDE.md` así, `git checkout -- CLAUDE.md` lo restaura |
| `oma agent spawn` termina con el código 3 | El proveedor terminó con 0, pero la ejecución no acabó en `completed` | Lee `unresolved` en el registro de ejecución; consulta [Resultados y reanudación de agentes](./agent-results-and-resume.md) |

## La CLI o la instalación usan archivos equivocados {#the-cli-or-install-is-using-the-wrong-files}

Comprueba el contexto explícitamente:

```bash
oma doctor --json
oma doctor --profile
```

| Síntoma | Causa | Solución |
|---------|-------|-----|
| Se ignora un ajuste, o prevalece un valor global predeterminado | Los comandos leen los valores globales predeterminados de `$OMA_HOME/.agents/` (de forma predeterminada, `~/.oma/.agents/`), después la configuración compartida del proyecto más cercano y una sobrecarga local. Las raíces de proyecto de distintos ancestros no se combinan | Comprueba qué rutas de configuración seleccionó `oma doctor --json` y edita el archivo que realmente se lee |
| OMA se detiene al cargar la configuración | Un archivo local no válido impide cargar la configuración. | Corrige o elimina `oma-config.local.yaml`. |
| La configuración del usuario se reemplazó después de una actualización | La actualización se ejecutó con `--force`. Las actualizaciones normales conservan la configuración propiedad del usuario; el modo forzado puede reemplazarla | Actualiza sin `--force` y después inspecciona la configuración y las rutas generadas |
| `oma doctor` advierte sobre `timezone: Asia/Seoul` | Las plantillas antiguas incluían `Asia/Seoul` como zona horaria predeterminada, y tu sistema usa otra | Elimina la línea `timezone` para seguir la zona horaria del sistema. Para conservar `Asia/Seoul`, defínela en tu configuración local (`oma-config.local.yaml`) |

Consulta la [referencia de configuración](/docs/guide/configuration-reference) para ver el orden de los archivos. Después de una actualización, inspecciona la configuración y las rutas generadas:

```bash
oma update --ci
oma doctor --json
```

`oma update --ci` mantiene la ejecución sin interacción.

## Una instalación o actualización no puede descargar la versión {#an-install-or-update-cannot-download-the-release}

<!-- oma-docs:ignore-start -->
`oma install`, `oma update` y la reparación de `oma doctor` descargan la release que corresponde a la CLI en ejecución: `oma` 25.9.0 instala los assets de `cli-v25.9.0`, así que `bunx oh-my-agent@25.9.0 update` fija un proyecto a esa release. La única fuente es el asset `agent-skills.tar.gz` de la release de GitHub `cli-v<version>`, verificado con su archivo `.sha256`. Una release sin ese asset, una discrepancia de checksum o un payload cuyo `.agents/skills/_version.json` indica una versión distinta detienen la ejecución; el archivo fuente de la etiqueta nunca se instala, porque nadie publica un checksum para él.
<!-- oma-docs:ignore-end -->

| Síntoma | Causa | Solución |
|---------|-------|-----|
| La descarga falla justo después de una release | Los assets de la release aún se están publicando, o la release se etiquetó sin publicarse | Espera unos minutos y reintenta, o ejecuta la versión publicada que indica el error (`npx oh-my-agent@<version> update`) |
| `oma update` informa de que los assets están al día, pero existe una release más reciente | Los assets siguen la versión de la CLI | Actualiza la CLI y vuelve a ejecutar `oma update`. Una CLI global se actualiza a sí misma al final de `oma update` y pide la segunda ejecución |
| `oma update` avisa de que los assets instalados son más recientes que la CLI | Una CLI más antigua reemplaza los assets más recientes por los de su propia versión | Detén la ejecución y ejecuta el comando que indica el aviso para usar una CLI más reciente |
| Necesitas contenido sin publicar de `main` | Las releases solo instalan contenido etiquetado | Actívalo expresamente para una ejecución con `OMA_UPDATE_CHANNEL=main oma update` |

```bash
OMA_UPDATE_CHANNEL=main oma update
```

La ejecución imprime una advertencia: el contenido de la rama main no es una release etiquetada ni está verificado por checksum.

## Un proveedor no se inicia {#a-vendor-does-not-start}

Ejecuta la comprobación de autenticación del proveedor y después inspecciona el perfil resuelto por OMA:

```bash
oma doctor --profile
oma agent spawn AGENT "print the resolved runtime and stop" SESSION --read-only
```

| Síntoma | Causa | Solución |
|---------|-------|-----|
| La CLI del proveedor no está autenticada | La sesión del proveedor caducó o nunca se configuró | Vuelve a autenticarte con el comando exacto del proveedor que muestra `oma doctor` |
| Se rechaza una sobreescritura del modelo | La sobreescritura no usa el formato `owner/model` que acepta el esquema, o su proveedor no admite el transporte CLI seleccionado | Usa el formato `owner/model` con un proveedor que admita el transporte |
| `model_preset: free` no puede llegar a su gateway | La URL de gateway o el modelo resueltos son incorrectos, o la variable de entorno de la clave de API configurada está vacía | Comprueba la URL de gateway y el modelo con `oma doctor --profile` y después define la clave en la variable de entorno |
| Un proceso hijo termina sin artefacto de resultado | El hijo no escribió su declaración de resultados (claim) en la ruta inyectada | Inspecciona el directorio de ejecución y el estado del padre (ver más abajo) |
| En una sesión de Codex que inicias tú, un agente no puede guardar su informe, o Codex pregunta cada vez | Codex mantiene `.agents` en solo lectura | Añade el ajuste de [Permisos de Codex](./codex-permissions.md) |

Si omites el mapa `free`, los valores predeterminados son `http://127.0.0.1:31415/v1`, `FREELLM_API_KEY` y el modelo `auto`; nunca pongas la clave de API en YAML.

Un hijo generado recibe la identidad de la ejecución y las instrucciones para informar del resultado, escribe la declaración de resultados (claim) en la ruta inyectada y comunica sus artefactos; el padre finaliza el registro de verificación gestionado (receipt) después de capturar el código de salida. Los hijos de solo lectura devuelven `OMA_RESULT_JSON: ...`; esa línea se registra como una inspección y no satisface la verificación ejecutable.

## Los hooks están instalados, pero no se ejecutan {#hooks-are-installed-but-do-not-run}

| Síntoma | Causa | Solución |
|---------|-------|-----|
| Codex no ejecuta los hooks de OMA | Los hooks aún no son de confianza: es la primera instalación, o una actualización cambió la cadena de comando de un hook | Inspecciona `.codex/hooks.json` y después ejecuta `/hooks` dentro de Codex |

```bash
test -f .codex/hooks.json
codex
# inside Codex: /hooks
```

Los subprocesos de Codex generados por OMA pasan la opción de bypass para su propia invocación administrada; eso no confía en un hook dentro de una sesión de Codex que inicies tú. Consulta [Confianza en hooks de Codex](/docs/guide/codex-hook-trust).

## Falta una programación o no se ejecutó {#a-schedule-is-missing-or-did-not-run}

Inspecciona el manifiesto y el estado del planificador. Los dos primeros comandos son de solo lectura; los dos últimos cambian el estado:

```bash
oma schedule list                 # read-only: synced, stale, missing-in-os, orphan-in-os
oma schedule inspect SCHEDULE_ID  # read-only: one manifest entry
oma schedule sync                 # writes: registers missing jobs and rewrites stale ones
oma schedule run SCHEDULE_ID      # executes the job now (normally invoked by the OS scheduler)
```

| Síntoma | Causa | Solución |
|---------|-------|-----|
| `schedule list` muestra `missing-in-os` o `stale` | Falta el registro en el sistema operativo o está desactualizado | `oma schedule sync` |
| El registro de ejecución muestra `Unknown command: schedule:run` | El registro es anterior al cambio de nombre del comando | `oma update` lo vuelve a sincronizar automáticamente; `oma schedule sync` también lo reescribe |
| `schedule list` muestra `orphan-in-os` | Un trabajo del sistema operativo no tiene entrada en el manifiesto | `oma schedule sync --prune`, solo cuando deban eliminarse los trabajos huérfanos |
| Una programación creada nunca se registró | Se creó con `--dry-run`, que solo muestra una vista previa | Vuelve a crearla sin `--dry-run` |
| No se registró un intervalo recurrente | El intervalo necesita redondeo | Revisa la vista previa y después acepta el redondeo con `--accept-rounded` |
| El trabajo se ejecutó, pero falló | El proveedor terminó con un código distinto de cero, o el registro indica `re-auth required` | Comprueba el registro de ejecución en `~/.oma/schedule/runs/<id>/` y vuelve a autenticar el proveedor |

## La evaluación u optimización no informa de cobertura {#evaluation-or-optimization-reports-no-coverage}

| Síntoma | Causa | Solución |
|---------|-------|-----|
| La evaluación u optimización de habilidades no informa de cobertura | Hay menos de cinco fixtures en `.agents/eval/<skill>/` | Añade fixtures hasta tener al menos cinco |
| El modo simulado rechaza los rollouts registrados | La procedencia de los rollouts registrados no coincide con la habilidad actual ni con los hashes de los fixtures | Vuelve a registrar con el modo live; no copies un archivo `_rollouts` antiguo a un directorio de una habilidad nueva ni lo trates como evidencia actual |
| `--apply` se niega a escribir | `--apply` requiere un resultado de validación positivo y estricto, además de una división de prueba propiedad del runner que haya pasado | Conserva el `--dry-run` predeterminado mientras revisas el diff propuesto, y corrige primero la validación fallida |

Una habilidad propiedad de OMA modificada por `--apply` puede sobrescribirse con un `oma update` posterior.

## Un resultado no puede finalizarse ni reanudarse {#a-result-cannot-finish-or-resume}

Inspecciona los archivos de ejecución y del plan:

```bash
ls ~/.oma/u/*/projects/*/agent-runs/
oma agent resume SESSION_ID --dry-run
```

| Síntoma | Causa | Solución |
|---------|-------|-----|
| Una declaración de resultados completada se rechaza o se degrada | Una comprobación fallida en los archivos actuales, una entrada en `unresolved`, una decisión obligatoria faltante, artefactos ausentes o un contrato de tarea cambiado | Tras una comprobación fallida, corrige los archivos y ejecuta `oma agent resume SESSION_ID --no-agents`. Una ejecución terminada conserva su declaración: para un punto abierto ya resuelto, una decisión faltante o un artefacto ausente, inicia una nueva ejecución con una declaración corregida. Las observaciones que no bloquean la finalización van en `notes`, no en `unresolved` |
| La reanudación deja una tarea en `blocked` | La repetición automática no puede iniciarse (necesita `retry_policy: "safe"`, un prompt reproducible e intentos restantes), una dependencia está bloqueada, fallida o en ejecución, una tarea sin terminar modificó un archivo entregado por esta, o las comprobaciones pasan pero un archivo entregado o la declaración no (`WORKFLOW_EVIDENCE_FAILURE`) | Lee el motivo en el informe de dry-run y búscalo en [Cuando una tarea no se acepta](./agent-results-and-resume.md#when-a-task-is-not-accepted). Con un plan congelado sin `retry_policy: "safe"`, vuelve a ejecutar la tarea manualmente o inicia una nueva sesión |
| La reanudación no reintenta una tarea | Un proceso activo, o un intento nativo interrumpido sin un resultado parcial o fallido claro, se deja intacto para evitar trabajo duplicado | Espera al proceso activo, o finaliza primero el intento nativo |

Consulta [Resultados y reanudación de agentes](./agent-results-and-resume.md) para ver el ciclo de vida completo.

## Pedir ayuda {#ask-for-help}

Al pedir ayuda, incluye la salida relevante de `oma doctor --json`, el comando, el ID de sesión/ejecución y el mensaje sin resolver. No incluyas credenciales ni el contenido de archivos que contengan secretos. Abre una incidencia en [github.com/first-fluke/oh-my-agent/issues](https://github.com/first-fluke/oh-my-agent/issues).

## Ver también {#see-also}

- [Uso de OMA](./usage.md#troubleshooting): problemas de configuración inicial, como habilidades o CLI ausentes y conflictos del espacio de trabajo
- [Resultados y reanudación de agentes](./agent-results-and-resume.md): registros de ejecución, declaraciones de resultados y recuperación
- [Glosario](../getting-started/glossary.md): términos como [registro de ejecución y declaración de resultados](../getting-started/glossary.md#run-record-and-claim)
