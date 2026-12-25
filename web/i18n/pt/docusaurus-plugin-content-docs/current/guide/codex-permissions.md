---
title: "Guia: Permissões do Codex"
sidebar_label: Permissões do Codex
description: Por que os agentes não conseguem salvar seus relatórios em uma sessão do Codex que você inicia, qual configuração permite isso e o que mais ela muda.
---

# Guia: Permissões do Codex

Um agente grava seu relatório em `.agents/results`, e suas notas e travas em `.agents/state`. O Codex mantém `.agents` somente leitura. Em uma sessão do Codex que você inicia, só uma configuração sua no Codex abre essas duas pastas. O oh-my-agent não grava essa configuração, porque ela dá mais permissões ao Codex em todos os projetos.

Os agentes que o oh-my-agent inicia, por exemplo com `oma agent spawn`, não precisam de configuração: o oh-my-agent abre as duas pastas para cada um deles.

---

## O que o Codex protege

Em um projeto em que você confia, os agentes podem alterar o projeto e as pastas temporárias, e seus comandos não têm rede. `.agents`, `.codex`, `.git` e `.aws` continuam somente leitura, com todo o conteúdo. A documentação do Codex descreve isso em [Protected paths in writable roots](https://learn.chatgpt.com/docs/agent-approvals-security#protected-paths-in-writable-roots).

Sem a configuração, isto acontece quando um agente salva seu relatório:

| Sessão do Codex | Resultado |
|:----------------|:----------|
| Interativa | O Codex pergunta antes de o agente editar um arquivo ali. Um comando de shell que grava ali é recusado |
| Sem perguntas: `codex exec` ou `approval_policy = "never"` | A gravação falha, e o relatório fica apenas na resposta do agente |

---

## A configuração

Adicione estas linhas a `~/.codex/config.toml`, ou a `$CODEX_HOME/config.toml` se você definir `CODEX_HOME`. `default_permissions` precisa ficar acima da primeira `[table]` do arquivo.

```toml
default_permissions = "oma"

[permissions.oma]
extends = ":workspace"

[permissions.oma.filesystem.":workspace_roots"]
".agents/results" = "write"
".agents/state" = "write"
```

A partir da próxima sessão, os agentes gravam nas duas pastas sem perguntar. O resto de `.agents` continua somente leitura, assim como `.codex`, `.git` e `.aws`. Os comandos continuam sem rede.

Essas linhas são um [perfil de permissões](https://learn.chatgpt.com/docs/permissions). O Codex marca os perfis como beta: eles podem mudar.

---

## O que mais a configuração muda

A configuração vale em todos os projetos, não só nos que usam o oh-my-agent:

- **Projetos sobre os quais você ainda não decidiu.** Sem a configuração, o Codex mantém um projeto assim somente leitura. Com ela, os agentes podem alterar o projeto inteiro e as pastas temporárias, exceto as pastas protegidas. O Codex interativo pergunta primeiro se você confia na pasta. `codex exec` não pergunta.
- **Projetos que você marcou com `trust_level = "untrusted"`.** O Codex continua perguntando antes de cada comando. Um comando que você permite pode então gravar também nas duas pastas.
- **Suas configurações de sandbox antigas.** O Codex usa um perfil ou as configurações antigas, nunca ambos. Remova `sandbox_mode` e `[sandbox_workspace_write]` do seu arquivo e passe suas próprias pastas e o acesso à rede para o perfil:

```toml
[permissions.oma.workspace_roots]
"~/shared" = true

[permissions.oma.network]
enabled = true
```

---

## Quando a configuração não funciona

- **O projeto escolhe a sandbox antiga.** `sandbox_mode` no `.codex/config.toml` de um projeto confiável desativa o perfil, e `--sandbox` na linha de comando também.
- **Falta uma pasta no Linux.** Lá, o Codex só abre uma pasta se ela existir antes de um comando começar. `oma install`, `oma update` e `oma link` criam as duas pastas em um projeto. O Git as ignora, então execute `oma link` depois de um novo clone. Se você só tem uma instalação global, crie-as: `mkdir -p .agents/results .agents/state`.

`oma doctor` mostra uma dica enquanto um projeto usa o Codex e as duas pastas não estão abertas. A dica não muda o resultado do comando.

## Veja também

- [Confiança nos hooks do Codex](./codex-hook-trust.md): a outra aprovação que o Codex precisa de você
- [Resultados e retomada](./agent-results-and-resume.md): o que os agentes salvam nas duas pastas
