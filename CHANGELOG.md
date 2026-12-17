# Changelog

All notable changes to TokitoUI are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## Unreleased

### Added

- The studio account menu switches organizations.
  - Each `AccountOrg` row shows a caption under its name (`.caption()`).
  - A click on another row, or Control+1 to Control+9 while the menu is
    open, returns `AccountAction::SelectOrg(id)`.
  - The active row is checked for screen readers.
  - A row marked `.switching(true)` reads "Switching…", shows a spinner and
    takes no input. `StudioLabels::switching` replaces the text.
  - With two or more organizations, rows and the header show shortcut hints
    (`org_row_shortcut_hint`, `org_menu_shortcut_hint`). The hints are
    platform-specific: ⌃n and ⌘⇧O on macOS, Ctrl+n and Ctrl+Shift+O
    elsewhere.
  - `open_account_menu(ctx, id)` opens the menu from code.
- `MenuRow::caption`, `menu_label_with_hint` and
  `Sizes::menu_row_caption_height` for two-line menu rows, and the studio
  `quiet_line` for a muted line of wrapped text.
- `status_card_with_id` shows two docked status cards that share a title in
  one parent. `status_card` keeps using the title as the id.

### Fixed

- After the toaster's hotkey takes focus to a notification, a click elsewhere
  on the page forgets where focus came from. A later Tab past the end of a
  notification that was entered the ordinary way moves on in the page's Tab
  order instead of jumping back to that place.
- With reduced motion on, popovers, menus, pickers, tooltips, dialogs, sheets
  and drawers appear at full opacity at once. egui's own area fade-in, which
  ignored the preference, is off.
- Sheet and drawer bodies show under their header. They had no room, so
  their content was clipped away.
- Toasts and the floating status card draw above an open dialog, and their
  buttons stay clickable.
  - A press on a card no longer counts as a press outside the dialog or a
    popover. A press between two cards still does.
  - Tab stays inside the dialog. The toaster's hotkey (Alt+T by default) is
    the key for going to notifications, with or without a dialog open: the
    toasts first, then the floating status card. Pressed again it moves to
    the next one and wraps after the last. Inside one, Tab and Shift+Tab move
    between its buttons. Past the last or first button, on Escape, or when it
    closes, focus goes back to where it was before the hotkey.
  - Their buttons' tooltips are overlay tooltips that draw above the card.
    Like every overlay tooltip, they also open on keyboard focus.
- A tooltip is as tall as its text. It used to fill the room between its
  trigger and the window edge.
- A focus ring on a control at the edge of a dialog, sheet or drawer body
  is drawn whole. The body's scroll area clipped it, along with the bottom
  row of the controls' borders.
- The account chip draws its open state while its menu is open. It now reads
  the overlay engine instead of egui popup memory.

### Changed

- Overlays run on one engine. Popovers, menus, selects, comboboxes, the
  command palette, date pickers, dialogs, sheets and drawers share one stack
  for Escape, outside presses, focus and layering.
  - An overlay opened inside a dialog draws above it.
  - Escape and an outside press reach only the topmost overlay.
  - A dialog opened from a popover or menu keeps that popover open beneath it.
  - A dialog belongs to the overlay whose control opened it, by a click or
    from keyboard focus. A dialog opened from code belongs to no overlay,
    wherever the pointer rests.
- The breadcrumb ellipsis menu, the native select list, the data grid
  page-size picker and the mobile sidebar sheet now use the overlay engine.
  They draw above a dialog that contains them, and Escape closes only them.
- The mobile sidebar sheet shows its `accessible_label` as a title and
  focuses its first item on open. `Sidebar::sheet_labels` replaces the text of
  its controls; the close button is still named "Close sidebar".
- `modal`, `modal_with` and `modal_closable` still move no focus on open, as
  before. A `Dialog` focuses its first control on open.

### Migration

- Overlays no longer write egui popup memory, so `egui::Popup::is_any_open`,
  `egui::Popup::is_id_open` and `egui::Popup::open_id` no longer see them. Use
  `tokito_ui::components::overlays::any_open`, `is_open` and `set_open`
  instead. `close_all` closes every uncontrolled overlay. A controlled overlay
  closes through its caller's flag.
- An open popover's accessible name now comes from its trigger, so look it up
  by the trigger's label.
- Overlay text that TokitoUI writes on its own can now be replaced:
  `DialogLabels` for dialogs, sheets and drawers, `PickerLabels` for
  comboboxes and the command palette, and `MenuLabels` for menus. Each has a
  `.labels(...)` setter. The defaults are the previous English strings.
- `AccountAction` and `AccountOrg` are no longer `Copy`, because
  `AccountAction::SelectOrg` carries the organization id. Clone them where you
  copied them before.
