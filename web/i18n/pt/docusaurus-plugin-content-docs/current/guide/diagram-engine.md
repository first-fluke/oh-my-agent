---
title: "Guia: Motor de diagramas (archify e stack-diagram)"
sidebar_label: Diagramas
description: "Como o oh-my-agent encaminha diagramas estruturais para a skill upstream tt-a1i/archify (com Mermaid como SSOT textual e alternativa de fallback) e pôsteres de stack tecnológica para Caru-ini/stack-diagram — nos dois casos apenas pelo roteamento de skills, sem comando oma próprio e sem chave de configuração."
---

# Motor de diagramas

`/architecture` (ADRs, recomendações e revisões) e `/explain` (sidecar archify opcional) podem produzir diagramas interativos. O artefato de `/architecture` sempre inclui um bloco **Mermaid** em Markdown: ele é a SSOT textual durável e comparável no Git. Por padrão, `/explain` desenha diagramas SVG inline.

Quando um diagrama HTML interativo é necessário, o oh-my-agent usa duas skills de agente upstream, no mesmo padrão de `oma-slide` (`ppt-master`) e `oma-explanation` (`Understand-Anything`) — **sem CLI `oma diagram` e sem chave de configuração `diagram:`**:

- **Rota estrutural — [archify](https://github.com/tt-a1i/archify)** (Apache-2.0, Node ≥ 18, zero dependências de runtime): transforma uma IR JSON tipada em um diagrama HTML interativo e validado (temas claro/escuro, pan-zoom, busca, rastreamento de relações, exportação PNG/SVG/WebM).
- **Rota stack — [stack-diagram](https://github.com/Caru-ini/stack-diagram)** (MIT, Python 3.9+, acesso à rede para os logos): transforma uma stack de produtos de fornecedores ou uma topologia de infraestrutura em um pôster HTML com os logos oficiais dos fornecedores.

Mermaid nunca é removido: ele continua sendo a SSOT textual nos artefatos Markdown. Os arquivos HTML das duas skills upstream são arquivos derivados que ficam ao lado: vinculados, nunca incorporados.

---

<a id="always-the-latest-archify--nothing-to-install"></a>
## Carregamento das skills upstream {#load-the-upstream-skills}

Você não instala nada. O agente usa uma cópia instalada para o seu runtime e, no caso do `archify`, também a pasta indicada em `ARCHIFY_HOME`. Caso contrário, ele carrega para a tarefa [a versão que a OMA revisou](../core-concepts/skills.md#skills-from-other-repositories). Ele lê o `SKILL.md` dessa pasta (`$SKILL_DIR`) e executa os scripts upstream a partir dali.

Quando a skills CLI recusa o `archify` por causa da própria auditoria de segurança, o agente só pergunta a você se você tiver citado `archify` pelo nome. Nos demais casos, você recebe o diagrama Mermaid.

---

## Escolha da rota {#route-selection}

O protocolo compartilhado está em `.agents/skills/_shared/conditional/diagram-engine.md`:

| Sinal (vale a primeira correspondência) | Rota |
|---|---|
| O prompt cita `archify` | estrutural (`archify`) |
| O prompt pede apenas Mermaid | estrutural (somente Mermaid) |
| O prompt cita `stack-diagram` ou pede logos de fornecedores | stack |
| A maioria dos nós são produtos ou serviços de fornecedores (AWS, Vercel, Postgres, Hono, …) e você quer a topologia de stack, infraestrutura ou implantação | stack |
| Limites, ordem de chamadas, fluxo de dados, ciclo de vida ou qualquer estrutura de ADR | estrutural (`archify` se puder ser resolvido, caso contrário Mermaid) |

---

## Rota estrutural (`archify` ↔ Mermaid) {#structural-route-archify--mermaid}

`/architecture` segue esta sequência quando uma decisão altera a estrutura:

1. Escreva primeiro o bloco Mermaid (sempre).
2. Carregue o `archify` como descrito acima. Se ele não estiver disponível ou se faltar Node.js ≥ 18, entregue apenas Mermaid e informe o motivo.
3. Leia `$SKILL_DIR/SKILL.md`, o schema correspondente e um exemplo e, em seguida, escreva `<artifact-stem>.archify.json` a partir do significado da topologia Mermaid.
4. Execute `validate` → reparar → `deliver` diretamente por `$SKILL_DIR/bin/archify.mjs` com `ARCHIFY_UPDATE_CHECK_DISABLED=1` (a skill não procura atualizações online):

```bash
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" validate architecture adr-auth.archify.json --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" deliver  architecture adr-auth.archify.json adr-auth.archify.html --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" visual-check adr-auth.archify.html --json   # optional; exit 2 = no Chrome
```

5. Reparo com limites: pare quando a especificação passar, quando a regra de convergência do archify for acionada, após 3 tentativas de reparo / 10 minutos (`/architecture`) ou 2 tentativas / 5 minutos (`/explain`), ou quando o mesmo diagnóstico se repetir. Rótulos semânticos nunca são apagados somente para passar.
6. Vincule o HTML ao lado do artefato Markdown: nunca o incorpore.

```mermaid
flowchart TD
  pick["Pick route in diagram-engine.md"] --> author["Author the Mermaid block"]
  author --> resolve{"archify skill resolves?"}
  resolve -->|no| mermaidOnly["Deliver Mermaid and report skip reason"]
  resolve -->|yes| spec["Author .archify.json from Mermaid using SKILL.md + schemas"]
  spec --> loop["validate and repair (bounded)"]
  loop -->|passes| deliver["deliver .archify.html"]
  loop -->|"bound or convergence reached"| keep["Keep Mermaid, leave .archify.json, report diagnostics"]
  deliver --> link["Link .archify.html from Markdown"]
```

### `/architecture` {#architecture}

Somente para decisões estruturais (limites, dependências e fluxo de dados). Saída ao lado do artefato Markdown em `docs/decisions/` ou `.agents/results/architecture/`:

```text
adr-notification-service.md            # Mermaid block + "Interactive:" link
adr-notification-service.archify.json  # frozen spec (kept even on failure)
adr-notification-service.archify.html  # delivered viewer
```

### `/explain` {#explain}

Opcional: peça isso no prompt (`/explain 640 with archify`). O contrato do próprio explainer (um único arquivo autocontido, com temas baseados em variáveis CSS) não permite incorporar um segundo documento HTML completo. Por isso, o agente resolve a skill upstream `archify` conforme `diagram-engine.md`, produz `{date}-{slug}.archify.html` (+ `.archify.json`) a partir do diagrama principal `flow` ou `sequence` do explainer (no máximo 2 tentativas / 5 minutos) e o vincula por uma âncora relativa simples. Uma skill ausente ou um sidecar com falha nunca impede o explainer.

---

## Pôsteres de stack (`stack-diagram`) {#stack-posters-stack-diagram}

Quando o diagrama é uma topologia de stack tecnológica ou de infraestrutura cujos nós são produtos de fornecedores (AWS, Vercel, Postgres, …) e você pede logos, `/architecture` segue a **rota stack**.

- Carregamento: como descrito acima. Se não for possível carregar a skill, o workflow recorre à rota estrutural e informa isso.
- Saída: `<artifact-stem>.stack.html` ao lado do artefato Markdown, vinculado na seção Diagram como `Stack: …`. O bloco Mermaid continua sendo a SSOT.
- Somente HTML. Os arquivos PNG e draw.io do upstream e sua verificação por captura de tela exigem Playwright + Chromium; o oma nunca os instala nem executa.
- O upload para a galeria do upstream (`share.py`) é ignorado, a menos que você peça explicitamente para publicar.
- Limites: 2 tentativas de build, 5 minutos no total; uma execução limpa de `build.py` é o critério de aceitação.

Diga "archify" no prompt para forçar a rota estrutural, ou "stack-diagram" / "with logos" para forçar a rota stack.

---

## Modos de falha {#failure-modes}

| Situação | Resultado |
|---|---|
| Não é possível resolver a skill upstream (offline, `bunx` ausente, Node/Python ausente) | O Mermaid (ou o HTML principal do `/explain`) é entregue, e o motivo da omissão ou da falha é informado |
| O `validate` do `archify` nunca converge | Mermaid continua sendo o diagrama entregue; o último `.archify.json` fica disponível para uma pessoa; os diagnósticos são informados literalmente |
| Chrome ausente para `visual-check` | Informado como `skipped`, nunca como aprovação |
| O `build.py` do `stack-diagram` falha após 2 tentativas ou 5 minutos | Mermaid continua sendo o diagrama entregue; o HTML de origem fica ao lado; o último erro é informado |

---

## Próximos passos {#next-steps}

- [Explicador de código](./code-explainer.md) — `/explain`, seu sidecar archify opcional e a rota `Understand-Anything`
- [Workflow `/architecture`](../core-concepts/workflows.md#architecture) — ADRs e revisões que carregam o bloco Mermaid
- archify upstream: [tt-a1i/archify](https://github.com/tt-a1i/archify)
- stack-diagram upstream: [Caru-ini/stack-diagram](https://github.com/Caru-ini/stack-diagram)
