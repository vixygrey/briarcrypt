#!/usr/bin/env python3
"""Keep GitHub issue bodies in step with docs/tasks.md.

This is a maintainer tool. It is not part of Briarcrypt and the shipped program
never uses it. It needs Python 3 (standard library only) and the GitHub CLI
(`gh`), authenticated for this repository.

Each issue body is built from two sources:

  * the slice checklist, taken from docs/tasks.md, so the issue and the plan
    cannot drift, and
  * the hand-written scope, acceptance criteria, verification, and
    dependencies, kept in scripts/issues.json.

Commands:

  validate        Check the manifest against tasks.md and the decision records. Offline.
  check           Compare the rendered bodies with the live issues. Read-only.
  apply           Update the title and body of every issue that has drifted.
  preview NUMBER  Print the body rendered for one issue.

`check` and `validate` exit with 1 when they find a problem. Labels are never
changed, and issues are never created or closed.
"""
import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "scripts" / "issues.json"
TASKS = ROOT / "docs" / "tasks.md"
DECISIONS_DIR = ROOT / "docs" / "decisions"
BRANCH = "main"

SLICE = re.compile(r"^  - \[( |x)\]\\?\*? (\d+\.\d+) (.*)$")
GROUP = re.compile(r"^- \[")


def run(args):
    result = subprocess.run(args, capture_output=True, text=True, cwd=ROOT)
    if result.returncode != 0:
        sys.exit(f"error: {' '.join(args[:4])}: {result.stderr.strip()}")
    return result.stdout.strip()


def repo_name():
    return run(["gh", "repo", "view", "--json", "nameWithOwner", "--jq", ".nameWithOwner"])


def parse_tasks():
    """Return {task id: {done, title, requirements, notes}} in file order."""
    tasks, current = {}, None
    for line in TASKS.read_text().split("\n"):
        match = SLICE.match(line)
        if match:
            current = match.group(2)
            tasks[current] = {"done": match.group(1) == "x", "title": match.group(3), "requirements": "", "notes": []}
            continue
        if GROUP.match(line) or line.startswith("## "):
            current = None
            continue
        if current and line.startswith("    - "):
            text = line[6:].strip()
            reqs = re.match(r"^_Requirements: (.*)_$", text)
            if reqs:
                tasks[current]["requirements"] = reqs.group(1)
            elif not text.startswith("Ask the user"):
                tasks[current]["notes"].append(text)
    return tasks


def decision_info(topic):
    """Return (file name, heading, status) for a decision record's topic, such as 'hardware-unlock'."""
    path = DECISIONS_DIR / f"{topic}.md"
    if not path.is_file():
        return None
    text = path.read_text()
    heading = re.search(r"^# (.+)$", text, re.M)
    status = re.search(r"^status: (\w+)$", text, re.M)
    if not heading or not status:
        return None
    return path.name, heading.group(1), status.group(1).capitalize()


def render(issue, tasks, repo):
    blob = f"https://github.com/{repo}/blob/{BRANCH}"
    tree = f"https://github.com/{repo}/tree/{BRANCH}"
    parts = [
        f"## Roadmap\nTask group {issue['group']} in [`docs/tasks.md`]({blob}/docs/tasks.md). "
        "Slices below use the task numbers from that file.",
        f"## Scope\n{issue['scope']}",
    ]
    lines, criteria = [], []
    for task_id in issue["slices"]:
        task = tasks[task_id]
        lines.append(f"- [{'x' if task['done'] else ' '}] **{task_id}** {task['title']}")
        if task["requirements"]:
            lines.append(f"  - Requirements: {task['requirements']}")
            criteria += re.findall(r"\d+\.\d+", task["requirements"])
        lines += [f"  - {note}" for note in task["notes"]]
    parts.append("## Slices\n" + "\n".join(lines))
    if criteria:
        unique = sorted(set(criteria), key=lambda c: tuple(map(int, c.split("."))))
        parts.append(f"## Requirements\nCriteria from [`docs/requirements.md`]({blob}/docs/requirements.md): "
                     + ", ".join(unique) + ".")
    if issue["decisions"]:
        entries = []
        for topic in issue["decisions"]:
            name, heading, status = decision_info(topic)
            suffix = "" if status == "Accepted" else f" ({status})"
            entries.append(f"- [{heading}{suffix}]({blob}/docs/decisions/{name})")
        parts.append("## Decisions\n" + "\n".join(entries))
    parts.append("## Acceptance criteria\n" + "\n".join(f"- [ ] {item}" for item in issue["acceptance"]))
    parts.append(f"## Verification\n{issue['verification']}")
    parts.append("## References\n"
                 f"- [Vision]({blob}/docs/vision.md)\n- [Requirements]({blob}/docs/requirements.md)\n"
                 f"- [Design]({blob}/docs/design.md)\n- [Threat model]({blob}/docs/threat-model.md)\n"
                 f"- [Decision records]({tree}/docs/decisions)")
    optional = " This work is optional for the beta." if issue.get("optional") else ""
    parts.append("## Dependency\nComplete " + ", ".join(f"#{n}" for n in issue["depends_on"]) + f" first.{optional}")
    return "\n\n".join(parts) + "\n"


def load():
    manifest = json.loads(MANIFEST.read_text())
    return manifest, parse_tasks()


def validate(manifest, tasks):
    problems, seen = [], {}
    for issue in manifest["issues"]:
        for task_id in issue["slices"]:
            if task_id not in tasks:
                problems.append(f"#{issue['number']}: slice {task_id} is not in docs/tasks.md")
            elif task_id in seen:
                problems.append(f"slice {task_id} is listed in #{seen[task_id]} and #{issue['number']}")
            seen[task_id] = issue["number"]
        for topic in issue.get("decisions", []):
            if decision_info(topic) is None:
                problems.append(f"#{issue['number']}: decision record {topic} was not found in docs/decisions")
    for task_id in tasks:
        if task_id not in seen and task_id not in manifest["ignore"]:
            problems.append(f"task {task_id} has no issue in scripts/issues.json")
    numbers = [issue["number"] for issue in manifest["issues"]]
    if len(numbers) != len(set(numbers)):
        problems.append("an issue number appears twice in scripts/issues.json")
    known = set(numbers) | {30}
    for issue in manifest["issues"]:
        for dep in issue.get("depends_on", []):
            if dep not in known:
                problems.append(f"#{issue['number']}: dependency #{dep} is not in the manifest")
    return problems


def live(number):
    data = json.loads(run(["gh", "issue", "view", str(number), "--json", "title,body"]))
    return data["title"], data["body"].replace("\r\n", "\n").strip()


def drifted(manifest, tasks, repo):
    for issue in manifest["issues"]:
        if not issue["managed"]:
            continue
        want = render(issue, tasks, repo).strip()
        title, body = live(issue["number"])
        reasons = (["title"] if title != issue["title"] else []) + (["body"] if body != want else [])
        if reasons:
            yield issue, reasons


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("command", choices=["validate", "check", "apply", "preview"])
    parser.add_argument("number", nargs="?", type=int)
    args = parser.parse_args()
    manifest, tasks = load()
    problems = validate(manifest, tasks)
    for problem in problems:
        print(f"invalid: {problem}")
    if problems:
        sys.exit(1)
    if args.command == "validate":
        print(f"ok: {len(manifest['issues'])} issues, {len(tasks)} tasks, every task covered")
        return
    repo = repo_name()
    if args.command == "preview":
        match = [i for i in manifest["issues"] if i["number"] == args.number and i["managed"]]
        if not match:
            sys.exit("error: give the number of a managed issue")
        print(render(match[0], tasks, repo))
        return
    changed = list(drifted(manifest, tasks, repo))
    if not changed:
        print("ok: every managed issue matches docs/tasks.md and scripts/issues.json")
        return
    for issue, reasons in changed:
        print(f"{'updating' if args.command == 'apply' else 'drift'}: #{issue['number']} ({', '.join(reasons)})")
        if args.command == "apply":
            run(["gh", "issue", "edit", str(issue["number"]), "--title", issue["title"],
                 "--body", render(issue, tasks, repo)])
    if args.command == "check":
        sys.exit(1)


if __name__ == "__main__":
    main()
