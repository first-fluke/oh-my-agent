---
title: "Comandos CLI"
description: "Referência completa de cada comando da CLI do oh-my-agent, com sintaxe, opções e exemplos organizados por categoria."
---

# Comandos CLI

Após uma instalação global (`bun install --global oh-my-agent`), use `oma` ou `oh-my-agent`. Para uma execução pontual sem instalação, execute `npx oh-my-agent`.

A variável de ambiente `OH_MY_AG_OUTPUT_FORMAT` pode ser definida como `json` para tornar JSON a saída padrão nos comandos que usam as opções compartilhadas `--json` / `--output`. Um `--output text` explícito continua tendo prioridade.

Se um comando falhar com `Unknown command`, `Unexpected argument` ou `Removed option`, consulte [Grafias removidas](#aliases) nesta página; para problemas de instalação, de hooks e de execução, consulte [Solução de problemas](../guide/troubleshooting.md).

## Comece por uma tarefa

Escolha o menor comando que responde a sua pergunta. Cada comando abaixo exibe um caminho ou relatório que você pode examinar antes de passar à etapa seguinte.

| Tarefa | Comece aqui | Resultado esperado |
|:-----|:-----------|:----------------|
| Instalar ou reparar um projeto | `oma install` e depois `oma doctor` | Recursos instalados e relatório de estado; use `oma doctor --profile` se o problema envolver a resolução do modelo. |
| Encontrar um comando ou opção a partir de um agente | `oma describe` ou `oma describe "image generate"` | JSON que descreve os argumentos, opções e comandos aninhados. |
| Gerar uma imagem | `oma image generate "<prompt>" --output json` | Caminhos das imagens e manifesto em `.agents/results/images/`. |
| Preparar ou produzir um vídeo | `oma video generate "<brief>" --dry-run` | Diretório de execução que contém os artefatos de planejamento; componha e renderize somente depois de escrever a composição. |
| Gerar fala ou transcrever áudio | `oma voice say "<text>" --profile <name>` ou `oma voice transcribe <file>` | Um arquivo WAV ou uma transcrição em Markdown, cada um com um manifest, em `.agents/results/voice/`. |
| Criar um explicador de código interativo | `/explain` | Artefato HTML autônomo validado em `.agents/results/explain/`. |
| Verificar um explainer HTML | `oma explain validate <file>` | Verificação determinística do arquivo HTML autocontido. |
| Pesquisar sinais da comunidade | `oma market detect-trap "<topic>"` | Resultado da pré-verificação; prossiga com `oma market resolve --output json` e a execução posterior somente se o controle for aprovado. |
| Converter ou inspecionar um artigo | `oma scholar search "<query>"` | Resultados de pesquisa do Knows, OpenAlex ou Semantic Scholar; recupere um sidecar com `oma scholar get`. |
| Criar uma apresentação | `oma slide create --output-dir <dir>` | Diretório de trabalho que pode ser escrito, validado, agrupado e exportado. |
| Examinar o drift documental | `oma docs verify --json` | Relatório estruturado de referências quebradas e índice de referências regenerado. |
| Agendar um agente recorrente | `oma schedule create backend "<task>" --every 2h --dry-run` | A expressão cron resolvida; nada é registrado até você executar o comando novamente sem `--dry-run`. |
| Verificar a qualidade de skills | `oma skill lint` ou `oma skill audit` | Relatórios offline; consulte [Escolher um comando de skill](#choosing-a-skill-command) antes de qualquer comando que chame modelos. |

Os nomes canônicos abaixo vêm de `oma describe`. Somente estes caminhos separados por espaços são aceitos: grafias antigas como `slide new`, `slide viewer`, `image list-vendors`, `video list-providers`, formas com dois-pontos como `agent:spawn` e os nomes curtos `viz`, `s` e `img` falham com `Unknown command` ou `Unexpected argument`. Consulte [Aliases e grafias removidas](#aliases).

## Superfície atual dos comandos

Use `--help` de cada família ou `oma describe <path>` para conhecer a gramática exata dos argumentos; [Opções CLI](./options.md) contém a matriz completa de opções do registro.

| Família | Caminhos registrados |
|:-------|:-----------------|
| `install` | `install` |
| `describe` | `describe` |
| `uninstall` | `uninstall` |
| `update` | `update`, `update mcp` |
| `link` | `link` |
| `intel` | `intel`, `intel suggest` |
| `market` | `market`, `market detect-trap`, `market resolve`, `market update`, `market run` |
| `doctor` | `doctor` |
| `profile` | `profile`, `profile list`, `profile show`, `profile create`, `profile use`, `profile run` |
| `home` | `home`, `home migrate` |
| `retro` | `retro` |
| `code` | `code`, `code install`, `code check`, `code hotspots` |
| `test-smells` | `test-smells` |
| `recap` | `recap` |
| `docs` | `docs`, `docs migrate`, `docs verify`, `docs sync`, `docs i18n`, `docs lint` |
| `emit` | `emit` |
| `cleanup` | `cleanup` |
| `verify` | `verify`, `verify agent`, `verify judge`, `verify reviews` |
| `vault` | `vault`, `vault store`, `vault get`, `vault list`, `vault delete` |
| `star` | `star` |
| `visualize` | `visualize` |
| `search` | `search`, `search providers`, `search web`, `search fetch`, `search meta`, `search media`, `search archive`, `search trust`, `search code`, `search doctor`, `search api`, `search api fetch`, `search api search`, `search rss`, `search rss fetch`, `search rss google` |
| `slide` | `slide`, `slide validate`, `slide bundle`, `slide edit`, `slide doctor`, `slide create`, `slide preview`, `slide export`, `slide export pdf`, `slide export png`, `slide export pptx`, `slide import`, `slide import pptx`, `slide asset`, `slide asset fetch-video`, `slide style`, `slide style list`, `slide style preview`, `slide style get` |
| `scholar` | `scholar`, `scholar search`, `scholar resolve`, `scholar get`, `scholar cite`, `scholar lint` |
| `image` | `image`, `image generate`, `image edit`, `image doctor`, `image vendor`, `image vendor list` |
| `video` | `video`, `video generate`, `video doctor`, `video compose`, `video render`, `video provider`, `video provider list` |
| `voice` | `voice`, `voice say`, `voice transcribe` |
| `explain` | `explain`, `explain render`, `explain lint`, `explain patch`, `explain components`, `explain validate` |
| `help` | `help` |
| `version` | `version` |
| `auth` | `auth`, `auth status` |
| `hook` | `hook`, `hook run`, `hook probe` |
| `state` | `state`, `state emit`, `state migrate`, `state get`, `state list`, `state repair`, `state verify`, `state decisions`, `state decisions list`, `state inject-log`, `state inject-log list`, `state inject-log get`, `state summary`, `state sync-views`, `state trajectory`, `state activate`, `state archive`, `state purge` |
| `goal` | `goal`, `goal set`, `goal status`, `goal cycle` |
| `run` | `run`, `run worktrees`, `run merge` |
| `stack` | `stack`, `stack detect` |
| `stats` | `stats`, `stats get`, `stats reset` |
| `agent` | `agent`, `agent board`, `agent context`, `agent resume`, `agent begin`, `agent verify`, `agent finish`, `agent restore`, `agent spawn`, `agent status`, `agent batch`, `agent review` |
| `model` | `model`, `model check`, `model probe`, `model propose` |
| `memory` | `memory`, `memory keys`, `memory init`, `memory setup`, `memory daemon`, `memory daemon status`, `memory daemon start`, `memory daemon stop`, `memory daemon restart`, `memory service`, `memory service install`, `memory service uninstall`, `memory status`, `memory retry`, `memory retry drain`, `memory hub`, `memory hub scope`, `memory hub sync`, `memory hub serve`, `memory import`, `memory maintain`, `memory maintain backup`, `memory maintain prune`, `memory maintain vacuum`, `memory gc`, `memory upgrade` |
| `skill` | `skill`, `skill audit`, `skill lint`, `skill eval` |
| `schedule` | `schedule`, `schedule create`, `schedule list`, `schedule delete`, `schedule run`, `schedule sync` |

Outros processos do OMA chamam alguns pontos de entrada internos (`hook script`, `hook cli-update`, `schedule inspect`). Eles continuam funcionando, mas a ajuda e `oma describe` os ocultam; você não precisa executá-los manualmente.

Quando um comando delega os argumentos restantes a outra ferramenta, o registro deixa suas opções abertas de propósito. Isso se aplica a `market run` e `profile run`; consulte a ajuda upstream resolvida antes de executar uma operação que modifica dados ou usa a rede.

---

## Configuração e instalação

### install

`oma` sem argumentos inicia o instalador interativo de runtime. `oma install`
é a forma explícita e aceita um preset de skills e opções de seleção de providers.
Para carregar instruções temporárias de uma tarefa, use [Escolher uma configuração](../getting-started/choose-setup.md).

```bash
oma
oma install
oma install --preset frontend --yes
oma install --web-search native --code-intelligence gortex --semantic-memory agentmemory
oma install --code-intelligence serena
```

| Opção | Valores aceitos |
|:-------|:----------------|
| `--preset <name>` | Um preset de instalação por função (`all`, `engineer`, `researcher` ou `marketing`) ou um preset legado apenas de skills (`frontend`, `research`, `fullstack` e os demais [presets de skills nomeados](../getting-started/installation.md#presets)). A seleção individual Custom usa o menu interativo. |
| `--web-search <provider>` | `native`, `brave` |
| `--code-intelligence <provider>` | `oma-code`, `gortex`, `serena` |
| `--semantic-memory <provider>` | `agentmemory`, `honcho`, `none` |
| `--honcho-url <url>` | Origem da API do Honcho (padrão para uma nova conexão: `http://127.0.0.1:8000`) |
| `--honcho-workspace <id>` | ID do workspace do Honcho (padrão para uma nova conexão: `oma`) |

`--web-search`, `--code-intelligence` e `--semantic-memory` mantêm a escolha de provider salva quando são omitidos. `--honcho-url` e `--honcho-workspace` configuram uma nova conexão Honcho quando esse provider é selecionado. A flag raiz `-y, --yes` ignora os prompts e usa os padrões; `--global` tem como alvo `$OMA_HOME/.agents/` (padrão `~/.oma/.agents/`). A instalação de projeto permanece em `<cwd>/.agents/` mesmo quando `OMA_HOME` está definido.

`--preset` tem prioridade sobre o prompt interativo de preset e sobre o padrão `all` do modo não supervisionado. Nomes desconhecidos, valores vazios e `custom` são rejeitados antes da instalação. Um pacote de função preenche inicialmente a lista de skills, a seleção do MCP de navegador DevTools e o provider de inteligência de código, e é salvo no nível superior como `preset:` em `.agents/oma-config.yaml`; cada valor preenchido ainda pode ser alterado em seu próprio prompt. Um nome legado apenas de skills seleciona somente conteúdo de skills. Nenhuma das camadas filtra arquivos compartilhados, definições de workflow/agente ou hooks, e ambas mantêm outras skills instaladas. As [dependências de workflow](../getting-started/installation.md#workflows-that-need-skills-outside-a-preset) podem, portanto, diferir do pacote selecionado.

**O que o comando faz:**
1. Executa as migrações que dispensam a escolha de um fornecedor.
2. No modo interativo, detecta outras ferramentas de agente e pergunta se deve desinstalá-las (padrão: manter). Instalações com `--yes`, `OMA_YES` e CI as mantêm; `oma update` não oferece remoção.
3. Usa `--preset` quando ele é informado; caso contrário, no modo interativo pede primeiro um preset de instalação (suas skills iniciais podem ser ajustadas ou substituídas pela seleção Custom) e reutiliza o `preset:` salvo em uma reinstalação não supervisionada. Uma configuração não supervisionada nova sem `--preset` instala todas as skills.
4. Se o backend for selecionado, pede a variante de linguagem (Python, Node.js, Rust, Other).
5. Pergunta quais ferramentas CLI configurar.
6. Baixa o tarball mais recente do registro.
7. Instala recursos compartilhados, workflows, configurações e as skills selecionadas.
8. Instala as adaptações de vendor para os vendors selecionados. Veja os [efeitos da instalação](../getting-started/installation.md#what-the-installer-also-does-by-default) para as mudanças no projeto e no nível HOME.
9. Cria os symlinks da CLI.
10. Oferece a configuração git **global** recomendada (confirmação opcional):
    - `rerere.enabled=true` — reutilização de conflitos de merge entre agentes
    - `init.defaultBranch=main` — branch padrão consistente para novos repositórios
    - Ignorada por completo com `--yes` / CI (em vez disso, imprime dicas de correção manual)
11. Oferece configurar o MCP quando aplicável.
12. Pede uma estrela no GitHub se `gh` estiver autenticado.

O resumo final lista as skills selecionadas e confere os manifests de skills referenciados
usando os arquivos realmente presentes, inclusive skills mantidas e ramificações
condicionais. Ele reporta referências de skills de workflow/agente ausentes ou ilegíveis e
aponta para o comando doctor dessa raiz de instalação. Isso é cobertura estática de manifest;
conteúdo de recursos, ferramentas, providers e execução não são verificados.

**Exemplo:**
```bash
cd /path/to/my-project
oma install --preset frontend
# Confirm the remaining runtime and provider choices
```

### doctor

Verificação de saúde das instalações da CLI, configurações MCP e estado das skills.

```text
oma doctor [--json] [--output <format>] [--profile]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--json` | Exibe a saída em formato JSON. O comando sai com o código `1` quando a contagem `issues` do relatório é maior que zero. |
| `--output <format>` | Formato de saída (`text` ou `json`) |
| `--profile` | Exibe a matriz de saúde dos perfis. Ela indica o slug de modelo resolvido, a CLI e o estado de autenticação de cada agente conforme o `model_preset` ativo e as substituições de `agents:`. Consulte [Modelos por agente](../guide/per-agent-models.md). |

**Verificações realizadas:**
- Instalações da CLI: `claude`, `codex`, `qwen`, `agy`, `grok`, `kiro-cli`, `kimi` e `pi` (versão e caminho). Uma CLI ausente só conta como problema quando `vendors:` em `oma-config.yaml` a lista.
- Estado de autenticação de cada CLI.
- Configuração MCP de cada CLI instalada: o primeiro arquivo lido pelo host que define um servidor, projeto antes do usuário.
- Skills instaladas: quais skills estão presentes e o estado de cada uma.
- Diretório do armazenamento de memória: existência de `.agents/state/memories/` e número de arquivos (projetos mais antigos recorrem ao caminho legado `.serena/memories/`).
- Marcadores de instalação dupla (projeto e global) e avisos associados.
- Configuração git **global** recomendada (`gitRecommended` no JSON):
  - `rerere.enabled=true`
  - `init.defaultBranch=main`
  - Cada divergência é contabilizada no total de problemas (`issues` no JSON)
- Arquivo de contexto do vendor do projeto (bloco OMA de `AGENTS.md` quando Codex, Qwen ou Claude Code ≥ 2.1.277 está instalado).
- AgentMemory, estado/saúde dos hooks, linguagens para as quais o `oma-code` responde e contadores de incidentes associados.
- Skills e workflows dos vendors listados em `vendors` (`hostSkills` em JSON): o que falta na pasta que cada um lê, que é `.agents/skills` para a maioria e uma pasta própria para Claude Code, Hermes e Kiro. Cada pasta incompleta conta no total de incidentes, e `oma link` a completa.
- Entradas antigas nas pastas de vendors: links e arquivos que o oma escreveu, para um vendor selecionado ou não. Aquelas cujo workflow ou skill não existe mais em `.agents/` (`danglingWrappers` em JSON) abrem um arquivo ausente, e cada uma conta no total de incidentes. As que mostram uma skill ou um workflow pela segunda vez (`secondEntries` em JSON) são apenas um aviso. `oma link` remove ambas.
- Links que o Git gravou como arquivos de texto (`linkTexts` em JSON), como acontece no Windows sem o Modo de Desenvolvedor: o vendor não encontra nada ali, e o OMA deixa o arquivo como está. O relatório os nomeia com os comandos que ajudam; consulte [Solução de problemas](../guide/troubleshooting.md#find-your-error). Todos juntos contam como um único incidente.
- Skills descontinuadas (`retiredSkills` em JSON): skills que o oma instalou e que esta versão não distribui mais. Elas são mantidas, porque nada no disco indica se você as alterou, e o relatório mostra o comando que remove cada uma. É um aviso e não conta como incidente.
- Skills listadas duas vezes (`pluginDuplicates` no JSON): o plugin oh-my-agent do Claude Code ou do Codex está ativo e o `oma install` deu as mesmas skills ao projeto ou a você. O relatório nomeia as skills e como desativar o plugin neste projeto. Nada é desativado, e isso não conta como problema.
- Relatórios no Codex (`codexReports` no JSON): o projeto usa o Codex, mas sua configuração do Codex mantém `.agents/results` e `.agents/state` somente leitura. O relatório nomeia a página com a configuração, [Permissões do Codex](../guide/codex-permissions.md). Isso não conta como problema.

**Reparo automático:** se skills ausentes forem detectadas, `doctor` propõe instalá-las de forma interativa. Se a configuração git recomendada estiver ausente ou incorreta, ele propõe as mesmas correções globais opcionais de install/update. Sem um terminal, ou com `CI=true` ou `OMA_YES=1`, ele não pergunta nada e informa esses problemas com o comando que corrige cada um.

**Exemplos:**
```bash
# Interactive text output
oma doctor

# JSON output for CI pipelines
oma doctor --json

# Pipe to jq for specific checks
oma doctor --json | jq '.clis[] | select(.installed == false)'

# Inspect the profile resolution matrix
oma doctor --profile
```

### update

Atualiza as skills para a versão mais recente do registro.

```text
oma update [-f, --force] [--with-new-skills] [--ci] [-y, --yes] [--all] [--vendor <vendors>] [--preset <name>]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `-f, --force` | Substitui os arquivos de configuração personalizados (`oma-config.yaml`, `mcp.json`) |
| `--with-new-skills` | Instala as skills adicionadas nesta versão; sem esta opção, o preset de instalação salvo decide (`all` mantém novas skills, os pacotes de função curados não), caso contrário apenas as skills já instaladas são atualizadas. |
| `--ci` | Executa em modo CI não interativo (ignora os prompts, saída em texto simples) |
| `-y, --yes` | Ignora os prompts. O escopo dos vendors permanece inalterado: somente os diretórios existentes são atualizados, exceto com `--all` ou `--vendor`. |
| `--allow-downgrade` | Substitui os assets instalados mais novos pela versão desta CLI mais antiga. Sem a opção, `oma update` primeiro atualiza a CLI e para, ou termina com um erro e o comando a executar, sem gravar assets (no modo interativo pode perguntar). |
| `--all` | Cria ou atualiza todos os vendors compatíveis no nível do projeto. |
| `--vendor <vendors>` | Cria ou atualiza vendors específicos. Aceita uma lista separada por vírgulas, como `claude,qwen`. |
| `--preset <name>` | Preset de instalação para reaplicar e salvar (`all`, `engineer`, `researcher` ou `marketing`). Sem ele, o `preset:` salvo decide a política de novas skills. Também aceito como `oma update mcp --preset <name>`, reaplicando a seleção inicial de navegador do pacote. |

**O que o comando faz:**
1. Usa a versão da CLI em execução como o release a instalar (`bunx oh-my-agent@25.9.0 update` instala a 25.9.0).
2. Compara com a versão local em `.agents/skills/_version.json`.
3. Sai se a versão já estiver atualizada.
4. Baixa o asset `agent-skills.tar.gz` desse release e verifica o checksum antes de extraí-lo. Um release sem esse asset interrompe a execução.
5. Preserva os arquivos personalizados pelo usuário (exceto com `--force`).
6. Copia os arquivos novos para `.agents/`.
7. Restaura os arquivos preservados.
8. Atualiza as adaptações dos vendors e os links simbólicos. Por padrão, apenas os diretórios de vendors já presentes no projeto são afetados. A mesma etapa remove os wrappers do oma cujo workflow ou skill não existe mais em `.agents/`, em todas as pastas de vendors, incluindo vendors não selecionados e a pasta descontinuada `.gemini/`. Essa limpeza também é executada quando a instalação já está atualizada.
9. Propõe a configuração git **global** recomendada (com a mesma confirmação opcional da instalação: `rerere.enabled`, `init.defaultBranch`). Ela é ignorada com `--yes` / `--ci` e quando não há um terminal.

**Exemplos:**
```bash
# Standard update (preserves config)
oma update

# Force update (resets all config to defaults)
oma update --force

# CI mode (no prompts, no spinners)
oma update --ci

# CI mode with force
oma update --ci --force

# Update existing vendors without prompts
oma update --yes

# Create/update every supported project-scoped vendor
oma update --all

# Create/update only Claude and Qwen integrations
oma update --vendor claude,qwen

# Also refresh browser MCP selections
oma update mcp --ci
```

`oma update mcp` tem suas próprias opções `--yes`, `--ci`, `--all`, `--vendor <vendors>` e `--preset <name>`. Ele seleciona os servidores MCP de navegador suportados (Aside, Chrome DevTools ou Firefox DevTools), ou a CLI ego lite, para os vendors selecionados no nível do projeto. O comando também sincroniza a entrada MCP de `providers.code_intelligence`.

### uninstall

Visualiza ou remove arquivos pertencentes ao OMA a partir da raiz de instalação selecionada:

```bash
oma uninstall --dry-run
oma uninstall --yes
```

`--dry-run` lista as remoções sem modificar os arquivos. `--yes` ignora o prompt de confirmação. O comando preserva `oma-config.yaml`, `mcp.json` e as skills, agentes, workflows e regras que você escreveu.

Nas pastas dos hosts, ele remove os hooks, plugins, agentes e regras gerados pelo OMA, as entradas MCP que iniciam `oma` e o bloco OMA em `AGENTS.md`. Suas próprias entradas nos mesmos arquivos permanecem; a visualização marca esses arquivos com `~`. Outras configurações adicionadas pelo OMA, como permissões, `env`, servidores MCP de navegador, linhas em `.gitignore` e `.githooks/`, também permanecem.

O serviço AgentMemory, o `oma-code` e os temporizadores que versões anteriores configuraram para o Serena atendem todos os projetos da máquina, portanto apenas `oma uninstall --global` os remove.

Se a visualização incluir um arquivo de que você ainda precisa, pare e guarde a saída do dry-run para análise.

### link

Regenera os arquivos nativos dos vendors a partir da fonte de verdade `.agents/` sem reinstalar.

```text
oma link [vendors...] [--dry-run] [--global]
```

`--dry-run` mostra o que seria gravado sem modificar os arquivos.

**Exemplos:**

```bash
# Preview the files link would write
oma link --dry-run

# Regenerate all configured vendors
oma link

# Regenerate only Claude and Codex files
oma link claude codex

# Regenerate the global install (~/.oma/.agents/) from any directory
oma link opencode --global
```

Sem `--global`, o `link` tem como alvo `<cwd>/.agents/`; com essa opção, `~/.oma/.agents/` (ou `$OMA_HOME/.agents/`). `OMA_HOME` não altera o alvo do projeto. Consulte [Instalação global](../guide/global-install.md).

**O que o comando faz:**
1. Reconstrói os arquivos nativos de agentes dos vendors a partir de `.agents/agents/`.
2. Atualiza os hooks e as configurações locais dos vendors selecionados.
3. Regenera o bloco de integração `AGENTS.md` para todo vendor configurado, inclusive o Claude Code. `CLAUDE.md` e `GEMINI.md` nunca são criados nem recebem um bloco OMA. O Claude Code ≥ 2.1.277 lê `AGENTS.md` nativamente, mas o ignora sempre que existe um `CLAUDE.md`; por isso, quando há um `CLAUDE.md` pertencente ao usuário, o `oma link` acrescenta uma única linha de importação `@AGENTS.md`; o `oma update` também remove o bloco OMA legado do `CLAUDE.md` assim que essa versão é detectada, ou quando `vendors` não inclui `claude`.
4. Vincula cada workflow em `.agents/skills`, a pasta que a maioria dos vendors lê. Claude Code, Hermes e Kiro não a leem; por isso o comando coloca links para as skills e os workflows na pasta própria de cada um e a cria quando ela não existe. A do Hermes fica no seu HOME e só é criada quando `vendors` lista o Hermes.
5. Remove as entradas antigas do oma de todas as pastas de vendors, não apenas dos vendors vinculados: links e arquivos gerados cujo workflow ou skill não existe mais e, quando o próprio vendor lê `.agents/skills`, todos eles. Um arquivo que você escreveu ou alterou é mantido. Se ele ainda leva a um workflow que não existe mais, um aviso informa o nome do arquivo. `--dry-run` lista o que seria removido.
6. Grava cada servidor com um endereço (`url`) de `.agents/mcp.json` no arquivo MCP de cada vendor, na forma que esse vendor espera, e mostra onde entrar na conta. Um vendor mantém o servidor que já tem com esse nome; Cursor e Antigravity seguem o arquivo compartilhado. Um servidor que o OMA copiou para Claude Code, Cursor ou Antigravity é removido quando sai do arquivo compartilhado, a menos que você tenha alterado a entrada dele. Um servidor cujos cabeçalhos ou endereço contêm uma chave ou uma referência não vai para nenhum outro vendor; o link informa em quais ele falta.

Use este comando depois de modificar `.agents/agents/`, `.agents/skills/`, `.agents/rules/`, `.agents/mcp.json` ou as definições de hooks.

**Comportamento dos modelos:**
- A delegação nativa para o mesmo vendor usa o modelo definido no arquivo de agente gerado para esse vendor.
- A delegação de fallback externa usa o `default_model` de cada vendor em `.agents/skills/oma-orchestration/config/cli-config.yaml`.

**Comportamento da delegação:**
- Se o vendor de destino corresponde ao ambiente de execução atual e esse ambiente suporta agentes nativos por função, o OMA usa delegação nativa.
- Caso contrário, o OMA recorre a `oma agent spawn`.

### Reconfigurar uma instalação existente {#setup-workflow}

Não existe um workflow `/setup`. Para modificar um projeto instalado, execute `oma install` novamente ou use `oma update mcp` para escolher os servidores MCP de navegador. Verifique a resolução de modelos por agente com `oma doctor --profile`; as fixações de modelo por agente ficam em `agents:` no `.agents/oma-config.yaml` ([Modelos por agente](../guide/per-agent-models.md)).

---

## Monitoramento e métricas

### stats

Exibe as métricas de produtividade.

```text
oma stats get [--json] [--output <format>]
oma stats reset [--json] [--output <format>]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--json` | Exibe em formato JSON |
| `--output <format>` | Formato de saída (`text` ou `json`) |

**Métricas acompanhadas:**
- Número de sessões
- Skills usadas (com frequência)
- Tarefas concluídas
- Duração total das sessões
- Arquivos modificados, linhas adicionadas, linhas removidas
- Timestamp da última atualização

**Telemetria de custos** (agregada em cada arquivo `session-cost-*.md` sob `.agents/state/memories/`):
- Tokens registrados, com o uso nativo real distinguido das estimativas pelo tamanho do prompt
- Total de spawns
- Spawns reservados e execuções com cobertura parcial de uso nativo
- Estimativa em USD usando uma tabela de tarifas por vendor; essa estimativa é separada das contagens reais de tokens
- Distribuição por vendor (tokens · spawns · USD)

A estimativa em USD não é um valor fiel ao faturamento. Configure `session.quota_cap` em `.agents/oma-config.yaml` para bloquear o próximo spawn quando o uso de tokens registrado ou a contagem de spawns atingir um limite. A ausência de uso nativo mantém uma estimativa explícita, e os processos filhos em execução não são interrompidos. Consulte [Limites de cota da sessão](../guide/configuration-reference.md#session-quota-caps).

As métricas são armazenadas em `.agents/state/metrics.json`; o arquivo legado `.serena/metrics.json` é lido quando existe. Os dados são coletados das estatísticas do git e dos arquivos de memória.

**Exemplos:**
```bash
# View current metrics
oma stats get

# JSON output
oma stats get --json

# Reset all metrics
oma stats reset
```

### recap

Resume o histórico de conversas das ferramentas de IA entre sessões Claude, Codex, Antigravity, Qwen, Cursor e Grok.

```text
oma recap [--window <period>] [--date <date>] [--since <date>] [--until <date>] [--tool <tools>] [--top <n>] [--sort <metric>] [--mermaid] [--graph] [--json] [--output <format>]
```

**Opções:**

| Opção | Descrição | Valor padrão |
|:-----|:-----------|:--------|
| `--window <period>` | Janela de tempo: `1d`, `3d`, `7d`, `2w`, `30d` | `1d` |
| `--date <date>` | Data específica (`YYYY-MM-DD`); tem prioridade sobre `--window` | |
| `--since <date>` | Primeiro dia de um período (`YYYY-MM-DD`); não se combina com `--window` nem `--date` | |
| `--until <date>` | Último dia do período, incluído (`YYYY-MM-DD`); requer `--since` | hoje |
| `--tool <tools>` | Filtro separado por vírgulas: `grok,claude,codex,qwen,cursor,antigravity` | todas |
| `--top <n>` | Exibe os N principais projetos/temas | |
| `--sort <metric>` | Ordena por `count` ou `duration` | `count` |
| `--mermaid` | Exibe um diagrama de Gantt Mermaid | |
| `--graph` | Abre um grafo interativo no navegador | |
| `--json` / `--output <format>` | Saída legível por máquina | `text` |

**Exemplos:**

```bash
oma recap                                     # Today (1d)
oma recap --window 7d                         # Últimos 7 dias
oma recap --date 2026-04-20 --tool grok,claude
oma recap --window 7d --mermaid > week.mmd
oma recap --window 30d --graph                # Interactive browser graph
oma recap --since 2026-04-13 --until 2026-04-19  # One week, both days included
```

### retro

Retrospectiva de engenharia com métricas e tendências.

```text
oma retro [window] [--json] [--output <format>] [--compare]
```

**Argumentos:**

| Argumento | Descrição | Valor padrão |
|:---------|:-----------|:--------|
| `window` | Janela de tempo `<n>h`, `<n>d` ou `<n>w` (por exemplo, `24h`, `7d`, `2w`). Meses não são aceitos; use `30d`. | Últimos 7 dias |

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--json` | Exibe em formato JSON |
| `--output <format>` | Formato de saída (`text` ou `json`) |
| `--compare` | Compara a janela de tempo atual com a janela anterior de mesma duração |

**O que é exibido:**
- Resumo publicável (métricas em uma linha)
- Tabela de resumo (commits, arquivos modificados, linhas adicionadas/removidas, contribuidores)
- Tendências em relação à última retrospectiva (se existir um instantâneo anterior)
- Ranking de contribuidores
- Distribuição horária dos commits (histograma)
- Sessões de trabalho
- Distribuição dos tipos de commit (feat, fix, chore, etc.)
- Áreas sensíveis (arquivos mais modificados)

Em um clone parcial (`git clone --filter=blob:none`), as contagens de linhas são omitidas (`null` no JSON), porque o Git teria de baixar conteúdos antigos de arquivos para calculá-las.

**Exemplos:**
```bash
# Last 7 days (default)
oma retro

# Last 30 days
oma retro 30d

# Last 2 weeks
oma retro 2w

# Compare with previous period
oma retro 7d --compare

# JSON for automation
oma retro 7d --json
```

---

## Home global, sessões e perfis locais

### home migrate

Copia as definições globais pertencentes ao OMA e os metadados de execução para o home unificado:

```bash
oma home migrate --dry-run --json
oma home migrate --json
oma schedule sync
```

`OMA_HOME` seleciona a raiz do armazenamento global; o padrão é `~/.oma`. As definições usam o `.agents/` dessa raiz; os agendamentos usam `schedule/`; o índice de nomes de chaves do vault usa `state/`. O armazenamento de perfis usa `u/`, a menos que `OMA_STATE_HOME` selecione explicitamente outra raiz de perfis.

A migração preserva o conteúdo original, ignora cópias idênticas, mescla os nomes de chaves do vault e informa conflitos de destino ou dados em uso. Os diretórios de skills verificados como pertencentes ao OMA podem ser arquivados em `$OMA_HOME/backup/legacy-global-skills/` antes que seus antigos caminhos de descoberta se tornem links gerenciados para as cópias migradas. As skills do usuário e os links externos permanecem no lugar. A migração não move a autenticação dos vendors, os segredos do Keychain do sistema nem os dados de memória externos. A instalação e a atualização globais executam essa migração automaticamente. O registro dos jobs no sistema operacional é separado: execute `oma schedule sync` após a migração quando houver agendamentos.

### state list

Lista as sessões de workflow OMA do projeto atual. A descoberta global explícita lista as sessões de todos os projetos no perfil local selecionado:

```bash
oma state list
oma state list --all-projects --json
oma state list --all-projects --project /path/to/project
oma state list --all-projects --search migration
```

`--all-projects` é somente leitura. Ele não pode ser combinado com a ativação ou a manutenção de uma sessão. As leituras e gravações normais de sessões continuam limitadas ao escopo do projeto. As sessões legadas de outros repositórios devem primeiro ser migradas para o armazenamento home antes de aparecer na listagem agregada.

### profile

Gerencia perfis de armazenamento locais em `~/.oma/u/<slot>/`. Os slots são inteiros decimais não negativos; eles são distintos dos presets de modelo e das contas de login dos vendors.

```bash
oma profile list --json
oma profile create 1
oma profile show
eval "$(oma profile use 1 --shell zsh)"
oma profile show
oma profile run 1 -- oma state list --all-projects --json
```

`profile use` exibe o código de ativação do shell; ao ser avaliado, ele define `OMA_PROFILE` no shell atual. Executado sozinho, não modifica o shell pai, não altera aplicativos já em execução nem salva um padrão separado apenas para a CLI. Os comandos da CLI e os hooks de vendors iniciados no shell ativado herdam o mesmo perfil. O perfil padrão é `0`; o armazenamento segue `OMA_HOME` (padrão `~/.oma`). Um `OMA_STATE_HOME` explícito substitui apenas o armazenamento de perfis.
`profile run <slot> -- <command> [args...]` seleciona o perfil somente para este comando e seus filhos. O separador mantém as opções filhas, como `--help` e `--json`, associadas ao comando filho.

---

## Gerenciamento de agentes

### agent spawn

Inicia um processo de agente secundário.

```text
oma agent spawn <agent-id> <prompt> <session-id> [--vendor <vendor>] [-w <workspace>] [--isolation <mode>]
```

**Argumentos:**

| Argumento | Obrigatório | Descrição |
|:---------|:---------|:-----------|
| `agent-id` | Sim | Tipo de agente. Um de: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore` |
| `prompt` | Sim | Descrição da tarefa. Pode ser um texto inline ou um caminho de arquivo. |
| `session-id` | Sim | Identificador de sessão, por exemplo `20260324-143000` ou o `sid` da execução de um workflow |

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--vendor <vendor>` | Substituição do vendor da CLI: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi` |
| `-w, --workspace <path>` | Diretório de trabalho do agente. Se omitido ou `.`, a primeira pasta usual do papel que existir, como `apps/web`; se não houver nenhuma, o diretório atual. |
| `--resumed-from <run-id>` | Vincula uma nova tentativa ao ID da execução anterior. |
| `--task-id <id>` | ID da tarefa no plano da sessão. Por padrão, o ID do agente. |
| `--isolation <mode>` | Modo de isolamento por execução. Atualmente suporta `worktree`: cria um novo worktree git em `${tmpdir}/oma-worktrees/{sessionId}/{agentId}` na branch `oma/{sessionId}/{agentId}` e executa o agente nele. O worktree é mantido após o término, com as alterações do agente sem commit; os comandos para revisá-las, fazer commit, fazer merge ou descartá-las são exibidos (sem merge automático). |
| `--read-only` | Para um revisor: o agente não altera nenhum arquivo, e a última mensagem dele é salva como relatório em `.agents/results/`. `claude`, `codex`, `grok` e `qwen` iniciam com as opções de [`agent review`](#agent-review); essa seção também diz o que um agente assim pode fazer e de qual versão ele precisa. `pi` inicia sem as ferramentas de edição e de shell. Qualquer outro vendor precisa de um `read_only_flag` na configuração e é recusado sem ele. |
| `--fallback-vendors <vendors>` | Ativa uma cadeia ordenada, separada por vírgulas, de até três vendors de CLI configurados. A continuação exige uma falha reconhecida de cota, limite de taxa ou falha transitória, além de um novo ponto de controle de transferência segura. |
| `--no-recheck` | Pula a execução de verificações faltantes ou desatualizadas ao finalizar a execução. Sem essa opção, o processo pai as executa com suas permissões fora do sandbox do agente. |

**Resolução do vendor:** a opção `--vendor` tem prioridade, seguida pela substituição `agents:` em `oma-config.yaml` e, depois, pelos valores padrão de agente do `model_preset` ativo.

**Resolução do prompt:** se o argumento do prompt for o caminho de um arquivo existente, seu conteúdo é usado; caso contrário, o argumento é tratado como texto inline. A política de execução, o contrato de resultado e o que só esse vendor precisa são adicionados automaticamente.

**Códigos de saída:**

| Código | Significado |
|:-----|:--------|
| `0` | O registro de execução terminou como `completed`. |
| `3` | O processo do vendor foi concluído com o código 0, mas a execução não terminou como uma execução `completed` verificada (por exemplo, `partial`, `blocked` ou `failed`), e um evento `blocker.raised` com o código `spawn.incomplete-result` é registrado. Também é retornado quando um sucessor de `--fallback-vendors` não consegue iniciar. A execução não deve ser considerada concluída. Os motivos e o caminho do arquivo de resultado são exibidos. |
| `130` | Interrompido (Ctrl+C ou SIGTERM). |
| outro | O próprio processo do vendor falhou; seu código de saída é repassado. |

Consulte [Resultados e retomada de agentes](../guide/agent-results-and-resume.md) para conhecer o registro de execução e o claim que determinam `completed`.

**Exemplos:**
```bash
# Inline prompt, auto-detect workspace
oma agent spawn backend "Implement /api/users CRUD endpoint" 20260324-143000

# Prompt from file, explicit workspace
oma agent spawn frontend ./prompts/dashboard.md 20260324-143000 -w ./apps/web

# Override vendor to Claude
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude -w ./api

# Allow a prepared task handoff to another configured vendor
oma agent spawn backend "Implement auth" 20260324-143000 --vendor claude --fallback-vendors codex,qwen -w ./api

# Mobile agent with auto-detected workspace
oma agent spawn mobile "Add biometric login" 20260324-143000

# Run inside an isolated git worktree (useful for hypothesis spawns or
# when parallel agents would touch shared files)
oma agent spawn backend "Try a Drizzle-based rewrite" 20260324-143000 --isolation worktree
```

**Fallback entre vendors:** os candidatos de fallback devem ter uma entrada de vendor na configuração instalada da CLI. Cada tentativa usa a configuração de modelo do vendor de destino e passa pelas verificações de cota de sessão existentes. O proxy multi-vendor `pi` fica excluído deste recurso inicial de fallback. Nenhuma credencial de vendor adicional nem rota de API paga é criada.

Quando o fallback está ativado, a tarefa recebe a instrução de preparar um registro de handoff seguro, específico da execução, em `.agents/results/`. Um sucessor lê esse registro e verifica o workspace antes de continuar o trabalho restante. Uma cota esgotada sem checkpoint utilizável termina com um registro needs-review. Um cancelamento, uma falha comum de tarefa ou uma execução concluída não dispara uma nova tentativa. `--read-only` não dispensa a exigência de checkpoint.

Os eventos da sessão registram o motivo da transição e os vendors de origem e destino; cada tentativa tem sua própria identidade de execução e o sucessor aponta para o antecessor. Isso se aplica aos subprocessos iniciados por `oma agent spawn`; o comando não troca automaticamente uma conversa interativa existente em um aplicativo de vendor. Omitir `--fallback-vendors` mantém a execução normal com um único vendor.

### agent status

Verifica o estado de um ou mais subagentes.

```text
oma agent status <session-id> [agent-ids...] [--project-root <path>]
```

**Argumentos:**

| Argumento | Obrigatório | Descrição |
|:---------|:---------|:-----------|
| `session-id` | Sim | Identificador de sessão a verificar. |
| `agent-ids` | Não | Lista de IDs de agentes separados por espaços. Se omitida, nenhuma saída é produzida. |

**Opções:**

| Opção | Descrição | Valor padrão |
|:-----|:-----------|:--------|
| `--project-root <path>` | Projeto cujos registros de execução, memórias e arquivos PID são verificados | Diretório atual |

**Valores de estado:**
- `running`, `completed`, `partial`, `blocked`, `failed`: o estado do registro de execução mais recente desse agente na sessão. `running` também aparece enquanto o OMA executa as verificações faltantes ou desatualizadas de um claim ao final de `finish` e `spawn`. Um registro `running` cujo processo executor não existe mais é informado como `failed`. O nome curto e o nome longo de um papel (`backend`, `backend-engineer`) encontram as mesmas execuções.
- `stale`: a execução está registrada como `completed`, mas suas evidências não são mais validadas.
- `legacy-<status>`, `unverified`, `legacy-completed`: lidos de um arquivo `result-<agent>.md` mais antigo ou de um arquivo de estado temporário quando não existe registro de execução.
- `running` / `crashed` a partir de um arquivo PID: o processo está ativo ou foi encerrado.
- `not-found`: nenhum registro de execução, arquivo de resultado, arquivo de estado ou arquivo PID foi encontrado.

**Formato de saída:** uma linha por agente: `{agent-id}:{status}`.

**Exemplos:**
```bash
# Check specific agents
oma agent status 20260324-143000 backend frontend

# Output:
# backend:running
# frontend:completed

# Check another project
oma agent status 20260324-143000 qa --project-root /path/to/project
```

### agent review

Executa uma revisão de código com uma CLI de IA externa (codex, claude, qwen ou grok).

```text
oma agent review [--vendor <vendor>] [-p <prompt>] [-w <path>] [--no-uncommitted]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--vendor <vendor>` | Vendor de CLI a usar: `codex`, `claude`, `qwen` ou `grok`. Por padrão, `codex` quando o vendor resolvido não é compatível. |
| `-p, --prompt <prompt>` | Prompt de revisão personalizado. Sem esta opção, um prompt de revisão padrão é usado. |
| `-w, --workspace <path>` | Caminho a revisar. Por padrão, o diretório de trabalho atual. |
| `--no-uncommitted` | Revisa somente as alterações commitadas: os commits que a branch padrão não tem ou, se não houver nenhum, o último commit. |

**O que o comando faz:**
- Executa em uma nova sessão ou na indicada com `--session-id`.
- Para `codex`, usa o subcomando nativo `codex review`.
- Para `claude`, `qwen` e `grok`, monta uma chamada baseada em um prompt e inicia a CLI com o prompt de revisão.
- Por padrão, examina as alterações não commitadas no diretório de trabalho, inclusive os arquivos que o Git ainda não rastreia.
- Com `--no-uncommitted`, revisa os commits feitos desde que a branch se separou da branch padrão (`origin/HEAD` ou, na falta dela, `main` ou `master`). Se não houver nenhum, por exemplo na branch padrão após um push, revisa o último commit. As alterações não commitadas ficam de fora.

**O que um revisor pode fazer:**

Uma revisão não altera nenhum arquivo. Cada CLI inicia no modo mais restrito em que ainda lê todo o repositório e executa `git diff`, `git show`, `git log` e `git status` sem pedir confirmação. O `auto_approve_flag` do vendor nunca é usado. Uma versão mais antiga que a da tabela é recusada com um erro.

| Vendor | A partir da versão | O que impede a escrita |
|:-----|:-----|:-----------|
| `codex` | 0.163.0 | O sandbox somente leitura, sejam quais forem as configurações do Codex. Apps e plugins ficam desativados. |
| `claude` | 2.1.323 | Não há ferramentas de edição. Os comandos rodam no sandbox do Claude Code, em que o repositório é somente leitura e a rede fica bloqueada. |
| `qwen` | 0.21.5 | O modo de planejamento sem ferramentas de edição, em que só rodam comandos de leitura. |
| `grok` | 1.0.114 | O sandbox somente leitura. Não há ferramentas de edição. É a versão do npm, que o Grok do instalador mostra como `public`. |

- O revisor só pode usar as ferramentas MCP de leitura do `oma-code`. Com `gortex` ou `serena`, ele pesquisa com `rg`, `grep` e `find`.
- No Linux, o sandbox do `claude` precisa de `bubblewrap` e `socat`, e o do `grok` precisa de `bubblewrap`. Sem `bubblewrap`, o Grok não inicia. O Claude Code avisa que o sandbox está desligado e então executa apenas comandos de leitura e os que as configurações do usuário permitem.
- No Windows, `claude` e `grok` não têm esse sandbox: um comando que as configurações do usuário permitem ainda pode alterar arquivos. O OMA avisa isso ao iniciar a revisão.
- Restam duas brechas. O Claude Code executa um comando fora do sandbox quando as configurações do usuário o citam em `sandbox.excludedCommands` e uma regra o permite. No Linux, um comando do Grok ainda pode alterar as permissões de um arquivo.
- O Grok encerra a revisão no primeiro comando que exige uma pergunta, por exemplo um que grava em um arquivo com `>`. O OMA informa então que a revisão não está completa e termina com o código de saída 1.

**Exemplos:**
```bash
# Review uncommitted changes with default vendor
oma agent review

# Review with codex (uses native codex review command)
oma agent review --vendor codex

# Review with claude using a custom prompt
oma agent review --vendor claude -p "Focus on security vulnerabilities and input validation"

# Review a specific path
oma agent review -w ./apps/api

# Review only committed changes (skip working tree)
oma agent review --no-uncommitted

# Review committed changes in a specific workspace with qwen
oma agent review --vendor qwen -w ./apps/web --no-uncommitted
```

### goal set {#goal-set}

Associa um contrato de objetivo a um workflow persistente ativo (oma-mode, ultrawork, work). O contrato é aplicado mecanicamente pelo hook Stop do modo persistente: o encerramento deixa de depender apenas do julgamento do modelo.

```text
oma goal set [--workflow <name>] [--session-id <id>] [--gate <keyword>] [--budget-minutes <n>] [--end <status> --reason <text>] [--description <text>]
```

Informe pelo menos uma das opções `--gate`, `--budget-minutes`, `--end` ou `--description`; caso contrário, o comando falha com `Nothing to set`. Consulte [Workflow persistente](../getting-started/glossary.md#persistent-workflow) e [Portão de parada](../getting-started/glossary.md#stop-gate) no glossário.

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--gate <keyword>` | Portão de parada determinístico: `typecheck`, `test` ou `lint`. Corresponde ao script de mesmo nome em package.json, executado como um array argv, sem shell. Enquanto estiver definido, o hook Stop só permite o fim do workflow **quando esse script passa**; em caso de falha, ele bloqueia com o final da saída para que o agente saiba o que corrigir. Comandos livres são rejeitados — o valor do gate fica em um arquivo de estado gravável pelo agente, então executar strings arbitrárias a partir dele contornaria a camada de permissão. |
| `--budget-minutes <n>` | Orçamento de tempo real (wall-clock), medido a partir da ativação do workflow. Quando excedido, o hook Stop desativa o workflow e permite uma parada parcial honesta (veredito de máquina, registrado como `gate.failed` com `gate: "budget"` na trilha de eventos da sessão). |
| `--end <status>`, `--reason <text>` | Encerra uma execução incompleta como `partial` ou `failed` e diz o que a encerrou. A próxima parada encerra o workflow sem executar o gate, também dentro do Orca, e o registra como falho com o motivo. Uma execução concluída é comprovada com `--gate`. |
| `--description <text>` | Descrição humana do objetivo. Apenas informativa. |
| `--workflow <name>` | Workflow de destino quando vários workflows persistentes estão ativos. |
| `--session-id <id>` | A execução à qual se aplica: o ID de sessão dela ou o sufixo do ID da sessão do vendor no arquivo de estado. Necessário com `--end` e quando vários workflows persistentes estão ativos. |

**Notas de comportamento:**
- Gate aprovado → o workflow é desativado, `gate.passed` é emitido e a parada é permitida.
- Cada execução do gate tem um orçamento de 25 segundos (`OMA_GATE_TIMEOUT_MS` só pode reduzi-lo). Falha do gate e estouro do prazo contam, ambos, para o limite de reforços (5); assim, um gate que falha continuamente não pode bloquear paradas indefinidamente. Prefira `--gate test` somente quando o script `test` terminar com folga dentro desse orçamento.
- Enquanto a sessão espera seus subagentes ou comandos em segundo plano, e sempre [dentro do Orca](../core-concepts/parallel-execution.md#inside-orca), a parada é permitida e o gate não é executado. `--budget-minutes` continua contando.
- Antes que um gate aprovado ou `--end` encerre o workflow, o hook Stop pergunta uma vez pelas decisões obrigatórias que a execução não registrou. [`state verify`](#state) mostra a mesma lista.
- Sem contrato de objetivo, o modo persistente se comporta exatamente como antes (apenas os prompts de reforço se aplicam): o contrato é totalmente opcional.

**Exemplos:**
```bash
# Near the end of /ultrawork: the session may end only when typecheck passes
oma goal set --gate typecheck

# Bound an autonomous run: stop honestly after 2 hours even if incomplete
oma goal set --workflow ultrawork --budget-minutes 120

# A limit ended the run before it was complete
oma goal set --session-id 20261225-101500 --end partial --reason "no review round is left"
```

### goal cycle {#goal-cycle}

Informa se uma revisão pode acontecer mais uma vez. Uma mudança tem duas rodadas de revisão, e uma correção precisa da segunda. A resposta vem dos recibos de execução dessa revisão: ninguém precisa contar, e perguntar não muda nada. `/work`, `/ultrawork` e `/review` perguntam antes de mandar corrigir um achado.

```text
oma goal cycle --session-id <id> --task-id <id> [--max <n>]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--session-id <id>` | Sessão em que a revisão é executada; em `/ultrawork` e `/review`, é `{sessionId}-reviews`. Obrigatório. |
| `--task-id <id>` | ID da tarefa da revisão. Obrigatório. |
| `--max <n>` | Rodadas de revisão que a mudança pode ter. Padrão: `2`. |

**Notas de comportamento:**
- Cada execução concluída da revisão é uma rodada. Uma execução interrompida não é, mas depois de 3 tentativas (ou `max_attempts` do plano) também não resta nenhuma rodada.
- Uma nova sessão que continua o plano (`lineage_id`) não reinicia a contagem.

**Códigos de saída:** `0` se outra rodada pode começar; `3` se não resta nenhuma; `1` se não há resposta, por exemplo porque o plano não tem essa tarefa.

**Exemplo:**
```bash
oma goal cycle --session-id 20261225-101500-reviews --task-id verify
# Review round 2/2 may start: 1 finished, 1 of 3 attempts used.
```

### run worktrees {#run-worktrees}

Dá a cada tarefa de um plano sua própria pasta e sua própria branch, para que os agentes possam trabalhar ao mesmo tempo sem tocar nos arquivos uns dos outros. Toda tarefa que pode começar agora recebe uma. Execute o comando de novo depois de cada `oma run merge`.

```text
oma run worktrees --session-id <id> [--task-id <ids...>]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--session-id <id>` | Sessão do plano `.agents/results/plan-{sessionId}.json`. Obrigatório. |
| `--task-id <ids...>` | Somente estas tarefas, mesmo que o trabalho delas já esteja mesclado e precise de uma correção. |

**Notas de comportamento:**
- A pasta fica ao lado do repositório, `{repository}-{sessionId}-{taskId}`, na branch `oma/{sessionId}/{taskId}`, e parte do último commit da sua branch. Ela não contém as mudanças sem commit; o comando as cita.
- Ela contém o plano e o que o Git ignora em `docs/plans/` e `.agents/results/api-contracts/`, mas não pacotes instalados nem um arquivo `.env`.
- Os papéis `qa`, `design`, `judge` e `explore` não alteram arquivos e não recebem pasta. Uma tarefa que falhou mantém sua pasta para a próxima tentativa.

### run merge {#run-merge}

Faz commit do que as tarefas concluídas deixaram em suas pastas, mescla-as na sua branch atual na ordem das dependências e executa as verificações do plano no resultado.

```text
oma run merge --session-id <id> [--yes]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--session-id <id>` | Sessão do plano. Obrigatório. |
| `-y, --yes` | Grava os commits sem perguntar. Um agente só pode usar esta opção quando você concordou. Sem ela, o comando mostra o que faria e pergunta; onde não há terminal, não muda nada e termina com `1`. |

**Notas de comportamento:**
- Também mescla worktrees criadas por `oma agent spawn --isolation worktree`, Claude Code ou Orca: a execução de uma tarefa informa onde ela trabalhou.
- O título da tarefa vira a mensagem do commit. Os commits têm sua identidade do Git, passam pelos hooks do Git do projeto e por `scm.merge_invariants`, e só recebem uma linha de coautor quando `scm.co_author` a pede. Nenhum push é feito.
- O comando para antes do primeiro commit e cita os arquivos quando suas próprias mudanças não têm commit, quando um arquivo novo existe nos dois lados ou quando uma tarefa deixou um provável segredo ou um arquivo fora do seu `scope`.
- Um conflito fica aberto na sua pasta. Resolva-o, faça commit e execute o comando de novo: ele continua com as tarefas que restam. Ou desfaça o merge com `git merge --abort`.
- Relatórios, planos e contratos escritos pelos agentes são copiados para o projeto. Depois do merge, uma pasta de `oma run worktrees` é removida, a menos que um arquivo ignorado só exista ali.

**Códigos de saída:** `0` se todo o trabalho concluído está mesclado e todas as verificações passam; `1` se algo está em aberto, como uma tarefa não concluída, um conflito ou uma verificação que falhou.

**Exemplo:**
```bash
oma run worktrees --session-id 20261225-101500
# task-1  backend   created  /projects/shop-20261225-101500-task-1  on oma/20261225-101500/task-1
# task-2  frontend  waits for task-1
oma agent spawn backend "Build the login API" 20261225-101500 --task-id task-1 -w ../shop-20261225-101500-task-1
oma run merge --session-id 20261225-101500
```

---

## Agentes agendados {#scheduled-agents}

### Ciclo de vida de um agendamento {#schedule-lifecycle}

Um job agendado passa pelos comandos abaixo. É o agendador do sistema operacional, e não um processo `oma` em execução, que dispara cada execução.

```mermaid
flowchart TD
  create["oma schedule create"] --> dry{"--dry-run?"}
  dry -->|yes| preview["Print the resolved cron; write nothing"]
  dry -->|no| rounded{"--every rounded without --accept-rounded?"}
  rounded -->|yes| refuse["Fail and ask for --accept-rounded"]
  rounded -->|no| envfile["Write the optional --env file"]
  envfile --> osjob["Register OS job dev.oma.sch_ID"]
  osjob --> manifest["Write the manifest entry"]
  manifest --> fire["OS scheduler runs: oma schedule run ID"]
  fire --> expired{"Recurring job past --expires-after?"}
  expired -->|yes| remove["Remove the job"]
  expired -->|no| spawn["oma agent spawn, 1-hour timeout"]
  spawn --> runlog["Write run log and update lastFiredAt"]
  runlog --> once{"--once job that exited 0?"}
  once -->|yes| remove
  once -->|no| fire
```

| Etapa | Acionada por | O que acontece | Registrado em |
|:------|:-------------|:-------------|:------------|
| Pré-visualização | `schedule create ... --dry-run` | Resolve a expressão cron e exibe a eventual nota de arredondamento de `--every` | somente stdout |
| Registro | `schedule create` | Grava o arquivo `--env` quando solicitado, registra o job no sistema operacional e depois grava a entrada do manifesto | agendador do sistema; `~/.oma/schedule/schedules.json`; `~/.oma/schedule/env/<id>` |
| Disparo | Agendador do sistema | Executa `oma schedule run <id>`; um job recorrente que ultrapassou a idade de `--expires-after` é removido em vez de executado | — |
| Execução | `schedule run` | Executa `oma agent spawn` para o job com um tempo limite de 1 hora | `~/.oma/schedule/runs/<id>/` |
| Registro do resultado | `schedule run` | Atualiza `lastFiredAt`; remove um job `--once` somente após uma execução que sai com código 0 | manifesto |
| Inspeção e reparo | `schedule list`, `schedule sync` | Compara o manifesto com o agendador do sistema e corrige o drift | — |
| Remoção | `schedule delete <id>` | Remove o job do manifesto e do agendador do sistema | — |

`~/.oma` é o `OMA_HOME` padrão. Para sintomas como um job que nunca dispara, consulte [Solução de problemas](../guide/troubleshooting.md).

### schedule create

Registra um job de agente agendado. Exatamente uma das opções `--cron` e `--every` é obrigatória.

```text
oma schedule create <agent-id> <prompt> (--cron <expr> | --every <phrase>) [--vendor <vendor>] [-w <path>] [--once] [--expires-after <duration>] [--env <KEY1,KEY2>] [--dry-run] [--accept-rounded]
```

**Argumentos:**

| Argumento | Obrigatório | Descrição |
|:---------|:---------|:-----------|
| `agent-id` | Sim | ID do agente repassado a `oma agent spawn` no momento do disparo, por exemplo `backend`, `frontend`, `qa` ou um alias de arquivo de agente como `qa-reviewer`. Ele só é validado quando o job dispara. |
| `prompt` | Sim | Descrição da tarefa passada ao agente no momento do disparo |

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--cron "<expr>"` | Expressão cron de 5 campos (por exemplo, `"0 9 * * *"`). Mutuamente exclusiva com `--every`. |
| `--every "<phrase>"` | Intervalo em linguagem natural: `5m`, `2h`, `1d`, `every 20m`, `every 5 minutes`. Um valor que não corresponde a um passo cron exato (por exemplo, `7m`) é arredondado, e o job **não** é registrado a menos que você adicione `--accept-rounded`. Mutuamente exclusiva com `--cron`. |
| `--vendor <vendor>` | Substituição do vendor da CLI repassada a `oma agent spawn`: `antigravity`, `claude`, `codex`, `cursor`, `opencode`, `qwen`, `grok`, `pi`. Detecção automática por padrão. |
| `-w, --workspace <path>` | Diretório de trabalho do agente. Por padrão, o diretório atual no momento do registro. |
| `--once` | Modo de execução única: dispara uma vez e depois se remove após uma execução bem-sucedida. |
| `--expires-after <duration>` | Remove um job recorrente no primeiro disparo após atingir essa idade. Informe dias inteiros com a unidade `d`, por exemplo `30d`; `0` significa nunca. Um número sem unidade, como `30`, e valores como `12h` ou `2w` são rejeitados. |
| `--env <KEY1,KEY2>` | Captura as variáveis de ambiente indicadas em `~/.oma/schedule/env/<id>` (0600) para injeção no momento da execução. Somente as chaves listadas são capturadas, nunca o ambiente inteiro. |
| `--dry-run` | Exibe o cron resolvido e a eventual nota de arredondamento sem criar um job no sistema operacional, uma entrada no manifesto ou um arquivo env. |
| `--accept-rounded` | Registra um intervalo que `--every` arredondou, depois de examinar a pré-visualização. |

**O que o comando faz:**
1. Analisa e valida a expressão cron (ou converte a frase `--every` em cron). Com `--dry-run`, o comando para aqui.
2. Com `--env`, grava as variáveis listadas em `~/.oma/schedule/env/<id>`.
3. Registra o job no agendador do sistema: launchd no macOS; no Linux, um timer systemd `--user` ou o crontab do usuário quando o systemd não está disponível; o Agendador de Tarefas (`schtasks`) no Windows; o crontab nos demais sistemas POSIX. O job do sistema chama `oma schedule run <id>` no intervalo configurado.
4. Grava o job em `~/.oma/schedule/schedules.json` (manifesto global, permissões 0600).

**Exemplos:**
```bash
# Exact cron: weekdays at 9 AM
oma schedule create qa-reviewer "Run QA review on latest changes" --cron "0 9 * * 1-5"

# Natural language: every 2 hours
oma schedule create backend "Check for slow queries" --every "2h"

# One-shot, pinned vendor and workspace
oma schedule create pm "Generate sprint plan" --cron "0 9 * * 1" --once --vendor claude -w /path/to/project

# Capture specific env vars for the job
oma schedule create backend "Sync external data" --cron "0 * * * *" --env SYNC_API_KEY,SYNC_TARGET_URL

# Expire a recurring job after 30 days
oma schedule create backend "Check for slow queries" --every "2h" --expires-after 30d

# Preview a rounded interval, then register it
oma schedule create backend "Check logs" --every 7m --dry-run
oma schedule create backend "Check logs" --every 7m --accept-rounded
```

A pré-visualização de `--every 7m` exibe:

```text
Preview: requested interval resolves to */6 * * * *
Note: Requested every 7m -- 7 is not a divisor of 60; rounded to every 6m (*/6 * * * *).
Preview only: no OS job, manifest entry, or env file was written.
```

Consulte o [guia de agentes agendados](../guide/scheduled-agents.md) para o passo a passo completo.

### schedule list

Lista todos os jobs agendados de todos os projetos, agrupados por projeto, com o estado de drift do sistema operacional.

```text
oma schedule list [--json] [--output <format>]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--json` | Exibe em formato JSON |
| `--output <format>` | Formato de saída (`text` ou `json`) |

**Estados de drift:**

| Estado | Significado | Reparo |
|:------|:--------|:-------|
| `synced` | A entrada do manifesto e o job do sistema estão consistentes | — |
| `stale` | O registro no sistema invoca um comando que a CLI atual não aceita mais | `oma schedule sync` (o `oma update` também faz isso) |
| `missing-in-os` | Uma entrada do manifesto não tem job no sistema | `oma schedule sync` |
| `orphan-in-os` | O sistema tem um job ausente do manifesto | `oma schedule sync --prune` |

**Exemplos:**
```bash
oma schedule list
oma schedule list --json | jq '.jobs[] | select(.drift != "synced")'
```

### schedule delete

Remove um job agendado do manifesto e do agendador do sistema.

```text
oma schedule delete <id>
```

**Argumentos:**

| Argumento | Obrigatório | Descrição |
|:---------|:---------|:-----------|
| `id` | Sim | Identificador do job fornecido por `schedule list` (formato: `sch_` seguido de 12 caracteres entre `a-z` e `2-7`) |

**Exemplo:**
```bash
oma schedule delete sch_k7d2mq4xa3pz
```

### schedule run

Executa um job agendado pelo identificador. Este é o ponto de entrada chamado pelo agendador do sistema no momento do disparo. Este comando normalmente não é executado manualmente, mas permite depurar uma tarefa.

```text
oma schedule run <id>
```

**O que o comando faz:**
1. Procura `<id>` no manifesto (sai com código diferente de zero se não for encontrado).
2. Remove um job recorrente cuja idade de `--expires-after` foi ultrapassada, em vez de executá-lo.
3. Carrega as variáveis de ambiente capturadas a partir de `~/.oma/schedule/env/<id>` e as injeta.
4. Chama `oma agent spawn <agentId> <prompt> schedule-<id>-<epoch-ms> [--vendor <vendor>] --workspace <workspace>` com um tempo limite de 1 hora. `--vendor` só é repassado quando o job tem um.
5. Grava o resultado em `~/.oma/schedule/runs/<id>/<timestamp>.md`.
6. Atualiza `lastFiredAt` no manifesto. Um job `--once` só é removido após uma execução que sai com código 0; uma execução única com falha dispara novamente no próximo horário correspondente.
7. Falha de forma explícita quando a autenticação expira: sai com código diferente de zero e exibe `re-auth required: <vendor>` no stderr. As demais falhas também saem com código diferente de zero. Nunca tem sucesso silenciosamente.

**Exemplo:**
```bash
# Invoke manually to debug a job
oma schedule run sch_k7d2mq4xa3pz
```

### schedule sync

Ressincroniza o manifesto com o agendador do sistema. Repara drifts após uma migração do sistema ou redefinição do agendador.

```text
oma schedule sync [--prune]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--prune` | Remove também os jobs do sistema ausentes do manifesto (orphan-in-os). Sem `--prune`, os jobs órfãos são informados, mas não são removidos. |

**Exemplos:**
```bash
# Repair missing-in-os jobs
oma schedule sync

# Repair missing-in-os AND remove orphans
oma schedule sync --prune
```

---

## Gerenciamento de memória

### memory init

Inicializa o esquema do armazenamento de memória de coordenação.

```text
oma memory init [--json] [--output <format>] [--force]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--json` | Exibe em formato JSON |
| `--output <format>` | Formato de saída (`text` ou `json`) |
| `--force` | Substitui os arquivos de esquema vazios ou existentes |

**O que o comando faz:** cria a estrutura de diretórios `.agents/state/memories/` e os arquivos de esquema iniciais usados pelos agentes e workflows para ler e gravar o estado de coordenação.

**Exemplos:**
```bash
# Initialize memory
oma memory init

# Force overwrite existing schema
oma memory init --force
```

---

## Integração e utilitários

### auth status

Verifica o estado de autenticação de todas as CLIs compatíveis.

```text
oma auth status [--json] [--output <format>]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--json` | Exibe em formato JSON |
| `--output <format>` | Formato de saída (`text` ou `json`) |

**Verificações:** GitHub CLI (`gh`), Claude CLI, Codex CLI, Command Code, Cursor CLI, Qwen CLI, Antigravity CLI (`agy`), Grok, Kimi Code CLI, Kiro CLI, pi e OpenCode CLI. `--json` exibe um booleano por chave, por exemplo `{ "github": true, "claude": true, "codex": false, ... }`.

**Exemplos:**
```bash
oma auth status
oma auth status --json
```

### stack detect

Lista, a partir dos manifestos, as partes backend, frontend e mobile de um projeto. Ele apenas lê: os arquivos que o Git rastreia ou não ignora, sem as pastas de dependências e de build. O `/stack-set` começa por ele.

```text
oma stack detect [dir] [--json] [--output <format>]
```

Sem `dir`, lê a raiz do projeto. Cada parte tem `path`, `language`, `framework`, `skill` (cujo `stack/` a descreve), `from` (os arquivos que deram a resposta) e `details` (versões e bibliotecas). Uma pasta sem uma resposta clara aparece em `unsure` com o motivo, por exemplo quando `package.json` e `pyproject.toml` estão lado a lado.

**Exemplo:**
```bash
oma stack detect --json
```

### verify

Verifica a saída de um subagente conforme os critérios esperados.

```text
oma verify agent <agent-type> [-w <workspace>] [--session-id <id>] [--task-id <id>] [--run-id <id>] [--json] [--output <format>]
oma verify judge --session-id <id> [--iteration <n>] [--no-emit] [--json] [--output <format>]
oma verify reviews --session-id <id> [--no-emit] [--json] [--output <format>]
```

**Argumentos de `verify agent`:**

| Argumento | Obrigatório | Descrição |
|:---------|:---------|:-----------|
| `agent-type` | Sim | Um papel: `architecture`, `design`, `qa`, `judge`, `pm`, `engineer`, `backend`, `frontend`, `mobile`, `db`, `debug`, `refactor`, `docs`, `tf-infra`, `explore`, ou o nome completo do agente (`db-engineer`) |

**Opções:**

| Opção | Descrição | Valor padrão |
|:-----|:-----------|:--------|
| `-w, --workspace <path>` | Espaço de trabalho a verificar | Diretório atual |
| `--session-id <id>` | Seleciona o plano e os relatórios da sessão | |
| `--task-id <id>` | Seleciona o escopo e o relatório de uma tarefa; exige um ID de sessão ou de execução | |
| `--run-id <id>` | Seleciona o relatório exato da execução; deduz a sessão/tarefa a partir do recibo local | |
| `--json` | Exibe em formato JSON | |
| `--output <format>` | Formato de saída (`text` ou `json`) | |

**O que o comando faz:** executa as verificações configuradas para o tipo de agente indicado, incluindo testes, inspeções estáticas e conformidade com o escopo. As verificações de código do workspace continuam inspecionando o workspace quando uma tarefa ou execução é selecionada.

Quando vários planos de sessão ou recibos de execução correspondem, a verificação falha e pede uma identidade explícita em vez de escolher um arquivo pelo nome. Uma nova execução sem relatório não pode reutilizar o relatório de uma execução anterior. `--run-id` verifica o agente e o workspace do recibo antes de usar a sessão/tarefa dele. Sem um recibo local, informe os três IDs. Os relatórios TDD legados sem escopo só são aceitos com o plano legado `.agents/plan.json`.

`verify judge` é o gate do juiz do `/oma-mode`. Lê apenas artefatos e termina com `0` quando `.agents/results/result-judge-{sessionId}-iter{N}.md` está vinculado, por hash de conteúdo, a um recibo de execução `judge` (ou `qa-reviewer`) concluído na sessão `{sessionId}-judge` cuja impressão digital do workspace ainda coincide, ou quando o arquivo de sessão registra `judge-inline-fallback at iteration {N}`. Verifica a última iteração salvo se `--iteration` indicar uma, e termina com `1` com o motivo e uma correção caso contrário — inclusive para qualquer iteração depois da quinta, o limite do `/oma-mode` — adicionando um evento `gate.failed` à sessão ativa salvo se `--no-emit` estiver definido. Cada linha `warning:` não bloqueia: uma informa sobre um juiz inline, outra sobre um juiz que compartilha fornecedor e modelo com o implementador.

`verify reviews` é a barreira de revisões do `/ultrawork`. Ele lê `.agents/results/reviews-{sessionId}.json`, o registro das revisões necessárias, e os recibos de execução. Só termina com `0` quando cada revisão necessária (`plan`, `verify`, `refine`, `flow`, `release`) tem uma execução `qa-reviewer` concluída com esse id de tarefa na sessão `{sessionId}-reviews`. `verify` é sempre necessária, cada revisão precisa de sua entrada com um motivo, e vale a execução mais recente de cada revisão. Um recibo não nomeia o agente, portanto um agente que inicia e conclui várias execuções por conta própria não é detectado. Em caso de falha, um evento `gate.failed` é adicionado à sessão ativa, a menos que `--no-emit` seja usado.

O caminho registrado é `verify agent`; a antiga forma no nível raiz, `oma verify <agent-type>`, é rejeitada com `Unexpected argument`.

**Verificações comuns (todos os tipos de agente):**
- **Verificação de escopo**: lê os escopos de tarefa em `.agents/results/plan-{sessionId}.json` na raiz do projeto, também quando `--workspace` é uma subpasta ou um worktree próprio. Falha em um arquivo mostrado pelo `git diff`, ou um novo não rastreado, fora do escopo do agente. Não contam os arquivos de outra tarefa do plano, arquivos novos anteriores ao plano nem os arquivos do próprio OMA.
- **Evidências de TDD**: exige que o relatório selecionado de cada tarefa aplicável contenha o ID exato da tarefa e suas próprias entradas `red:` e `green:` não vazias. Relatórios de outra sessão ou de outra tentativa não podem substituir o relatório selecionado.
- **Segredos fixos no código**: examina os arquivos `.py`, `.ts`, `.tsx`, `.js`, `.dart` em busca de padrões como `password = "..."` e `api_key = "..."` (arquivos de teste e de exemplo são excluídos). Só são lidos os arquivos que o Git rastreia ou não ignora.
- **Test Smells**: analisa os arquivos de teste que a árvore de trabalho altera em relação a `HEAD` (mais os não rastreados) e falha em testes que passam independentemente do código. Nada é executado. JS/TS (`*.test.*`, `*.spec.*`, `__tests__/`) são analisados com `oxc-parser`: sem asserção (`JS001`), teste focado (`JS002`), teste ignorado (`JS003`), título duplicado (`JS004`), hook duplicado (`JS005`), promise flutuante (`JS006`), asserção tautológica (`JS007`). Python (`test_*.py`, `*_test.py`) é analisado com o `ast` da biblioteca padrão via `uv run --no-project python`, com fallback para `python3`: sem asserção (`TS001`), asserções apenas sob `if`/`for`/`while`/`except` (`TS002`), exceção engolida (`TS003`), skip incondicional ou `xfail` não estrito (`TS004`), tautologia (`TS005`). Um teste que só verifica ausência de falha indica isso no título ou em um comentário (`smoke`, `does not throw`); qualquer outro caso deliberado recebe `test-smell: ignore[CODE] <reason>` em um comentário na linha relatada ou na linha acima. Ignorado quando nenhum arquivo de teste mudou; avisa quando um arquivo de teste alterado não pôde ser analisado. `--json` lista cada achado em `details`.
- **Comentários TODO/FIXME**: conta os comentários `TODO`, `FIXME`, `HACK` e `XXX` (avisa se algum for encontrado).

**Verificações específicas de cada agente:**

<!-- Stack manifests in this table are optional outputs of /stack-set, not shipped files. -->
<!-- oma-docs:ignore-start -->
| Tipo de agente | Verificações adicionais |
|:-----------|:-----------------|
| `backend` | Validação de sintaxe, busca por possíveis injeções de SQL (em Python com a regra `S608` do ruff via `uvx`; nos demais casos, com padrões de texto) e testes, tudo a partir dos comandos `verify` em `.agents/skills/oma-backend/stack/stack.yaml` (gerado por `/stack-set`). Ignorados quando esse arquivo não existe |
| `frontend` | Validação de sintaxe e testes a partir dos comandos `verify` em `.agents/skills/oma-frontend/stack/stack.yaml` (ou em `.agents/skills/angular-developer/stack/stack.yaml` se essa skill estiver instalada); sem esse arquivo, compilação TypeScript (`tsc --noEmit`) e testes de frontend (`vitest`). Sempre: detecção de estilos inline (`style={{`, apenas aviso), uso do tipo `any` (falha acima de 3) |
| `mobile` | Validação de sintaxe e testes a partir dos comandos `verify` em `.agents/skills/oma-mobile/stack/stack.yaml`; sem esse arquivo, análise Flutter/Dart (`flutter analyze` ou `dart analyze`) e testes Flutter (`flutter test`) |
| `engineer` | As checagens de `backend`, `frontend` e `mobile` de cada domínio que a mudança toca: os domínios cujas skills a tarefa do plano nomeia (`oma-backend`, `oma-frontend`, `oma-mobile`) ou, sem plano ou sem esse nome, as partes do `oma stack detect` que contêm arquivos alterados. Cada checagem informa o seu domínio, e um domínio sem arquivo alterado fica de fora |
| `qa` | Falha quando a sessão não tem relatório de QA (`.agents/results/result-qa-*.md`) ou ele não declara um veredito (`PASS`, `WARNING`, `FAIL`, `NOT_ASSESSED`) |
| `debug` | Executa os testes de Python ou de frontend conforme o tipo de projeto detectado |
| `pm` | Verifica se `.agents/results/plan-{sessionId}.json` existe e contém um JSON válido |
| `refactor` | Avisa quando um arquivo de teste que já existia foi alterado ou removido |
| `db` | Falha quando uma migração nova de Alembic, Prisma Migrate, SQLx ou sea-orm-migration não tem caminho de volta nem um comentário `irreversible: <reason>` |
| `docs` | Falha quando há referências quebradas nos documentos que esta tarefa alterou, como o `oma docs verify` as encontra |
| `tf-infra` | `terraform fmt -check` nos arquivos alterados e `terraform validate` nos módulos deles; ignorado quando falta o terraform ou o `terraform init` |
| `architecture` | Avisa sobre arquivos alterados fora de `docs/decisions/` e `.agents/results/` |
| outros papéis | Apenas as checagens comuns |
<!-- oma-docs:ignore-end -->

`stack.yaml` é lido do workspace ou, se não houver, da raiz do projeto. Seus comandos são executados na pasta que contém esse `.agents/`, ou em `verify.cwd` abaixo dela, por exemplo uma parte de um monorepo.

As checagens de `engineer`, `refactor`, `db`, `docs`, `tf-infra` e `architecture` olham o que esse papel alterou desde que o plano foi escrito, commits incluídos, ou, sem plano, o que não foi commitado. Arquivos no escopo de outra tarefa ficam com essa tarefa.

**Formato de saída:**
Cada verificação informa `PASS`, `FAIL`, `WARN` ou `SKIP` com uma mensagem detalhada. O resultado global é `ok: true` somente se nenhuma verificação falhar.

**Exemplos:**
```bash
# Verify backend output in default workspace
oma verify agent backend

# Verify frontend in specific workspace
oma verify agent frontend -w ./apps/web

# JSON output for CI
oma verify agent backend --json

# Verify one run's scope and evidence
oma verify agent backend --run-id run-123 --json

# Check that the /oma-mode judge ran as an independent run
oma verify judge --session-id 20260101-120000

# Check that each due /ultrawork review ran as a run of its own
oma verify reviews --session-id 20260101-120000
```

### hook run {#hook}

Despacha um evento de hook do vendor pelo ponto de entrada único de hooks do oma. Esta é a ABI canônica chamada pelo wrapper `oma-hook.sh` gerado para cada vendor. O comando também pode ser usado diretamente para depurar ou testar cadeias de handlers isoladamente.

```text
oma hook run --vendor <v> --event <nativeEvent> [--matcher <tool>]
```

**Opções:**

| Opção | Obrigatório | Descrição |
|:-----|:---------|:-----------|
| `--vendor <v>` | Sim | Identidade do vendor. Um de: `antigravity`, `claude`, `codex`, `commandcode`, `cursor`, `grok`, `kimi`, `kiro` ou `qwen`. |
| `--event <e>` | Sim | Nome do evento de hook nativo registrado nas configurações do vendor (por exemplo, `UserPromptSubmit`, `PreToolUse`, `Stop`) |
| `--matcher <m>` | Não | Nome de ferramenta ou matcher opcional repassado pelo registro do hook (por exemplo, `Bash`) |
| `--raw` | Não | Imprime o resultado dos handlers como JSON. É usado pelas bridges em processo; `--vendor` também aceita `pi`, `opencode` e `kilo` nesse caso |

**Contrato de stdin / stdout:**
- **stdin**: payload JSON nativo do vendor (o mesmo objeto que o vendor repassa aos processos de hook).
- **stdout**: JSON no dialeto do vendor (ou texto simples para os prompts do kiro) quando um handler dispara; vazio quando nenhum handler produz saída.
- **código de saída**: sempre `0` (fail-open — os erros são gravados no stderr e o agente nunca é bloqueado).

**Fluxo de dados em tempo de execução:**

```mermaid
flowchart TD
  fire["Vendor fires oma-hook.sh --vendor claude --event UserPromptSubmit"] --> stdin["stdin: vendor JSON payload with prompt, cwd, sessionId"]
  stdin --> resolve["Resolve the handler chain from the route table built into the CLI (source: .agents/hooks/variants/claude.json)"]
  resolve --> run["Run in-process: keyword-detector, state-boundary, skill-injector, code-intelligence-primer"]
  run --> merge["Merge results: context concatenates; pre_tool last mutate wins; stop any block wins"]
  merge --> emit["Emit vendor dialect JSON on stdout"]
  emit --> exit["Exit 0"]
```

**Depurar cadeias de handlers isoladamente:**

```bash
# Test what keyword-detector injects for a given prompt (Claude)
echo '{"prompt":"ultrawork the auth feature","cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Test a Bash pre_tool block (Claude): scm-guard denies staging a likely-secret file
echo '{"tool_name":"Bash","tool_input":{"command":"git add .env"},"cwd":"/path/to/project"}' \
  | oma hook run --vendor claude --event PreToolUse --matcher Bash

# Test persistent-mode Stop enforcement (Codex)
echo '{"cwd":"/path/to/project"}' \
  | oma hook run --vendor codex --event Stop

# Test Antigravity prompt-time injection (agy fires PreInvocation)
echo '{"prompt":"brainstorm","cwd":"/path/to/project"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

Uma saída stdout vazia significa que a cadeia não fez nada para esse evento. Um nome de evento que a tabela de rotas do vendor não registra (por exemplo, `BeforeTool` para `antigravity`) executa uma cadeia vazia e não exibe nada. Um objeto JSON no stdout é o dialeto do vendor que a sessão do agente receberia.

**Notas de escopo:**
- As entradas `statusLine`/hud não passam por `oma hook run` (a exibição no caminho crítico continua em um caminho `bun` direto).
- Quando uma instalação de projeto e uma global registram o mesmo evento, a global não faz nada em `oma hook run`; os hooks do projeto cuidam dele.

Consulte `apps/cli/commands/hook/command.ts` para a implementação do roteador e `apps/cli/commands/hook/probe/` para a matriz de compatibilidade por vendor.

**Exemplos:**
```bash
# Inspect Claude keyword-detection output for a real prompt
echo '{"prompt":"plan the new checkout feature","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor claude --event UserPromptSubmit

# Verify a Qwen Stop event fires the persistent-mode block
echo '{"cwd":"'$(pwd)'"}' | oma hook run --vendor qwen --event Stop

# Check Antigravity hook output format
echo '{"prompt":"brainstorm","cwd":"'$(pwd)'"}' \
  | oma hook run --vendor antigravity --event PreInvocation
```

`oma hook script --vendor <v> --script <name>` executa um único handler de hook instalado por meio do adaptador de memória da CLI.

---

### hook probe

Sonda a compatibilidade dos hooks por vendor e exibe uma matriz de cobertura.

```text
oma hook probe [--vendor <list>] [--output <fmt>] [--hooks-dir <dir>]
```

**Opções:**

| Opção | Descrição | Valor padrão |
|:-----|:-----------|:--------|
| `--vendor <list>` | Vendors a sondar, separados por vírgulas | `claude,codex,cursor,grok,kimi,kiro,qwen,antigravity` |
| `--output <fmt>` | Formato de saída: `text`, `md` ou `json` | `text` |
| `--hooks-dir <dir>` | Substitui o diretório `.agents/hooks/core` | Detectado automaticamente |

**O que o comando verifica:** para cada vendor, sonda se os scripts de hook principais (`keyword-detector`, `persistent-mode`, etc.) estão presentes e se o JSON de variante mapeia corretamente os eventos para as cadeias de handlers. O código de saída é `1` se algum vendor informar o estado `failed`.

**Exemplos:**
```bash
# Text matrix for all vendors
oma hook probe

# Markdown matrix (useful in CI PR comments)
oma hook probe --output md

# JSON for programmatic consumption
oma hook probe --output json | jq '.results[] | select(.status == "failed")'

# Probe a subset of vendors
oma hook probe --vendor claude,codex,antigravity
```

---

### vault

Gerencia chaves de API e outros segredos no chaveiro do sistema (Keychain do macOS, Secret Service do Linux ou Gerenciador de Credenciais do Windows), com suporte de `@napi-rs/keyring`. Os valores nunca aparecem no histórico do shell nem em arquivos de ambiente; somente os nomes das chaves são rastreados em `~/.oma/state/vault-index.json`, para que `oma vault list` possa enumerá-las sem expor os valores secretos.

```text
oma vault store <name> [--value <value>]
oma vault get <name>
oma vault list [--json]
oma vault delete <name>
```

**Subcomandos:**

| Subcomando | Descrição |
|:------------|:-----------|
| `store <name>` | Solicita um valor secreto (entrada oculta) e o grava sob `name` no chaveiro do sistema. `--value <value>` aceita o valor inline para uso não interativo (visível no histórico do shell; prefira o prompt). |
| `get <name>` | Exibe o valor armazenado no stdout, sem decoração, para que possa ser usado em shells: `export ANTHROPIC_API_KEY=$(oma vault get anthropic)`. Sai com o código `2` se a chave não existir. |
| `list` | Lista os nomes das chaves armazenadas com o carimbo de data `createdAt`. Os valores nunca são exibidos. |
| `delete <name>` | Remove o segredo do chaveiro e do índice. A antiga grafia `vault rm` é rejeitada. |

**Regras para nomes de chaves:** de 1 a 64 caracteres entre `[A-Za-z0-9._-]`. Exemplos: `anthropic`, `openai-prod`, `github_pat`, `sentry.dsn`.

**Dependência nativa:** o módulo nativo `@napi-rs/keyring` é carregado sob demanda; se não puder ser carregado (por exemplo, em Linux headless sem `libsecret` ou `gnome-keyring`), o comando exibe um erro explícito com uma dica de instalação em vez de recorrer silenciosamente a um fallback.

**Exemplos:**
```bash
# Store with a hidden interactive prompt
oma vault store anthropic

# Non-interactive (note: value is visible in shell history)
oma vault store openai --value sk-test-...

# Use in a shell pipeline
export ANTHROPIC_API_KEY=$(oma vault get anthropic)
oma agent spawn backend "Refactor /api/auth" 20260517-150000

# List entries (names only)
oma vault list

# Remove
oma vault delete anthropic
```

### cleanup

Limpa processos órfãos de subagentes e arquivos temporários.

```text
oma cleanup [--dry-run] [--json] [--output <format>]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--dry-run` | Exibe o que seria limpo, sem modificar os arquivos |
| `--json` | Exibe em formato JSON |
| `--output <format>` | Formato de saída (`text` ou `json`) |

**O que o comando limpa:**
- Arquivos `subagent-*.pid` órfãos no diretório temporário do sistema (`os.tmpdir()`: geralmente `/tmp` no Linux, `$TMPDIR` no macOS, `%TEMP%` no Windows).
- Arquivos `subagent-*.log` órfãos no mesmo diretório.

**Exemplos:**
```bash
# Preview what would be cleaned
oma cleanup --dry-run

# Clean up
oma cleanup

# JSON output for automation
oma cleanup --json
```

### code

Prepara o `oma-code`, o programa que responde às perguntas dos seus agentes sobre código, e verifica um pacote Dart com ele.

```text
oma code install
oma code check [--project <path>] [--dart-sdk <path>] [--timeout <duration>] [--staged]
```

**Subcomandos:**

| Comando | Descrição |
|:--------|:-----------|
| `code install` | Baixa o `oma-code` desta versão do OMA para `$OMA_HOME/tools/oma-code/` (padrão `~/.oma/tools/oma-code/`) e confere seu SHA-256. `oma install` e `oma update` fazem o mesmo. |
| `code check` | Analisa um pacote Dart com o SDK do Dart do projeto, por exemplo em um hook do Git. `--project` usa `apps/mobile` por padrão; `--timeout` (padrão `60s`) se aplica a cada pergunta; `--staged` rejeita entradas que diferem do índice do Git. |

O que o `oma-code` consegue responder e para quais linguagens: [Capability Providers](https://github.com/first-fluke/oh-my-agent/blob/main/docs/capability-providers.md#oma-code).

### code hotspots

Classifica os arquivos de código que mudam com frequência e são complexos: os primeiros candidatos a uma refatoração.

```text
oma code hotspots [path] [--limit <n>] [--json] [--output <format>]
```

**Argumentos:**

| Argumento | Descrição | Valor padrão |
|:---------|:-----------|:--------|
| `path` | Pasta cujos arquivos são classificados | Diretório atual |

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--limit <n>` | Número de arquivos exibidos (padrão: `30`) |
| `--json` | Exibe em formato JSON |
| `--output <format>` | Formato de saída (`text` ou `json`) |

**O que é exibido:** para cada arquivo, `changes` (commits do último ano), `complexity` (a complexidade ciclomática de todas as suas funções somadas) e `score` (o produto dos dois), do maior para o menor. São medidos os 300 arquivos de código que mais mudaram.

Requer [lizard](https://github.com/terryyin/lizard): `uv tool install lizard` ou `pip install lizard`.

**Exemplo:**
```bash
oma code hotspots --limit 4
```

```text
score  changes  complexity  file
12328       67         184  apps/cli/commands/update/run.ts
11250       45         250  apps/cli/__tests__/hooks-keyword-detector.test.ts
10192       49         208  apps/cli/commands/update/update-global.test.ts
10040       20         502  apps/cli/commands/skills/eval.test.ts
```

### visualize

Visualiza a estrutura do projeto como um grafo de dependências.

```text
oma visualize [--focus <node-or-path>] [--affected <paths...>] [--json] [--output <format>]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--focus <node-or-path>` | Seleciona apenas as referências exigidas (transitivamente) pelo nó ou caminho |
| `--affected <paths...>` | Encontra as definições, workflows e verificações afetados por alterações nesses caminhos |
| `--json` | Exibe em formato JSON |
| `--output <format>` | Formato de saída (`text` ou `json`) |

**O que o comando faz:** analisa a estrutura do projeto e gera um grafo de dependências mostrando as relações entre skills, agentes, workflows e recursos compartilhados.

**Exemplos:**
```bash
oma visualize
oma visualize --json
```

### search

Primitivas mecânicas de pesquisa que cobrem busca, metadados, RSS, mídia, código e avaliação de confiança. A maioria dos subcomandos escreve JSON em stdout (formatado com `--pretty`); `rss google` exibe uma URL.

```text
oma search <subcommand> ...
```

**Subcomandos:**

| Subcomando | Função |
|:-----------|:--------|
| `fetch <url>` | Obtém uma URL por meio de um pipeline de estratégias com escalonamento automático (api → probe → impersonate → browser → archive) |
| `api fetch <url>` | Obtém via o handler de API da plataforma correspondente (a primeira estratégia que `fetch` tenta) |
| `api search <query>` | Distribui uma pesquisa por palavras-chave entre as plataformas compatíveis (`--platforms <list>`) |
| `meta <url>` | Extrai os metadados OGP / JSON-LD / Schema.org |
| `rss fetch <url>` | Descobre e analisa um feed RSS / Atom |
| `rss google <query>` | Monta uma URL de RSS do Google News para uma consulta (`--locale`, padrão `en-US`) |
| `web <query>` | Pesquisa com o vendor web selecionado (`--provider`, `--limit`, `--timeout`) |
| `providers` | Lista os vendors registrados sem fazer nenhuma requisição de rede |
| `media <url>` | Extrai os metadados de mídia via `yt-dlp` (1858 sites) |
| `archive <url>` | Obtém via o fallback AMP / archive.today / Wayback |
| `trust <domain>` | Resolve o nível ou a pontuação de confiança de um domínio |
| `code <query>` | Pesquisa código via `gh` (GitHub) ou `glab` (GitLab) |
| `doctor` | Verifica as dependências (Chrome, `python3` + `curl_cffi`, `yt-dlp`, `gh`) |

**Opções comuns dos subcomandos de URL/consulta:**

| Opção | Descrição | Valor padrão |
|:-----|:-----------|:--------|
| `--timeout <duration>` | Tempo limite por estratégia, por exemplo `15s` (não aceito por `trust` nem por `code`) | `15s` (`30s` para `media`) |
| `--locale <value>` | Cabeçalho `Accept-Language` | `en-US,en;q=0.9` |
| `--pretty` | Formata a saída JSON | `false` |

**Opções adicionais de `fetch`:**

| Opção | Descrição |
|:-----|:-----------|
| `--only <strategies>` | Estratégias a executar, separadas por vírgulas (`api,probe,impersonate,browser,archive`) |
| `--skip <strategies>` | Estratégias a ignorar, separadas por vírgulas |
| `--include-archive` | Acrescenta a estratégia de archive como último fallback |

**Opções adicionais de `media`:**

| Opção | Descrição |
|:-----|:-----------|
| `--subs` | Grava as legendas |
| `--sub-lang <list>` | Idiomas das legendas, separados por vírgulas (padrão: `en`) |
| `--format <spec>` | Especificação de formato do yt-dlp |

**Opções adicionais de `code`:**

| Opção | Descrição | Valor padrão |
|:-----|:-----------|:--------|
| `--host <github\|gitlab>` | Host | `github` |
| `--language <lang>` | Filtro de linguagem | |
| `--repo <owner/repo>` | Limita a um repositório | |
| `--limit <n>` | Número máximo de resultados | `20` |

**Códigos de saída:** `0` OK, `1` erro, `2` bloqueado, `3` não encontrado, `4` entrada inválida, `5` autenticação obrigatória, `6` tempo limite excedido.

**Exemplos:**

```bash
# Auto-escalating fetch
oma search fetch https://example.com/article --pretty

# Force a single strategy
oma search fetch https://example.com --only browser

# Cross-platform keyword search via API handlers
oma search api search "RAG patterns" --platforms hackernews,reddit

# Find a repo's trust score
oma search trust github.com

# Code search (defaults to GitHub)
oma search code "useEffect cleanup" --language ts --limit 10

# Verify your local dependencies
oma search doctor
```

O registro também expõe os seguintes auxiliares explícitos de descoberta:

```bash
# Inspect which providers are registered without making a network request
oma search providers --json

# Use the selected web provider with bounded output
oma search web "latest browser automation" --limit 10 --timeout 30s --pretty

# Fetch metadata and feeds directly
oma search meta https://example.com/article --pretty
oma search media https://example.com/video --subs --sub-lang en --pretty
oma search archive https://example.com/article --pretty

# Platform API and RSS routes
oma search api fetch https://example.com/article --pretty
oma search api search "RAG patterns" --platforms hackernews,reddit --pretty
oma search rss fetch https://example.com/feed.xml --pretty
oma search rss google "browser automation"
```

`search` emite JSON mesmo sem `--json` (exceto `rss google`, que exibe uma URL). `--pretty` altera apenas a apresentação; não altera o esquema do resultado. `search web` aceita `--provider`, `--limit`, `--timeout`, `--json` e `--pretty`. Se uma estratégia for bloqueada ou faltar uma dependência, use a tabela de códigos de saída acima e execute `oma search doctor` novamente antes de mudar de estratégia.

### image

Gera imagens de IA com o vendor em que você está conectado, ou com vários para comparar.

```text
oma image <subcommand> ...
```

**Subcomandos:**

| Subcomando | Função |
|:-----------|:--------|
| `generate <prompt...>` | Gera imagens via `codex` (seu plano do ChatGPT), `antigravity` (CLI `agy`, gratuito com login no Gemini Code Assist) ou `pollinations` (chave de API, pago com o saldo de pollen) |
| `edit <picture> <change...>` | Muda uma coisa em uma imagem com `codex` ou `antigravity`; o original fica como está |
| `doctor` | Mostra, para cada vendor, se está pronto, o que faz e quanto custa uma imagem |
| `vendor list` | Lista os vendors registrados e os modelos compatíveis |

**Opções de `image generate`:**

| Opção | Descrição | Valor padrão |
|:-----|:-----------|:--------|
| `--vendor <name>` | `auto` (primeiro vendor pronto) \| `codex` \| `antigravity` \| `pollinations` \| `all` (comparar) | `image.default_vendor` ou, na falta dele, `auto` |
| `--size <size>` | Qualquer valor `WxH` cujas bordas sejam divisíveis por 16, de 16 a 3840, e com proporção de 1:3 a 3:1; `auto` também é aceito. | `1024x1024` |
| `--quality <level>` | `low` \| `medium` \| `high` \| `auto` | `auto` |
| `-n, --count <n>` | Número de imagens (1..5) | `1` |
| `--output-dir <path>` | Diretório de saída | `.agents/results/images/{timestamp}-{shortid}/` (sufixo `-compare` com `--vendor all`) |
| `--allow-external-output` | Autoriza os caminhos de saída fora de `$PWD` | `false` |
| `--model <name>` | Modelo do vendor `pollinations`; `codex` e `antigravity` escolhem o próprio modelo. | `flux` |
| `--timeout <duration>` | Tempo limite por imagem | `180s` |
| `-r, --reference <path>` | Imagem(ns) de referência; repetível ou separada por vírgulas. `codex` aceita até 5, `antigravity` até 3 e `pollinations` nenhuma. Cada arquivo ≤5 MB em PNG/JPEG/GIF/WebP (validação por magic bytes). | |
| `-y, --yes` | Ignora a confirmação de custo | `false` |
| `--no-prompt-in-manifest` | Armazena o SHA256 do prompt em vez do texto bruto | `false` |
| `--dry-run` | Exibe o plano e a estimativa de custo; não executa nada | `false` |
| `--output <format>` | Formato de saída da CLI: `text` \| `json` | `text` |

Cada execução grava um `manifest.json` ao lado das imagens geradas; ele registra o vendor, o modelo, o prompt (ou seu hash), o tamanho, a qualidade e o custo. Nenhum é substituído: em uma pasta que já tem um, ela grava `manifest-2.json`, `manifest-3.json` e assim por diante, e mostra o caminho.

**Opções de `image edit`:** `--vendor auto|codex|antigravity` (`auto` usa `codex` e depois `antigravity`), `--output-dir`, `--allow-external-output`, `--timeout`, `-y`, `--no-prompt-in-manifest`, `--dry-run` e `--output`, como em `generate`. O resultado é salvo como `<name>-edit.<ext>` sem substituir arquivos; `pollinations` e `--vendor all` são recusados com o código de saída 4. O vendor redesenha a imagem inteira e escolhe o tamanho e o formato; veja [Editar uma imagem](../guide/image-generation.md#editing-a-picture).

**Exemplos:**

```bash
# Needs at least one authenticated vendor: POLLINATIONS_API_KEY (free key),
# a Codex login, or a signed-in agy. Check first with: oma image doctor
oma image generate "minimalist sunrise over mountains"

# Specific vendor + size + count, skip cost prompt
oma image generate "logo concept" --vendor codex --size 1024x1024 -n 3 -y

# All vendors in parallel for comparison
oma image generate "cat astronaut" --vendor all

# Cost estimate without spending
oma image generate "test prompt" --dry-run

# Use a reference image to guide style / subject (codex or antigravity)
oma image generate "same otter in dramatic lighting" --vendor codex -r ~/Downloads/otter.jpeg

# Multiple references (repeatable or comma-separated)
oma image generate "blend these styles" --vendor antigravity -r a.png -r b.png
oma image generate "blend these styles" --vendor antigravity -r a.png,b.png

# Mudar uma coisa em uma imagem; cup.png fica, out/cup-edit.png é novo
oma image edit cup.png "make only the background light gray" --output-dir out

# Per-vendor doctor check
oma image doctor --output json
```

### video

Planeja, escreve e renderiza vídeos curtos, explicativos e de demonstração. `generate` cria o brief, o script, a especificação de renderização e o manifesto de execução; uma composição e um compositor funcional são necessários antes de renderizar um MP4 de verdade.

```text
oma video generate "three ways to reduce build times" --mode shorts --dry-run --output json
oma video generate "product walkthrough" --mode demo --polish --capture ./capture.mp4 --output json
oma video doctor --output json
oma video provider list --output json
oma video compose <runDir> --output json
oma video render <runDir> --output json
```

`generate` aceita `--mode shorts|explainer|demo`, `--aspect`, `--locale`, `--captions`, `--visual`, `--voice`, `--music`, `--duration`, `--compositor hyperframes|mpt`, `--capture`, `--source file|web`, `--url`, `--device`, `--ready-selector`, `--show-cursor`, `--polish`, `--capture-timeout` e `--capture-stop duration:<seconds>|selector:<css>`. Uma demo usa uma gravação que você fornece com `--capture`; `--source file` é o valor padrão, e `--source web --url <url>` apenas adiciona a URL como contexto (a CLI não abre nem grava um navegador). `--polish` encaminha a captura pela composição `Demo`, na qual as informações pessoais são mascaradas; sem ela, o MP4 de saída é a captura bruta, sem mascaramento. `--visual stock` seleciona o provider Pexels quando a chave dele está definida, e um visual de slide precisa que `visual.ref`, no roteiro, aponte para um diretório de deck existente. `--output-dir` escolhe a raiz de execução, `--allow-external-output` autoriza um caminho fora de `$PWD`, `--max-usd` define um teto de custo, `-y, --yes` pula a confirmação de custo, `--seed` estabiliza as entradas de planejamento, `--timeout` limita cada chamada a um provider visual ou de música, `--script` injeta um `script.json` escrito pelo agente e `--no-brief-in-manifest` armazena um hash do brief em vez do texto. `--dry-run` para após o planejamento. `--output text|json` controla o envelope da CLI. `--force` gera todas as imagens de novo; sem a flag, as imagens de uma execução anterior são mantidas quando nada do que foi pedido mudou.

`doctor` verifica a cadeia de ferramentas HyperFrames/MPT em cache e aceita `--install`, `--upgrade`, `--install-mpt` e `--install-strudel`. `provider list` informa a disponibilidade dos vendors e o estado das chaves. `compose` cria ou atualiza a composição da execução e exibe o contrato de autoria; `render` executa o lint, renderiza e verifica a saída. A ausência do compositor, da composição ou de uma dependência da cadeia de ferramentas é um erro. O caminho reservado a testes `OMA_VIDEO_MOCK=1` é o único modo de substituição; uma execução normal nunca substitui o resultado por um MP4 de texto ou de tamanho mínimo.

Uma saída JSON bem-sucedida contém `runDir`, `manifestPath`, `scriptPath` e `renderSpecPath`; o manifesto registra os vendors selecionados, as entradas e os recursos gerados. Depois de `compose`, escreva a composição gerada conforme o `AUTHORING.md` dela e execute `render` novamente. Se uma chave de vendor estiver indisponível, execute `oma video doctor`; se uma execução de demo parar com instruções de gravação, forneça a gravação com `--capture`; se a renderização falhar, corrija os diagnósticos da composição antes de tentar novamente.

### voice

Transforma texto em um arquivo WAV, ou um arquivo de áudio em uma transcrição, com o aplicativo local Voicebox ou um backend VoiceStudio (`voice.backend`).

```text
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe standup.m4a --output-file standup.md --language en
```

`say` aceita `--profile`, `--output-file`, `--language`, `--engine`, `--force` e `--no-manifest`. Sem `--profile`, usa `voice.asset_profile`; `--language` e `--engine` funcionam apenas com o Voicebox, e nada é reproduzido. `transcribe` aceita `--output-file`, `--language`, `--model` e `--force`. Sem `--output-file`, o resultado vai para uma pasta nova em `.agents/results/voice/`. Os dois gravam um `manifest.json` e mantêm um arquivo existente a menos que `--force` seja passado. O Voicebox recusa quando falta um modelo; o VoiceStudio pode baixar os pesos de um motor de fala no primeiro uso.

### star

Dá uma estrela ao oh-my-agent no GitHub.

```text
oma star
```

Nenhuma opção. A CLI `gh` deve estar instalada e autenticada. O comando adiciona uma estrela ao repositório `first-fluke/oh-my-agent`.

**Exemplo:**
```bash
oma star
```

### describe

Descreve os comandos da CLI em JSON para introspecção em tempo de execução.

```text
oma describe [command-path]
```

**Argumentos:**

| Argumento | Obrigatório | Descrição |
|:---------|:---------|:-----------|
| `command-path` | Não | Comando a descrever. Se omitido, descreve o programa raiz. |

**O que o comando faz:** exibe um objeto JSON contendo o nome, a descrição, os argumentos, as opções e os subcomandos do comando. Agentes de IA o usam para entender os recursos disponíveis da CLI. Os caminhos usam espaços, por exemplo `skill eval`; as grafias com dois-pontos e outras grafias removidas retornam `Unknown command`. `--json` é aceito e não altera nada, porque a resposta é sempre JSON.

**Exemplos:**
```bash
# Describe all commands
oma describe

# Describe a specific command
oma describe "agent spawn"

# Describe a subcommand
oma describe "agent status"
```

---

## Comandos de pesquisa e artefatos

Estas famílias são úteis quando a saída é um artefato de pesquisa, uma apresentação ou um relatório. Elas são intencionalmente curtas aqui; os guias relacionados explicam o workflow e as opções de recuperação.

### intel suggest

Sugere trabalho de produto a partir de sinais de mercado e do repositório:

```bash
oma intel suggest --topic "developer onboarding" --target ./my-product --dry-run
oma intel suggest --config .agents/intel.yaml --json
```

`--config` fornece a configuração completa. Para execuções pontuais, `--topic`, `--target`, `--repos`, `--since` e `--last-commits` definem as entradas. `--output-dir` controla os relatórios locais e `--fixture` fornece uma fixture JSON local para revisão determinística. `--create-issue` registra os candidatos aceitos no GitHub e exige um destino configurado, além de confirmação; combine-o com `--base-repo <owner/name>` para selecionar o repositório e use `--yes` apenas em um contexto de automação já aprovado. `--dry-run` e `--json` são caminhos seguros de inspeção.

### market

A família market delega para o engine upstream `last30days` resolvido. Comece pelo gate e pelo resolvedor:

```bash
TOPIC="browser automation pain points"
oma market detect-trap "$TOPIC"
oma market resolve --output json
oma market run "$TOPIC" --days 30 --emit=compact
```

`market detect-trap` retorna o código 2 com uma reformulação para temas problemáticos de palavras-chave armadilha ou amplos demais; `--force` contorna esta proteção somente se o usuário quiser explicitamente continuar. `market resolve` aceita `--refresh` e `--offline`, enquanto `market update` instala a versão do last30days que a OMA revisou, ou leva a ela uma já instalada. Ele pergunta antes; sem terminal, ou com `--json`, não instala nada sem `--yes`. `market run` repassa seus argumentos restantes ao engine Python resolvido e adiciona `--save-dir` a partir de `market.save_dir` quando um tema é informado. Leia [Pesquisa de mercado](../guide/market-research.md) antes de escolher as opções do engine; a saída de `--help` dele pertence ao engine gerenciado e muda a cada versão.

### docs

Use a família docs para examinar o drift documental. Os comandos produzem relatórios; `sync` lista candidatos para o agente host e não modifica arquivos.

```bash
oma docs verify --json
oma docs verify --no-urls --report-file .agents/results/docs-drift.md
oma docs sync HEAD~3..HEAD --json
oma docs i18n --json --min-severity HIGH
oma docs lint --json --locales ko,ja
```

`verify` verifica as referências locais e regenera `docs/generated/doc-refs.json`; `--urls-sync` aguarda a etapa opcional de URLs do `lychee`. `sync` usa por padrão as alterações em staging e, depois, `HEAD~1..HEAD`, e emite candidatos `{doc, changedFiles, matchedRefs}`. `i18n` informa o drift estrutural entre os documentos de origem e as traduções, enquanto `lint` informa problemas de estilo dos documentos traduzidos (`cjk-em-dash`, `wrong-language`, `broken-bold`). Ambos leem `web/docs` e as pastas do Docusaurus em `web/i18n`; outros locais são indicados por [`docs.i18n` em `oma-config.yaml`](../guide/configuration-reference.md). Uma verificação que não encontra nenhum documento termina com erro. Nenhum desses subcomandos edita a documentação automaticamente.

### slide

`oma slide` trabalha em um diretório de fragmentos HTML de slides em 1920×1080. O menor fluxo funcional é:

```bash
oma slide create --output-dir .agents/results/slides/demo
# author slide-01.html and meta.json in that directory
oma slide validate --workspace .agents/results/slides/demo --output json
oma slide preview --workspace .agents/results/slides/demo
oma slide bundle --workspace .agents/results/slides/demo
```

O gate de qualidade sinaliza estouros, sobreposições e problemas de tamanho de fonte. Use `--slide <file>` para verificar um único slide e `--report-file <path>` com a saída JSON. Exporte somente após validar:

```text
oma slide export pdf --workspace <dir> --output-file <file>
oma slide export png --workspace <dir> --output-dir <dir> --resolution 1080p
oma slide export pptx --workspace <dir> --output-file <file>
```

A exportação PPTX é experimental: o texto fica em caixas de texto sobre uma imagem de cada slide, e `--pictures-only` deixa todo o texto nas imagens. `slide import pptx <file>`, `slide asset fetch-video <url>` e `slide style list|preview|get <slug>` cobrem os recursos de entrada e a descoberta de estilos. Use [oma-slide](../guide/content-and-research.md#slides-and-presentations) para as decisões de autoria e as restrições do palco fixo.

### scholar

Pesquisa artigos e metadados de trabalhos e valida sidecars antes do compartilhamento:

```bash
oma scholar search "vision language action" --limit 10
oma scholar resolve "Attention Is All You Need"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
```

`search` pode limitar os resultados do OpenAlex com `--year-min` e acrescentar o Semantic Scholar com `--always-fallback`. `get --section` aceita `statements`, `evidence`, `relations`, `artifacts` ou `citation`. `lint --lenient` rebaixa referências cruzadas pendentes a avisos; `--fail-on-warning` faz os avisos falharem na CI. A CLI consulta o Knows e o OpenAlex juntos, recorre ao Semantic Scholar quando o OpenAlex não tem resultado e lista uma só vez um artigo com o mesmo título; ela não envia sidecars para o upstream. `cite` imprime uma referência BibTeX, APA ou IEEE (`--style`) para um DOI ou `arXiv:<id>` a partir do registro da agência do DOI; um campo ausente no registro é omitido.

### explain

`/explain` é o workflow de autoria. A CLI renderiza o rascunho escrito pelo workflow e valida o resultado:

```bash
oma explain render draft.md
oma explain render draft.md --template doc --theme card
oma explain lint draft.md
oma explain components flow
oma explain patch .agents/results/explain/2026-09-09-change.html --panel C panel.md
oma explain validate .agents/results/explain/2026-09-09-change.html
oma explain validate --input-dir .agents/results/explain --output json --report-file .agents/results/explain/report.json
```

`render` transforma um rascunho em Markdown (um arquivo, ou stdin com `-`) em uma página HTML autocontida em `.agents/results/explain/{YYYY-MM-DD}-{slug}.html`; `--output-file` escolhe outro caminho. O rascunho contém apenas o conteúdo: um painel para cada título `## ` e, dentro dele, blocos de componentes (`flow`, `sequence`, `tree`, `timeline`, `limits`, `annot`, `kv`, `callout`, `quiz`). O renderizador calcula o layout dos diagramas, distribui os painéis em linhas e aplica o tema (`--theme blueprint|card`, `--mode auto|light|dark`). `--style off|warn|strict` define a verificação do texto; com `strict`, um único aviso faz a renderização falhar. `components [name]` mostra a sintaxe de um componente. `patch` substitui um único painel usando o rascunho incorporado na página. `render --template sheet|doc` escolhe entre uma grade de painéis e uma coluna com sumário. `lint` verifica apenas o texto de um rascunho, sem renderizar.

Passe um arquivo ou `--input-dir`, nunca os dois. A validação cobre o contrato HTML autônomo e sinaliza falhas legíveis por máquina; ela não avalia a exatidão da explicação. Consulte [Explicador de código](../guide/code-explainer.md).

## Inspeção de estado, modelos e memória

As famílias seguintes expõem o estado persistente dos workflows e os diagnósticos de modelos e vendors. Prefira `--dry-run` para ações do tipo limpeza e `--json` quando outro programa consumir o resultado.

### state

```text
oma state list --json
oma state list --all-projects --project /path/to/project --search migration
oma state get <session-id> --json
oma state trajectory <session-id>
oma state trajectory <session-id> --open
oma state decisions list work --json
oma state verify --workflow work --session-id <session-id> --json
oma state verify --workflow work --checkpoint remediation-choice --instance <review-round> --session-id <session-id> --json
oma state archive --older-than 90d --dry-run --json
oma state purge --older-than 90d --dry-run --json
```

`state verify --workflow <name>` mostra as decisões que uma execução de `work`, `ultrawork` ou `oma-mode` deveria ter registrado e não registrou; os recibos de execução mostram quais eram necessárias. Com `--checkpoint` e `--instance`, o comando verifica uma única decisão de qualquer workflow; liste os checkpoints de um workflow com `state decisions list <workflow>`. `state summary [session-id]` exporta um resumo da sessão para o armazenamento de coordenação.

`state emit` registra um evento [L1](../getting-started/glossary.md#l1-and-l2-memory) com uma categoria e metadados explícitos da sessão. O comando recusa uma decisão exigida por um workflow se ela não tiver `instanceId`, que diz do que ela trata. `state migrate` move sessões legadas para o perfil selecionado. `state repair` repara arquivos de estado malformados. `state decisions list` e `state inject-log list|get` inspecionam as decisões obrigatórias e as entradas de auditoria de injeção. `state trajectory` combina os eventos L1 de uma sessão com as transcrições das sessões de vendor em que ela foi executada. O resultado é um único registro, turno a turno, de prompts, respostas do modelo, chamadas de ferramenta, durações e uso de tokens; `--open` o exibe no dashboard web, em `/trajectory`. As transcrições são lidas do armazenamento de sessões de cada vendor: Claude Code, Codex, Antigravity, Grok, Qwen Code, Kiro, pi, Command Code, Kimi, DeepSeek Harness e Cursor. `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `KIMI_SHARE_DIR` e `DSH_HOME` são respeitados. O Kiro só registra o horário dos prompts, e o Cursor não registra horários nem resultados de ferramentas; por isso, uma transcrição do Cursor é exibida por inteiro, em vez de ser recortada para a sessão. Um vendor sem transcrição legível aparece apenas com seus eventos L1. `state activate`, `state archive` e `state purge` são ações explícitas; os antigos indicadores booleanos de ação são rejeitados. Arquive ou faça limpeza somente após examinar um dry-run, pois esses comandos modificam o estado local.

### model

```bash
oma model check --json
oma model check --owner openai --fail-on-drift
oma model probe openai/gpt-5 --timeout 30s --json
oma model propose --owner anthropic --json
```

`model check` compara o registro com as listas ao vivo dos vendors e pode sondar novos candidatos. `model probe` testa um slug na CLI do vendor. `model propose` gera um patch `models:` para o `oma-config`; use `--write` somente se você pretende modificar a configuração. A disponibilidade do vendor e a cota podem fazer as sondagens falharem mesmo quando uma entrada do registro é válida.

### agent evidence commands

As execuções nativas de agentes seguem uma sequência apoiada por evidências:

```bash
SESSION_ID="session-$(date +%Y%m%d-%H%M%S)"
oma agent context docs --difficulty Medium
oma agent begin docs docs "$SESSION_ID" --workspace .
# Use the runId and claimPath printed by begin.
oma agent verify "<run-id>" --required
# Or record one check and its real exit code
oma agent verify "<run-id>" -- bun run test
oma agent finish "<run-id>" "<claim-path>"
# Inspect, recheck without agents, or resume a session
oma agent resume "$SESSION_ID" --dry-run
oma agent resume "$SESSION_ID" --no-agents
# Run failed checks again, for example after a service was down
oma agent resume "$SESSION_ID" --no-agents --rerun-failed
# Preview or restore delivered files that changed after a claim
oma agent restore "<run-id>" --dry-run
oma agent restore "<run-id>"
```

- `agent context`: carrega o contexto selecionado pelo grafo para o papel.
- `agent begin`: inicia uma execução, imprime um ID gerado e `claimPath`, e avisa quando não encontra um plano da sessão neste checkout.
- `agent verify`: executa as verificações fixadas (`--required`), as restringe com `--affected` ou executa o comando após `--`. Stdout imprime apenas os recibos em JSON; a saída das verificações vai para stderr.
- `agent finish`: grava o claim e executa as verificações faltantes ou desatualizadas antes de decidir. Recusa um arquivo gravado antes de `begin` ou o `claimPath` de outra execução, mantendo a execução aberta.
- `agent resume`: com `--dry-run`, classifica cada tarefa como `reused`, `ready` (com `due`: `recheck` ou `agent`), `running` ou `blocked`. Com `--no-agents`, executa as reverificações pendentes e decide sem iniciar agentes. `--rerun-failed` também executa novamente as verificações com falha mesmo que nenhum arquivo tenha mudado. `--max-attempts <n>` (padrão `3`) limita as tentativas de agente permitidas pelo plano.
- `agent restore <run-id> [files...]`: traz os arquivos entregues de volta byte a byte a partir da cópia salva em `finish`, guardando uma cópia do que substituiu. `--dry-run` imprime JSON em stdout e o diff em stderr sem gravar. Um arquivo cujo conteúdo atual é necessário para outro claim aceito é deixado intacto, salvo se você o nomear explicitamente.

Passe `--no-recheck` para `agent finish`, `agent resume` ou `agent spawn` para pular as verificações automáticas. Caso contrário, elas rodam com as permissões de quem chama: fora do sandbox do agente para `spawn` e dentro dele quando um agente nativo chama `finish` por conta própria. `agent verify`, `agent finish`, `agent restore` e `agent resume` aceitam `--project-root <path>` para ter como alvo outro projeto.

Consulte [Resultados de agentes e retomada](../guide/agent-results-and-resume.md) para o formato do plano e do claim. Esses comandos pertencem ao contrato de execução do OMA; o trabalho comum do usuário pode usar `agent spawn` ou `agent review`.

### memory

```bash
oma memory status --json
oma memory keys --kind connection --dry-run --json
oma memory init --json
oma memory setup --port 3111 --dry-run --json
oma memory import --source claude --since 7d --dry-run --json
oma memory gc --scope sessions --keep 20 --dry-run --json
```

`memory gc --scope` aceita `all` (padrão), `sessions` ou `serena`. `--max-age <duration>` exige uma unidade, por exemplo `50d`; `0` desativa a limpeza por idade. Ao podar sessões, `memory gc` também remove as cópias de arquivos entregues e snapshots da árvore de trabalho citados apenas por execuções de sessões removidas (`prunedRunFiles` no JSON); os registros de execução em si permanecem.

`memory keys` configura credenciais de conexão do Honcho ou de embedding; `--dry-run` visualiza os destinos sem ler nem gravar chaves. `memory setup` prepara um endpoint do AgentMemory e pode, opcionalmente, instalá-lo ou iniciá-lo com `--install` ou `--start`. `memory daemon` e `memory service` gerenciam a integração com um processo local ou um serviço do sistema operacional. `memory maintain backup|prune|vacuum`, `memory retry drain`, `memory upgrade` e `memory gc` são ações de manutenção; inspecione a saída JSON ou o dry-run antes de aplicá-las. Um backup copia `~/.agentmemory` e, quando o AgentMemory guarda o armazenamento em outra pasta, também essa pasta como `data-dir/`.

A [continuação do trabalho em outro dispositivo](https://github.com/first-fluke/oh-my-agent/blob/main/docs/memory-hub.md) vem desativada por padrão. Guarde as credenciais de cada dispositivo fora do repositório. `oma memory hub scope --namespace <id>` mostra como a cópia de trabalho atual, a branch exata e o valor opcional de `OMA_HANDOFF_WORK` serão associados. No host do gateway, execute `oma memory hub serve` atrás de um proxy HTTPS privado da tailnet. O gateway escuta apenas na interface de loopback. Antes de abrir a CLI de outro provedor, execute `oma memory hub sync` para trocar resumos sem dados sensíveis e guardá-los no cache local como referência.

## Gerenciamento de skills

### Escolher um comando de skill {#choosing-a-skill-command}

Comece pelos comandos offline. Os comandos marcados como **ao vivo** chamam modelos por meio das CLIs de vendor configuradas, o que consome cota ou dinheiro; a maioria deles exibe uma pré-visualização do custo e pede confirmação, a menos que você passe `--yes`.

| Objetivo | Comando | Chamadas de modelo | Gravações | Pré-requisito |
|:-----|:--------|:------------|:-------|:-------------|
| Verificar a sobreposição de descrições entre skills | `oma skill audit` | Nenhuma | Nada | Skills instaladas |
| Verificar a autoria de SKILL.md | `oma skill lint [--skill <id>]` | Nenhuma | Nada | Skills instaladas |
| Reproduzir veredictos de utilidade registrados | `oma skill eval --skill <id>` (mock, o padrão) | Nenhuma | Nada | Fixtures de tarefas em `.agents/eval/<id>/` com `_rollouts/` registrados; pelo menos 5 tarefas avaliáveis para uma decisão |
| Medir a utilidade de uma skill | `oma skill eval --skill <id> --live [--record]` | **Ao vivo**: um braço de referência e um de tratamento por tarefa (repetidos com `--trials`), além das chamadas ao juiz | `_rollouts/` somente com `--record` | Fixtures de tarefas |

Para resultados "no coverage" ou "insufficient", consulte [Solução de problemas](../guide/troubleshooting.md).

### skill audit {#skills-audit}

Verifica as skills instaladas em busca de descrições sobrepostas, de generalismo que captura tudo ("buraco negro") e de degradação do roteamento ligada ao tamanho da biblioteca.

```text
oma skill audit [--json] [--output <format>]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--json` | Exibe JSON para a CI/CD |
| `--output <format>` | Formato de saída (`text` ou `json`) |

**Verificações realizadas:**
- **Similaridade pareada das descrições**: similaridade de cosseno TF-IDF entre cada par de skills instaladas. Avisa a partir de ≥ 60%, falha a partir de ≥ 75%.
- **Detecção de generalismo abrangente (buraco negro)**: sinaliza qualquer skill cuja similaridade média com as demais seja um valor atípico positivo (≥ média + 1,5 × desvio-padrão), o que indica uma descrição genérica demais que pode desviar o roteamento.
- **Degradação ligada ao tamanho da biblioteca**: avisa quando mais de 60 skills estão instaladas (a precisão do roteamento diminui de forma logarítmica à medida que a biblioteca cresce).
- **Verificação de foco**: avisa quando uma skill se expande até virar um bundle — mais de 20 documentos de referência (arquivos `.md` além de `SKILL.md`, excluídas as árvores vendored) ou um corpo de `SKILL.md` com mais de 25.000 caracteres. Skills focadas superam bundles (SkillsBench, arXiv:2602.12670); a correção é dividir, não remover.

**Códigos de saída:** `0` se todos os resultados estão na faixa de aviso ou se não há nenhum; `1` se ao menos um par está na faixa de falha.

**Exemplos:**
```bash
oma skill audit
oma skill audit --json | jq '.findings'
```

### skill lint {#skills-lint}

Detecta problemas de autoria específicos de uma skill em um único `SKILL.md`, ao contrário de `skill audit`, que verifica as relações *entre* skills. A verificação usa a taxonomia de smells de skill do arXiv:2607.01456 (mais de 99% dos arquivos SKILL.md encontrados na prática apresentam ao menos um smell).

```text
oma skill lint [--skill <id>] [--json] [--output <format>]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--skill <id>` | Verifica uma única skill |
| `--json` | Exibe JSON para a CI/CD |
| `--output <format>` | Formato de saída (`text` ou `json`) |

**Problemas:**

| Problema | Severidade | Significado |
|:------|:---------|:--------|
| `missing-name` | fail | `name` ausente ou vazio no frontmatter |
| `missing-description` | fail | `description` ausente ou vazia no frontmatter — o roteamento depende dela |
| `weak-description` | warn | Descrição com menos de 40 caracteres — fina demais para o roteamento |
| `body-too-long` | warn | Corpo do SKILL.md com mais de 500 linhas — mova o detalhe para `resources/` com divulgação progressiva |
| `template-placeholder` | warn | Texto `{Placeholder}` residual fora de trechos de código |
| `broken-reference` | fail | Referência a um arquivo `resources/`, `config/`, `scripts/` ou `assets/` inexistente |
| `verbose-description` | warn | Descrição com mais de 350 caracteres — mantenha nela os gatilhos e as exclusões de roteamento e mova os detalhes operacionais para as referências |
| `malformed-frontmatter` | fail | O SKILL.md não começa com um mapeamento de frontmatter YAML válido |
| `invalid-directory`, `missing-skill-file`, `unreadable-skill-file` | fail | A skill selecionada com `--skill` não é um diretório, não tem SKILL.md ou não pode ser lida |

**Códigos de saída:** `0` quando não há problemas de severidade fail; `1` se ao menos um problema fail estiver presente.

**Exemplos:**
```bash
oma skill lint
oma skill lint --skill oma-scholar
oma skill lint --json | jq '.smells'
```

### skill eval {#skills-eval}

Mede a utilidade de cada skill: carregar uma skill realmente melhora os resultados em tarefas reservadas? Este é o complemento de *utilidade* de `skill audit` (que mede a sobreposição dos limites das descrições). Enquanto `audit` pergunta "duas skills são redundantes?", `eval` pergunta "esta skill ajuda?".

```text
oma skill eval [--skill <id>] [--mock | --live] [--record] [--yes]
               [--against <path>]
               [--task-dir <path>] [--max-tasks <n>] [--trials <n>]
               [--neg-transfer] [--routing] [--require-coverage]
               [--json] [--output <format>]
```

**Opções:**

| Opção | Descrição |
|:-----|:-----------|
| `--skill <id>` | Skill ou workflow a avaliar (nome simples, sem separadores de caminho). Padrão: `_all`. |
| `--mock` | Reproduz as execuções registradas a partir de `_rollouts/` (padrão; determinístico, sem despacho para LLM). Seguro para a CI. |
| `--live` | Despacho de agente ao vivo — executa dois braços (referência e tratamento) por tarefa por meio do despacho interno. Exibe uma pré-visualização do custo e pede confirmação, a menos que `--yes` seja usado. |
| `--against <path>` | Executa também outro `SKILL.md`, ou uma pasta que contenha um, e compara os textos. Requer `--live` e `--skill`. |
| `--record` | Grava as execuções ao vivo capturadas (incluindo os veredictos do juiz) em `_rollouts/` para uma futura reprodução com `--mock`. Relevante somente com `--live`. |
| `--yes` | Ignora a confirmação da pré-visualização do custo. Relevante somente com `--live`. |
| `--task-dir <path>` | Substitui o diretório das fixtures de tarefas (deve ficar dentro da raiz do workspace). Padrão: `.agents/eval/<skill>/`. |
| `--max-tasks <n>` | Limita o número de tarefas avaliadas (aplicado na ordem de classificação determinística). |
| `--trials <n>` | Repete cada braço n vezes em ordem alternada (de 1 a 10; somente com `--live`). |
| `--neg-transfer` | Amostra também tarefas vizinhas do mesmo domínio para detectar transferência negativa (desativado por padrão). |
| `--routing` | Mede a ativação: qual skill instalada o modelo carregaria para cada tarefa (`--live` mede; o modo mock reproduz a gravação). |
| `--require-coverage` | Sai com código diferente de zero quando menos de 5 tarefas são encontradas (evita um falso verde silencioso na CI). |
| `--json` | Exibe JSON para a CI/CD |
| `--output <format>` | Formato de saída (`text` ou `json`) |

**Como funciona:**

Para cada fixture de tarefa em `.agents/eval/<skill>/`:
1. **Braço de referência** — o prompt da tarefa é despachado sem carregar a skill.
2. **Braço de tratamento** — `SKILL.md` é adicionado ao início do prompt, e então o prompt é despachado. Os arquivos da skill ficam em uma pasta que o prompt informa.
3. Cada braço é avaliado pelo seu verificador (juiz por padrão; assert ou regex para adesões determinísticas; command para tarefas que alteram um projeto).
4. `utilityLift = weighted_mean(treatment scores) − weighted_mean(baseline scores)`.

**Decisões:**

| Decisão | Condição |
|:---------|:---------|
| `pass` | `utilityLift ≥ 5%` com pelo menos 2 tentativas e um intervalo de 95% acima de zero |
| `warn` | `utilityLift > 0%`, mas não o suficiente para um `pass` |
| `fail` | `utilityLift ≤ 0%` (código de saída 1) |
| `insufficient` | Menos de 5 tarefas avaliáveis (código de saída 1 somente com `--require-coverage`) |

**Modo recomendado:** use `--live` com verificadores do tipo juiz para medir a utilidade real de uma skill. Use `--mock` para reproduzir offline veredictos de juiz registrados ou para executar verificações de contrato determinísticas `assert`/`regex`.

**Seleção do modo:** apenas as opções escolhem o modo. Uma execução só é ao vivo quando `--live` é passado; a reprodução mock é o padrão. Nenhuma variável de ambiente substitui esse comportamento; por isso, mantenha `--live` fora dos comandos de CI.

**Códigos de saída:** `0` para pass ou warn; `1` para fail ou insufficient com `--require-coverage`.

**Exemplos:**
```bash
# Replay recorded rollouts (CI-safe)
oma skill eval --skill oma-scholar

# Live run with cost preview
oma skill eval --skill oma-scholar --live

# Live run, record results for future mock replay, skip prompt
oma skill eval --skill oma-scholar --live --record --yes

# JSON output for CI
oma skill eval --skill oma-scholar --json

# Fail CI when no tasks exist
oma skill eval --skill oma-scholar --require-coverage

# Compare a shorter text with the installed one
oma skill eval --skill oma-scholar --live --trials 3 --against drafts/oma-scholar/SKILL.md

# Limit to 10 tasks
oma skill eval --skill oma-scholar --max-tasks 10
```

Consulte o [guia de avaliação da utilidade de skills](../guide/skill-eval.md) para o formato das fixtures `.agents/eval/` e os tipos de verificadores.

---

### help

Exibe as informações de ajuda.

```text
oma help
```

Exibe o texto completo de ajuda com todos os comandos disponíveis.

### version

Exibe o número da versão.

```text
oma version
```

Exibe a versão atual da CLI e sai.

---

## Solução de problemas {#troubleshooting}

| Sintoma | Causa | Correção |
|:--------|:------|:----|
| `Unknown command: ... Use oma --help.` | Um alias curto (`viz`, `s`, `img`), uma grafia com dois-pontos (`agent:spawn`, `memory:init`) ou um plural `skills audit` / `lint` / `eval` | Use o caminho canônico indicado em [Aliases e grafias removidas](#aliases) |
| `Unexpected argument for oma <path>. Use oma <replacement>.` | Um subcomando renomeado, como `vault rm`, `search api <url>` ou `verify backend` | `vault delete`, `search api fetch <url>`, `verify agent backend` |
| `Removed option -r. Use --project-root.` (também `--root`, `--session`, `--timeout-minutes`, `--max-age-days`) | A opção foi renomeada | Use a grafia que a mensagem exibe: `--project-root`, `--session-id`, `--timeout`, `--expires-after` ou `--max-age` |
| `Invalid duration: 30. Include a unit, e.g. 30s or 2m.` | Uma opção de duração, como `--expires-after` ou `--max-age`, recebeu um número sem unidade | Adicione uma unidade, por exemplo `30d` |
| `Interval was rounded. Review with --dry-run, then re-run with --accept-rounded to register it.` | O valor de `--every` não corresponde a um passo cron exato | Visualize com `--dry-run` e depois adicione `--accept-rounded` ou use `--cron` |
| `Nothing to set: pass at least one of --gate, --budget-minutes, --end, --description` | `oma goal set` foi executado sem contrato | Adicione `--gate`, `--budget-minutes`, `--end` ou `--description` |

Para problemas de instalação, de vendors, de hooks e de agendamentos, consulte o [guia de solução de problemas](../guide/troubleshooting.md).

---

## Variáveis de ambiente

| Variável | Descrição | Usada por |
|:---------|:-----------|:--------|
| `OH_MY_AG_OUTPUT_FORMAT` | Defina como `json` para tornar JSON a saída padrão; um `--output text` explícito tem prioridade | Comandos que usam as opções compartilhadas `--json` / `--output` |
| `MEMORIES_DIR` | Substitui o caminho do diretório de memórias | `agent status` |
| `OMA_GATE_TIMEOUT_MS` | Reduz o orçamento de 25 segundos do portão de parada definido por `oma goal set --gate` | hook Stop do modo persistente |

`oma skill eval` não tem substituição por variável de ambiente para o modo; somente `--live` torna uma execução ao vivo.

---

## Aliases e grafias removidas {#aliases}

`oma` é o único alias: é o nome binário curto de `oh-my-agent`, e ambos são instalados com o pacote.

As grafias antigas são rejeitadas com `Unknown command`, `Unexpected argument` ou `Removed option`. Use a forma canônica:

| Grafia antiga | Use |
|:-------------|:----|
| `viz`, `s`, `img`, `vid`, `sl` | `visualize`, `search`, `image`, `video`, `slide` |
| Formas com dois-pontos, como `agent:spawn`, `memory:init`, `schedule:add` | `agent spawn`, `memory init`, `schedule create` |
| `skills audit`, `skills lint`, `skills eval` | `skill audit`, `skill lint`, `skill eval` |
| `verify <agent-type>` | `verify agent <agent-type>` |
| `vault rm` | `vault delete` |
| `recap --tool gemini`, `memory import --source gemini` | Sem substituto: a leitura do histórico do Gemini CLI foi removida; o Antigravity tem a sua (`--tool antigravity`) |
| `bridge <url>`, `OMA_BRIDGE_URL` | Informe a URL diretamente no cliente MCP |
| `serena check`, `serena setup` | `code check`, `code install` |
| `oma-dart-check` | `oma code check` |
| `search api <url>`, `search api:search`, `search rss <url>`, `search rss:google` | `search api fetch <url>`, `search api search`, `search rss fetch <url>`, `search rss google` |
| `slide new`, `slide viewer`, `image list-vendors`, `video list-providers` | `slide create`, `slide preview`, `image vendor list`, `video provider list` |
| `-r`, `--root` | `--project-root` |
| `--session` | `--session-id` |
| `--timeout-minutes <n>` | `--timeout <duration>` |
| `--max-age-days <n>` | `--expires-after <duration>` (`schedule create`) ou `--max-age <duration>` (`memory gc`) |

O que versões anteriores escreveram em agendadores, arquivos MCP e hooks do Git continua funcionando: `schedule:run`, `bridge`, `serena check`, `serena reap` e `serena daemon:gc` ainda são resolvidos.
