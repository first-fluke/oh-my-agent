# Review Guides

For the reviews of `/ultrawork`. A reviewer reads "Every review" and the section that its prompt names, nothing else here.

## Every review

### Isolation contract

One new agent does the reviews of one section: never the session that did or coordinated the work, and never together with the work or with another section. Its prompt holds only

1. what is reviewed, by path, so that the reviewer reads it fresh: the plan, the diff, the changed files, the output of the checks, and the request word for word
2. the section of this file that says what to look for.

It never holds the history of a session, the reasons of those who did the work, or the verdict of another review.

### Report

Do every review of your section, one after the other, and no others; the other subjects of `oma-qa` belong to other reviewers. Verdict and form are those of `.agents/agents/qa-reviewer.md`, one verdict for the section. Say for each review which files you have read and what came out, and put its name in front of its findings. In a review of the plan, a finding names the task or the requirement in place of `file:line`.

## plan

- **Completeness**: Is anything missing? Compare every requirement of the request with the tasks of the plan. It passes when each one has a task that covers it.
- **Simplicity**: Is this more than the request needs? Ask of every component why it has to exist. "Might need it later" and speculative features go.

## verify

- **Alignment**: Was built what was asked for? Compare the plan with the code, point by point and in both directions: nothing is missing, nothing is extra.
- **Safety**: Is anything dangerous? Go through the OWASP Top 10, look for bugs, and read the output of the dependency audit.
- **Regression**: Did the change break anything? The existing tests pass, and the features that use the changed code still work.

## refine

- **Reuse**: Does the project already have it? Look for similar functions and components, and name what the new code should use in place of its own.
- **Consistency**: Does it fit in? Compare names, style and architecture with the code around it.
- **Quality**: Does it meet the standards of the project? Lint, types, coverage, complexity.

## flow

- **User flow**: Do the flows of the users still work from end to end? Walk the main ones that the diff touches: routes, navigation, forms, and the states for error, empty and loading.

## release

- **Release**: Can this go out without a surprise? Look at every use of each changed symbol, at secrets in the code and at the migrations, and go through SHIP_GATE in `phase-gates.md`.
