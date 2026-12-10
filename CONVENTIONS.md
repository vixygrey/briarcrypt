# Conventions

Methodology profile: `issue-per-task`.

GitHub Issues own task descriptions and acceptance criteria. Link each implementation
task and pull request to its issue. Commits are atomic, follow Conventional Commits,
and include an issue ID. The optional grouping key is a ticket.

Backlog ownership is independent of methodology. `.agent/tasks/backlog.yml`
must point to the GitHub Issues URL once the repository remote is configured.
The runtime does not contact GitHub automatically.

## GitHub integration

Do not push directly to `main`. Push changes to a topic branch, open a pull
request linked to its GitHub Issue, and wait for the required `project` CI and
`zizmor` checks to pass on an up-to-date branch. Squash merge the PR; GitHub
deletes the merged branch. CodeQL scanning runs separately and should be
reviewed for findings.
