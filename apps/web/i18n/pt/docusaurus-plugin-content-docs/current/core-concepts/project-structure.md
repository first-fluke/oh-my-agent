---
title: Estrutura do projeto
description: "Mapa voltado ao leitor de uma instalação do oh-my-agent, com a SSOT em .agents/, recursos representativos de skills, workflows, definições de agentes versionadas, estado de runtime, camadas de integração dos vendors e a estrutura do repositório-fonte."
---

# Estrutura do projeto

Depois de instalar o oh-my-agent, o projeto ganha duas árvores de diretórios principais: `.agents/` (a única fonte de verdade, incluindo o armazenamento de coordenação `.agents/state/memories/`) e as camadas de integração do runtime (por exemplo, `.claude/`, `.cursor/` e `.codex/`).

---

## Árvore de diretórios representativa

A árvore abaixo mostra em detalhe os recursos compartilhados e as skills de domínio representativas. As skills omitidas seguem o mesmo padrão de `SKILL.md` com `resources/`, `stack/` ou um diretório específico da skill opcional. Considere a árvore ativa de `.agents/` como autoridade quando um arquivo gerado ou opcional estiver ausente.

```text
your-project/
├── .agents/                          ← Single Source of Truth (SSOT)
│   ├── oma-config.yaml           ← Language, model_preset, providers, agent overrides
│   │
│   ├── skills/
│   │   ├── _shared/                  ← Resources used by ALL agents
│   │   │   ├── README.md
│   │   │   ├── core/
│   │   │   │   ├── execution-policy.md
│   │   │   │   ├── code-intelligence.md
│   │   │   │   ├── skill-routing.md
│   │   │   │   ├── context-loading.md
│   │   │   │   ├── clarification-protocol.md
│   │   │   │   ├── dispatch.md
│   │   │   │   ├── runtime-errors.md
│   │   │   │   ├── test-approach.md
│   │   │   │   ├── anti-ai-prose.md
│   │   │   │   ├── git-signals.md
│   │   │   │   └── api-contracts/
│   │   │   │       ├── README.md
│   │   │   │       └── template.md
│   │   │   ├── runtime/
│   │   │   │   ├── memory-protocol.md
│   │   │   │   ├── result-contract.md
│   │   │   │   └── event-spec.md
│   │   │   └── conditional/
│   │   │       ├── experiments.md
│   │   │       └── diagram-engine.md
│   │   │
│   │   ├── oma-frontend/
│   │   │   ├── SKILL.md
│   │   │   └── resources/              ← execution, stack, Angular, snippets, checks
│   │   │
│   │   ├── oma-backend/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, ORM, checklist, recovery
│   │   │   └── stack/                  ← chosen backend variant (python, node, or rust) or /stack-set output
│   │   │
│   │   ├── oma-mobile/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/              ← execution, tech stack index, checks
│   │   │   ├── variants/               ← platform references (Flutter, React Native, Swift, Kotlin): stack.yaml, tech-stack.md, snippets.md
│   │   │   └── stack/                  ← created by /stack-set from the detected project
│   │   │
│   │   ├── oma-db/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── document-templates.md
│   │   │       ├── anti-patterns.md
│   │   │       ├── vector-db.md
│   │   │       ├── migration-playbook.md
│   │   │       ├── query-tuning.md
│   │   │       ├── iso-controls.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-design/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── external-design-skills.md
│   │   │       ├── product-interface-review.md
│   │   │       ├── redesign-protocol.md
│   │   │       ├── design-md-spec.md
│   │   │       ├── design-tokens.md
│   │   │       ├── data-grid.md
│   │   │       ├── asset-strategy.md
│   │   │       ├── getdesign-fetcher.md
│   │   │       ├── stitch-integration.md
│   │   │       ├── checklist.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-pm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── examples.md
│   │   │       ├── iso-planning.md
│   │   │       ├── task-template.json
│   │   │       ├── tracker-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-qa/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── iso-quality.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       ├── test-smell-audit.md
│   │   │       └── test-smell-audit.py
│   │   │
│   │   ├── oma-debug/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── bug-report-template.md
│   │   │       └── error-playbook.md
│   │   │
│   │   ├── oma-tf-infra/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── execution-protocol.md
│   │   │       ├── multi-cloud-examples.md
│   │   │       ├── cost-optimization.md
│   │   │       ├── policy-testing-examples.md
│   │   │       ├── iso-42001-infra.md
│   │   │       ├── checklist.md
│   │   │       ├── error-playbook.md
│   │   │       └── examples.md
│   │   │
│   │   ├── oma-dev-workflow/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── mise-basics.md
│   │   │       ├── validation-pipeline.md
│   │   │       ├── example-task-wiring.md
│   │   │       ├── release-coordination.md
│   │   │       ├── tooling-profiles.md
│   │   │       ├── affected-checks.py
│   │   │       └── troubleshooting.md
│   │   │
│   │   ├── oma-translation/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── translation-rubric.md
│   │   │       ├── anti-ai-patterns.md
│   │   │       ├── style-skills.md
│   │   │       └── lang/
│   │   │           ├── _template.md
│   │   │           ├── en.md
│   │   │           ├── ja.md
│   │   │           ├── ko.md
│   │   │           └── zh.md
│   │   │
│   │   ├── oma-orchestration/
│   │   │   ├── SKILL.md
│   │   │   ├── resources/
│   │   │   │   └── subagent-prompt-template.md
│   │   │   └── config/
│   │   │       └── cli-config.yaml
│   │   │
│   │   ├── oma-brainstorm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       └── triz-lite.md
│   │   │
│   │   ├── oma-scm/
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   │       ├── conventional-commits.md
│   │   │       ├── merge-risk.md
│   │   │       ├── merge-invariants.md
│   │   │       └── ...
│   │   │
│   │   └── work/                      ← One such folder for each workflow
│   │   ├── work/                      ← Workflow folder (`metadata.oma-kind: workflow`)
│   │   │   └── SKILL.md
│   │   ├── oma-mode/                  ← Persistent: autonomous mode with a judge
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   ├── ultrawork/                 ← Persistent: 5-phase quality workflow
│   │   │   ├── SKILL.md
│   │   │   └── resources/
│   │   └── plan/ / brainstorm/ / architecture/ / deepinit/ / review/ / ...
│   │
│   ├── workflows/                    ← Optional: user-created custom workflows (`*.md`)
│   │
│   ├── agents/                        ← Checked-in subagent definitions
│   │   ├── architecture-reviewer.md / backend-engineer.md
│   │   ├── db-engineer.md / debug-investigator.md / design-reviewer.md / docs-curator.md
│   │   ├── engineer.md / frontend-engineer.md / judge.md / mobile-engineer.md / pm-planner.md
│   │   ├── qa-reviewer.md / refactor-engineer.md
│   │   ├── research-explorer.md / tf-infra-engineer.md
│   │   └── variants/                  ← per-vendor generation settings (destination, model, tools)
│   │
│   ├── results/                       ← Plans, claims, reports, and generated artifacts
│   ├── state/                         ← Active workflow state files
│   │   ├── work-state-{sessionId}.json    ← (exists only while the workflow is active)
│   │   ├── ultrawork-state-{sessionId}.json
│   │   └── memories/                  ← Coordination memory store (canonical path)
│   │       ├── task-board-{sessionId}.md          ← Task assignments and status
│   │       ├── progress-{agentId}-{taskId}-{runId}-{sessionId}.md ← Run-scoped progress updates
│   │       ├── session-metrics.md         ← Session evidence and experiment results
│   │       ├── experiment-ledger-{sessionId}.md ← Experiment tracking (conditional)
│   │       ├── lessons-{sessionId}.md     ← Lessons from actual experiments (conditional)
│   │       ├── session-work-{sessionId}.md ← Work workflow session state
│   │       ├── session-ultrawork-{sessionId}.md ← Ultrawork workflow session state
│   │       ├── session-oma-mode-{sessionId}.md ← oma-mode session state
│   │       ├── session-cost-{sessionId}.md ← Per-session spawn cost telemetry
│   │       └── archive/
│   │           └── metrics-{date}.md      ← Archived session metrics
│   └── mcp.json                       ← MCP server configuration
│
├── .claude/                           ← IDE Integration Layer
│   ├── settings.json                  ← Hooks registration and permissions
│   ├── hooks/                         ← Only the variant's runtime-required files (see below)
│   │   └── oma-hook.sh                ← Generated wrapper: resolves oma binary, exec oma hook "$@"
│   ├── skills/                        ← Symlinks → .agents/skills/
│   │   ├── oma-frontend -> ../../.agents/skills/oma-frontend
│   │   ├── oma-backend -> ../../.agents/skills/oma-backend
│   │   └── ...
│   └── agents/                        ← Subagent definitions for Claude Code
│       ├── backend-engineer.md
│       ├── frontend-engineer.md
│       └── ...
│
└── .serena/                           ← Older projects only: the former coordination store, still read
```

---

## .agents/: a fonte de verdade {#agents-the-source-of-truth}

Este é o diretório central. Tudo de que os agentes precisam fica aqui. É o único diretório que importa para o comportamento dos agentes; todos os outros diretórios são derivados dele.

### oma-config.yaml {#oma-configcue-and-oma-configyaml}

**`oma-config.yaml`**: arquivo central de configuração com:
- `language`: código do idioma de resposta (en, ko, ja, zh, es, fr, de, pt, ru, nl, pl)
- `date_format`: string do formato de timestamp (`ISO`, `US` ou `EU`; padrão `ISO`)
- `timezone`: identificador de fuso horário IANA; valores omitidos usam o fuso horário do sistema
- `model_preset`: chave do preset de modelo ativo (`auto` por padrão ou um preset integrado fixo)
- `providers`: providers de capacidade para docs, web, inteligência de código e memória semântica
- `auto_update_cli`: verificação de atualização em segundo plano (padrão `true`, desative com `false`)
- `telemetry`: adesão à telemetria do vendor (padrão `false`)
- `mcp.devtools_browsers`: lista opcional de navegadores; quando omitida, preserva as entradas existentes
- `agents`: overrides opcionais por agente (somente o objeto `AgentSpec`)
- `models`: slugs de modelo definidos opcionalmente pelo usuário

Esta lista cobre as chaves mais comuns. Consulte a [referência de configuração](../guide/configuration-reference.md) para ver as chaves compatíveis, seus tipos e valores padrão, e a [semântica do oma-config](../guide/oma-config-semantics.md) para entender como os arquivos `oma-config.yaml` e o overlay local se combinam.

### skills/

É onde fica a expertise das skills. Contém os diretórios de skills mais os recursos `_shared`; o preset `all` é derivado dessa árvore ativa.

**`_shared/`**: recursos usados por todos os agentes:
- `core/`: política de execução, regras de inteligência de código, roteamento, carregamento de contexto, protocolo de clarificação, abordagem de testes e templates de contratos de API
- `runtime/`: protocolo de memória, especificação de eventos e contrato de resultados
- `conditional/`: experimentos e lições aprendidas e mecanismo de diagramas (carregados somente quando acionados)

**`oma-{skill}/`**: diretórios por skill. Cada um contém:
- `SKILL.md`: camada 1, carregada quando a skill é roteada; identidade, roteamento e regras principais.
- `resources/`: camada 2, carregada sob demanda; protocolos de execução, exemplos, checklists, playbooks de erros, stacks tecnológicos, snippets e templates.
- Algumas skills têm subdiretórios adicionais: `stack/` (a variante de backend escolhida na instalação ou as referências geradas por `/stack-set`), `variants/` (as referências de stack distribuídas; uma skill instalada sem uma variante escolhida mantém seu diretório `variants/` e lê a variante correspondente) e scripts/configurações específicos da skill.

**`{workflow}/`**: Uma pasta por workflow do OMA (`SKILL.md` com `disable-model-invocation: true` e `metadata.oma-kind: workflow`, além de `resources/` opcional para `oma-mode` e `ultrawork`). Como `SKILL.md` é um arquivo real, cada host, incluindo Codex e Antigravity, lista o workflow nativamente sem duplicatas. O OMA não conta pastas de workflow como skills.

### workflows/ (opcional, workflows personalizados) {#workflows}

O OMA entrega seus workflows integrados em `.agents/skills/{workflow}/SKILL.md`. Se você mantiver workflows personalizados do projeto como arquivos Markdown avulsos em `.agents/workflows/{name}.md`, o `oma link` continua criando links para eles em `.agents/skills/{name}/SKILL.md` e os preserva em atualizações e desinstalações.

Workflows persistentes: `oma-mode`, `work` e `ultrawork`.
Workflows não persistentes incluem `plan`, `brainstorm`, `architecture`, `deepinit`, `review`, `security`, `debug`, `design`, `scm`, `stack-set`, `convert`, `docs`, `explain`, `recap`, `schedule`, `unslop` e `video`.

### agents/

Arquivos de definição de subagentes, usados ao iniciar agentes pela ferramenta Agent (Claude Code) ou pela CLI, além das configurações por vendor em `variants/`. Cada arquivo define:
- frontmatter: `name`, `description` e `skills` (qual skill carregar)
- referência ao protocolo de execução (contrato de resultados e arquivo de resultado específico da execução)
- resumo da arquitetura
- regras específicas do domínio numeradas
- declaração: "Never modify `.agents/` files"

### plan-\{sessionId\}.json

Gerado pelo workflow `/plan`. Contém a decomposição estruturada da tarefa, com atribuições de agentes, prioridades, dependências e critérios de aceitação. É consumido por `/work`. O tracker legível por humanos correspondente fica em `docs/plans/work/{NNN}-{name}.md` (ciclo de vida pelo campo `Status`). As propostas de abordagem e as decisões retidas ficam em `docs/decisions/{NNN}-{name}.md`.

### state/

Arquivos de estado de workflows persistentes. Esses arquivos JSON existem somente enquanto um workflow persistente está em execução. Deletá-los (ou dizer “workflow done”) desativa o workflow.

O subdiretório `state/memories/` é o armazenamento canônico do estado de coordenação: estado da sessão do orquestrador, quadro de tarefas, progresso, arquivos de resultado, métricas de sessão e telemetria de custo. É o caminho resolvido primeiro pela CLI; projetos criados antes da mudança usam o caminho legado `.serena/memories/`. Consulte [.agents/state/memories/: estado em tempo de execução](#agentsstatememories-runtime-state) abaixo.

### results/

Arquivos de resultado dos agentes. São criados por agentes concluídos com status (completed/failed), resumo, arquivos alterados e checklist de critérios de aceitação. O orquestrador os lê durante a coleta.

### mcp.json

Configuração do servidor MCP que inclui:
- definições de servidores (`oma-code` etc.)
- configuração de memória: `memoryConfig.provider`, `memoryConfig.basePath` e `memoryConfig.tools` (nomes das ferramentas de leitura/escrita/edição)

---

## .claude/: integração com a IDE

Este diretório conecta o oh-my-agent ao Claude Code e a outras IDEs.

### settings.json

Registra hooks e permissões do Claude Code. Cada entrada de evento de hook agora usa a ABI canônica `oma hook run`:

```json
{
  "hooks": {
    "UserPromptSubmit": [
      {
        "hooks": [{
          "name": "oma-hook-UserPromptSubmit",
          "type": "command",
          "command": "\"$CLAUDE_PROJECT_DIR/.claude/hooks/oma-hook.sh\" --vendor 'claude' --event 'UserPromptSubmit'",
          "timeout": 15
        }]
      }
    ]
  }
}
```

A entrada `statusLine` continua usando um caminho direto de `bun` (caminho de baixa latência, não roteado por `oma hook run`).

### hooks/

O diretório `hooks/` de um vendor contém **somente os arquivos que algo executa ou lê nesse diretório em runtime**. A cadeia de handlers (detecção de palavras-chave, modo persistente, injeção de skills e outros) é executada em processo dentro do binário `oma` por meio de `oma hook run`; os arquivos de handler `.ts` são agrupados na CLI durante o build e **NÃO** são materializados nos diretórios dos vendors.

**`oma-hook.sh`**: script wrapper gerado por `oma link`/`oma install`/`oma update`. Cada evento de hook do vendor passa por esse arquivo. A ordem de resolução em runtime é: `$OMA_BIN` (override explícito) → `command -v oma` (PATH) → diretórios de instalação conhecidos, como `$HOME/.bun/bin` e `$HOME/.local/share/mise/shims` (agentes iniciados pela GUI herdam um PATH mínimo) → `exit 0` (fail-open, nunca bloqueia o agente). Nada específico da máquina é gravado no script, então o arquivo é idêntico byte a byte para cada desenvolvedor e pode ser versionado com segurança. O script repassa `"$@"` literalmente, para que os argumentos `--vendor`, `--event` e `--matcher` cheguem a `oma hook run` sem alterações.

**`hud.ts`**: renderiza o indicador `[OMA]` na barra de status, mostrando o nome do modelo, o uso de contexto (codificado por cor: verde/amarelo/vermelho) e o estado do workflow ativo. É registrado diretamente em `statusLine` (não roteado por `oma hook run`) para preservar a latência de renderização do caminho rápido.

**`filter-test-output.sh`**: Filtro de shell que reduz saídas ruidosas de executores de teste. O handler interno test-filter reescreve comandos de teste Bash detectados para passar pela cópia em `.agents/hooks/core/` do projeto, ou da instalação global (`~/.oma`) quando o projeto não tem uma. O pacote npm do opencode e o mod do Command Code usam a cópia que acompanham.

#### Onde a lógica dos handlers realmente fica

As fontes dos handlers são a SSOT em `.agents/hooks/core/` e são executadas em processo por meio de `oma hook run`:

**`keyword-detector.ts`**: handler puro (`run(input, ctx): HandlerResult | null`) para detecção de palavras-chave. Lógica:
1. Sanitiza a entrada (remove blocos de código, strings entre aspas e blocos de eco do sistema colados)
2. Examina a entrada limpa em busca de `keywords` de disparo
3. Verifica padrões informativos em uma janela de 60 caracteres ao redor de cada correspondência e se a frase chama o workflow (`workflow-call.ts`)
4. Retorna um resultado `context` que injeta `[OMA WORKFLOW: ...]`


**`persistent-mode.ts`**: handler puro (`run()`) que verifica arquivos de estado ativos em `.agents/state/` e reforça a execução de workflows persistentes. É chamado em processo por `oma hook run` em eventos `Stop`.

**`scm-guard.ts`**: Handler puro (`run()`) em `PreToolUse` (ferramentas Bash/shell) que bloqueia `git add`, `git stage` e `git commit -a` quando colocariam em stage um arquivo provável de conter segredos. Aplica `scm.forbidden_patterns` menos `scm.allowed_exceptions` de `.agents/oma-config.yaml` (padrões embutidos quando ausentes); `*.env.schema` (Varlock) é sempre permitido. Roda antes de `test-filter` na cadeia para claude, codex, cursor, grok, kimi, kiro e qwen, e também na ponte do opencode (`tool.execute.before` lança erro para bloquear) e na ponte do pi (`tool_call` retorna `{ block: true, reason }`); um comando prefixado com `OMA_SCM_ALLOW_SECRETS=1` ignora a proteção após aprovação explícita do usuário. Staging amplo (`git add -A`, `git add .`, `git add <folder>`) não é bloqueado apenas por ser amplo, pois essa regra depende do consentimento do usuário que o hook não consegue observar. A proteção pergunta ao Git quais arquivos novos ou alterados entrariam em stage e bloqueia apenas quando algum corresponde. Uma busca, um `echo` ou uma mensagem de commit que apenas cita tal comando não é afetado. O mesmo handler bloqueia `git commit` enquanto um subagente da sessão ainda está rodando, porque um hook pre-commit que faz stash de mudanças fora do stage pode descartar edições que o subagente está gravando. Subagentes abertos vêm dos hooks `SubagentStart` / `SubagentStop` do host (Claude Code, Codex, Copilot), registrados um arquivo por subagente em `.agents/state/open-subagents/`; um início sem parada expira após duas horas, e dois tipos de agentes são ignorados: os integrados somente leitura `Explore` e `Plan`, e no Claude Code um subagente da sessão cuja definição remove `Write`, `Edit`, `NotebookEdit` e `Agent` (os revisores). Um commit prefixado com `OMA_SCM_ALLOW_BUSY=1` ignora a verificação depois que o usuário confirma que os agentes não estão editando a árvore.

**`code-intelligence-guard.ts`**: Handler puro (`run()`) em `PreToolUse` que aplica mecanicamente a regra "Code Search". Enquanto `providers.code_intelligence` resolver para `oma-code`, `gortex` ou `serena` e `providers.code_intelligence_guard` não for `off`, ele bloqueia ferramentas nativas de busca (`Grep`, `Glob` no Claude Code) e comandos de shell que apenas buscam no projeto (`rg`, `ag`, `ack`, `fd`, `grep -r`, `find -name`/`-path`, `git grep`), e o motivo da recusa informa a ferramenta do provider a usar no lugar (para `oma-code`: `code_search`, `code_files` ou `code_symbols`). Quando um comando também faz outro trabalho, como `npm test && grep -rn total src`, recusá-lo desperdiçaria esse trabalho. Assim o comando roda e o agente recebe uma dica curta indicando a ferramenta para a próxima busca. Ler um arquivo conta como outro trabalho; `cd`, `echo` ou `| head` não. A proteção lê a linha de comando inteira, com seus loops, grupos, `$(…)` e `bash -c '…'`. `grep` não recursivo (filtros em pipe, arquivos únicos), `rg` filtrando um pipe, busca apenas em arquivos nomeados, busca cuja saída vai para outro programa ou arquivo (`| xargs sed -i`, `> list.txt`), `find` sem predicado de nome e leituras nunca são tocados. Registrado logo após `scm-guard` para claude, codex, cursor, grok, kimi, kiro e qwen; o instalador une os matchers da cadeia, de modo que a entrada `PreToolUse` do Claude vira `Bash|Grep|Glob|Edit|Write|NotebookEdit|MultiEdit|PowerShell`.

**`role-guard.ts`**: handler puro (`run()`) em `PreToolUse` que mantém um subagente dentro dos limites do seu papel, nos hosts que informam o papel no evento (Claude Code e Codex). Ele nega edições do projeto por `qa-reviewer`, `design-reviewer`, `judge` e `research-explorer`, e edições de `.agents/` por qualquer papel que a instalação define. `.agents/results/`, `.agents/state/`, a pasta de notas definida em `.agents/mcp.json` e arquivos fora do projeto continuam permitidos. Onde `.agents/` é a fonte e não foi instalado (`_version.json` não tem `mode`), ele pode ser editado. O guard lê os caminhos das ferramentas de edição e do `apply_patch`; um arquivo escrito por um comando de shell não é visto. `role_guard.enabled: false` o desativa.

**`triggers.json`**: mapeamento de palavras-chave para workflows, incorporado estaticamente ao binário `oma` no build (fonte: `.agents/hooks/core/triggers.json`). Define:
- `workflows`: mapa do nome do workflow para `{ persistent: boolean, keywords: { language: [...] } }`. `keywords` lista os nomes que iniciam o workflow.
- `informationalPatterns`: frases que indicam perguntas (filtradas da detecção automática)

As seções de idioma em `keywords` e `informationalPatterns` seguem esta convenção:
- `*`: universal/inglês.
- `en`: funcionalmente equivalente a `*`.
- `ko`/`ja`/`zh`/etc.: formulações específicas do idioma.

Todas as seções são sempre carregadas; a configuração `language` em `.agents/oma-config.yaml` controla apenas o idioma das respostas. Os limites de palavra dependem da própria palavra-chave: palavras-chave ASCII correspondem a palavras inteiras, e palavras-chave com texto não ASCII correspondem como substrings.

#### Depuração de uma cadeia de handlers isolada

Você pode executar qualquer cadeia de handlers com um payload real sem acionar a sessão ativa do agente:

```bash
# Inspect what keyword-detector injects for a given prompt
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a pre_tool block (Bash tool)
echo '{"tool_name":"Bash","tool_input":{"command":"rm -rf /"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event Stop
```

`oma hook run` sempre sai com código 0 (fail-open). A saída vazia significa que a cadeia não produziu nenhuma operação para o evento. O JSON no dialeto do vendor (ou texto simples para prompts do kiro) é escrito em stdout quando um handler é acionado.

#### Atualização de instalações anteriores ao oma 8.43.0 {#migration-from-pre-019-installs}

Instalações anteriores ao oma 8.43.0 que tenham as entradas antigas `bun "$CLAUDE_PROJECT_DIR/.claude/hooks/keyword-detector.ts"` são migradas automaticamente na próxima execução de `oma install`, `oma update` ou `oma link`. O instalador usa substituição baseada em marcadores: somente grupos de hooks gerenciados pelo OMA (identificados pelos padrões de `name`/`command`) são substituídos; quaisquer grupos de hooks adicionados por você permanecem na ordem original. O caminho de `statusLine`/HUD não muda. O bridge em processo do pi não é afetado. Consulte `apps/cli/commands/hook/command.ts` para a implementação do roteador e `apps/cli/platform/hooks-composer/` para a lógica de materialização por vendor.

### skills/

Links simbólicos para cada skill e workflow disponível em `.agents/skills/`. O Claude Code lê apenas esta pasta; `.agents/` continua sendo a única fonte da verdade. A maioria das outras ferramentas lê `.agents/skills/` diretamente e não precisa dessa pasta.

### agents/

Definições de subagentes formatadas para a ferramenta Agent do Claude Code, geradas a partir de `.agents/agents/`. Elas referenciam os arquivos de skills.

---

## .agents/state/memories/: estado em tempo de execução {#agentsstatememories-runtime-state}

É onde os agentes escrevem o progresso durante as sessões de orquestração. Esse é o armazenamento canônico de coordenação; a CLI o resolve primeiro e recorre ao legado `.serena/memories/` em projetos criados antes da mudança. Os arquivos da sessão e do quadro de tarefas incluem o ID da sessão; os arquivos de progresso e resultados incluem o agente, a tarefa, a execução e os IDs da sessão.

| Arquivo | Proprietário | Finalidade |
|---------|-------------|-----------|
| `task-board-{sessionId}.md` | Orquestrador | Atribuições de tarefas: agente, tarefa, prioridade, status e dependências |
| `progress-{agentId}-{taskId}-{runId}-{sessionId}.md` | Essa execução | Uma entrada quando algo mudou: uma parte concluída, um bloqueio, outra abordagem |
| `.agents/results/result-{agentId}-{taskId}-{runId}-{sessionId}.md` | Essa execução | Saída final: status de conclusão, resumo, arquivos alterados e critérios de aceitação |
| `session-metrics.md` | Orquestrador | Correções relevantes e evidências de experimentos |
| `experiment-ledger-{sessionId}.md` | Orquestrador/QA | Linhas de evidência de experimentos reais |
| `lessons-{sessionId}.md` | Orquestrador | Lições respaldadas por evidências de experimentos (condicional) |
| `session-work-{sessionId}.md` | Workflow Work | Estado específico da sessão do workflow Work |
| `session-ultrawork-{sessionId}.md` | Workflow Ultrawork | Acompanhamento de fases específico do Ultrawork |
| `session-oma-mode-{sessionId}.md` | Workflow oma-mode | Critérios, registros de iteração e resultados do juiz de uma execução |
| `session-cost-{sessionId}.md` | Sistema | Telemetria de custo por sessão |
| `archive/metrics-{date}.md` | Sistema | Métricas de sessão arquivadas (retenção de 30 dias) |

Os caminhos dos arquivos de memória e os nomes das ferramentas são configuráveis em `.agents/mcp.json` por meio de `memoryConfig`.

---

## Estrutura do repositório-fonte do oh-my-agent

Se você está trabalhando no próprio oh-my-agent (e não apenas usando-o), o repositório é um monorepo:

```text
oh-my-agent/
├── .agents/              ← EDITABLE in source repo (this IS the source)
├── apps/cli/             ← CLI tool source (TypeScript, run with bun)
│   ├── cli.ts / bin/     ← CLI entry points
│   ├── commands/         ← User-facing command families
│   ├── platform/         ← Agent, vendor, skill, hook, and emit adapters
│   ├── state/ / io/      ← Run receipts, sessions, runtime dispatch
│   ├── vendors/ / utils/ / types/ / dashboard/
│   └── package.json
├── cli/                  ← Public installer URLs
│   ├── install.sh        ← Bootstrap installer (macOS, Linux)
│   └── install.ps1       ← Bootstrap installer (Windows)
├── apps/web/             ← Documentation site (Docusaurus)
│   ├── docs/             ← English documentation pages (base locale)
│   └── i18n/             ← Translated documentation pages
├── apps/update-action/   ← GitHub Action for automated skill updates
├── packages/hook-core/   ← Hook adapters and handler loading
├── packages/config/      ← Domain presets
├── packages/providers/   ← Provider selector choices
├── packages/vendors/     ← OpenCode family metadata
├── action/action.yml     ← Public GitHub Action entry point
├── benchmarks/           ← Benchmark harness and results
├── integrations/         ← dsh, grok-bot, and orca integrations
├── docs/                 ← Translated READMEs and specifications
├── plugin.json / skills/ / mcp.json / com.firstfluke.oma/
│                         ← Agent Plugins package generated from .agents/ by `oma emit` (do not edit)
├── generated/            ← `oma emit` output: agent-skills/, agents-md/ (do not edit)
├── .claude-plugin/       ← Claude Code plugin marketplace generated by `oma emit`
├── .claude/              ← IDE integration
├── AGENTS.md / CLAUDE.md ← Project instructions for agents
└── package.json          ← Root workspace config
```

No repositório-fonte, alterações em `.agents/` são permitidas (essa é a exceção de SSOT para o próprio repositório). As regras de `.agents/` sobre não modificar esse diretório se aplicam a projetos consumidores, e não ao repositório do oh-my-agent.

Comandos de desenvolvimento (executados na raiz do repositório):
- `bun run test`: testes da CLI (vitest)
- `bun run lint`: lint dos workspaces da CLI e web
- `bun run build`: build da CLI
- `bun run typecheck`: verificação de tipos da CLI e web
- Commits devem seguir o formato convencional de commit (commitlint aplicado)

---

## Veja também

- [Workflows](./workflows.md): o que cada workflow em `.agents/skills/` faz
- [Execução paralela](./parallel-execution.md): como os arquivos de memória específicos da execução são produzidos
- [Instalação global](../guide/global-install.md): modo de projeto e modo global
- [Referência de configuração](../guide/configuration-reference.md)
- [Semântica do oma-config](../guide/oma-config-semantics.md)
- [Solução de problemas](../guide/troubleshooting.md)
- [Glossário](../getting-started/glossary.md)
