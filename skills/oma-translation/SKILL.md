---
name: oma-translation
description: Translate or revise localized UI strings and prose while preserving
  meaning, terminology, placeholders, and structure.
---

# Translation

Translate, review, or adapt text so that it reads as if it had been written in the target language, while everything exact stays exact: placeholders, code, links, formatting, terminology, and file structure.

## Steps

1. Settle the source, the target locale and its variant, the content type, and the mode: translate, review, or diff-sync. Mark what must not change first: placeholders, code, URLs, locale keys, and structural markers.
2. Load the one language profile that applies (below) and read the sibling translations and the glossary of the project. The configured `code_intelligence` tools show where a string is used; without them, plain search does.
   Long prose, documentation, marketing copy, mixed tables and code, and every review also need `resources/translation-rubric.md`. A short UI string with established siblings does not.
3. Choose the style pass by the **target** language; the source language and English code snippets do not count.

   | Text | Style pass |
   |---|---|
   | Product UI or landing page | `references/_shared/core/copy-review.md` |
   | English (`en` and its regional variants), more than about 500 words, or a style pass was asked for | `humanizer`, by `resources/style-skills.md` |
   | Korean (`ko` and its regional variants), under the same condition | `humanize-korean`, by `resources/style-skills.md` |
   | Shorter prose, and every other language at any length | `references/_shared/core/anti-ai-prose.md` with `resources/anti-ai-patterns.md` and the language profile |

   Record a chosen prose style with subject `translation.route-selection` per `references/_shared/runtime/route-selection.md`: the style skill, the target subtag that selected it, and `translation_voice`.
4. Draft by the translation method below.
5. Apply the style pass to the draft before the checks. It keeps facts, terminology, disclosures, and everything exact, and stays inside the scope of a review or a diff-sync. For product copy, read the localized page or flow with its siblings when you can; page order is reviewed only with that context. Layout and source copy change only when the user authorized it; otherwise report them as findings.
6. Run the checks, then deliver the translation, the patch, or the review, and name any limit of the context that matters.

Files change only when the user asked for it; otherwise the translation or the findings are the answer.

## Language profile loading

Resolve the BCP 47 primary subtag and load one profile, never that of another language as a substitute:

| Target | Profile |
|---|---|
| Korean | `resources/lang/ko.md` |
| Japanese | `resources/lang/ja.md` |
| Chinese | `resources/lang/zh.md`; resolve the declared variant |
| English | `resources/lang/en.md` |
| Other | None: use the shared guidance and mention that limit once |

A profile holds typography, register, and checks of its language, and wins over shared guidance. Add one from `resources/lang/_template.md` only when the task is to extend this skill.

## Translation method

1. Read for meaning, intended effect, and domain terms. Decide for each figurative expression: **interpret**, **substitute**, or **retain**. No new metaphor, and no intentional one removed, without a reason.
2. Take the register from the source, the audience, and the sibling translations. `translation_voice` in `.agents/oma-config.yaml` only sets rhythm and formality, and never overrides meaning or the norms of the target language:
   - `formal`: complete sentences, no fragments, formal register only.
   - `balanced` (default): what the content type calls for; fragments only in labels and table cells.
   - `interpreter`: punchy, audience first, spoken cadence; fragments where they are natural.
3. Rebuild the sentence in the target language. Change the word order, split or merge sentences, and drop implied subjects where that language calls for it.
4. Keep the author's style where it belongs: prose, dialogue, adaptation, or documentation that the user wrote. Match the rhythm and diction you can observe.

## Checks

- Every placeholder, code span, identifier, URL, and locale key is unchanged.
- Headings, links, table rows, list nesting, and code blocks keep their structure.
- Typography and register follow the profile; terminology and UI style match established siblings.
- Substantive content and reviews also pass the rubric: naturalness, accuracy, register, terminology, and technical integrity.

## Review mode

Review from evidence, not from the expectation that a draft is machine-translated. Zero findings is a valid result; do not rewrite a sound translation to have some. Show the original, the evidence, and a revision only when it is warranted, and separate:

- **Accuracy or safety defects**: changed meaning, broken placeholder, wrong term, wrong register.
- **Supported style findings**: a concrete problem in the target language, with the reason and a fix.
- **Preferences**: options that do not make the existing translation wrong.

## Batch and diff-sync work

Batch: read the whole set first, translate values only, and keep one decision on terminology and register. Check placeholders and keys across the set.

Diff-sync: find the counterpart of each source hunk by its heading and context, not by line number. Change only that section and leave everything else byte-identical. Report the sections updated, cosmetic hunks skipped, and decisions on terminology.

## Rules

- Meaning, protected syntax, and file structure come before style.
- Never add facts, opinions, stance, jokes, first person, emphasis, examples, citations, or personality.
- Add a note only for a real ambiguity or a cultural reference that this audience needs explained.
- Never claim a check that the source at hand cannot support.
- UI strings in `*.arb` files follow `references/_shared/rules/i18n-arb.md`: they are the only source, and generated files are not edited.
- A missing style skill may be fetched from upstream; reuse one that is installed or cached. Its intermediate files stay in a scratch folder.

## When it fails

- Meaning is ambiguous and changes the result: ask one precise question, or flag the choice.
- Target context is missing: use the register of the source and state the assumption.
- The literal wording conflicts with a convention of the project: follow the convention, and explain a difference that matters.
- A placeholder or the structure does not match: fix it before you deliver or apply anything.
- The style skill is unavailable: use the fallback in `resources/style-skills.md`, finish the translation checks, and say that the external pass did not run. Do not claim it did, or use the style skill of another language.

## Hand over

- i18n infrastructure, locale registration, key extraction, and date or plural APIs: the skill that owns the code.
- What to load, and when: `references/_shared/core/context-loading.md`.