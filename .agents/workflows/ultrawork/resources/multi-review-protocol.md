# Review Guides

For the ten reviews of `/ultrawork`. A reviewer reads "Every review" and its own section, nothing else here.

## Every review

### Isolation contract

A review runs in a new agent: never in the session that did or coordinated the work, and never together with the work or with another review. Its prompt holds only

1. what is reviewed, by path, so that the reviewer reads it fresh: the plan, the diff, the changed files, the output of the checks, and the request word for word
2. the section of this file that says what to look for.

It never holds the history of a session, the reasons of those who did the work, or the verdict of another review.

### Report

Do only the review that your prompt names; the other subjects of `oma-qa` belong to other reviewers. Verdict and form are those of `.agents/agents/qa-reviewer.md`. Add the name of the review and the files that you have read. In a review of the plan, a finding names the task or the requirement in place of `file:line`.

## 1. Completeness (step 2)

Is anything missing? Compare every requirement of the request with the tasks of the plan. It passes when each one has a task that covers it.

## 2. Simplicity (step 3)

Is this more than the request needs? Ask of every component why it has to exist. "Might need it later" and speculative features go.

## 3. Alignment (step 5)

Was built what was asked for? Compare the plan with the code, point by point and in both directions: nothing is missing, nothing is extra.

## 4. Safety (step 6)

Is anything dangerous? Go through the OWASP Top 10, look for bugs, and read the output of the dependency audit.

## 5. Regression (step 7)

Did the change break anything? The existing tests pass, and the features that use the changed code still work.

## 6. Reuse (step 9)

Does the project already have it? Look for similar functions and components, and name what the new code should use in place of its own.

## 7. Consistency (step 11)

Does it fit in? Compare names, style and architecture with the code around it.

## 8. Quality (step 13)

Does it meet the standards of the project? Lint, types, coverage, complexity.

## 9. User flow (step 14)

Do the flows of the users still work from end to end? Walk the main ones that the diff touches: routes, navigation, forms, and the states for error, empty and loading.

## 10. Release (step 15)

Can this go out without a surprise? Look at every use of each changed symbol, at secrets in the code and at the migrations, and go through SHIP_GATE in `phase-gates.md`.

## The number of reviews

Ten reviews are what `/ultrawork` promises to those who choose it; other work does not start them. Whether another number is better is a question for an evaluation (`../../../skills/oma-skill-creation/resources/prompt-evaluation.md`), which compares verified findings, completion, time and cost across models and risks. Until then keep all ten, each in a context of its own.
