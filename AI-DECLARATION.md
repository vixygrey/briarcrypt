# AI Declaration

This page states how AI tools are used in Briarcrypt and what is expected of contributors who use them.
The goal is for readers to know what they are looking at and who stands behind it.

## Summary

- AI coding assistants help draft documents, plans, tests, and code for this project.
- A human maintainer decides what goes in, reviews every change, and is accountable for it.
- No AI tool sees real secrets, real vault files, or real provider exports.
- Security-critical code is held to a stricter standard, described below.

## Tools in use

| Tool | Use |
| --- | --- |
| An AI coding assistant in the Kiro IDE | Drafting and revising the documents in `docs/`, and exploring the repository |
| OMP (Oh My Pi) coding agent | Planning, drafting, and reviewing documents, tests, and code. It runs with local models served through llama.cpp, and with hosted GPT and Anthropic models |
| Claude Code, Anthropic's coding agent, running Claude Opus models | Drafting and revising documents, tests, code, and workflows, and opening the pull requests that carry them. Each commit it wrote carries a `Co-Authored-By:` trailer naming it |

This list changes as tools change.
The git history and pull requests are the record of what was done.

## What AI has produced so far

The vision, requirements, design, task plan, threat model, and architecture decision records in `docs/` were drafted with an AI assistant.
The maintainer chose the direction and settled each architecture decision, and reviews the result.
AI coding agents have also helped write the Rust code and tests in `crates/`, which so far cover the vault format, atomic persistence, the record model, password generation, and the `init`, `add`, `get`, `list`, `search`, `edit`, and `rm` commands.
Each pull request's AI assistance section says which tools helped with it and how, and each commit an agent wrote names the agent in a `Co-Authored-By:` trailer.

## Human accountability

- The maintainer reads, understands, and approves every change before it merges.
  Nobody merges AI output unreviewed.
- The maintainer's merge is the approval, and GitHub records it.
- The maintainer's own changes, with or without AI help, have no second reviewer.
  Briarcrypt has one maintainer, so nobody else reviews them before they merge.
- A passing test suite does not replace review.
  Tests written by an AI tool are checked for whether they test the right thing.
- Decisions that shape the product, the security model, or a persisted format are made by a person and recorded in a decision record with the reasoning.

## Boundaries

- **No secrets in prompts.**
  Passwords, keys, tokens, vault files, and provider exports are never given to an AI tool.
  Test data is synthetic.
  This holds for local models too, because their prompts and logs can persist on disk.
  Hosted models receive whatever the agent sends them, which is the repository's public content and the maintainer's instructions.
- **No invented cryptography.**
  AI tools may not design or implement cryptographic primitives.
  Code uses the maintained libraries that the decision records name.
- **Security-critical areas get extra scrutiny.**
  Key derivation and wrapping, envelope parsing, the save and recovery path, secret handling in memory, clipboard clearing, the import parsers, Git sync authentication, and any unlock agent need a human review that checks the code against the relevant requirement and decision record, and property or fault-injection tests as the design specifies.
- **No unverified claims.**
  A statement about a standard, a library, or a platform comes from its documentation or from a test, not from an assistant's memory.
  Decision records and the design note when a detail still needs a prototype or a check against current documentation.
- **Licensing.**
  Contributions must not include code or text copied from a source whose license is incompatible with MIT.
  Third-party data, such as the passphrase word list, is vendored with its license and attribution.

## For contributors

You may use AI tools.
When you do:

1. State in the pull request that an AI tool helped, and how (drafting, tests, refactoring, review).
2. Make sure you understand every line and can explain it in review.
3. Run the tests and checks yourself.
   Do not rely on the tool's report that they pass.
4. Do not paste secrets or real user data into any tool.
5. Do not submit large generated changes you have not read.
   Small, reviewed pull requests are easier to merge.

Reviewers may ask you to explain or rewrite a section.
A pull request that the author cannot explain will not be merged.

## For vulnerability reports

If an AI tool helped you find or write up a vulnerability, verify it yourself and include a working reproduction.
See [SECURITY.md](SECURITY.md).

## Changes to this page

Changes to this declaration go through a pull request like any other document.
