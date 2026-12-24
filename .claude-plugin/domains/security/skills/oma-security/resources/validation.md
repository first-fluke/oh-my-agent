# Independent candidate validation

Load for triage, reproduction, or final candidate review. Cloudflare's security-audit-skill supplies the source/local verification method; ARTEX has a separate authorized-runtime replay branch.
This resource does not claim Cloudflare detects more accurately than another engine. Scanner confidence and static revalidation are inputs; they do not replace the review below.

## Independent reviewer

Assign each unique candidate to a fresh verifier who did not discover it. Supply the candidate, relevant current target identity/locations, raw evidence, threat model, and the applicable proof boundary.
Do not supply another verifier's conclusion as an authority. The verifier must re-read decisive evidence and attempt to refute the claim through preventing controls, reachability, input constraints, identity, and impact.
Use a unique verifier ID and scratch area. The parent retains final artifacts; target code and the verifier must not write evidence directly into trusted retained storage.
Return one structured decision using the findings contract. Keep malformed or unsupported verdicts unvalidated rather than repairing them into a stronger claim.
If budget or independence prevents review, retain the candidate in `pending_candidates`, record the missing review, and mark required coverage partial.

## Local proof: Cloudflare method

Use `proof_context: local_sandbox`. This branch reads current source and performs bounded local reproduction; it never contacts deployed endpoints or external/shared services.
Before any target-controlled execution, require an OS-enforced sandbox with no external network, an empty allowlisted environment, read-only target/tools, scratch-only writes, and explicit low resource and wall-clock limits.
Separate trusted parent orchestration from target code and all sandbox processes. Shell access, an agent instruction, a temporary directory, or a plain subprocess is not evidence that these controls exist.
If a control is unavailable, do not execute: record which one was missing and decide the claim from the code. Do not silently move the proof to ARTEX, a deployment, or a less constrained runner.
Use the target's native interface: library call, file fixture, message, CLI input, local browser action, rendered policy, or local HTTP fixture when appropriate. Do not require a live endpoint for a source/library target.
Reproduce the minimum claimed result with dummy principals/resources, stop at the demonstrated boundary, and retain only evidence supporting the observed impact.
Do not build or compile a missing harness/target without an explicit build request; missing executable prerequisites remain gaps.

### Evidence from the sandbox

Treat every scratch entry as target-controlled after execution. Wait until the sandbox and all its processes terminate, then copy only the files named before the run, one by one, into new files and within a byte limit.
Never follow a symlink, in a parent directory either. Reject hard links, devices, FIFOs, sockets, directories, changing files, and oversized output; no recursive copy, archive extraction, or globbing.
Read the current pinned upstream validation procedure before using its implementation. When invoking the full upstream skill, preserve its native schema/ledger/validator outputs separately from the normalized OMA records.

## Runtime proof: ARTEX replay

Use `proof_context: authorized_runtime` only for the recorded test deployment of a selected runtime stage, within the scope and limits in `runtime.json`; it is not the local method under another name.
A non-discoverer verifier repeats the smallest request sequence with dummy accounts and records the request, the expected and observed behavior, the time, the deployment or session, and sanitized log references.
The engine's label, success message, screenshot, or narrative is not that observation. A failed or incomplete attack does not show that the target is secure and starts no other engine.

## Final disposition

Use the findings contract's separate validation, reproduction, proof-context, status, and severity fields.

| Evidence | Disposition |
|---|---|
| A fresh reviewer read the current code and agrees with the claim | `confirmed`, with a severity and the note "not executed" |
| A fresh reviewer agrees, and the attack was also run in a sandbox or on the agreed test deployment | `confirmed`, with a severity and the note "reproduced" |
| A decisive fact is missing, or a run did not produce the claimed result | `needs_validation`; the missing fact, the next check, and the scanner's own severity, not a normalized one |
| Source, visible control, observed behavior, or impossible prerequisite refutes the claim | `rejected`; preserve counterevidence |
| No fresh independent review | Keep pending; do not present it as a reviewed validation lead or confirmed finding |

The note stands beside the finding in the report; the record carries it as `reproduction` (`reproduced`, or `not_attempted`/`blocked` for "not executed").
A Deepsec `true-positive` revalidation is the scanner's own verdict. Preserve it in provenance; it is neither the fresh review nor a reproduction.
A failed replay alone is not counterevidence that the entire claim is false; document the observed inputs, conditions, and remaining unknowns.
Keep likelihood, impact, and confidence distinct. Rate severity from the impact that the code or the bounded result shows under realistic conditions, not beyond it, and give an unresolved lead no normalized severity.
The verifier checks the final structured record against current evidence. A material promotion or change to root cause, trace, observed result, impact, or severity requires another fresh verifier that did not discover or propose that replacement.
Non-material wording corrections can be applied without rerunning the proof; changed target identity invalidates decisive proof until affected checks rerun.
Never verify only confirmed records: misleading validation leads also waste owner time and preserve false premises.

## Completion and evidence limits

Use existing validators for native artifacts and the normalized schema where available; syntax/schema success is format evidence, not proof of a vulnerability or scanner accuracy.
If full validator execution is unavailable, record the exact missing check and perform available syntax/reference/identity checks; do not claim a full schema pass.
Report completed proof, blocked proof, unreviewed candidates, rejected claims, and measured coverage separately. Preserve raw originals in restricted storage and share only redacted derivatives.
Keep the final result proportional to evidence; zero confirmed findings is valid, with unresolved scope or validation gaps reported explicitly.

## Source

[Cloudflare validation and reporting procedure](https://github.com/cloudflare/security-audit-skill/blob/main/skills/security-audit/VALIDATION-AND-REPORTING.md) defines the source/local non-discoverer review and bounded sandbox contract. Record the consulted revision when executing it; do not import its network restrictions into ARTEX as a false claim that runtime testing is local.
