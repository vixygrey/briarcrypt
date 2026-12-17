# Linux is the only platform for the MLP

Status: Accepted Date: 2026-12-16 Issue: [#130](https://github.com/vixygrey/briarcrypt/issues/130) Requirements: 17.1, 17.6, 9.4 Amends: [ADR 0007](0007-clipboard-clearing.md) (macOS clipboard backend and its tests) and [ADR 0010](0010-hardware-unlock.md) (hardware check on macOS).
Everything else in those ADRs stands.

## Context

Requirement 17 promised Linux and macOS for the MLP, and CI ran the store and CLI tests on both.
Development is moving to Linux only, so nobody would use or check Briarcrypt on macOS before the release, and a password manager shouldn't claim a platform nobody checks.

## Options considered

- **Linux only for the MLP, keeping the macOS code (chosen):** one platform to build, test, and document.
  The macOS code can break without anyone noticing.
- **Linux only, and delete the macOS code:** nothing untested is left, but the work has to be redone if macOS returns.
- **Keep macOS, tested only in CI:** costs a second job on every pull request and a clipboard backend, and CI can't check hardware keys or how the desktop behaves.

## Decision

- Linux is the only platform the MLP supports. macOS, like Windows, is a later decision.
- CI runs on Linux only.
- The macOS clipboard backend in ADR 0007 and the macOS hardware check in ADR 0010 are not part of the MLP. Their designs stand for when macOS is taken up.
- The macOS code that exists stays, and the README says it isn't tested.

## Consequences

The clipboard, hardware unlock, and release work each have one platform to finish.
Anyone who builds Briarcrypt on macOS does so without support, and with a known gap: directory flushes there may not reach the disk ([#66](https://github.com/vixygrey/briarcrypt/issues/66)).
Supporting macOS later needs a new record, the CI job back, and #66 fixed.

## Verification

CI runs every check on Linux (Requirements 17.4 and 17.6).
