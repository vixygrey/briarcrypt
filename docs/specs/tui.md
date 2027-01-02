---
spec: tui
type: functional
sources: [the maintainer]
paths: [crates/briarcrypt/src/tui/*.rs]
anchored: false
---

# Interactive TUI

Requirements for the keyboard-driven terminal interface, in the format Muniment's [specs](https://github.com/vixygrey/muniment/blob/main/docs/decisions/specs.md) sets out.

## Purpose

The TUI lets a user browse and edit secrets quickly from the keyboard without leaving the terminal.

## Requirements

- **TUI-1:** When the TUI starts, the TUI MUST prompt for unlock and, on success, show the record list.
  Test: `tui::tests::unlock_then_shows_the_record_list`
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **TUI-2:** While the vault is unlocked, the TUI MUST support keyboard-only browsing, searching, viewing, adding, editing, deleting, and copying of records.
  Test: `tui::tests::keyboard_alone_browses_searches_views_adds_edits_deletes_and_copies`
  Why: [interface-conventions](../decisions/interface-conventions.md)
- **TUI-3:** While the TUI displays a record, the TUI MUST mask secret values until the user explicitly reveals them.
  Test: `tui::tests::secret_values_stay_masked_until_revealed`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [record-schema](../decisions/record-schema.md)
- **TUI-4:** When the user quits or the idle time exceeds the auto-lock timeout, the TUI MUST discard the unlocked keys and plaintext and clear the screen.
  Test: `tui::tests::quit_and_auto_lock_discard_keys_and_clear_the_screen`
  Type: security
  Source: EU Cyber Resilience Act, OWASP ASVS 5.0
  Why: [cli-input-sessions-and-config](../decisions/cli-input-sessions-and-config.md)
- **TUI-5:** When the TUI exits normally or through a panic, the TUI MUST restore the terminal to its prior mode.
  Test: `tui::tests::normal_exit_and_panic_restore_the_terminal`
  Why: [interface-conventions](../decisions/interface-conventions.md)
- **TUI-6:** The TUI MUST perform every vault change through the same vault service operations as the CLI.
  Test: `tui::tests::every_change_goes_through_vault_service_apply`
  Why: [crate-structure-and-dependencies](../decisions/crate-structure-and-dependencies.md)
- **TUI-7:** When the terminal is resized, the TUI MUST redraw without losing unsaved input.
  Test: `tui::tests::resize_redraws_and_keeps_the_draft`
  Why: [interface-conventions](../decisions/interface-conventions.md)

## Non-goals

- Using the unlock agent: the TUI keeps its own session in process, and nothing in the MLP connects to an agent.
- Scriptable output, which the cli area covers.

## Related decisions

- [The TUI uses the Estate palette](../decisions/tui-estate-palette.md)
- [CLI input, sessions, and configuration](../decisions/cli-input-sessions-and-config.md)

## History

- 2026-12-18: first recorded (#136).
- 2026-12-22: TUI-1, TUI-3, and TUI-5 open in the EARS form, because Muniment's requirement-areas asks for it (#149); [the old text](https://github.com/vixygrey/briarcrypt/blob/48275b4325c62d4a6ad70af3072a0a6574593b84/docs/requirements/tui.md).
