# Conventions

GitHub Issues own task descriptions and acceptance criteria. Link each implementation
task and pull request to its issue. Keep commits atomic: each commit represents one
coherent change that can be verified independently, is signed, follows Conventional
Commits, and references its issue in a `Refs: #N` footer. [AGENTS.md](AGENTS.md)
has the full workflow, with each step in jj and in git.

## GitHub integration

Do not push directly to `main`. Push changes to a topic branch, open a pull
request linked to its GitHub Issue, and wait for the required `project` CI and
`zizmor` checks to pass on an up-to-date branch. Land the PR with the `Land`
workflow, never GitHub's merge button, which can't keep commits signed; GitHub
deletes the landed branch. CodeQL scanning runs separately and should be
reviewed for findings.

## Trunk-based development

`main` is the single trunk. Start each change from current `main` on a short-lived
topic branch; avoid long-lived integration, release, or feature branches. Keep PRs
small and single-purpose, integrating frequently. If a feature needs multiple
changes, land independently valid slices behind safe defaults rather than
holding a branch open. The required checks must pass on the latest trunk before
landing. `Land` fast-forwards `main` to the branch, so each signed, atomic commit
reaches `main` unchanged.

## Specifications and decisions

Product intent lives in `docs/`: [vision](docs/vision.md), [requirements](docs/requirements.md),
[design](docs/design.md), [tasks](docs/tasks.md), and the [threat model](docs/threat-model.md).
Requirements are numbered, and each acceptance criterion has an `N.M` number. Every issue and pull
request cites the criteria it satisfies. A change that alters behavior updates the requirement, the
design, and the plan in the same pull request.

Architecture decisions are recorded as ADRs in `docs/decisions/`, following the process in the
[ADR index](docs/decisions/README.md). An implementation issue names the ADRs it depends on and starts
only after each is Accepted. Accepted ADRs change only through a new ADR, except for typos and links.

[CONTRIBUTING.md](CONTRIBUTING.md) is the contributor-facing summary of this page, and [SECURITY.md](SECURITY.md) covers vulnerability reports.

Write documents in plain, direct prose. Do not use em dashes, filler praise, or sales language.

