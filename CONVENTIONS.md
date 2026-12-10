# Conventions

Methodology profile: `issue-per-task`.

GitHub Issues own task descriptions and acceptance criteria. Link each implementation
task and pull request to its issue. Commits are atomic, follow Conventional Commits,
and include an issue ID. The optional grouping key is a ticket.

Backlog ownership is independent of methodology. `.agent/tasks/backlog.yml`
must point to the GitHub Issues URL once the repository remote is configured.
The runtime does not contact GitHub automatically.
