# Conventions

Methodology profile: `issue-per-task`.

This project uses TrueNorth-MCP's Senior Developer skill by default and has
not opted out of it.

GitHub Issues own task descriptions and acceptance criteria. Link each implementation
task and pull request to its issue. Keep commits atomic: each commit represents one
coherent change that can be verified independently, follows Conventional Commits,
and includes an issue ID. The optional grouping key is a ticket.

Backlog ownership is independent of methodology. `.agent/tasks/backlog.yml`
must point to the GitHub Issues URL once the repository remote is configured.
The runtime does not contact GitHub automatically.

## GitHub integration

Do not push directly to `main`. Push changes to a topic branch, open a pull
request linked to its GitHub Issue, and wait for the required `project` CI and
`zizmor` checks to pass on an up-to-date branch. Squash merge the PR; GitHub
deletes the merged branch. CodeQL scanning runs separately and should be
reviewed for findings.

## Trunk-based development

`main` is the single trunk. Start each change from current `main` on a short-lived
topic branch; avoid long-lived integration, release, or feature branches. Keep PRs
small and single-purpose, integrating frequently. If a feature needs multiple
changes, merge independently valid slices behind safe defaults rather than
holding a branch open. The required checks must pass on the latest trunk before
merging. Squash merge produces one atomic commit on `main`; do not use the squash
step to combine unrelated work.
