---
spec: clipboard
type: security
sources: [EU Cyber Resilience Act, OWASP ASVS 5.0]
paths: [crates/briarcrypt-core/src/clipboard.rs]
anchored: false
---

# Clipboard

Requirements for copying secrets to the system clipboard and clearing them, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

A user copies a secret and Briarcrypt clears it automatically, so it does not linger on the clipboard.

## Requirements

- **CLIP-1:** When a user copies a secret value, the clipboard service MUST place it on the system clipboard and schedule clearing after the configured interval, which defaults to 45 seconds.
  Test: `clipboard::tests::copy_schedules_clearing_after_the_configured_interval`
  Why: [clipboard-clearing](../decisions/clipboard-clearing.md)
- **CLIP-2:** When the clearing deadline arrives, the clipboard service MUST clear the clipboard only if it still contains the value Briarcrypt copied.
  Test: `clipboard::tests::clears_only_what_it_copied`
  Why: [clipboard-clearing](../decisions/clipboard-clearing.md)
- **CLIP-3:** If the clipboard contains a different value at the deadline, the clipboard service MUST leave it unchanged.
  Test: `clipboard::tests::clears_only_what_it_copied`
  Why: [clipboard-clearing](../decisions/clipboard-clearing.md)
- **CLIP-4:** When a CLI copy command returns before the deadline, the clipboard service MUST still clear the clipboard at the deadline through a detached watcher, which on X11 and Wayland serves the selection from a zeroizing buffer until ownership changes or the deadline arrives; otherwise the CLI MUST tell the user that it cannot.
  Test: `detached_watcher_clears_after_the_cli_exits`
  Why: [clipboard-clearing](../decisions/clipboard-clearing.md)
- **CLIP-5:** When a frontend copies a value, the frontend MUST show the clearing deadline and state that clipboard history managers can retain the value.
  Test: `copy_shows_the_deadline_and_the_history_manager_warning`
  Why: [clipboard-clearing](../decisions/clipboard-clearing.md)
- **CLIP-6:** If the platform clipboard is unavailable or the copy fails, the clipboard service MUST return an error and MUST NOT print the secret as a fallback.
  Test: `clipboard::tests::unavailable_clipboard_errors_without_printing_the_secret`
  Why: [clipboard-clearing](../decisions/clipboard-clearing.md)
- **CLIP-7:** If the configured interval is not a positive duration within the bounds in [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md) (5 to 600 seconds), the clipboard service MUST reject the configuration value.
  Test: `config::tests::validates_bounds_without_echoing_invalid_values`
- **CLIP-8:** The clipboard service MUST be the only component that writes secret values to the clipboard, and both frontends MUST use it.
  Test: `clipboard::tests::both_frontends_copy_through_the_clipboard_service`
  Why: [clipboard-clearing](../decisions/clipboard-clearing.md)
- **CLIP-9:** If clearing cannot be guaranteed and the CLI is running non-interactively without the explicit allow-no-clear option, the CLI MUST refuse to copy the value.
  Test: `non_interactive_copy_without_guaranteed_clear_is_refused`
  Why: [clipboard-clearing](../decisions/clipboard-clearing.md)

## Non-goals

- Removing copies that clipboard history managers keep when they ignore the concealed or transient hints.
- A macOS watcher before Linux ships: Linux is the only MLP platform.

## Related decisions

- [Clipboard clearing](../decisions/clipboard-clearing.md)
- [CLI input, sessions, and configuration](../decisions/cli-input-sessions-and-config.md)
- [Linux is the only MLP platform](../decisions/linux-first.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: CLIP-5 opens in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/clipboard.md).
