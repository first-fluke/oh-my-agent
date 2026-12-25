---
title: "Guide : Workflows de contenu et de recherche"
sidebar_label: Vue d’ensemble
description: Choisir le bon parcours oh-my-agent, avec ses prérequis, pour l’extraction PDF, HWP et Office, la voix, la recherche scientifique et web, les diapositives, les images, la vidéo, les explications de code, les diagrammes, l’étude de marché, les récapitulatifs, la traduction et la rédaction académique.
---

# Workflows de contenu et de recherche

Ce guide achemine les travaux documentaires, audio, de recherche, multimédias et de présentation vers la capacité qui en est responsable. Commencez par l’artefact dont vous avez besoin, puis utilisez le plus petit point d’entrée de commande ou de compétence qui produit un résultat révisable. Les capacités qui disposent de leur propre guide y renvoient dans la dernière colonne ; les autres sont traitées sur cette page.

| Besoin | Point d’entrée | Prérequis | Premier résultat | Guide |
|---|---|---|---|---|
| Extraire un PDF | compétence `oma-pdf`, ou les commandes `uvx opendataloader-pdf` ci-dessous | `uv` (pour `uvx`), Java 11+ ; Bun pour les scans en coréen et en anglais | Markdown, texte, JSON ou court rapport d’extraction | [ci-dessous](#extract-pdf-content) |
| Extraire des fichiers HWP, Word, Excel ou PowerPoint | compétence `oma-hwp` et `bunx kordoc@latest` | Bun | Markdown ou JSON/chunks structuré | [ci-dessous](#extract-hwp-family-documents) |
| Lire ou transcrire de l’audio | `/oma-voice`, `oma voice` | Application Voicebox sur `127.0.0.1:17493`, ou VoiceStudio sur `127.0.0.1:3900` | Audio avec manifeste, ou `transcript.md` avec manifeste | [ci-dessous](#generate-speech-or-transcribe-audio) |
| Trouver et valider des articles | `oma scholar` | aucun ; `S2_API_KEY`, `OPENALEX_API_KEY` facultatifs | Résultats de recherche, sidecar récupéré ou rapport de lint | [ci-dessous](#search-and-validate-scholarly-material) |
| Rechercher sur le web ou récupérer une page | compétence `oma-search`, `oma search` | Chrome, Python `curl_cffi`, `yt-dlp`, `gh` facultatifs (à vérifier avec `oma search doctor`) | JSON sur stdout | [Commandes CLI : search](../cli-interfaces/commands.md#search) |
| Construire une présentation | compétence `oma-slide` et `oma slide` | Chrome, ou `OMA_CHROME_PATH` | Diapositives HTML validées et exports facultatifs | [ci-dessous](#slides-and-presentations) |
| Générer des images | compétence `oma-image`, `oma image generate` | l’un de `POLLINATIONS_API_KEY`, `codex login` ou un `agy` connecté | Images avec `manifest.json` sous `.agents/results/images/` | [Génération d’images](./image-generation.md) |
| Réaliser une vidéo courte, explicative ou de démonstration | `/video`, `oma video` | Node.js 22+, FFmpeg, puis `oma video doctor --install` | Un répertoire d’exécution sous `.agents/results/videos/` ; un MP4 après `oma video render` | [Génération de vidéos](./video-generation.md) |
| Expliquer un changement ou un sujet en une page | `/explain`, `oma explain` | git pour le mode changement ; `gh` pour les références de PR | HTML autonome sous `.agents/results/explain/` | [Explication de code](./code-explainer.md) |
| Graphe de connaissances interactif d’une base de code ou d’un wiki | `/explain` (route `understand-anything`) | `.ua/knowledge-graph.json` existant pour les requêtes ; Bun (et Node.js 22+) pour compiler le plugin | Graphe de connaissances sous `.ua/`, guide d’onboarding, superposition des diffs ou tableau de bord sur `127.0.0.1` | [Explication de code](./code-explainer.md#interactive-knowledge-graphs-understand-anything-route) |
| Diagramme d’architecture interactif | `/architecture` (route structurelle) | Node.js 18+ | Bloc Mermaid, plus `.archify.html` issu de la compétence amont `archify` | [Moteur de diagrammes](./diagram-engine.md) |
| Poster de stack technique avec logos des fournisseurs | `/architecture` (route stack) | Python 3.9+, réseau pour les logos | Bloc Mermaid, plus `.stack.html` issu de la compétence amont stack-diagram | [Moteur de diagrammes](./diagram-engine.md#stack-posters-stack-diagram) |
| Étude de marché communautaire | compétence `oma-market`, `oma market` | Python 3.12+ | Un brief sous `.agents/results/market/` | [Étude de marché](./market-research.md) |
| Résumer des conversations d’agents | `/recap`, `oma recap` | aucun | JSON de récapitulatif depuis le CLI ; récapitulatif Markdown daté depuis `/recap` | [ci-dessous](#recap-agent-conversations) |
| Réviser des textes produit | `/unslop` | compétence `oma-unslop` | Constats ou texte révisé | [Révision des textes](../core-concepts/workflows.md#unslop) |
| Traduire ou réviser une prose localisée | compétence `oma-translation` | aucun | Texte dans la langue cible ou revue fondée sur les preuves | [ci-dessous](#translate-or-review-localized-content) |
| Rédiger ou auditer une prose académique | compétence `oma-academic-writing` | aucun | Brouillon, révision ou rapport de conformité avec une Claim-Evidence Map | [ci-dessous](#draft-or-audit-academic-writing) |

Les noms de commande `oma` de cette page sont des commandes publiques enregistrées. `uvx`, `bunx` et `bun` sont des outils de conversion externes documentés par leurs compétences propriétaires. Les autres [compétences](../getting-started/glossary.md#skill) sont des points d’entrée en langage naturel ou en commande slash ; il n’existe pas de commande autonome `oma pdf`, `oma hwp`, `oma translation` ou `oma academic-writing`.

## Extraire le contenu PDF {#extract-pdf-content}

Utilisez la compétence `oma-pdf` lorsque l’entrée est un PDF et que la sortie doit fournir une structure lisible à une personne, à un LLM ou à un pipeline de récupération. La compétence sonde la couche de texte avant de choisir une extraction standard ou balisée, ou une voie OCR pour un scan.

Pour vérifier rapidement la couche de texte, affichez une petite plage de pages sans créer de fichier de sortie :

```bash
uvx opendataloader-pdf "<input.pdf>" -f text --pages 1-3 --to-stdout -q
```

Pour extraire en Markdown :

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf "<input.pdf>" --format markdown --output-dir "$OUT"
```

Choisissez une plage avec `--pages` pour les documents volumineux. Si la couche de texte est lisible, restez sur l’extraction standard. Si une structure balisée est présente mais que l’ordre de lecture est mauvais, réessayez avec `--use-struct-tree` ; pour les tableaux brisés, essayez kordoc (`--ocr-mode off`), `--table-method cluster` ou `--markdown-with-html` avant de passer à l’OCR.

Sans Java ni `uv`, un PDF avec du texte se convertit quand même avec kordoc. Il peut perdre des titres et mélanger l’ordre du texte sur les pages à plusieurs colonnes et encadrés ; utilisez donc la voie Java dès que possible. Gardez `--ocr-mode off` : une fois le modèle OCR téléchargé, le réglage par défaut lit aussi les images et peut prendre 100 secondes au lieu de 1,5.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode off
```

Pour un PDF numérisé ou fondé sur des images, vérifiez d’abord la langue. kordoc lit les scans en coréen et en anglais sans serveur. Pour les autres écritures, il produit un texte illisible et se termine pourtant avec succès. Le texte coréen perd beaucoup d’espaces entre les mots.

```bash
bunx kordoc@latest "<input.pdf>" -o "<output.md>" --table-format gfm --ocr-mode on
```

Pour toute autre écriture, ou pour les formules et les descriptions d’images, démarrez le serveur hybride puis lancez le convertisseur hybride :

```bash
# Terminal 1: leave this local server running while the conversion runs.
uvx --from "opendataloader-pdf[hybrid]" opendataloader-pdf-hybrid \
  --port 5002 --force-ocr --ocr-lang "ja,en"
```

Dans un second terminal, définissez le répertoire de sortie et lancez le convertisseur :

```bash
OUT=".agents/results/pdf/<document>"
uvx opendataloader-pdf --hybrid docling-fast --hybrid-mode full \
  "<input.pdf>" --format markdown --output-dir "$OUT"
```

L’artefact réussi est le fichier Markdown ou texte du répertoire de sortie sélectionné, accompagné du nombre de pages et des éventuelles notes de qualité. Les PDF chiffrés nécessitent une copie déverrouillée ou un mot de passe. Les fichiers volumineux peuvent nécessiter des plages de pages et répertoires de sortie distincts afin que des exécutions répétées n’écrasent pas le même basename. Ne traitez pas les suppositions de l’OCR comme des faits de la source ; signalez les tableaux incertains ou manquants.

## Extraire les documents HWP et Office {#extract-hwp-family-documents}

Utilisez `oma-hwp` pour les fichiers `.hwp`, `.hwpx`, `.hwpml`, `.docx`, `.xlsx` et `.pptx`. La compétence exécute `kordoc` via Bun et écrit chaque tableau sous forme de tableau GFM à barres verticales. Elle lit ces fichiers sans les créer ni les modifier ; un PPTX destiné à devenir un deck relève d’`oma-slide`.

```bash
OUT=".agents/results/hwp/<document>.md"
bunx kordoc@latest "<input.hwp>" -o "$OUT" --table-format gfm
```

Utilisez un répertoire de sortie explicite pour un lot :

```bash
bunx kordoc@latest "./incoming/*.hwpx" -d ".agents/results/hwp" --table-format gfm
```

La sortie par défaut est Markdown. Pour un AST structuré, utilisez `bunx kordoc@latest "<input.hwp>" --format json` ; pour des fragments orientés récupération, utilisez `--format chunks`. Les options de conversion `--dedupe-headers`, `--keep-empty-cols` et `--inline-images` contrôlent les cas courants de tableaux et d’images. Vérifiez les titres, tableaux imbriqués ou fusionnés, listes, images, notes de bas de page et liens du résultat avant de le transmettre à une autre compétence.

`bun` et `bunx` sont des prérequis ; la première exécution installe environ 400 Mo. Une sortie vide peut indiquer un contenu sous forme d’image numérisée ; relancez avec `--ocr-mode on`, qui intègre l’OCR coréen et anglais et télécharge un modèle d’environ 18 Mo à la première utilisation. Pour un document HWP protégé par mot de passe, transmettez celui-ci dans `KORDOC_PASSWORD` ; un fichier Office verrouillé ne peut pas être ouvert. Un contenu limité par DRM peut rester incomplet. Les entrées PDF relèvent d’`oma-pdf`.

## Générer de la parole ou transcrire de l’audio {#generate-speech-or-transcribe-audio}

`oma voice` transforme un texte en fichier WAV et un fichier audio en transcription, avec l’application locale Voicebox ou un backend VoiceStudio :

```bash
oma voice say "The build is ready for review." --profile narrator --output-file done.wav
oma voice transcribe ~/Downloads/standup.m4a --output-file standup.md
```

Dans un agent, `/oma-voice` choisit la voix, pose les questions nécessaires et lance ces commandes :

```text
/oma-voice "The build is ready for review."
/oma-voice --profile prof_warm_korean "다음 단계 진행 준비됐어요"
/oma-voice transcribe ~/Downloads/standup.m4a
```

La parole nécessite un profil vocal ; la transcription, non. Voicebox découpe lui-même les longs textes : on peut envoyer jusqu’à 50 000 caractères tels quels. Un fichier audio est produit sans être lu ; seule une notification est prononcée à voix haute. La transcription accepte un audio allant jusqu’à 30 minutes. Les deux commandes écrivent un manifest et, sans `--output-file`, placent le résultat sous `.agents/results/voice/` ; les options sont décrites sous [`oma voice`](../cli-interfaces/commands.md#voice). Le mode notification reste normalement dans Voicebox Captures et n’écrit pas de fichier audio local.

Les notifications et les nouvelles voix passent par l’endpoint MCP local de Voicebox, `http://127.0.0.1:17493/mcp`. Une configuration de première utilisation enregistre Voicebox auprès de l’agent et l’application de bureau Voicebox fournit les profils vocaux. La compétence découvre les vrais noms d’outils MCP avec `tools/list`, puis utilise `voicebox_speak` et `voicebox_list_profiles`. S’il n’y a aucun profil, créez-en un dans Voicebox ou demandez à l’agent d’en concevoir un (cloner une voix exige l’autorisation de son propriétaire). Si le serveur est indisponible, vérifiez l’endpoint de santé local et redémarrez Voicebox avant de réessayer.

Pour utiliser [VoiceStudio](https://github.com/debpalash/VoiceStudio) à la place, définissez `voice.backend` sur `voicestudio` dans `.agents/oma-config.yaml`, ou laissez `auto` pour utiliser VoiceStudio chaque fois que Voicebox n’est pas lancé. La compétence charge la compétence amont `voicestudio`, utilise les identifiants de profil VoiceStudio et demande confirmation avant de cloner ou de concevoir une voix, ou de télécharger un modèle. La narration de `oma video` suit le même réglage.

## Rechercher et valider des ressources scientifiques {#search-and-validate-scholarly-material}

Utilisez le CLI `oma scholar` pour les sidecars Knows et les métadonnées d’articles. search et resolve sont des opérations de découverte ; `get` récupère un enregistrement ou une section choisie ; `lint` est la porte de partage.

```bash
oma scholar search "vision language action" --limit 10
oma scholar search --year-min 2024 "vision language action"
oma scholar resolve "Attention Is All You Need"
oma scholar get "10.48550/arXiv.1706.03762"
oma scholar get --section statements "knows:generated/reconvla/1.0.0"
oma scholar cite "10.1109/CVPR.2016.90" --style apa
oma scholar lint paper.knows.yaml
oma scholar lint --lenient paper.knows.yaml
oma scholar lint --fail-on-warning paper.knows.yaml
```

`search` interroge Knows et OpenAlex ensemble, et Semantic Scholar quand OpenAlex n’a aucun résultat. `--section` peut demander `statements`, `evidence`, `relations`, `artifacts` ou `citation`. Utilisez `--lenient` lorsque des références croisées pendantes sont attendues pendant l’assemblage local ; utilisez `--fail-on-warning` pour une porte CI stricte. Un résultat de recherche ou un sidecar récupéré constitue une preuve de découverte, pas une affirmation que l’article soutient chaque conclusion. Générez ou révisez un sidecar dans l’agent, puis lancez `oma scholar lint` avant de le partager. `cite` produit une référence BibTeX, APA ou IEEE (`--style`) pour un DOI ou `arXiv:<id>` à partir de la notice de son agence DOI ; un champ absent de la notice est omis.

Si un service distant expire, réessayez une requête plus large ou autorisez le repli du CLI ; `--always-fallback` interroge Semantic Scholar même lorsque OpenAlex renvoie des résultats. Un 429 de Semantic Scholar peut être une limite du pool anonyme ; réessayez plus tard, ou définissez `S2_API_KEY`. Sans clé, OpenAlex autorise environ 100 recherches par jour, partagées par tous ceux qui utilisent votre adresse IP ; une `OPENALEX_API_KEY` gratuite vous en donne 1 000 à vous seul. Si un sidecar contient une erreur d’énumération de provenance, utilisez `tool`, `person` ou `org` ; si des avertissements de densité des relations persistent, ajoutez uniquement les relations de preuve prises en charge lorsque la source les justifie.

## Diapositives et présentations {#slides-and-presentations}

Utilisez `oma-slide` lorsque le livrable est une présentation sur une scène fixe. La compétence d’écriture produit des fragments HTML en 1920×1080 ; le CLI valide la géométrie, assemble le deck et l’exporte.

```bash
DECK_DIR=".agents/results/slides/<session-id>"
oma slide create --output-dir "$DECK_DIR"
# author slide-01.html and meta.json in "$DECK_DIR"
oma slide validate --workspace "$DECK_DIR" --output json
oma slide preview --workspace "$DECK_DIR"
oma slide bundle --workspace "$DECK_DIR"
```

Exportez uniquement après validation :

```bash
oma slide export pdf --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pdf"
oma slide export png --workspace "$DECK_DIR" --output-dir "$DECK_DIR/out/png" --resolution 1080p
oma slide export pptx --workspace "$DECK_DIR" --output-file "$DECK_DIR/out/deck.pptx"
```

Utilisez `--slide <file>` pour une vérification sur une seule diapositive et `--report-file <path>` avec une sortie JSON lorsqu’un autre processus a besoin des résultats. `slide import pptx <file>` démarre un workflow d’importation ; `slide asset fetch-video <url>` télécharge un élément vidéo ; `slide style list|preview|get <slug>` examine les styles. La validation et l’export nécessitent Chrome/puppeteer ; définissez `OMA_CHROME_PATH` lorsque l’exécutable n’est pas détectable. Si la validation ne converge pas après trois itérations d’auto-correction, utilisez les problèmes de géométrie signalés pour modifier le fragment concerné.

Dans un PPTX, le texte se trouve dans des zones de texte au-dessus d’une image de chaque diapositive ; vous pouvez donc le modifier. Un texte reste dans l’image lorsqu’une zone de texte n’aurait pas l’aspect de la diapositive : texte tourné, rogné, masqué, ombré, justifié ou en dégradé, texte de droite à gauche, et texte dans un SVG, un canvas ou un `content` CSS. Les formes, les graphiques et les puces font toujours partie de l’image. L’export affiche combien de textes sont modifiables, combien sont restés dans l’image et quelles polices ils utilisent. Un ordinateur sans ces polices en affiche une autre : les lignes s’allongent ou se coupent ailleurs. Installez-y les polices, ou exportez avec `--pictures-only`, qui laisse tout le texte dans les images.

### PowerPoint modifiable (route native-pptx)

Lorsque le livrable doit être un fichier PowerPoint modifiable, `oma-slide` bascule sur sa route `native-pptx`. La même route remplit ou modifie un PPTX existant en conservant sa conception, transforme un PDF, DOCX, XLSX ou une URL en deck, construit une marque, un style, une mise en page ou un modèle de deck réutilisable, et produit un PPTX ou un MP4 narré. Les decks web, animés et Canva restent sur la route HTML ci-dessus.

La route exécute la compétence amont [ppt-master](https://github.com/hugohe3/ppt-master) (MIT, par Hugo He) sans la modifier. `oma-slide` utilise la copie installée pour votre environnement ; sinon elle charge pour la tâche [la version qu’OMA a relue](../core-concepts/skills.md#skills-from-other-repositories).

ppt-master rédige des pages SVG et exporte des formes DrawingML natives, des zones de texte, des graphiques et des tableaux, de sorte que le PPTX arrive dans le dossier `exports/` du projet sous `.agents/results/slides/<session-id>/`. Ses scripts Python ont besoin des paquets listés dans le `requirements.txt` de la compétence ; `oma-slide` demande confirmation avant de les installer dans un environnement virtuel `uv`. Si vous refusez, elle propose la route HTML à la place. Les images IA de cette route sont générées avec `oma-image`, et les portes ainsi que l’écran de confirmation propres à ppt-master décident du reste du flux.

## Récapituler les conversations d’agents {#recap-agent-conversations}

Utilisez `/recap` (ou demandez un récapitulatif à l’agent) pour des synthèses de travail fondées sur les preuves ; il exécute `oma recap` pour collecter l’historique. Une date calendaire et une fenêtre glissante sont des entrées différentes :

```bash
# A calendar day
oma recap --date "$(date +%F)" --json

# A week or any range of days, both ends included
oma recap --since 2026-12-21 --until 2026-12-25 --json

# A rolling 24-hour window ending now
oma recap --json

# A rolling multi-day window, capped at 30 days
oma recap --window 7d --tool claude,codex --json
```

Ces commandes affichent l’historique collecté (texte de terminal par défaut, JSON avec `--json` ou diagramme de Gantt Mermaid avec `--mermaid`), et `--graph` ouvre à la place un graphe interactif dans le navigateur ; le CLI lui-même n’écrit aucun fichier. `/recap` enregistre le récapitulatif Markdown sous `.agents/results/recap/`, normalement sous la forme `{date}.md` pour un récapitulatif quotidien ou `{start-date}~{end-date}.md` pour une plage. Le récapitulatif regroupe par contenu de travail, distingue le travail demandé et en cours du travail terminé et consigne l’historique manquant des outils. Utilisez `--top` ou `--sort` lorsque le rapport doit être plus ciblé. Si le CLI est indisponible, la compétence peut utiliser le repli documenté de l’historique Claude, mais la couverture réduite de la source doit être indiquée.

Utilisez `oma retro` pour une rétrospective technique fondée sur git. Elle répond à une question différente d’un récapitulatif de conversation et peut comparer des fenêtres adjacentes avec `--compare`.

## Traduire ou réviser du contenu localisé {#translate-or-review-localized-content}

Utilisez `oma-translation` pour les chaînes d’interface, la documentation, les rapports, le texte marketing ou la prose académique. Invoquez-la en langage naturel ou avec le point d’entrée de compétence `/oma-translation` ; il n’existe pas de commande publique `oma translation`.

Donnez à la compétence la source, la locale cible, le type de contenu et indiquez s’il s’agit d’une traduction, d’une revue ou d’une synchronisation avec un diff source. Elle charge un profil linguistique correspondant depuis les ressources de la compétence lorsqu’il existe, conserve les placeholders, liens, structure Markdown et syntaxe protégée, puis suit les traductions sœurs et le glossaire du projet. Pour un document long ou une revue, elle applique aussi le rubric de traduction. Si aucun profil cible n’existe, elle utilise les règles partagées et signale cette limite une fois.

Pour la documentation, traduisez la page anglaise stable après la mise en place de ses ancres et exemples de commandes. Gardez les noms de CLI, flags, chemins, variables d’environnement et blocs de code exacts ; traduisez l’explication autour et vérifiez la structure de la page cible par rapport à l’anglais. Une signification ambiguë dans la source doit être signalée plutôt que devinée silencieusement.

## Rédiger ou auditer une écriture académique {#draft-or-audit-academic-writing}

Utilisez `oma-academic-writing` pour les essais, rapports, revues de littérature, analyses, synthèses exécutives, conclusions et révisions, rédigés dans la langue de remise. Sélectionnez un mode et fournissez la grille ou les contraintes de source :

```text
Draft a literature review in draft mode from these sources. Include a Claim-Evidence Map.
Revise this section in revise mode against the quoted rubric below.
Review this draft in review mode and return the compliance report with recommended fixes.
```

`draft` renvoie la prose, des Writing Notes et une Claim-Evidence Map. `revise` renvoie les blocs original et révisé ainsi que les changements concrets. `review` renvoie les constats PASS/FAIL pour la structure des phrases, les verbes, le hedging, la spécificité, les motifs anti-IA, la clarté des paragraphes, le rythme et l’alignement des claims et des preuves. La compétence lit entièrement un brouillon existant pour revise/review, affaiblit ou retire les claims non étayés et rédige dans la langue dans laquelle le travail est rendu.

Utilisez `oma scholar` pour découvrir les sources et les preuves sidecar avant de rédiger. Si une citation ou une grille manque, marquez le claim comme en attente ou demandez la contrainte manquante ; ne comblez pas le manque avec une source inventée. Renvoyez la prose avec sa carte des preuves ou son rapport d’audit, afin que les lecteurs puissent retracer ses claims.

## Liste de récupération

| Symptôme | Action suivante |
|---|---|
| La sortie est vide ou structurellement déformée | Vérifiez le type d’entrée, puis choisissez le mode balisé, tableaux ou OCR pour les PDF ; pour HWP et Office, vérifiez Bun et retraitez les pages composées uniquement d’images avec `--ocr-mode on`. |
| Une compétence locale ne peut pas se connecter | Vérifiez le service ou CLI local propriétaire (`Voicebox`, `Chrome`, `uvx`, `bunx`) avant de modifier la demande de contenu. |
| Un résultat de recherche est pauvre | Élargissez la requête, examinez l’état du repli/de la source et conservez l’incertitude dans le rapport. |
| Un export de diapositive échoue | Lancez `oma slide validate --workspace <dir> --output json`, corrigez les problèmes de géométrie ou de police, puis exportez à nouveau. |
| Un récapitulatif exagère l’achèvement | Revérifiez les reçus et les artefacts ; une invite ou un appel d’outil seul ne constitue pas une preuve d’achèvement. |
| Une traduction modifie la syntaxe du code | Restaurez les noms protégés et relancez les vérifications de structure avant de réviser la prose. |
| La prose académique contient des claims non étayés | Supprimez ou nuancez le claim, ajoutez des preuves via le parcours scholar et relancez la Claim-Evidence Map. |

## Étapes suivantes

- [Génération d’images](./image-generation.md), [Génération de vidéos](./video-generation.md), [Explication de code](./code-explainer.md), [Moteur de diagrammes](./diagram-engine.md) et [Étude de marché](./market-research.md) — les guides des capacités du tableau ci-dessus
- [Commandes CLI](../cli-interfaces/commands.md) et [Options CLI](../cli-interfaces/options.md) — les chemins CLI enregistrés complets et les alias d’options
- [Référence de configuration](./configuration-reference.md) — les sections de configuration `pdf`, `hwp`, `voice` et `scholar`
