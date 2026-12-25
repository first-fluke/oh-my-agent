---
title: "Guide : Moteur de diagrammes (archify et stack-diagram)"
sidebar_label: Diagrammes
description: "Comment oh-my-agent dirige les diagrammes structurels vers la compétence amont tt-a1i/archify (avec Mermaid comme SSOT textuel et solution de repli) et les posters de stack technique vers Caru-ini/stack-diagram — dans les deux cas par simple routage de compétences, sans commande oma dédiée ni clé de configuration."
---

# Moteur de diagrammes

`/architecture` (ADR, recommandations, revues) et `/explain` (sidecar archify facultatif) peuvent produire des diagrammes visuels interactifs. L’artefact `/architecture` inclut toujours un bloc **Mermaid** dans le Markdown : c’est le SSOT textuel durable, comparable dans git. `/explain` dessine par défaut des diagrammes SVG inline.

Lorsqu’un diagramme HTML interactif est nécessaire, oh-my-agent s’appuie sur deux compétences d’agent amont, selon le même modèle que `oma-slide` (`ppt-master`) et `oma-explanation` (`Understand-Anything`) — **sans commande `oma diagram` ni clé de configuration `diagram:`** :

- **Route structurelle — [archify](https://github.com/tt-a1i/archify)** (Apache-2.0, Node ≥ 18, aucune dépendance d’exécution) : transforme un IR JSON typé en diagramme HTML interactif et validé (thèmes sombre et clair, déplacement et zoom, recherche, traçage des relations, export PNG/SVG/WebM).
- **Route stack — [stack-diagram](https://github.com/Caru-ini/stack-diagram)** (MIT, Python 3.9+, accès réseau pour les logos) : transforme une stack de produits de fournisseurs ou une topologie d’infrastructure en poster HTML avec les logos officiels.

Mermaid ne disparaît jamais : il reste le SSOT textuel dans les artefacts Markdown. Les sorties HTML des deux compétences amont sont des fichiers dérivés placés à côté — liés, jamais intégrés.

---

<a id="always-the-latest-archify--nothing-to-install"></a>
## Charger les compétences amont {#load-the-upstream-skills}

Vous n’installez rien. L’agent utilise une copie installée pour votre runtime et, pour `archify`, aussi le dossier indiqué par `ARCHIFY_HOME`. Sinon, il charge pour la tâche [la version qu’OMA a relue](../core-concepts/skills.md#skills-from-other-repositories). Il lit `SKILL.md` dans ce dossier (`$SKILL_DIR`) et exécute les scripts amont à partir de là.

Lorsque la skills CLI refuse `archify` à cause de son audit de sécurité, l’agent ne vous interroge que si vous avez nommé `archify`. Sinon, vous recevez le diagramme Mermaid.

---

## Choix de la route {#route-selection}

Le protocole partagé se trouve dans `.agents/skills/_shared/conditional/diagram-engine.md` :

| Signal (la première correspondance l’emporte) | Route |
|---|---|
| L’invite nomme `archify` | structurelle (`archify`) |
| L’invite demande uniquement Mermaid | structurelle (Mermaid seul) |
| L’invite nomme `stack-diagram` ou demande des logos de fournisseurs | stack |
| La plupart des nœuds sont des produits ou services de fournisseurs (AWS, Vercel, Postgres, Hono, …) et vous voulez une topologie de stack, d’infrastructure ou de déploiement | stack |
| Frontières, ordre des appels, flux de données, cycle de vie ou toute structure d’ADR | structurelle (`archify` s’il peut être résolu, sinon Mermaid) |

---

## Route structurelle (`archify` ↔ Mermaid) {#structural-route-archify--mermaid}

`/architecture` suit cette séquence lorsqu’une décision modifie la structure :

1. Rédiger d’abord le bloc Mermaid (toujours).
2. Charger `archify` comme décrit plus haut. S’il est indisponible ou si Node.js ≥ 18 manque, livrer uniquement Mermaid et en indiquer la raison.
3. Lire `$SKILL_DIR/SKILL.md`, le schéma correspondant et un exemple, puis rédiger `<artifact-stem>.archify.json` d’après le sens de la topologie Mermaid.
4. Exécuter `validate` → réparer → `deliver` directement avec `$SKILL_DIR/bin/archify.mjs` et `ARCHIFY_UPDATE_CHECK_DISABLED=1` (la compétence ne cherche alors pas de mise à jour en ligne) :

```bash
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" validate architecture adr-auth.archify.json --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" deliver  architecture adr-auth.archify.json adr-auth.archify.html --quality showcase --json
ARCHIFY_UPDATE_CHECK_DISABLED=1 node "$SKILL_DIR/bin/archify.mjs" visual-check adr-auth.archify.html --json   # optional; exit 2 = no Chrome
```

5. Réparation bornée : arrêt lorsque la spécification passe, lorsque la règle de convergence d’archify se déclenche, après 3 tentatives de réparation / 10 minutes (`/architecture`) ou 2 tentatives / 5 minutes (`/explain`), ou lorsque le même diagnostic se répète. Les libellés sémantiques ne sont jamais supprimés uniquement pour réussir.
6. Lier le HTML à côté de l’artefact Markdown — ne jamais l’intégrer.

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

Uniquement pour les décisions structurelles (frontières, dépendances, flux de données). Sortie à côté de l’artefact Markdown sous `docs/decisions/` ou `.agents/results/architecture/` :

```text
adr-notification-service.md            # Mermaid block + "Interactive:" link
adr-notification-service.archify.json  # frozen spec (kept even on failure)
adr-notification-service.archify.html  # delivered viewer
```

### `/explain` {#explain}

Facultatif : demandez-le dans l’invite (`/explain 640 with archify`). Le contrat propre à l’explicateur (fichier unique autonome, thème par variables CSS) n’autorise pas l’intégration d’un second document HTML complet. L’agent résout donc la compétence amont `archify` selon `diagram-engine.md`, construit `{date}-{slug}.archify.html` (+ `.archify.json`) à partir du diagramme `flow` ou `sequence` principal de l’explicateur (dans la limite de 2 tentatives / 5 minutes) et le relie avec une ancre relative simple. Une compétence absente ou un sidecar en échec ne bloque jamais l’explicateur.

---

## Posters de stack (`stack-diagram`) {#stack-posters-stack-diagram}

Lorsque le diagramme est une topologie de stack technique ou d’infrastructure dont les nœuds sont des produits de fournisseurs (AWS, Vercel, Postgres, …) et que vous demandez des logos, `/architecture` emprunte la **route stack**.

- Chargement : comme décrit plus haut. Si la compétence ne se charge pas, le workflow se rabat sur la route structurelle et le signale.
- Sortie : `<artifact-stem>.stack.html` à côté de l’artefact Markdown, lié sous la section Diagramme sous la forme `Stack: …`. Le bloc Mermaid reste le SSOT.
- HTML uniquement. Les sorties PNG et draw.io de la source amont et sa vérification par capture d’écran nécessitent Playwright + Chromium ; oma ne les installe ni ne les exécute jamais.
- Le téléversement vers la galerie amont (`share.py`) est ignoré sauf si vous demandez explicitement une publication.
- Bornes : 2 tentatives de build, 5 minutes au total ; une exécution propre de `build.py` constitue le critère d’acceptation.

Écrivez « archify » dans l’invite pour forcer la route structurelle, ou « stack-diagram » / « with logos » pour forcer la route stack.

---

## Modes d’échec {#failure-modes}

| Situation | Résultat |
|---|---|
| La compétence amont ne peut pas être résolue (hors ligne, `bunx` absent, Node/Python absent) | Mermaid (ou le HTML principal de `/explain`) est livré et la raison de l’omission ou de l’échec est signalée |
| `validate` d’`archify` ne converge jamais | Mermaid reste le diagramme livré ; le dernier `.archify.json` est laissé à une personne ; les diagnostics sont rapportés textuellement |
| Chrome absent pour `visual-check` | Signalé comme `skipped`, jamais comme une réussite |
| `build.py` de `stack-diagram` échoue après 2 tentatives ou 5 minutes | Mermaid reste le diagramme livré ; la source HTML est laissée à côté et la dernière erreur est signalée |

---

## Étapes suivantes {#next-steps}

- [Explicateur de code](./code-explainer.md) — `/explain`, son sidecar archify facultatif et la route `Understand-Anything`
- [Workflow `/architecture`](../core-concepts/workflows.md#architecture) — ADR et revues qui portent le bloc Mermaid
- Source archify : [tt-a1i/archify](https://github.com/tt-a1i/archify)
- Source stack-diagram : [Caru-ini/stack-diagram](https://github.com/Caru-ini/stack-diagram)
