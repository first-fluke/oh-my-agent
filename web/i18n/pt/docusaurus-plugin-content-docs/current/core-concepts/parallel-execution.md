---
title: Execução Paralela
description: "Execute vários papéis de dispatch do OMA em paralelo com a sintaxe atual da CLI, arquivos de tarefas, modo inline, isolamento de workspace, resolução de modelo e vendor, monitoramento, IDs de sessão e padrões de recuperação."
---

# Execução Paralela

O oh-my-agent executa vários agentes especializados em paralelo. Por exemplo, os agentes de backend, frontend e mobile podem trabalhar em partes distintas de uma aplicação, enquanto o orquestrador os coordena por meio de estado de execução durável e recibos.

---

## oma agent spawn: criação de um agente {#agentspawn-single-agent-spawning}

### Sintaxe básica

```bash
oma agent spawn <agent-id> <prompt> <session-id> [options]
```

### Parâmetros

| Parâmetro | Obrigatório | Descrição |
|-----------|----------|-------------|
| `agent-id` | Sim | Papel canônico de dispatch: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra` ou `explore` |
| `prompt` | Sim | Descrição da tarefa (string entre aspas ou caminho para um arquivo de prompt) |
| `session-id` | Sim | Agrupa agentes que trabalham na mesma funcionalidade. Formato: `YYYYMMDD-HHmmss` ou qualquer string única. |
| `options` | Não | Consulte a tabela de opções abaixo |

### Opções

| Flag | Curta | Descrição |
|-----------|----------|-------------|
| `--workspace <path>` | `-w` | Diretório de trabalho do agente. Os agentes só modificam arquivos dentro desse diretório. |
| `--vendor <vendor>` | | Substitui o vendor da CLI para esta criação (`antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok` ou `pi`). |
| `--resumed-from <run-id>` | | Vincula um retry à execução anterior respaldada por evidências. |
| `--fallback-vendors <vendors>` | | Fallbacks de vendor ordenados e separados por vírgula quando o primário não puder executar. |
| `--task-id <id>` | | Vincula a criação a um ID de tarefa do plano da sessão. |
| `--isolation <mode>` | | `worktree` cria um worktree Git novo no diretório temporário de worktrees do OMA. O worktree permanece, com as alterações do agente sem commit, para que você possa revisá-las, fazer commit e merge ou descartá-las. |
| `--read-only` | | Para um revisor: o agente não altera nenhum arquivo e sua resposta é salva como relatório. |
| `--edit-only` | | Aprova edições de arquivo e nada mais. O agente não executa comandos, então o processo pai executa as verificações. Um vendor sem esse modo recusa o início. |
| `--model-id <id>` | | Executa neste modelo, grafado como a CLI de destino espera. Substitui o plano configurado para esta execução, incluindo esforço e rota de provider. |

`--read-only`, `--edit-only` e nenhum dos dois são os três níveis de permissão de um spawn. Sem nenhum deles, o agente roda com a flag de aprovação automática do vendor.

| Vendor | `--edit-only` envia | Efeito |
|--------|---------------------|--------|
| Claude Code | `--disallowedTools Bash --permission-mode acceptEdits` | Edições são aplicadas; o shell fica indisponível |
| Grok | `--permission-mode acceptEdits --allow Edit --allow Write` | Edições são aplicadas; o shell é recusado |
| Antigravity | `--mode accept-edits` | Edições são aplicadas; o shell é recusado |
| Qwen Code | `--approval-mode auto-edit` | Edições são aplicadas; o shell fica indisponível. O Qwen redefine o modo em uma pasta em que não confia |
| Kiro | `--trust-tools=fs_read,fs_write` | Edições são aplicadas; o shell é recusado |
| Codex | `--sandbox workspace-write` | O Codex não tem regra por ferramenta: o shell roda na sandbox, as gravações ficam no workspace e a rede fica desligada |
| pi | `--exclude-tools bash,powershell` | As ferramentas de shell são removidas |
| Cursor, OpenCode, Kilo, Kimi | (nenhum) | Recusado salvo se `vendors.<id>.edit_only_flag` indicar uma restrição |

As seis primeiras linhas foram testadas nas CLIs instaladas em 2026-11-16 (Claude Code 2.1.325, Grok 1.0.77, agy 1.5.9, Qwen Code 0.27.1, kiro-cli 3.2.1, Codex 0.167.1). O Cursor é recusado porque sua ferramenta de shell executou sem `--force`, com e sem `--sandbox enabled`. Regras próprias de permissão do usuário no vendor continuam valendo além dessas flags.

### Exemplos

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

## Criação paralela com processos em segundo plano

Para executar vários agentes simultaneamente, use processos em segundo plano do shell:

```bash
# Spawn 3 agents in parallel
oma agent spawn backend "Implement auth API" session-01 -w ./apps/api &
oma agent spawn frontend "Build login form" session-01 -w ./apps/web &
oma agent spawn mobile "Auth screens with biometrics" session-01 -w ./apps/mobile &
wait  # Block until all agents complete
```

O `&` executa cada agente em segundo plano. `wait` bloqueia até que todos os processos em segundo plano terminem.

### Padrão com workspace {#workspace-aware-pattern}

Sempre atribua workspaces separados ao executar agentes em paralelo para evitar conflitos de arquivos:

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

## oma agent batch: uma sessão por item da lista {#agentbatch-worklist}

Use um lote quando muitos itens têm o mesmo formato, como arquivos para traduzir ou módulos para migrar. Cada item termina quando um comando confirma, não quando um agente diz.

```bash
oma agent batch <agent-id> <prompt-template> --items <file> --check "<command>" [options]
```

- `--items` é um arquivo com um item por linha (`-` lê stdin). Linhas em branco e comentários `#` são ignorados, e duplicatas são descartadas.
- `--check` é um comando que sai com 0 quando um item está pronto. `{item}` é substituído pelo item em todos os argumentos; o comando roda sem shell.
- `<prompt-template>` é um arquivo que contém `{item}`. Cada sessão recebe o modelo preenchido, o comando de verificação e a saída atual da verificação.

O lote executa primeiro a verificação para cada item e pula os que já passam. Cada item restante recebe uma sessão de agente por tentativa, e o processo pai executa a verificação novamente depois da sessão. Uma saída limpa do agente não conta: só a verificação conta. Executar o mesmo comando de novo retoma o lote, porque a verificação decide o que falta.

| Flag | Descrição |
|------|-----------|
| `--vendor <vendor>` | Vendor CLI para todos os itens |
| `--fallback-vendors <vendors>` | Vendors para alternar, em ordem, quando o atual continua falhando |
| `--model-id <id>` | Modelo para o vendor principal; vendors de fallback usam a própria configuração |
| `--edit-only` | Aprovar edições de arquivo e nada mais |
| `--concurrency <count>` | Sessões em paralelo (padrão 3) |
| `--max-attempts <count>` | Sessões por item antes de relatar falha (padrão 2) |
| `--dry-run` | Executar as verificações e mostrar o que seria disparado |
| `--session-id <id>`, `--workspace <path>`, `--timeout-seconds`, `--deadline` | Mesmo significado de `oma agent spawn` |

Uma falha de vendor é um spawn que termina com código diferente de 0 ou 3, indicando que a própria CLI do vendor falhou (cota, autenticação, travamento). Ela não consome tentativa. Após duas falhas de vendor seguidas, o lote passa para o próximo vendor de fallback; se não restar nenhum, ele para e relata os itens restantes como `not-run`, evitando enviar o resto da lista para um vendor esgotado.

```bash
# Fix lint errors one file per session; rerun the same command to resume
oma agent batch frontend ./prompts/fix-lint.md \
  --items ./files-with-lint-errors.txt \
  --check "bunx biome check {item}" \
  --vendor antigravity --fallback-vendors grok,claude --edit-only
```

O relatório é gravado em `.agents/results/batch-<timestamp>/report.json` com uma entrada por item: `already-passing`, `fixed`, `failed` ou `not-run`. O comando sai com 1 quando algum item está como `failed` ou `not-run`.

---

## Configuração multi-CLI

oh-my-agent encaminha cada agente para a CLI apropriada por meio de `model_preset` em `.agents/oma-config.yaml`. Escolha um preset integrado para o vendor usado e, opcionalmente, substitua agentes individuais.

### Exemplo de configuração

```yaml
# .agents/oma-config.yaml
language: en
model_preset: mixed   # mixed: Claude for coordination, Codex for implementation/explore

# Override specific agents on top of the preset
agents:
  frontend: { model: anthropic/claude-sonnet-5-6 }
  backend:  { model: openai/gpt-6.1-terra, effort: high }
```

Presets integrados: `auto`, `free`, `antigravity`, `claude`, `codex`, `qwen`, `cursor`, `kiro` e `mixed`. Consulte [Modelos por agente](../guide/per-agent-models.md) para obter detalhes.

### Resolução de vendor

Quando `oma agent spawn` determina qual CLI usar:

| Prioridade | Fonte | Exemplo |
|---------|---------|---------|
| 1 (mais alta) | Flag `--vendor` | `oma agent spawn backend "task" session-01 --vendor claude` |
| 2 | Substituição em `agents:` no `oma-config.yaml` | `agents: { backend: { model: openai/gpt-6.1-terra } }` |
| 3 | Defaults de agente do `model_preset` ativo | busca do preset para o papel do agente |

A flag `--vendor` sempre vence. Se nenhuma flag for fornecida, o sistema verifica as substituições de `agents:`, depois os defaults do preset e, por fim, a CLI de fallback configurada. Com `model_preset: auto`, as configurações nativas do runtime atual fornecem o modelo.

---

## Dentro do Orca {#inside-orca}

Dentro do [Orca](https://github.com/stablyai/orca), o oma mantém o conteúdo de uma execução (papéis, planos, regras de revisão e de juiz, recibos de evidência) e o Orca executa os workers. Uma sessão conta como sessão do Orca quando seu ambiente tem `ORCA_CLI_COMMAND` ou `ORCA_TERMINAL_HANDLE`, que o Orca define para cada agente que inicia. Nenhuma chave de configuração do oma seleciona esse caminho.

| O quê | Fora do Orca | Dentro do Orca |
|---|---|---|
| Dispatch | Subagente nativo quando o vendor coincide; caso contrário, `oma agent spawn` | Todo agente é um worker do Orca: `orca orchestration worker-start --agent <vendor>`, com `--model` e `--effort` quando a configuração fixa um modelo. Qualquer vendor instalado no Orca pode executar um papel |
| Estado das tarefas | Arquivos `task-board-*.md` e `progress-*.md` | Tarefas do Orca criadas com `orca orchestration task-create --deps` |
| Espera | Notificações de conclusão, ou polling de `oma agent status` e dos arquivos de progresso | O coordenador encerra seu turno; o Orca o acorda quando um worker envia `worker_done` ou faz uma pergunta. Sem polling |
| Paradas antecipadas | O hook Stop manda um workflow persistente de volta ao trabalho | O hook Stop não interfere, porque não enxerga os workers. Se o coordenador parar antes da hora, diga para ele continuar |
| Evidência | Recibos de `oma agent begin`/`verify`/`finish` | Inalterado. Cada worker executa esses comandos por conta própria, e o recibo registra o vendor do worker |
| Revisores somente leitura | `oma agent spawn --read-only` | Somente por instrução: a especificação do worker diz "do not edit files" |
| Limites de custo e tempo | `session.quota_cap`, `session.execution` | Não aplicados. Ambos contam apenas execuções de `oma agent spawn` |
| Agendamentos | `oma schedule` | `orca automations`; `oma schedule` imprime uma dica que aponta para lá |

Duas coisas continuam em `oma agent spawn` dentro do Orca: as worklists de `oma agent batch` e os agentes sob `model_preset: free`, porque o roteamento do FreeLLMAPI só existe no caminho de spawn.

O agente lê o procedimento dos workers em `orca skills get orchestration` em tempo de execução, então segue a versão do Orca instalada. A regra em si está em `.agents/skills/_shared/core/dispatch.md`.

---

## Métodos de criação específicos do vendor

O mecanismo de criação varia conforme a IDE ou CLI:

| Vendor | Como os agentes são criados | Tratamento do resultado |
|--------|-----------------------------|-------------------------|
| **Claude Code** | Tarefas do mesmo vendor usam a ferramenta Agent com `.claude/agents/{name}.md`; tarefas entre vendors recorrem a `oma agent spawn`. | Uma notificação por agente |
| **Codex CLI** | Tarefas do mesmo vendor usam agentes personalizados nativos de `.codex/agents/{name}.toml`; tarefas entre vendors recorrem a `oma agent spawn`. | Saída JSON |
| **Antigravity CLI/IDE** | `oma agent spawn` por meio do runtime `agy`; subagentes nativos personalizados não são necessários | Poll de recibos e arquivos de resultado duráveis |
| **Cursor** | Usa a integração gerada do Cursor quando disponível; caso contrário, `oma agent spawn` | Poll do arquivo de resultado |
| **OpenCode / pi** | Usa a ponte de extensão em processo quando selecionado; o trabalho entre vendors usa `oma agent spawn` | Poll do arquivo de resultado |
| **Fallback da CLI** | `oma agent spawn {agent} {prompt} {session} -w {workspace}` | Poll do resultado respaldado por evidências |

Ao executar dentro do Claude Code, o workflow usa diretamente a ferramenta `Agent`:

```text
Agent(subagent_type="backend-engineer", prompt="...", run_in_background=true)
Agent(subagent_type="frontend-engineer", prompt="...", run_in_background=true)
```

Várias chamadas da ferramenta Agent na mesma mensagem executam em paralelo real, sem espera sequencial.

A mesma regra de dispatch se aplica a todos os vendors:

1. Resolva `target_vendor_for_agent` a partir de `.agents/oma-config.yaml`
2. Se corresponder ao vendor do runtime atual, use o arquivo de agente nativo desse vendor
3. Se não corresponder, use `oma agent spawn` somente para esse agente

---

## Monitoramento de agentes

### Verificação do status de um agente

```bash
oma agent status <session-id> <agent-id>
```

Imprime `{agent-id}:{status}`, por exemplo `backend:running`.

---

## Estratégia de ID de sessão

IDs de sessão agrupam agentes que trabalham na mesma funcionalidade. Práticas recomendadas:

- **Uma sessão por funcionalidade:** Todos os agentes que trabalham em "autenticação de usuário" compartilham `session-auth-01`
- **Formato:** Use IDs descritivos: `session-auth-01`, `session-payment-v2`, `20260324-143000`
- **Gerado automaticamente:** `/work` usa o `sid` do hook ou, sem hook, um ID no formato `YYYYMMDD-HHmmss`
- **Reutilizável para iteração:** Use o mesmo ID de sessão ao criar novamente agentes com refinamentos

Os IDs de sessão determinam:
- Quais arquivos de memória específicos da execução os agentes leem e escrevem (`progress-{agentId}-{taskId}-{runId}-{sessionId}.md`, `result-{agentId}-{taskId}-{runId}-{sessionId}.md`)
- Como os resultados são agrupados no relatório final

---

## Dicas para execução paralela

### Faça

1. **Trave os contratos de API primeiro.** Execute `/plan` antes de criar agentes de implementação para que os agentes frontend e backend concordem sobre endpoints, schemas de request/response e formatos de erro.

2. **Use um ID de sessão por funcionalidade.** Isso mantém as saídas dos agentes agrupadas.

3. **Atribua workspaces separados.** Sempre use `-w` para isolar os agentes:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   ```

4. **Monitore ativamente.** Consulte `oma agent status` para detectar problemas cedo. Um agente com falha desperdiça turnos se o problema não for detectado rapidamente.

5. **Execute QA após a implementação.** Crie o agente QA sequencialmente depois que todos os agentes de implementação terminarem:
   ```bash
   oma agent spawn backend "task" session-01 -w ./apps/api &
   oma agent spawn frontend "task" session-01 -w ./apps/web &
   wait
   oma agent spawn qa "Review all changes" session-01 --read-only
   ```

6. **Itere recriando agentes.** Se a saída de um agente precisar de refinamento, recrie-o com a tarefa original e o contexto da correção. Não inicie uma sessão nova.

7. **Comece com `/oma-mode` se estiver em dúvida.** Ele escolhe a rota a partir do seu objetivo. Escolha `/work` quando quiser o fluxo conduzido pelo PM com uma passagem de QA sobre o resultado inteiro.

### Não faça

1. **Não deixe dois agentes alterarem os mesmos arquivos.** Eles sobrescrevem o trabalho um do outro. Dê a cada agente seus próprios arquivos, ou sua própria worktree: `--isolation worktree` para um único spawn, [`oma run worktrees` e `oma run merge`](../cli-interfaces/commands.md#run-worktrees) para as tarefas de um plano.

2. **Não execute mais de 3 agentes ao mesmo tempo.** Mais agentes concorrentes nem sempre são mais rápidos. Cada agente precisa de memória e CPU; o padrão 3 é ajustado para a maioria dos sistemas.

3. **Não pule a etapa do plano.** Criar agentes sem um plano leva a implementações desalinhadas, em que o frontend constrói contra uma forma de API e o backend contra outra.

4. **Não ignore agentes que falharam.** O trabalho de um agente que falhou está incompleto. Verifique seu claim estruturado ou o arquivo de resultado específico da execução para saber o motivo, corrija o prompt e crie-o novamente.

5. **Não misture IDs de sessão para trabalho relacionado.** Se agentes backend e frontend estiverem trabalhando na mesma funcionalidade, eles devem compartilhar um ID de sessão para que o orquestrador possa coordená-los.

---

## Exemplo de ponta a ponta

Um workflow completo de execução paralela para construir uma funcionalidade de autenticação de usuário:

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

## Veja também

- [Resultados de agentes e retomada](../guide/agent-results-and-resume.md): recibos de execução, claims e `oma agent resume`
- [Guia de projeto multiagente](../guide/multi-agent-project.md)
- [Modelos por agente](../guide/per-agent-models.md)
- [O workflow /work](./workflows.md#work)
- [Referência de comandos da CLI](../cli-interfaces/commands.md)
