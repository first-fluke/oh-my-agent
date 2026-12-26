---
title: "Guia: Resultados de agentes e retomada"
sidebar_label: Resultados e retomada
description: Registre o trabalho dos agentes com declarações verificáveis, entenda as reverificações automáticas, restaure arquivos entregues modificados e retome sessões incompletas.
---

# Resultados de agentes e retomada

O OMA trata o resultado de um agente como um registro de evidências, não apenas como um código de saída de processo. Um registro de execução guarda os IDs da tarefa e da sessão, hashes da árvore de trabalho, recibos de verificação, arquivos alterados, pontos em aberto (`unresolved`), notas (`notes`) e hashes dos arquivos entregues.

Use este ciclo de vida diretamente para agentes nativos. Os fluxos de trabalho e `oma agent spawn` criam os mesmos registros e deixam o passo final para o processo pai. Para definições, consulte [Registro de execução e declaração](../getting-started/glossary.md#run-record-and-claim), [Reverificação](../getting-started/glossary.md#recheck) e [Plano](../getting-started/glossary.md#plan) no glossário.

## Quando uma tarefa não é aceita {#when-a-task-is-not-accepted}

Execute primeiro `oma agent resume SESSION_ID --dry-run`. O comando não executa nada, não altera nada e mostra um status e um motivo para cada tarefa da sessão. Eles indicam o que fazer em seguida:

| Status e motivo | O que significa | Próximo passo |
| --- | --- | --- |
| `ready`, `due: "recheck"` | Uma verificação não foi executada, um arquivo ou dependência mudou depois, ou ela falhou apenas na sessão de um agente | Execute `oma agent resume SESSION_ID --no-agents`. O OMA executa as verificações e a declaração permanece válida se elas passarem |
| `ready`, `TASK goes first, because its last run has left FILE changed` | Outra tarefa não está concluída e alterou um arquivo entregue por esta | Execute `oma agent resume SESSION_ID`. Primeiro inicia um agente para aquela tarefa. Esta volta a valer quando a nova declaração citar o arquivo |
| `ready`, `due: "agent"` | O trabalho não está concluído: uma verificação falha, `unresolved` cita um ponto em aberto ou o agente terminou com erro | Corrija você mesmo ou execute `oma agent resume SESSION_ID` para iniciar um agente |
| `ready` ou `blocked`, `... If something else than the files is the reason, ...` | Uma verificação falhou e nada mudou desde então. O trabalho pode estar errado, mas o motivo também pode ser uma sandbox, um login antigo ou um serviço fora do ar | Se não for o trabalho, resolva o motivo e [execute a verificação novamente](#run-a-failed-check-again---rerun-failed): `oma agent resume SESSION_ID --no-agents --rerun-failed` |
| `blocked`, `A current contract with retry_policy=safe is required ...` | O trabalho não está concluído e o OMA não pode iniciar um agente porque a política é `manual` (padrão). O restante do motivo informa a causa | Corrija você mesmo ou inicie uma nova execução |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed` | As verificações passam, mas um arquivo entregue mudou e nenhuma declaração posterior o cita no estado atual | [Restaure o arquivo ou declare o novo conteúdo](#restore-a-changed-delivered-file) |
| `blocked`, `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold` | As verificações passam, mas falta na declaração uma decisão obrigatória, um campo ou um arquivo entregue | Inicie uma nova execução com uma declaração corrigida |
| `blocked`, `A dependency is blocked, failed or still running` | Esta tarefa aguarda outra tarefa | Resolva primeiro aquela tarefa |
| `blocked`, `TASK has to be settled first, because ...` | Aquela tarefa alterou um arquivo entregue por esta. Ela não está concluída e o OMA não pode iniciar um agente para ela | [Resolva primeiro aquela tarefa](#files-that-several-tasks-write). Só restaure o arquivo se ninguém for continuar com ela |
| `blocked`, `Attempt limit reached` | As tentativas do plano se esgotaram, então não é possível iniciar outra execução | Corrija você mesmo |
| `running`, mas ninguém está trabalhando nela | Ninguém finalizou uma execução nativa | Finalize-a com uma declaração que informe `partial` ou `failed` |

**Para corrigir você mesmo**, altere os arquivos e execute `oma agent resume SESSION_ID --no-agents`. O OMA executa a verificação novamente porque um arquivo mudou, e a declaração anterior permanece válida se ela passar. Isso não exige nova declaração, nova execução nem tentativa, e também funciona com `retry_policy: "manual"`.

**Execute uma verificação com falha novamente** quando os arquivos estão certos e outra coisa foi o motivo, como uma sandbox sem rede ou um serviço fora do ar. Resolva isso e então execute `oma agent resume SESSION_ID --no-agents --rerun-failed`. Isso também não exige nova declaração, nova execução nem nova tentativa.

**Inicie uma nova execução** quando nenhuma das opções acima resolver. Uma execução finalizada mantém sua declaração. Portanto você precisa de uma nova execução quando um ponto em aberto foi resolvido ou era apenas uma observação (coloque-a em `notes` desta vez), ou quando falta uma decisão obrigatória.

Apenas uma sessão com plano pode ser retomada. Sem plano, o motivo aparece em `unresolved` na saída de `finish`.

## Ciclo de vida em resumo

| Etapa | Comando | Registra | Guardar |
| --- | --- | --- | --- |
| 1. Contrato | Editar `.agents/results/plan-SESSION_ID.json` | `acceptance_criteria` e `required_checks` da tarefa | ID da sessão, ID da tarefa |
| 2. Início | `oma agent begin AGENT TASK SESSION_ID --workspace .` | Registro de execução com status `running` | `runId`, `claimPath` |
| 3. Contexto (opcional) | `oma agent context AGENT --difficulty Medium` | Nada | Contexto do prompt |
| 4. Verificação | `oma agent verify RUN_ID --required` | Um recibo por verificação (JSON em stdout, saída das verificações em stderr) | Código de saída |
| 5. Declaração | Escrever JSON em `claimPath` | Arquivo de declaração | Nada |
| 6. Finalização | `oma agent finish RUN_ID CLAIM_PATH` | A declaração, depois as verificações faltantes ou desatualizadas executadas pelo OMA e o status final | `status` |
| 7. Recuperação | `oma agent resume SESSION_ID --dry-run`, `--no-agents` ou sem ambos | Nada com `--dry-run`; caso contrário, um relatório de progresso e o que foi decidido | Status por tarefa |

`oma agent spawn` realiza as etapas 2 e 6 para você: o processo pai inicia a execução e a finaliza quando o filho termina, incluindo qualquer reverificação.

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

Uma declaração também pode informar `partial`, `blocked` ou `failed` diretamente. `finish` nunca promove uma declaração, e um código de saída diferente de zero torna qualquer execução `failed`. Com `--no-recheck`, uma execução sem nenhum recibo termina como `partial`. Uma execução com recibos termina como `failed` quando uma verificação fixada falta, falhou ou é mais antiga que uma mudança nas entradas. Uma mudança fora dos `inputs` declarados a mantém como `completed`, com a mensagem `Nobody has checked this`.

## Iniciar uma execução nativa {#start-a-native-run}

Defina primeiro a tarefa, seus `acceptance_criteria` e `required_checks` em `.agents/results/plan-SESSION_ID.json`:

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

Substitua a tarefa, o critério e a verificação pelo contrato de aceitação real do projeto. O campo opcional `inputs` restringe o cálculo de hashes a arquivos ou pastas relativos ao projeto. Liste tudo o que as verificações leem, incluindo testes, configuração e arquivos de dependências. Em caso de dúvida, omita `inputs`; então toda a árvore conta. O que o Git ignora dentro de uma pasta declarada não conta (como `__pycache__`), a menos que o Git ignore tudo dentro dela. Declare explicitamente um arquivo ou pasta ignorado quando uma verificação depender dele.

A partir da raiz do projeto, inicie a execução:

```bash
oma agent begin docs docs demo-1 --workspace .
```

O comando imprime JSON com um UUID `runId` gerado e `claimPath`:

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

`begin` cria o registro de execução em `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` e grava um instantâneo do contrato da tarefa. Se uma execução anterior já trabalhou na mesma tarefa, `begin` informa em stderr o que ela deixou pendente.

## Carregar contexto e executar a tarefa

Carregue as referências selecionadas pelo grafo antes de editar:

```bash
oma agent context docs --difficulty Medium
```

A dificuldade deve ser `Simple`, `Medium` ou `Complex`. Se não houver contexto baseado em grafo, corrija a definição da tarefa ou siga o caminho nativo de busca documentado do projeto; não fabrique um recibo.

Execute a tarefa no workspace registrado por `begin`. Mantenha o plano da sessão fixo enquanto a execução estiver ativa. Se os critérios de aceitação ou as verificações obrigatórias mudarem, atualize o plano com um novo ID de sessão e inicie uma nova execução.

## Registrar verificação

Execute todas as verificações fixadas ao contrato de aceitação:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 --required
```

`verify` imprime apenas JSON em stdout: um array de recibos para `--required` e `--affected`, e um único recibo para `-- <command>`. O que as verificações imprimem vai para stderr, então `oma agent verify RUN_ID --required | jq` funciona.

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

`place` informa o agente em cuja sessão a verificação rodou, com os sinais da sua sandbox, por exemplo `codex (CODEX_SANDBOX_NETWORK_DISABLED)`. O recibo de uma verificação que você executa no seu próprio terminal não tem `place`.

Você também pode registrar qualquer comando individual:

```bash
oma agent verify 492b44a0-e5db-47e9-b9b3-47f673a333d0 -- git diff --check -- README.md
```

Ele conta para um critério apenas se seu comando e sua pasta corresponderem a uma verificação fixada. Outro comando que falhe nos arquivos atuais faz o OMA recusar a declaração, mesmo que todas as verificações fixadas tenham passado.

Use `--affected PATH...` apenas quando o grafo tiver uma seleção completa de testes para esses caminhos. As verificações executam em série por execução. Um código de saída diferente de zero é uma verificação que falhou. Quando um arquivo muda durante ou após uma verificação, o OMA executa a verificação novamente antes de aceitar a declaração.

## Escrever e finalizar a declaração

Para tarefas que tomam uma decisão de arquitetura, API ou migração da qual o trabalho posterior depende, declare `required_decisions` na tarefa antes do despacho:

```json
"required_decisions": [
  {
    "subject": "db.migration-strategy",
    "description": "Choose the compatibility window and rollback strategy for the account migration."
  }
]
```

Omita este campo quando a tarefa seguir uma decisão existente. Liste os assuntos sugeridos com `oma state decisions list --agent db-engineer --json`.

Escreva o arquivo de declaração:

```json
{
  "status": "completed",
  "changedFiles": ["README.md"],
  "unresolved": [],
  "notes": ["src/app.js had an unrelated warning on main"],
  "artifacts": [".agents/results/report.md"]
}
```

- `status` é `completed`, `partial`, `blocked` ou `failed`.
- `changedFiles` lista cada arquivo que você alterou, moveu ou removeu. O OMA registra seus hashes para saber depois qual execução responde por [um arquivo que várias tarefas escrevem](#files-that-several-tasks-write).
- `unresolved` lista o que ainda falta à tarefa, como um critério não atendido ou uma dúvida sobre o próprio trabalho. Qualquer entrada em `unresolved` bloqueia a declaração, então declare `partial` quando algo ficar em aberto.
- `notes` lista o que mais uma pessoa deve saber, como uma falha prévia na `main` ou uma mudança que não foi sua. Notas não bloqueiam nada; `finish`, `resume` e `spawn` as exibem.
- Se uma verificação obrigatória não pôde rodar, ou falhou apenas por causa do lugar onde você trabalha (sem rede, ferramenta ausente, sem login), declare `completed` e informe isso em `notes`. O OMA executa a verificação por conta própria. Se `finish` rodar na mesma sandbox, a verificação também falha lá e a execução termina como `failed` por enquanto. A próxima decisão [em outro lugar](#run-a-failed-check-again---rerun-failed) a executa mais uma vez. Uma verificação que falha por causa do trabalho não é um caso desses.
- `artifacts` lista arquivos regulares pelo caminho a partir da raiz do projeto. `finish` guarda uma cópia de cada arquivo entregue de até 10 MB ao lado dos registros de execução.
- Use `verificationSkipped` apenas para uma revisão não executável; nunca substitui uma verificação que falhou.

Inclua decisões relevantes no array opcional `decisions`:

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

Uma decisão obrigatória ausente mantém o resultado como `partial`, mesmo que as verificações passem. Decisões de outra tarefa ou tentativa não contam.

Finalize uma execução nativa após escrever a declaração:

```bash
oma agent finish 492b44a0-e5db-47e9-b9b3-47f673a333d0 …/agent-runs/492b44a0-e5db-47e9-b9b3-47f673a333d0.claim.json
```

Você pode usar `claimPath` de `begin` ou outro nome de arquivo escrito durante a execução. `finish` recusa dois tipos de arquivos e deixa a execução aberta:

- um arquivo escrito antes de a execução começar, e
- o `claimPath` de outra execução.

`finish` grava primeiro a declaração e depois executa as verificações fixadas que estejam faltando ou desatualizadas. Se um limite de tempo interromper `finish`, a declaração fica gravada e o próximo `oma agent resume` continua a partir daí. Enquanto o OMA executa essas verificações, `oma agent status` informa `running`. Quando outra execução está trabalhando na mesma pasta, `finish` deixa mudanças fora de `inputs` para o próximo `resume`. Nesse caso, uma execução pode terminar `completed` e `resume` ainda responder `ready`.

`finish` imprime o registro de execução com `checksRun`, o número de verificações que o OMA executou por conta própria, e `changed`, os arquivos que mudaram desde as verificações da declaração. O recibo de tal verificação traz `"recheck": true`. `recheck` no registro informa quando o OMA aceitou a declaração, o que estava pendente e quais arquivos haviam mudado:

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

`finish` sai com `0` apenas quando a execução termina `completed`.

`finish` recusa finalizar uma execução gerenciada iniciada por `oma agent spawn`; o processo pai é o dono dela.

## Comportamento de spawn e execuções nativas

`oma agent spawn` cria uma execução, injeta a identidade da execução e as instruções da declaração no prompt do filho, captura o código de saída do filho e executa as verificações fixadas faltantes ou desatualizadas quando o filho termina. Um filho somente leitura encerra sua última mensagem com uma linha `OMA_RESULT_JSON: {...}`; o pai a persiste e salva o restante como relatório em `.agents/results/`. Quando um agente iniciado falha, o final da sua saída fica em `RUN_ID.output.txt` ao lado do registro de execução.

Relatórios legíveis em `.agents/results/` e notas em `.agents/state/memories/` ajudam a acompanhar o progresso. O registro de execução em `~/.oma/u/<profile>/projects/<project-hash>/agent-runs/` é a evidência usada para reutilização e retomada. Em uma sessão do Codex iniciada por você, consulte [Permissões do Codex](./codex-permissions.md) para que os agentes possam escrever em `.agents/`.

## Inspecionar e retomar uma sessão

Primeiro inspecione o que o OMA faria sem executar nada:

```bash
oma agent resume demo-1 --dry-run
```

Cada tarefa é classificada como `reused`, `ready`, `running` ou `blocked`. Após executar algo, `resume` também responde `completed` (aceita agora) e `failed` (o novo agente também não trouxe evidência válida). Para uma tarefa `ready`, `due` informa se ela aguarda `recheck` ou `agent`:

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

Regras principais durante `resume`:

- **Reverificações não exigem `retry_policy: "safe"` nem consomem tentativa.** Uma verificação compartilhada por várias tarefas executa uma vez por estado de arquivos.
- **O que dispara uma reverificação:** uma verificação fixada não foi executada, falhou apenas em outro lugar, uma entrada declarada mudou, outro arquivo da árvore de trabalho mudou ou uma tarefa pai tem um novo resultado de agente. Uma tarefa pai que passou na própria reverificação conta como atual. Arquivos escritos pelo próprio OMA não contam, nem o que as verificações reescrevem a cada execução, como um relatório.
- **Rodada final de verificação:** após o último agente terminar, o OMA executa mais uma rodada de reverificações para tarefas cujos arquivos mudaram e inspeciona mais uma vez sem executar verificações. Apenas uma tarefa que continue falhando, cujos arquivos continuem mudando ou cujo arquivo entregue tenha mudado sem uma declaração posterior que o cite fica `blocked`.
- **Arquivos que várias tarefas escrevem:** um arquivo entregue, como um changelog, não conta como alterado quando uma declaração posterior aceita o cita no estado atual. Se uma tarefa inacabada o deixou alterado, essa tarefa vai primeiro. Veja [abaixo](#files-that-several-tasks-write).
- **A repetição automática de agente** requer `retry_policy: "safe"`, prompt e agente repetíveis e tentativas restantes. A política padrão é `manual`. `max_attempts` do plano é `3` por padrão, incluindo a tentativa original; `--max-attempts` pode reduzi-lo, não aumentá-lo.
- **Código de saída:** `resume` sai com `0` apenas quando todas as tarefas são aceitas. `--dry-run` sempre sai com `0`.

### Reverificar sem iniciar agentes (`--no-agents`)

Para conferir pela manhã se o trabalho da noite continua válido, execute:

```bash
oma agent resume demo-1 --no-agents
```

`--no-agents` executa toda reverificação pendente e decide sobre cada tarefa, mesmo após o limite de tempo da sessão, sem iniciar nenhum agente:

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

Para executar também as tarefas `ready` (`due: "agent"`) em ordem de dependência:

```bash
oma agent resume demo-1
oma agent resume demo-1 --max-attempts 2
```

O OMA grava um relatório de progresso em `~/.oma/u/<profile>/projects/<project-hash>/agent-resume/` e mantém um lease de sessão para impedir que dois coordenadores retomem a mesma sessão ao mesmo tempo. `resume` inicia uma nova tentativa; não restaura uma conversa de modelo interrompida. Finalize uma execução nativa interrompida com uma declaração `partial` ou `failed` antes de retomar.

### Executar uma verificação com falha novamente (`--rerun-failed`) {#run-a-failed-check-again---rerun-failed}

Uma verificação pode falhar mesmo com os arquivos corretos: a sandbox de um agente não tem rede, falta uma ferramenta, um login expirou ou um serviço estava fora do ar. Nesse caso, nenhuma alteração de arquivo ajuda.

O OMA resolve sozinho o caso mais comum. Uma verificação que falhou na sessão de um agente roda mais uma vez quando alguém decide em outro lugar: quando você executa `resume` no seu terminal, por exemplo, ou quando o pai de um agente iniciado finaliza a execução.

```json
{
  "taskId": "docs",
  "status": "ready",
  "reason": "A recheck is due, because net failed with exit code 1 in the session of codex (CODEX_SANDBOX_NETWORK_DISABLED). OMA runs net once more here",
  "due": "recheck",
  …
}
```

No mesmo lugar a verificação não roda novamente. Uma falha fora de qualquer agente é a palavra final em todo lugar, assim como uma falha registrada por uma versão anterior. Assim, uma verificação realmente incorreta falha no máximo uma vez em cada lugar, e uma verificação que passou vale em todo lugar.

Em todos os outros casos, resolva o motivo e peça a verificação novamente:

```bash
oma agent resume demo-1 --no-agents --rerun-failed
```

O OMA então executa novamente as verificações com falha de cada declaração, onde quer que tenham falhado. A declaração permanece válida se passarem, e o registro informa que alguém solicitou isso. Adicione `--dry-run` para ver primeiro quais verificações são essas. A opção não funciona junto com `--no-recheck`.

O nome do lugar vem do ambiente do comando. Estas variáveis indicam uma sandbox:

| Agente | Variáveis |
| --- | --- |
| Codex | `CODEX_SANDBOX` (somente no macOS), `CODEX_SANDBOX_NETWORK_DISABLED` |
| Claude Code | `SANDBOX_RUNTIME` |
| Cursor | `CURSOR_SANDBOX` |
| Qwen Code | `SANDBOX` |

Sem uma variável desse tipo, o interior e o exterior de uma sandbox são um só lugar para o OMA. Use `--rerun-failed` nesse caso. O OMA nunca aceita uma declaração por causa do seu lugar.

### Pular reverificações automáticas (`--no-recheck`)

As reverificações rodam com as permissões de quem executa `finish`, `resume` ou `spawn`, sobre código escrito por um agente. O pai de `oma agent spawn` as executa fora do sandbox do agente; quando um agente nativo chama `finish` por conta própria, elas rodam dentro do seu sandbox. Fixe apenas verificações seguras para repetir.

Passe `--no-recheck` para `finish`, `resume` ou `spawn` quando não quiser que o OMA execute verificações automaticamente:

```bash
oma agent resume demo-1 --no-agents --no-recheck
```

Com `--no-recheck`, apenas os `inputs` declarados decidem se as evidências valem, e o motivo lista os arquivos fora de `inputs` que ninguém verificou:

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

## Restaurar um arquivo entregue modificado {#restore-a-changed-delivered-file}

Quando um arquivo entregue (`artifacts`) difere do que foi declarado, o OMA primeiro executa as verificações faltantes ou anteriores a uma mudança. Se alguma falhar, o trabalho não está concluído e um agente ou uma pessoa precisa trabalhar novamente. Se todas passarem, `resume` marca a tarefa como `blocked` com `WORKFLOW_EVIDENCE_FAILURE` e informa o arquivo e ambos os hashes SHA-256. Nenhum agente é iniciado para essa tarefa, nem mesmo com `retry_policy: "safe"`, para ninguém sobrescrever o que uma pessoa acabou de alterar. Enquanto uma verificação ainda estiver pendente, `--dry-run` informa `ready` (`due: "recheck"`) e o motivo também cita o arquivo.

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

Inspecione primeiro o que mudou sem gravar nada. O motivo traz o comando:

```bash
oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 --dry-run
```

`restore --dry-run` imprime JSON em stdout e um diff no formato Git em stderr:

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

Você tem então duas saídas:

1. **O conteúdo declarado estava certo:** restaure o arquivo byte a byte a partir da cópia salva em `finish`:
   ```bash
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0
   # Ou restaure apenas arquivos específicos:
   oma agent restore 492b44a0-e5db-47e9-b9b3-47f673a333d0 .agents/results/report.md
   ```
   O OMA salva uma cópia do que substituiu e imprime o caminho em `replaced`. Após restaurar, a declaração volta a valer (`reused`). Se outra declaração aceita precisar do conteúdo atual, `restore` deixa o arquivo intacto e sai com `1`, a menos que você o informe explicitamente. O OMA não tem cópia de arquivos acima de 10 MB, de declarações gravadas por uma versão anterior ou após `oma memory gc` removê-las; `restore` avisa e sai com `1`.
2. **O novo conteúdo está certo:** deixe o produto e o plano como estão e declare o novo arquivo em uma nova execução (`begin` / `spawn` com `verify --required`, e o arquivo listado em `artifacts`, ou em `changedFiles` se tiver sido removido). Essa execução pode reescrever o arquivo. Ela termina `failed` se alterar qualquer outra coisa coberta pelas verificações, e `partial` se a declaração omitir o arquivo. Conta como tentativa, e o OMA recusa outra execução desse tipo até que uma declaração da tarefa seja aceita novamente.

### Arquivos que várias tarefas escrevem {#files-that-several-tasks-write}

Muitas vezes uma tarefa posterior explica a mudança, por exemplo quando três tarefas seguidas adicionam uma linha a `CHANGELOG.md`. Um arquivo entregue não conta como alterado quando o OMA aceitou uma declaração posterior que o cita no estado atual, em `artifacts` ou em `changedFiles`. O mesmo vale quando essa tarefa moveu ou removeu o arquivo. A tarefa anterior continua aceita e o motivo informa a execução que responde pelo arquivo:

```json
{
  "taskId": "api",
  "status": "reused",
  "reason": "Acceptance evidence and declared inputs remain current. CHANGELOG.md has changed since this claim, and run 7d1f0c9e-… of task docs has claimed it as it is now. 1 line of the claimed version is not there any more: oma agent restore 492b44a0-… --dry-run shows it",
  …
}
```

Linhas que sumiram não decidem nada. Mas examine-as quando o motivo mencionar alguma: a tarefa posterior pode ter sobrescrito o trabalho da anterior, e uma verificação nem sempre percebe isso.

Se alguém alterar o arquivo após a última dessas declarações, todas essas tarefas ficam `blocked` e uma única decisão resolve todas. Cada motivo indica a execução com a última versão aceita. Restaure essa versão ou declare a nova em uma nova execução de qualquer uma dessas tarefas.

A última dessas tarefas também pode estar inacabada: seu agente adicionou uma linha a `CHANGELOG.md` e depois a execução terminou `partial` ou o computador desligou. Ninguém responde pelo arquivo como está agora, e apenas a próxima declaração dessa tarefa pode fazê-lo. Por isso `resume` a executa primeiro, mesmo antes das tarefas nas quais ela se apoia, desde que as verificações delas passem. Elas aguardam como `ready` (`due: "recheck"`), e o motivo informa a tarefa que vai primeiro.

O prompt do novo agente informa os arquivos que a última execução deixou modificados, e `oma agent begin` imprime o mesmo em stderr. A nova declaração precisa citar esses arquivos, salvo se o agente restaurar o conteúdo declarado. Se não fizer nenhuma das duas coisas, as tarefas anteriores terminam `blocked`. Elas também ficam `blocked` quando o OMA não pode iniciar um agente para a tarefa inacabada, por exemplo por ser `manual`. Resolva então essa tarefa, e elas voltam a valer.

Um relatório em `.agents/results/` pertence apenas à sua execução, portanto qualquer mudança ali exige sempre uma decisão.

## Exemplos de recuperação

| Situação | Ação | Resultado esperado |
| --- | --- | --- |
| Uma verificação obrigatória não foi executada ou as entradas mudaram | Execute `oma agent finish` ou `oma agent resume SESSION_ID --no-agents`. | O OMA executa as verificações faltantes ou desatualizadas. Se passarem, a declaração permanece válida sem iniciar um agente. |
| Uma verificação obrigatória falhou | Antes de `finish`: corrija os arquivos e execute `oma agent verify RUN_ID --required` novamente. Depois de `finish`: corrija os arquivos e execute `oma agent resume SESSION_ID --no-agents`. | O OMA executa a verificação novamente porque um arquivo mudou. A declaração permanece válida se passar, sem nova declaração nem nova execução. |
| Uma verificação falhou por causa de uma sandbox, um login antigo ou um serviço fora do ar | Resolva isso e então execute `oma agent resume SESSION_ID --no-agents --rerun-failed`. | O OMA executa as verificações com falha novamente nos mesmos arquivos. A declaração permanece válida se passarem, sem nova declaração nem nova execução. |
| Um arquivo entregue mudou após a declaração | Execute o comando `oma agent restore` do motivo, primeiro com `--dry-run`, ou declare o novo conteúdo em uma nova execução. | Restaurar faz a declaração voltar a `reused`; uma nova execução declara o novo conteúdo. |
| O processo morreu antes de escrever uma declaração | Execução nativa: finalize-a com uma declaração `partial` ou `failed`. Execução gerada: nada a fazer, `resume` percebe que o processo sumiu. Depois execute `oma agent resume SESSION_ID --dry-run`. | Uma tarefa `safe` fica `ready` (`due: "agent"`); uma tarefa `manual` fica `blocked`. |
| Uma dependência tem um novo resultado de agente | Execute `oma agent resume SESSION_ID --no-agents` (ou sem `--no-agents`). | Tarefas dependentes são reverificadas primeiro; um agente só inicia se alguma verificação falhar. |
| O contrato do plano mudou | Inicie uma nova sessão e uma nova execução após o plano estabilizar. | A nova execução grava o novo contrato; evidências antigas não são reutilizadas. |
| Uma tarefa precisa de uma decisão | Registre-a como `blocked` ou liste o ponto em aberto em `unresolved`. | Uma tarefa `manual` continua `blocked`. Para uma tarefa `safe`, `oma agent resume` inicia um agente, então decida antes ou use `--no-agents`. |

## Próximos passos

- Mensagens de erro de `begin`, `verify`, `finish`, `restore` e `resume`: [Solução de problemas](./troubleshooting.md#find-your-error)
- Erros de análise, ferramentas de provedor ausentes, agendamentos e dados de avaliação obsoletos: [Solução de problemas](./troubleshooting.md)
- Definir planos com contratos de tarefas: [Projetos multiagente](./multi-agent-project.md)
