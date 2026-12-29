---
title: "Guia: Solução de problemas"
sidebar_label: Solução de problemas
description: Diagnostique falhas de instalação, configuração, vendors, hooks, agendamento, avaliação e resultados de agentes pelo sintoma ou pela mensagem de erro exata, com verificações e correções baseadas no código-fonte.
---

# Solução de problemas

Comece por um diagnóstico legível por máquina a partir da raiz do projeto ou da instalação:

```bash
oma doctor --json
```

O comando deve terminar com um JSON que identifique a instalação, o vendor, a configuração e as integrações encontradas. Adicione `--profile` quando o problema envolver a resolução de modelos ou agentes. Guarde o JSON ao relatar um problema; ele contém os caminhos e as verificações selecionados sem exigir uma suposição em prosa.

## Encontre seu sintoma {#find-your-symptom}

| Sintoma | Vá para |
|---------|-------|
| O OMA lê a configuração errada, ou uma atualização substituiu suas configurações | [A CLI ou a instalação está usando os arquivos errados](#the-cli-or-install-is-using-the-wrong-files) |
| `oma install` ou `oma update` não consegue baixar um release | [Uma instalação ou atualização não consegue baixar o release](#an-install-or-update-cannot-download-the-release) |
| A CLI ou o modelo de um vendor não inicia | [Um vendor não inicia](#a-vendor-does-not-start) |
| Os hooks estão instalados, mas nada acontece | [Os hooks estão instalados, mas não executam](#hooks-are-installed-but-do-not-run) |
| Um job agendado está ausente ou falhou | [Um agendamento está ausente ou não foi executado](#a-schedule-is-missing-or-did-not-run) |
| A avaliação ou a otimização de skills não informa cobertura | [A avaliação ou a otimização não informa cobertura](#evaluation-or-optimization-reports-no-coverage) |
| Uma execução de agente não é verificada, não termina ou não é retomada | [Um resultado não pode ser finalizado ou retomado](#a-result-cannot-finish-or-resume) |
| A CLI exibiu uma mensagem de erro | [Encontre seu erro](#find-your-error) |

## Encontre seu erro {#find-your-error}

Cada mensagem abaixo é exibida pela CLI. Compare com o início da mensagem.

| Mensagem | Causa | Correção |
|---------|-------|-----|
| `Unknown plan task: <id>` | O ID da tarefa (de `--task-id` ou, por padrão, o ID do agente) não é um `id` de tarefa em `.agents/results/plan-<session>.json` | Passe `--task-id` com um ID de tarefa do plano |
| `Plan is immutable after dispatch; ...` | O plano da sessão mudou depois do primeiro dispatch | Restaure o plano ou salve o plano alterado com um novo ID de sessão (e um novo `lineage_id`, se você definiu um) |
| `Task acceptance contract changed before dispatch` ou `Plan changed before dispatch` | O plano foi editado enquanto uma execução estava iniciando | Tente novamente quando o plano estiver estável |
| `Attempt limit reached for workflow lineage and logical goal` | O `max_attempts` do plano (padrão 3, incluindo a primeira tentativa) se esgotou | Inspecione as tentativas que falharam antes de planejar outra |
| `Cannot verify a finished run; start a new run` | `oma agent verify` foi executado depois que a execução terminou | Se você apenas corrigiu uma verificação que falhou, execute `oma agent resume SESSION_ID --no-agents`. Caso contrário, inicie uma nova execução com `oma agent begin` |
| `Choose a command, --required, or --affected` | `oma agent verify` não recebeu nenhum modo de verificação, ou recebeu mais de um | Use exatamente um entre `--required`, `--affected PATH...` ou `-- <argv>` |
| `No complete test selection for affected paths: ...` | O grafo não tem uma seleção de testes completa para esses caminhos | Use `--required` |
| `The spawning parent finalizes managed runs; write the claim file instead` | `oma agent finish` foi chamado em uma execução iniciada por `oma agent spawn` | Grave o claim no caminho injetado; o pai finaliza a execução |
| `<file> is not the claim of run <id> ...` | O arquivo de declaração foi gravado antes de a execução começar ou é o `claimPath` de outra execução; a execução permanece aberta | Grave a declaração no `claimPath` desta execução e execute `oma agent finish` novamente |
| `A recheck is due, because ...` | Uma verificação fixada não foi executada, falhou apenas na sessão de um agente, arquivos mudaram desde que ela rodou ou uma tarefa da qual esta depende tem um novo resultado | Execute `oma agent resume SESSION_ID --no-agents` para rodar as verificações sem iniciar agentes, ou `oma agent resume SESSION_ID` |
| `The last run is failed: <check> failed with exit code <n> ...` | Uma verificação fixada falhou e nada mudou desde então | Corrija os arquivos e execute `oma agent resume SESSION_ID --no-agents`. Se o motivo foi uma sandbox, um login antigo ou um serviço fora do ar, resolva isso e execute o mesmo comando com `--rerun-failed` |
| `WORKFLOW_EVIDENCE_FAILURE: ... a delivered file is not what was claimed ...` | As verificações passam, mas um arquivo entregue (`artifacts`) mudou desde a declaração e nenhuma declaração posterior o cita no estado atual | Execute o comando `oma agent restore` do motivo com `--dry-run` para ver a diferença, depois sem `--dry-run` para trazer o arquivo declarado de volta, ou declare o novo conteúdo em uma nova execução |
| `WORKFLOW_EVIDENCE_FAILURE: ... its claim does not hold ...` | As verificações passam, mas falta na declaração uma decisão obrigatória, um campo ou um arquivo entregue | Inicie uma nova execução com uma declaração corrigida |
| `Nobody has checked this: ...` | Uma verificação estava pendente e o OMA não a executou: por causa de `--no-recheck`, porque outra execução ainda estava trabalhando na mesma pasta ou porque a reverificação foi interrompida | Execute `oma agent resume SESSION_ID --no-agents` quando nenhuma outra execução estiver trabalhando na pasta |
| `Resume requires a session plan with task contracts` | A sessão não tem arquivo de plano | A retomada só funciona em sessões baseadas em plano; crie a tarefa novamente com spawn |
| `A resume coordinator already owns this session` | Outro `oma agent resume` da sessão está em execução, ou seu lease veio de outro host | Aguarde a outra retomada terminar; um lease deixado por um processo morto no mesmo host é recuperado automaticamente |
| `No graph-backed context found for <agent>` | Não existe contexto de grafo para esse agente | Corrija a definição da tarefa ou continue com o caminho de busca nativo documentado do projeto |
| `Invalid DASHBOARD_PORT: ...` | `DASHBOARD_PORT` não é um inteiro de 1 a 65535 | Defina uma porta válida ou remova a variável para usar 9847 |
| `Removed option <old>. Use <new>.` | O comando usou uma grafia de flag que foi removida | Use a flag indicada na mensagem |
| `Unknown command: ... Use oma --help.` | O caminho do comando foi removido ou renomeado | Execute `oma --help` ou `oma describe` para ver os caminhos atuais |
| `Git wrote <path> as a text file instead of a link ...` | Sem o Modo de Desenvolvedor, o Git para Windows não cria links (`core.symlinks` está desligado). Ele grava no lugar um pequeno arquivo de texto com o caminho, e o vendor não encontra nada ali. O OMA deixa o arquivo como está, porque qualquer outra coisa nesse lugar seria commitada em vez do link | Ative o Modo de Desenvolvedor nas configurações do Windows e depois execute os comandos da mensagem. O segundo comando também desfaz o que alguém escreveu nesses arquivos, então salve isso antes em outro lugar. Se o Git disser `unable to create symlink`, o Modo de Desenvolvedor ainda está desligado: execute `git config core.symlinks false` e faça de novo o checkout dos arquivos que faltam. Se um OMA mais antigo adicionou `@AGENTS.md` a um `CLAUDE.md` assim, `git checkout -- CLAUDE.md` o restaura |
| `oma agent spawn` termina com código 3 | O vendor terminou com 0, mas a execução não terminou como `completed` | Leia `unresolved` no registro de execução; consulte [Resultados de agentes e retomada](./agent-results-and-resume.md) |

## A CLI ou a instalação está usando os arquivos errados {#the-cli-or-install-is-using-the-wrong-files}

Verifique o contexto explicitamente:

```bash
oma doctor --json
oma doctor --profile
```

| Sintoma | Causa | Correção |
|---------|-------|-----|
| Uma configuração é ignorada, ou um padrão global vence | Os comandos leem os padrões globais de `$OMA_HOME/.agents/` (padrão `~/.oma/.agents/`), depois a configuração compartilhada do projeto mais próximo e uma sobreposição local. Raízes de projeto ancestrais diferentes não são mescladas | Verifique quais caminhos de configuração o `oma doctor --json` selecionou e edite o arquivo que é realmente lido |
| O OMA para ao carregar a configuração | Um arquivo local inválido interrompe o carregamento da configuração. | Corrija ou remova `oma-config.local.yaml`. |
| A configuração do usuário foi substituída após uma atualização | A atualização foi executada com `--force`. Atualizações normais preservam a configuração pertencente ao usuário; o modo force pode substituí-la | Atualize sem `--force` e depois inspecione a configuração e os caminhos gerados |
| O `oma doctor` avisa sobre `timezone: Asia/Seoul` | Templates antigos distribuíam `Asia/Seoul` como fuso horário padrão, e o seu sistema usa outro | Apague a linha `timezone` para seguir o fuso horário do sistema. Para manter `Asia/Seoul`, defina-o na sua configuração local (`oma-config.local.yaml`) |

Consulte a [Referência de configuração](/docs/guide/configuration-reference) para ver a ordem dos arquivos. Depois de uma atualização, inspecione a configuração e os caminhos gerados:

```bash
oma update --ci
oma doctor --json
```

`oma update --ci` mantém a execução não interativa.

## Uma instalação ou atualização não consegue baixar o release {#an-install-or-update-cannot-download-the-release}

<!-- oma-docs:ignore-start -->
`oma install`, `oma update` e o reparo do `oma doctor` baixam o release que corresponde à CLI em execução: `oma` 25.9.0 instala os assets de `cli-v25.9.0`, então `bunx oh-my-agent@25.9.0 update` fixa um projeto nesse release. A única origem é o asset `agent-skills.tar.gz` do release `cli-v<version>` do GitHub, verificado com o arquivo `.sha256` correspondente. Um release sem esse asset, uma divergência de checksum, ou um payload cujo `.agents/skills/_version.json` indique outra versão, interrompe a execução; o arquivo compactado do código-fonte da tag nunca é instalado, porque nenhum checksum é publicado para ele.
<!-- oma-docs:ignore-end -->

| Sintoma | Causa | Correção |
|---------|-------|-----|
| O download falha logo depois de um release | Os assets do release ainda estão sendo publicados, ou o release recebeu a tag sem ser publicado | Aguarde alguns minutos e tente novamente, ou execute a versão publicada que o erro indica (`npx oh-my-agent@<version> update`) |
| `oma update` informa que os assets estão atualizados, mas existe um release mais recente | Os assets seguem a versão da CLI | Atualize a CLI e execute `oma update` novamente. Uma CLI global se atualiza sozinha no fim do `oma update` e pede a segunda execução |
| `oma update` avisa que os assets instalados são mais recentes que a CLI | Uma CLI mais antiga substitui assets mais recentes pelos da própria versão | Interrompa a execução e rode o comando indicado no aviso para usar uma CLI mais recente |
| Você precisa de conteúdo ainda não lançado da `main` | Releases instalam somente conteúdo com tag | Ative a opção apenas para uma execução com `OMA_UPDATE_CHANNEL=main oma update` |

```bash
OMA_UPDATE_CHANNEL=main oma update
```

A execução exibe um aviso: o conteúdo da branch main não é um release com tag nem tem o checksum verificado.

## Um vendor não inicia {#a-vendor-does-not-start}

Execute a verificação de autenticação do próprio vendor e depois inspecione o perfil resolvido pelo OMA:

```bash
oma doctor --profile
oma agent spawn AGENT "print the resolved runtime and stop" SESSION --read-only
```

| Sintoma | Causa | Correção |
|---------|-------|-----|
| A CLI do vendor não está autenticada | A sessão do vendor expirou ou nunca foi configurada | Autentique novamente com o comando exato do vendor listado por `oma doctor` |
| Uma substituição de modelo é rejeitada | A substituição não está no formato `owner/model` aceito pelo schema, ou seu vendor não oferece suporte ao transporte de CLI selecionado | Use o formato `owner/model` com um vendor que ofereça suporte ao transporte |
| `model_preset: free` não alcança seu gateway | A URL do gateway ou o modelo resolvidos estão errados, ou a variável de ambiente de chave de API configurada está vazia | Verifique a URL do gateway e o modelo com `oma doctor --profile` e depois defina a chave na variável de ambiente |
| Um filho termina sem artefato de resultado | O filho não gravou seu claim no caminho injetado | Inspecione o diretório da execução e o status do pai (veja abaixo) |
| Em uma sessão do Codex que você inicia, um agente não consegue salvar seu relatório, ou o Codex pergunta toda vez | O Codex mantém `.agents` somente leitura | Adicione a configuração da página [Permissões do Codex](./codex-permissions.md) |

Se você omitir o mapa `free`, os padrões são `http://127.0.0.1:31415/v1`, `FREELLM_API_KEY` e o modelo `auto`; nunca coloque a própria chave de API no YAML.

Um filho criado recebe a identidade da execução e as instruções de resultado, grava o claim no caminho injetado e informa seus artefatos; o pai finaliza o recibo gerenciado depois de capturar o código de saída. Filhos somente leitura retornam `OMA_RESULT_JSON: ...`; essa linha é registrada como inspeção e não satisfaz uma verificação executável.

## Os hooks estão instalados, mas não executam {#hooks-are-installed-but-do-not-run}

| Sintoma | Causa | Correção |
|---------|-------|-----|
| O Codex não executa os hooks do OMA | Os hooks ainda não são confiáveis: esta é a primeira instalação, ou uma atualização alterou a string de comando de um hook | Inspecione `.codex/hooks.json` e depois execute `/hooks` dentro do Codex |

```bash
test -f .codex/hooks.json
codex
# inside Codex: /hooks
```

Os subprocessos Codex criados pelo OMA passam a flag de bypass para sua própria invocação gerenciada; isso não estabelece confiança em um hook de uma sessão do Codex que você iniciou por conta própria. Consulte [Confiança nos hooks do Codex](/docs/guide/codex-hook-trust).

## Um agendamento está ausente ou não foi executado {#a-schedule-is-missing-or-did-not-run}

Inspecione o manifesto e o estado do agendador. Os dois primeiros comandos são somente leitura; os dois últimos alteram o estado:

```bash
oma schedule list                 # read-only: synced, stale, missing-in-os, orphan-in-os
oma schedule inspect SCHEDULE_ID  # read-only: one manifest entry
oma schedule sync                 # writes: registers missing jobs and rewrites stale ones
oma schedule run SCHEDULE_ID      # executes the job now (normally invoked by the OS scheduler)
```

| Sintoma | Causa | Correção |
|---------|-------|-----|
| `schedule list` mostra `missing-in-os` ou `stale` | O registro no sistema operacional está ausente ou desatualizado | `oma schedule sync` |
| O log da execução mostra `Unknown command: schedule:run` | O registro é anterior à renomeação do comando | O `oma update` o ressincroniza automaticamente; `oma schedule sync` também o reescreve |
| `schedule list` mostra `orphan-in-os` | Um job do sistema operacional não tem entrada no manifesto | `oma schedule sync --prune`, somente quando os jobs órfãos devem ser removidos |
| Um agendamento criado nunca foi registrado | Ele foi criado com `--dry-run`, que apenas gera uma prévia | Crie-o novamente sem `--dry-run` |
| Um intervalo recorrente não foi registrado | O intervalo precisa de arredondamento | Revise a prévia e depois aceite o arredondamento com `--accept-rounded` |
| O job foi executado, mas falhou | O vendor terminou com código diferente de zero, ou o log informa `re-auth required` | Verifique o log da execução em `~/.oma/schedule/runs/<id>/` e autentique o vendor novamente |

## A avaliação ou a otimização não informa cobertura {#evaluation-or-optimization-reports-no-coverage}

| Sintoma | Causa | Correção |
|---------|-------|-----|
| A avaliação ou a otimização de skills não informa cobertura | Existem menos de cinco fixtures em `.agents/eval/<skill>/` | Adicione fixtures até haver pelo menos cinco |
| O modo mock rejeita rollouts registrados | A proveniência dos rollouts registrados não corresponde à skill atual e aos hashes das fixtures | Grave novamente no modo live; não copie um arquivo antigo `_rollouts` para um novo diretório de skill e o trate como evidência atual |
| `--apply` se recusa a gravar | `--apply` exige um resultado de validação estritamente positivo e uma divisão de testes do runner aprovada | Mantenha o padrão `--dry-run` enquanto revisa o diff proposto e corrija primeiro a validação que falha |

Uma skill pertencente ao OMA alterada por `--apply` pode ser sobrescrita por um `oma update` posterior.

## Um resultado não pode ser finalizado ou retomado {#a-result-cannot-finish-or-resume}

Inspecione os arquivos de execução e do plano:

```bash
ls ~/.oma/u/*/projects/*/agent-runs/
oma agent resume SESSION_ID --dry-run
```

| Sintoma | Causa | Correção |
|---------|-------|-----|
| Um claim concluído é rejeitado ou rebaixado | Uma verificação que falhou nos arquivos atuais, uma entrada em `unresolved`, uma decisão obrigatória ausente, artefatos ausentes ou um contrato de tarefa alterado | Após uma verificação que falhou, corrija os arquivos e execute `oma agent resume SESSION_ID --no-agents`. Uma execução finalizada mantém sua declaração: para um ponto em aberto resolvido, uma decisão ausente ou um artefato ausente, inicie uma nova execução com uma declaração corrigida. Observações que não bloqueiam a conclusão pertencem a `notes`, não a `unresolved` |
| A retomada deixa uma tarefa como `blocked` | A repetição automática não pode iniciar (exige `retry_policy: "safe"`, um prompt reproduzível e tentativas restantes), uma dependência está bloqueada, falhou ou está em execução, uma tarefa inacabada alterou um arquivo entregue por esta, ou as verificações passam mas um arquivo entregue ou a declaração não (`WORKFLOW_EVIDENCE_FAILURE`) | Leia o motivo no relatório do dry-run e procure-o em [Quando uma tarefa não é aceita](./agent-results-and-resume.md#when-a-task-is-not-accepted). Com um plano congelado sem `retry_policy: "safe"`, execute a tarefa novamente à mão ou inicie uma nova sessão |
| A retomada não tenta a tarefa novamente | Um processo ativo, ou uma tentativa nativa interrompida sem resultado parcial ou falha clara, permanece intacto para evitar trabalho duplicado | Aguarde o processo ativo ou finalize primeiro a tentativa nativa |

Consulte [Resultados de agentes e retomada](./agent-results-and-resume.md) para ver o ciclo de vida completo.

## Peça ajuda {#ask-for-help}

Ao pedir ajuda, inclua a saída relevante de `oma doctor --json`, o comando, o ID da sessão ou da execução e a mensagem não resolvida. Não inclua credenciais nem o conteúdo de arquivos que contenham segredos. Abra uma issue em [github.com/first-fluke/oh-my-agent/issues](https://github.com/first-fluke/oh-my-agent/issues).

## Veja também {#see-also}

- [Usando o OMA](./usage.md#troubleshooting): problemas de configuração, como skills e CLIs ausentes e conflitos de workspace
- [Resultados de agentes e retomada](./agent-results-and-resume.md): registros de execução, claims e recuperação
- [Glossário](../getting-started/glossary.md): termos como [registro de execução e claim](../getting-started/glossary.md#run-record-and-claim)
