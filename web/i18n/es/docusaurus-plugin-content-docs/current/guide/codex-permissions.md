---
title: "Guía: Permisos de Codex"
sidebar_label: Permisos de Codex
description: Por qué los agentes no pueden guardar sus informes en una sesión de Codex que inicias tú, qué ajuste lo permite y qué más cambia ese ajuste.
---

# Guía: Permisos de Codex

Un agente escribe su informe en `.agents/results`, y sus notas y bloqueos en `.agents/state`. Codex mantiene `.agents` en solo lectura. En una sesión de Codex que inicias tú, solo un ajuste en tu propia configuración de Codex abre estas dos carpetas. oh-my-agent no escribe ese ajuste, porque da más permisos a Codex en todos los proyectos.

Los agentes que inicia oh-my-agent, por ejemplo con `oma agent spawn`, no necesitan ningún ajuste: oh-my-agent abre las dos carpetas para cada uno.

---

## Qué protege Codex

En un proyecto en el que confías, los agentes pueden cambiar el proyecto y las carpetas temporales, y sus comandos no tienen red. `.agents`, `.codex`, `.git` y `.aws` siguen en solo lectura, con todo su contenido. La documentación de Codex lo describe en [Protected paths in writable roots](https://learn.chatgpt.com/docs/agent-approvals-security#protected-paths-in-writable-roots).

Sin el ajuste, esto ocurre cuando un agente guarda su informe:

| Sesión de Codex | Resultado |
|:----------------|:----------|
| Interactiva | Codex te pregunta antes de que el agente edite un archivo ahí. Un comando de shell que escribe ahí se rechaza |
| Sin preguntas: `codex exec` o `approval_policy = "never"` | La escritura falla, y el informe solo está en la respuesta del agente |

---

## El ajuste

Añade estas líneas a `~/.codex/config.toml`, o a `$CODEX_HOME/config.toml` si defines `CODEX_HOME`. `default_permissions` tiene que estar por encima de la primera `[table]` del archivo.

```toml
default_permissions = "oma"

[permissions.oma]
extends = ":workspace"

[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
```

A partir de la siguiente sesión, los agentes escriben en las dos carpetas sin preguntar. El resto de `.agents` sigue en solo lectura, igual que `.codex`, `.git` y `.aws`. Los comandos siguen sin red.

Estas líneas son un [perfil de permisos](https://learn.chatgpt.com/docs/permissions). Codex marca los perfiles como beta: pueden cambiar.

---

## Qué más cambia el ajuste

El ajuste vale en todos los proyectos, no solo en los que tienen oh-my-agent:

- **Proyectos sobre los que no has decidido.** Sin el ajuste, Codex mantiene ese proyecto en solo lectura. Con él, los agentes pueden cambiar todo el proyecto y las carpetas temporales, salvo las carpetas protegidas. El Codex interactivo pregunta primero si confías en la carpeta. `codex exec` no pregunta.
- **Proyectos que marcaste con `trust_level = "untrusted"`.** Codex sigue preguntando antes de cada comando. Un comando que permitas puede entonces escribir también en las dos carpetas.
- **Tus ajustes de sandbox anteriores.** Codex usa un perfil o los ajustes anteriores, nunca ambos. Elimina `sandbox_mode` y `[sandbox_workspace_write]` de tu archivo y pasa al perfil tus propias carpetas y el acceso a la red:

```toml
[permissions.oma.workspace_roots]
"~/shared" = true

[permissions.oma.network]
enabled = true
```

---

## Cuando el ajuste no funciona

- **El proyecto elige el sandbox anterior.** `sandbox_mode` en el `.codex/config.toml` de un proyecto de confianza desactiva el perfil, y también lo hace `--sandbox` en la línea de comandos.
- **Falta una carpeta en Linux.** Ahí Codex abre una carpeta solo si existe antes de que empiece un comando. `oma install`, `oma update` y `oma link` crean las dos carpetas en un proyecto. Git las ignora, así que ejecuta `oma link` después de clonar. Si solo tienes una instalación global, créalas tú: `mkdir -p .agents/results .agents/state`.

`oma doctor` muestra un aviso mientras un proyecto usa Codex y las dos carpetas no están abiertas. El aviso no cambia el resultado del comando.

## Consulta también

- [Confianza de los hooks de Codex](./codex-hook-trust.md): la otra aprobación que Codex necesita de ti
- [Resultados y reanudación](./agent-results-and-resume.md): qué guardan los agentes en las dos carpetas
