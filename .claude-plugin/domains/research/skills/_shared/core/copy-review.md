# Copy review

Use this pass for new or changed product copy and for requested copy reviews. Work in the target language and follow the product's terminology and register.

## Scan

Write down the reader, the decision or action on this screen, and what the source actually supports. Review the page in reading order, then inspect individual strings. Include navigation, headings, evidence links, calls to action, labels, and states such as errors and empty views when they are in scope. If available, use the rendered page and its accessible names. Keep a source-only finding scoped to what the source shows.

## Rewrite

Use these stable rule IDs in findings when helpful. Keep IDs when revising the rules and leave gaps if retiring one.

| ID | Check | Edit |
|---|---|---|
| COPY-1 | Can this reader find the benefit and next action without reading repeated navigation, sections, badges, or implementation details? | Keep one useful home for each topic. Put the main action where it is needed and secondary evidence behind a descriptive link. Keep navigational landmarks, skip links and repeated actions that serve distinct needs. Remove visible placeholders and redundant demo badges from customer copy. Keep a clear demo label where readers could mistake it for a live feature. Put meaningful implementation detail in developer documentation when in scope. Preserve technical behavior and non-visible metadata. |
| COPY-2 | Do neighboring headings all use the same split-clause rhythm, or do link titles read like sentences explaining why to click? | Name each section's concrete subject or action. In Korean, check comma-balanced headlines across the page and read the headings together. Shorten evidence links to describe the actual destination, keeping any detail needed to distinguish similar reports. Preserve punctuation that helps comprehension, exact technical syntax, and accessible link meaning. |
| COPY-3 | Do caveats, approval steps, or parenthetical explanations crowd out what the reader can do? | Remove internal process narration and duplicate qualifications. State consequential limitations once at the point of use. Keep required consent, disclosures, warnings, availability, conditions, uncertainty, and support boundaries. Keep a caveat prominent when it affects safety or the reader's choice. Never turn a demo, unsupported integration, or tentative result into an available feature or guarantee. |

Examples use fictional products and pages.

- COPY-1, physician-facing page. `JSON-LD · MedicalClinic · POST /indexnow → 200 OK · clinic.example · 시연 · 시연` → `진료 안내 예시 보기`, with one `데모` label on the example. This works when the link opens that example. Keep the endpoint, status code, and schema name in developer instructions where they explain what to verify.
- COPY-2, page headlines. `환자가 묻는 순간, 우리 홈페이지가 답합니다` → `환자가 자주 묻는 질문`, if the section displays an FAQ. `진료가 끝나면, 기록 정리가 시작됩니다` → `진료 기록 초안`. `예시 사이트로 이전한 기관의 실측 결과 자세히 보기` → `이전 전후 측정 결과`, if the report compares those periods. Keep the original link destination.
- COPY-3, feature copy. `본 기능은 내부 검토 기준에 따라 시연 목적으로만 제공되며 (연동 검토 중), 실제 진료에 사용하는 시스템이 아닙니다. 기록은 직접 복사해 붙여넣어야 합니다.` → `데모에서 기록 초안을 확인하세요. 데모 초안은 실제 진료에 사용하지 마세요. 전자의무기록에 넣으려면 직접 복사해 붙여넣으세요.`
- English. `Following internal review (integration pending), this feature is provided for demonstration purposes only.` → `Preview a draft note in the demo. Copy it into your EMR manually.` Use the second sentence only if manual transfer is supported. `Responses may arrive within two business days` still needs its uncertainty if the product offers no guarantee.

## Verify

Compare the revised reading order with the original. Verify that the reader can still find every distinct section and task, and that links, controls, and their accessible names still make sense out of context. Check claims against source facts, including demo status, what is manual, consent, and safety. Preserve protected tokens, terminology, locale keys, URLs, and markup in translation. If scope permits only string edits, report structural duplication without changing the layout. Apply this pass once per draft and use the owning skill's normal output.

## Source

The stable rule IDs and prose editing pass were inspired by Lauren Tan's MIT-licensed Cursor pstack [Unslop skill](https://github.com/cursor/plugins/blob/aa9d1dfec8a1e0a24e6cd71fb4f85d8ce66e75cb/pstack/skills/unslop/SKILL.md) and its use in [Technical writing](https://github.com/cursor/plugins/blob/aa9d1dfec8a1e0a24e6cd71fb4f85d8ce66e75cb/pstack/skills/technical-writing/SKILL.md) under [Poteto mode](https://github.com/cursor/plugins/blob/aa9d1dfec8a1e0a24e6cd71fb4f85d8ce66e75cb/pstack/skills/poteto-mode/SKILL.md). The page-level rules and examples are OMA's.
