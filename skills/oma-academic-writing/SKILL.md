---
name: oma-academic-writing
description: Draft and revise academic prose against a rubric, evidence, and
  citation requirements. Use for essays, reports, literature reviews, or
  academic style audits.
---

# Academic writing

Drafts, revises and reviews academic prose in the language in which the work is submitted. Every claim maps to evidence that a reader can check; style comes after that.

## Modes
- `draft`: section heading, drafted prose, Writing Notes (sentence mix, key verbs, anti-AI flags resolved, paragraph lengths) and the Claim-Evidence Map.
- `revise`: the original block, the revised block, and a list of the specific changes (verbs, structure, anti-AI fixes). Needs an existing draft.
- `review`: a PASS/FAIL Compliance Report across Sentence Structure, Verb Quality, Anti-AI, Specificity, Hedging, Paragraph Clarity, Rhythm/Burstiness, and Claim-Evidence Alignment, with recommended fixes. Needs an existing draft.

When request and material do not fit, such as a review of a text that is not there, confirm the mode before you write.

## Steps
1. **Read** the draft in full, and the rubric, brief or limits that came with it. Without a draft there has to be a rubric or a constraint, and the source data and citations you may use are confirmed first. A missing rubric does not block a revision or a review: keep to the requested scope. Take the submission language from the brief; ask only when the brief does not show it. The register is formal academic prose, for English in American spelling (en-US).
2. **Plan** each paragraph as Topic-Support-Conclude, and mark where weak evidence or a vague claim needs a hedge or a more precise verb. Read only what the section needs: `resources/sentence-structure-reference.md` for rhythm, openers and the paragraph model, `resources/academic-verb-guide.md` for a verb that is vague or says more than its evidence, `resources/hedging-guide.md` where certainty is material to a claim. An abstract follows `resources/abstract-guide.md`: motivation, approach, measured results, and a supported contribution within the venue's format.
3. **Draft** by that plan and the rules below.
4. **Audit** with `references/_shared/core/anti-ai-prose.md` and `resources/anti-ai-checklist.md` together. In `draft` and `revise`, fix the defects you can support. In `review`, quote the passage, name the defect and recommend a local fix, without a full rewrite or an estimate of AI authorship. When the same flag survives one fix, restructure the two sentences around it instead of changing words again.
5. **Reverse-outline** the section and build the Claim-Evidence Map, a table of Claim / Evidence / Status with one row per major claim. A row from `oma-scholar` puts its source, DOI and quoted sentence under Evidence.
6. **Polish** cohesion, specificity, word count, rhythm and paragraph lengths, and answer in the format of the mode. Over the word count, cut filler adverbs and redundant qualifiers; under it, add supporting evidence. Then audit again.

What cannot be finished leaves with explicit `needs evidence` / `pending citation` markers, and the report says which audit items are still at risk. Stop only at a real blocker: source data that is required but unavailable, or limits that contradict each other.

## Rules
- Never fabricate data, statistics, or citations. Build a reference entry from its record (`oma scholar cite <doi> --style apa|ieee|bibtex`), not from memory.
- Each claim has its evidence in the map. Otherwise add the citation, weaken the claim to what the evidence carries, or remove it.
- Quote a rubric constraint before you judge by it, and apply it exactly as written: never combine distinct rules into a new one. Quote an ambiguous line back to the user and ask. Without a rubric, judge prose and evidence against the requested scope and invent no criteria.
- Choose verbs for their exact meaning and support. A common verb stays when it is accurate and natural; replace a vague one only when the new wording names the action, method, result or evidence without inflating the claim.
- Hedges match the evidence, by the evidence-level table of `resources/hedging-guide.md` and its limits on intensifiers and first-person opinion markers. No double hedges.
- Repeated structure and sentence length are judged in context. Change the rhythm where that helps clarity or emphasis; no quotas of sentence types, no rewrite of clear prose, and no paragraph added only to vary the length.
- Counts of words trigger a look at the context, not an automatic replacement: precise terms stay, with the evidence and register exceptions of the academic checklist. That checklist also asks for literal statements where the shared guide speaks of mannered prose.
- Punctuation and headings follow `resources/anti-ai-checklist.md`. No didactic disclaimers (`It is important to note`), no summary phrases (`In summary`, `Overall`).
- The word lists, transitions, and verb and hedge wordings in `resources/` are English. In another language, draft, audit and revise in that language: the same tests with the conventions of the language and the discipline, and with `../oma-translation/resources/lang/{code}.md` for its typical prose defects where a profile exists.
- Write to the user's file or inline. The files in `resources/` stay as they are.

## Hand over
A handoff is a note to the user or the workflow; this skill starts no other one.
- Finding sources: this skill does not search. For a structural gap in the citations, ask `oma-scholar` for one row per claim: Claim | Source (authors, year, title) | DOI | Sentence that supports it.
- Translation, or an English text that is also needed in another language: `oma-translation`, once the draft is finished. A paper in one other language starts in that language.
- Code documentation, README or API reference: the skill of that domain (`oma-frontend`, `oma-backend`, `oma-mobile`, `oma-db`). Chat and marketing copy need no skill.

What to load, and when: `references/_shared/core/context-loading.md`.