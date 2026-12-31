# Conventions

GitHub Issues own task descriptions and acceptance criteria.
Link each implementation task and pull request to its issue.
Keep commits atomic: each commit represents one coherent change that can be verified independently, is signed, follows Conventional Commits, and references its issue in a `Refs: #N` footer.
[AGENTS.md](AGENTS.md) has the full workflow, with the command for each step.

## GitHub integration

Do not push directly to `main`.
Push changes to a topic branch, open a pull request linked to its GitHub Issue, and wait for the required `Checks` CI and `zizmor` checks to pass on an up-to-date branch.
Land the PR with GitHub's **Create a merge commit** button; GitHub deletes the landed branch.
CodeQL scanning runs separately and should be reviewed for findings.

## Trunk-based development

`main` is the single trunk.
Start each change from current `main` on a short-lived topic branch; avoid long-lived integration, release, or feature branches.
Keep PRs small and single-purpose, integrating frequently.
If a feature needs multiple changes, land independently valid slices behind safe defaults rather than holding a branch open.
The required checks must pass on the latest trunk before landing.
The merge commit leaves the branch's commits as they are, so each signed, atomic commit reaches `main` unchanged.

## Specifications and decisions

Product intent lives in `docs/`: [vision](docs/vision.md), [specs](docs/specs/README.md), [design](docs/design/README.md), and the [threat model](docs/threat-model.md).
The plan lives in GitHub Issues and [milestones](https://github.com/vixygrey/briarcrypt/milestones).
Requirements live in specs in `docs/specs/`, each with an ID such as `STORE-6`.
Every issue and pull request cites the requirement IDs it satisfies.
A change that alters behavior updates the requirement and the design in the same pull request.

Design decisions are recorded as topic files in `docs/decisions/`, in the format Muniment's [decision-records](https://github.com/vixygrey/muniment/blob/main/docs/decisions/decision-records.md) sets out, and listed in the [index](docs/decisions/README.md).
An implementation issue names the records it depends on and starts only after each is accepted ([decision-gates](docs/decisions/decision-gates.md)).
A changed decision is rewritten in place, after the maintainer approves its decision paragraph, with a History line.

[CONTRIBUTING.md](CONTRIBUTING.md) is the contributor-facing summary of this page, and [SECURITY.md](SECURITY.md) covers vulnerability reports.

Write documents in plain, direct prose.
Do not use em dashes, filler praise, or sales language.
