---
title: "Guia: Semântica de oma-config.yaml"
sidebar_label: Carregamento da configuração
description: Como o OMA carrega as configurações YAML globais e do projeto e aplica os ajustes locais.
---

## Visão geral

O OMA lê os padrões globais de `$OMA_HOME/.agents/` (padrão `~/.oma/.agents/`)
e depois aplica por cima o `.agents/` de projeto mais próximo encontrado acima do diretório de trabalho.
Cada escopo pode ter estas camadas:

- **Compartilhada:** `oma-config.yaml`.
- **Local:** `oma-config.local.yaml`.

As configurações compartilhadas e locais do projeto substituem as configurações globais. Raízes de projeto
ancestrais diferentes nunca são mescladas; um `.agents/` mais próximo vazio ainda é um limite
de projeto. Os padrões globais não alteram a identidade do projeto. Consulte a
[Referência de configuração](/docs/guide/configuration-reference) para chaves e padrões suportados.

## Fluxo de resolução

O OMA executa as mesmas etapas para o escopo global e para o escopo de projeto mais próximo e, em seguida, mescla os dois resultados:

```mermaid
flowchart TD
  global["Global shared YAML"] --> globalLocal["Global local YAML"]
  globalLocal --> project["Nearest project shared YAML"]
  project --> projectLocal["Project local YAML"]
  projectLocal --> envPreset["OMA_MODEL_PRESET"]
  envPreset --> effective(["Effective configuration"])
```

Quando nenhum `.agents/` de projeto é encontrado, ou a busca chega ao próprio diretório `.agents/` global, somente o resultado global é usado.

## Tabela de precedência {#precedence-table}

As linhas posteriores prevalecem. Mapas comuns são mesclados recursivamente; arrays, escalares e `null` substituem o valor anterior.

| Ordem | Camada | Regra |
|:-----:|-------|------|
| 1 | `oma-config.yaml` global| O OMA lê a configuração compartilhada em `.agents/oma-config.yaml`. |
| 2 | `oma-config.local.yaml` global| Um arquivo local inválido interrompe o carregamento da configuração. |
| 3 | `oma-config.yaml` do projeto | O `.agents/` de projeto mais próximo no diretório de trabalho ou acima dele. |
| 4 | `oma-config.local.yaml` do projeto| Um arquivo local inválido interrompe o carregamento da configuração. |
| 5 | `OMA_MODEL_PRESET` | Um valor não vazio substitui `model_preset` nesse processo. Um valor vazio é um erro. |

:::tip[Qual arquivo devo editar?]
O OMA lê a configuração compartilhada em `.agents/oma-config.yaml`. Em cada escopo, `oma-config.local.yaml` tem prioridade sobre `oma-config.yaml`. `oma doctor --profile` lista os arquivos que carregou em **Configuration sources**.
:::

Para uma substituição local do projeto, coloque apenas as folhas alteradas no arquivo local. Por exemplo, uma escolha local de modelo pode ficar fora do arquivo compartilhado:

```yaml
# .agents/oma-config.local.yaml
model_preset: claude
agents:
  backend:
    model: anthropic/claude-sonnet-5-6
```

Execute o comando no projeto para que o diretório `.agents/` mais próximo seja selecionado. Um arquivo local malformado falha de modo explícito; corrija-o ou remova-o antes de tentar novamente.

## Verifique sua configuração

```bash
oma doctor --profile                           # loaded files, resolved preset, per-role model and CLI
```

Execute `oma update` para migrar uma configuração CUE antiga. O OMA salva uma cópia dos arquivos originais e converte os ajustes editados se `cue` estiver disponível. Se a conversão falhar, o OMA preserva o arquivo antigo. Transfira os ajustes para o YAML compartilhado ou local correspondente.

| Sintoma ou mensagem | Causa | Correção |
|--------------------|-------|-----|
| `OMA_MODEL_PRESET must be non-empty` | A variável está exportada, mas vazia | `unset OMA_MODEL_PRESET` |
| `Unknown model_preset "..."` | Erro de digitação ou um nome definido na chave removida `custom_presets` | Use um preset citado na mensagem de erro |
| `Legacy preset name "..." is no longer valid` | Uma chave anterior à renomeação, como `claude-only` | Renomeie-a como a mensagem indica ou execute `oma update` |
| `[model-registry] User inline model "..." failed validation` | Uma entrada `models:` incompleta ou inválida | Consulte [Inclusão inline de slugs de modelos](/docs/guide/per-agent-models#inlining-model-slugs) |

## Valores padrão

| Chave | Padrão | Quando aplicado |
|-----|---------|--------------|
| `auto_update_cli` | `true` | Os dois arquivos estão ausentes ou a chave não existe |
| `serena.mode` | `bridge` | Os dois arquivos estão ausentes ou a chave não existe |
| `serena.auto_update` | `true` | Os dois arquivos estão ausentes ou a chave não existe |
| `telemetry` | `false` | Os dois arquivos estão ausentes ou a chave não existe |
| `vendor_auto_update` | não definido | Os dois arquivos estão ausentes ou a chave não existe; as configurações de atualização dos vendors ficam então como estão |
| `language` | `en` | Os dois arquivos estão ausentes ou a chave não existe |
| `model_preset` | Obrigatório | O template de projeto distribuído usa `auto`; o schema exige um valor não vazio. |
| `translation_voice` | `balanced` | Os dois arquivos estão ausentes ou a chave não existe |
| `timezone` | Fuso horário do sistema | Os dois arquivos estão ausentes ou a chave não existe |

## Justificativa da ordem de leitura

Edite `~/.oma/.agents/oma-config.yaml` (com `OMA_HOME` definido: `<OMA_HOME>/.agents/oma-config.yaml`)
para padrões válidos para todo o usuário. Os arquivos compartilhados/locais do projeto substituem esses padrões
sem herdar projetos ancestrais não relacionados. Uma seleção `none` no projeto
para memória semântica substitui a seleção global do AgentMemory.

## Observações {#notes}

- `language` em `oma-config.yaml` controla o idioma das respostas do agente. A instalação preserva um valor salvo nos modos interativo e sem supervisão. Instalações novas leem `LC_ALL`, `LC_MESSAGES` e depois `LANG`, recorrendo ao locale do runtime quando nenhum está definido. Sufixos regionais, de script e de encoding são mapeados para um idioma base compatível; locales sem suporte, `C` e `POSIX` usam `en`. Não há prompt de idioma. As mensagens de aviso de instalação e atualização usam o locale do sistema (`$LANG`).
- `auto_update_cli` usa as substituições do projeto antes dos padrões globais e fica habilitado por padrão quando nenhum escopo o define.
- `telemetry` (padrão `false`) é mapeado para o opt-out próprio de cada vendor, escrito por `oma install` / `oma update` / `oma link`: Claude usa `DISABLE_TELEMETRY` + `CLAUDE_CODE_DISABLE_FEEDBACK_SURVEY`, Gemini/Qwen usam `privacy.usageStatisticsEnabled`, Codex usa `analytics.enabled` + `feedback.enabled`, Grok usa `[features] telemetry` e Antigravity (agy) usa `enableTelemetry` em `~/.gemini/antigravity-cli/settings.json`. Definir `telemetry: true` ativa novamente a telemetria ao remover o opt-out do oma para esse vendor.
- `vendor_auto_update` não é definido por padrão, e o oma então não altera as configurações de atualização de nenhum vendor. `false` grava, em `oma install` / `oma update` / `oma link`, o opt-out de atualização do próprio vendor: Claude `env.DISABLE_AUTOUPDATER`, Codex `check_for_update_on_startup` e Qwen `general.enableAutoUpdate` na configuração do projeto; Grok `[cli] auto_update`, Kiro `app.disableAutoupdates`, opencode `update`, Kilo `autoupdate`, Kimi `[upgrade] auto_install` e Copilot `autoUpdate` na configuração de usuário de cada CLI, depois que essa CLI criar o diretório de configuração. `true` remove os opt-outs que o oma gravou. Antigravity, Cursor, pi, Command Code, ZCode e Hermes não têm opt-out em arquivo de configuração e não são alterados.
- `diagram` está aposentado e é ignorado: `archify` e `stack-diagram` agora são resolvidos diretamente como skills de agente upstream, sem comando CLI próprio e sem seção de configuração. Consulte [Motor de diagramas](/docs/guide/diagram-engine).
- `video.hyperframes.check_interval_min` limita a frequência das verificações de versão mais recente da toolchain HyperFrames por execução (`oma video compose`, `oma update`); as skills heygen-com/hyperframes são instalações da CLI de skills.
- `market` (`path|python|save_dir`) configura o engine `last30days` instalado por trás de `oma market`; `managed|channel|check_interval_min` estão obsoletos e são ignorados. Consulte o [Market Research](/docs/guide/market-research).
- O schema de runtime tipado cobre `providers`, `free`, `agents`, `models`, `vendors`, `session`, `docs` e as seções esparsas de skills. Os templates distribuídos também contêm blocos pertencentes ao consumidor, como `scm`, `memory`, `serena_reaper` e `mcp`; os consumidores são responsáveis pelas chaves aninhadas. Não deduza uma chave a partir desta lista; use a [Referência de configuração](/docs/guide/configuration-reference) e o guia da feature desse bloco.
- Editar `oma-config.yaml` diretamente é seguro. `oma install` e `oma update` usam substituição de campos no nível de regex e preservam chaves editadas pelo usuário que não gerenciam (por exemplo, substituições personalizadas em `agents:` e `session.quota_cap`).
- `oma update` também acrescenta chaves de nível superior que o template distribuído define, mas que faltam no seu arquivo (com os padrões do template), sob um marcador `# Added by oma update`. Chaves que você já tem nunca são modificadas: o conteúdo existente permanece byte a byte idêntico. Chaves que você apagou deliberadamente reaparecem com o padrão do template; defina o valor explicitamente em vez de apagar a chave para optar por não usá-la.
