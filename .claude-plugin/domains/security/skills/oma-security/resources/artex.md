# ARTEX runtime testing

Load for an explicit ARTEX request, or to check the platform prerequisite of a concrete `web_runtime`/`pentest` target.
The user supplies a running copy; this skill does not install, build, or deploy one.
Its author ended public releases and support on 2026-10-08 ([statement](https://github.com/Autumn-27/Autumn-27/blob/main/README.md)), so every copy that can still be found is a fork by somebody else.

Before the first task, review the copy and record:

- the repository, the exact commit, and the digests of its dependencies, its tools, and every container image;
- that automatic updates are off, and that the network, not the prompt, lets it reach only the agreed test address;
- the test address, the accounts, the changes that are allowed, and the limits for time, requests, and money.

Use a test deployment that the user owns: a URL alone does not permit testing production.
If one of these cannot be had, start no task and record the runtime stage as `skipped` with the missing item.
Run nothing from the copy outside its isolated environment.

Keep the task ID, the settings actually used, and the exported request and response logs, which can hold cookies and tokens; note what was exercised and what was not.
Its report or a screenshot proves nothing by itself: a second agent repeats the important findings against the same test deployment, and [validation.md](validation.md) decides their status.
