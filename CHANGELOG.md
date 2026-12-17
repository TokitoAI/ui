# Changelog

All notable changes to TokitoUI are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.0.0] - 2026-12-17

The first public release. It has buttons, forms, overlays, layout, data views and feedback components in one theme, with keyboard and screen reader support. From here on, the public API changes only in a major version.

### Added

- The parts of the first release:
  - Foundation ([#89](https://github.com/TokitoAI/ui/pull/89)): egui, eframe and egui_kittest 0.38 with egui-phosphor 0.15. The `Tokens` theme with four presets (`dark`, `light`, `high_contrast_dark` and `high_contrast_light`), `theme::apply`, `theme::follow_system` and `theme::set_direction`. The shared focus ring, keyboard and accessibility helpers, the `testing` harness and the `studio` feature.
  - Actions ([#90](https://github.com/TokitoAI/ui/pull/90)): builders for `Button` with its variants and sizes, `ButtonGroup`, `ToggleButton`, `ToggleGroup`, `Kbd`, `Badge`, `Separator`, `TypeText`, `Progress`, `LoadingSpinner`, `SkeletonView` and `AspectRatio`. The existing free functions stay.
  - Forms ([#91](https://github.com/TokitoAI/ui/pull/91)): `form`, `field` with validation messages that screen readers announce, `input`, `textarea`, `input_group`, `input_otp`, `checkbox` with a mixed state, `switch`, `radio_group`, `number_field`, `slider_field`, `range_slider` and `native_select`.
  - Layout and navigation ([#94](https://github.com/TokitoAI/ui/pull/94)): `Sidebar`, `AppHeader`, `Breadcrumb`, `Tabs`, `Card`, `Accordion`, `Carousel`, `Pagination`, `ResizableGroup`, `Toolbar` and `Empty`.
  - Data and feedback ([#95](https://github.com/TokitoAI/ui/pull/95)): `data_grid`, `tree_view`, `chart` in seven kinds (area, bar, line, pie, donut, radar and radial), `StatTile`, `toaster` with `ToastStack`, `Alert` and `banner`.
  - Studio kit ([#96](https://github.com/TokitoAI/ui/pull/96)): the chat parts `message`, `bubble`, `attachment`, `MessageScroller`, `Questionnaire`, `trace` and `marker`. A keyboard path for dragging files uses `drag_source_named` and `drop_zone`. `StudioLabels` replaces the words the parts write themselves.
  - Overlays on one engine ([#98](https://github.com/TokitoAI/ui/pull/98)): popovers, menus, selects, comboboxes, the command palette, date pickers, dialogs, sheets and drawers share one stack. See Changed below.
  - Blocks and full gallery coverage ([#100](https://github.com/TokitoAI/ui/pull/100)): twelve example screens and a gallery page for every public component. Every component and every studio control follows a right-to-left layout.
  - API docs ([#101](https://github.com/TokitoAI/ui/pull/101)): every public item is documented and the crate denies `missing_docs`. `just ci` also builds the library on the oldest supported Rust, builds it for `wasm32-unknown-unknown`, and checks the crates.io package.
  - The README and its images ([#102](https://github.com/TokitoAI/ui/pull/102)): a rewritten README, `docs/blocks.md` and generated screenshots in `docs/images/`. The same change adds the licence, a contributor guide, the code of conduct, a security policy, and issue and pull request templates. `just docs-check` checks links, naming and style in every Markdown file.
- The studio account menu switches organisations.
  - Each `AccountOrg` row shows a caption under its name (`.caption()`).
  - A click on another row, or Control+1 to Control+9 while the menu is
    open, returns `AccountAction::SelectOrg(id)`.
  - The active row is checked for screen readers.
  - A row marked `.switching(true)` reads "Switching…", shows a spinner and
    takes no input. `StudioLabels::switching` replaces the text.
  - With two or more organisations, rows and the header show shortcut hints
    (`org_row_shortcut_hint`, `org_menu_shortcut_hint`). The hints are
    platform-specific: ⌃n and ⌘⇧O on macOS, Ctrl+n and Ctrl+Shift+O
    elsewhere.
  - `open_account_menu(ctx, id)` opens the menu from code.
- `MenuRow::caption`, `menu_label_with_hint` and
  `Sizes::menu_row_caption_height` for two-line menu rows, and the studio
  `quiet_line` for a muted line of wrapped text.
- `SettingsRow::new(label)` starts a settings row from its label.
- `ChartOptions::paint_label` paints each label of a chart set to
  `LabelMode::Custom`. Without a painter, `Custom` prints like `Value`, using
  `label_format`.
- `PaginationLabels` holds every word of a `Pagination`, including the
  accessible names of its buttons and the "Page n of m" summary. The defaults
  are the previous English text.
- `status_card_with_id` shows two docked status cards that share a title in
  one parent. `status_card` keeps using the title as the id.
- Twelve example screens in `examples/blocks` (`cargo run --example blocks
  [name]`): app shell, dashboard, settings, data workspace, dual pane, charts
  dashboard, command palette, sign-in dialog, inspector sheet, date range
  filter, file tree and empty states. The gallery has a Blocks page, and
  `cargo run --example gallery -- <name>` opens it on one block.
- The gallery shows every public component. `just ci` runs
  `scripts/check-gallery-coverage.py`, which fails when one is missing. It
  counts only calls in files the gallery compiles, ignores comments and
  strings, and has its own tests.
- Each block returns a typed `Action` when a button is pressed, and the blocks
  example shows each one as a toast. Ctrl+K in the app shell opens the command
  palette, and the settings theme switch changes the theme at once.
- `Separator::label` draws its text in the middle of the line. The line is
  decorative only when it has no label.
- `theme::vertical`, a column layout that starts at the start edge, and
  `testing::text_span`, the horizontal extent of a painted text.
- `Sizes::column_narrow`, `column_medium` and `column_wide` for table column
  widths.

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
  They draw above a dialog that contains them. Escape closes only them.
- The mobile sidebar sheet shows its `accessible_label` as a title and
  focuses its first item on open. `Sidebar::sheet_labels` replaces the text of
  its controls. The close button is still named "Close sidebar".
- `modal`, `modal_with` and `modal_closable` still move no focus on open, as
  before. A `Dialog` focuses its first control on open.

- Info banners, action banners and info status cards use the `info` colour
  instead of grey. Status chips, pills and dots stay grey.
- The default `StudioLabels::status_stale` text is "Stale: schematic changed"
  (it was the same words with a dash instead of a colon).
- The `radio_group` docs say it follows the WAI-ARIA radio group pattern: the
  arrow keys on both axes move the selection.
- The `stat_tile` docs name the real colours of its caption and value.
- **Upgrading from a pre-1.0 revision:**
  - Studio widgets are behind the `studio` feature and live in `tokito_ui::studio`.
  - Public enums and option structs are `#[non_exhaustive]`. Build options with a constructor or `Default`, then set their public fields. Add a fallback arm to a `match` on an enum.
  - `colors.accent` and `colors.accent_soft` are now `colors.primary` and `colors.primary_soft`. The purple is `colors.violet`.
  - Overlays no longer write egui popup memory, so `egui::Popup::is_any_open`,
    `egui::Popup::is_id_open` and `egui::Popup::open_id` no longer see them. Use
    `tokito_ui::components::overlays::any_open`, `is_open` and `set_open`
    instead. `close_all` closes every uncontrolled overlay. A controlled overlay
    closes through its caller's flag.
  - An open popover's accessible name now comes from its trigger, so look it up
    by the trigger's label.
  - Overlay text that TokitoUI writes on its own can now be replaced.
    `DialogLabels` covers dialogs, sheets and drawers. `PickerLabels` covers
    comboboxes and the command palette. `MenuLabels` covers menus. Each has a
    `.labels(...)` setter. The defaults are the previous English strings.
  - `AccountAction` and `AccountOrg` are no longer `Copy`, because
    `AccountAction::SelectOrg` carries the organisation id. Clone them where you
    copied them before.
  - `Pagination::labels(prev, next)` becomes
    `Pagination::labels(PaginationLabels { previous, next, .. })`. Start from
    `PaginationLabels::english()` and set the fields you want.
  - `number_input(ui, t, id, value, ...)` becomes
    `number_input(ui, t, id, label, value, ...)`. The accessible name is no
    longer a fixed "Quantity".
  - `Typeahead::push(text, now)` becomes `Typeahead::push(ctx, text, now)`.
  - `DataTable::header_height` is now `Option<f32>`. Read it as
    `table.header_height.unwrap_or(t.sizes.table_header_height)`. The setter call
    is unchanged.
  - `AttachmentState::Idle` is removed. It drew exactly like `Done`. Use `Done`.
  - Removed token fields that nothing read: `colors.success_foreground`,
    `colors.warning_foreground`, `colors.info_foreground`, `Radius::xl`,
    `Layers::BASE`, `Layers::SURFACE`, `KitMetrics::avatar_lg` and
    `KitMetrics::scroller_row_estimate`. Saved themes that name the colour
    fields still load. Use `egui::Order::Background` or `egui::Order::Middle`
    in place of the two layers.
  - `KitMetrics::avatar_sm` defaults to 28 (was an unread 24). The chat
    avatar now reads it.
  - `ToggleGroupItem` gains a public `icon_only` field. It is
    `#[non_exhaustive]`, so only code that builds it with a literal is affected.
  - `column_widths` and `header_min_widths` are no longer public. They stay
    reachable through `testing::inspect`.

### Fixed

- After the toaster's hotkey takes focus to a notification, a click elsewhere
  on the page forgets where focus came from. A later Tab past the end of a
  notification that was entered the ordinary way moves on in the page's Tab
  order instead of jumping back to that place.
- Every component, the studio controls included, follows the layout direction set with
  `theme::set_direction`. These were wrong in a right-to-left layout: `Card`, `field`, `field_set`, `field_separator`,
  `radio_group`, `search_field`, `text_input`, `status_badge`, `TabHeader`,
  `PageHeader::show_with_actions`, `action_banner`, a vertical `ButtonGroup`
  and `Toolbar`, the notices list, `settings_facts`, `action_row`, the chat
  composer and the chat activity line of the studio, and a chart's title,
  side legend and label list start at the right edge. Their columns were left aligned and
  their text, labels, descriptions and error messages stuck to the left.
  The studio settings screen mirrors from end to end: `settings_shell` puts
  the section list at the right and its hairline on the left of it, rows put
  the label at the right and the control at the left, and the page title,
  notes, the `FieldStatus` marks of `inline_text_field`, badges, the licence notices and their filter
  follow. The account identity, chip and navigation, the billing meter, ring,
  pill link, note and plan option, `save_status`, the chat bubbles
  (`chat_bubble`, `chat_user_message`, `message`, `bubble`; the assistant at
  the start edge, the person at the end edge), the scroller's jump button,
  chat events, `inline_gate` and the suggestion card mirror too. The
  search icon of `search_field` is on the right, and typing starts beside it.
  `theme::vertical(ctx)` is the layout of a column that starts at the start
  edge.
- A category axis on a bar or line chart labels every category that fits.
  It showed only the first label, or dropped the labels of a bar chart.
- A resize handle keeps focus across arrow presses. egui moved focus away
  after the first press, so a keyboard resize took one step.
- A `Dialog` body taller than egui's default area size grows to the room the
  dialog has. It was cut off at that size.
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

- `editable_title` puts the previous title back in `value` when Enter is
  pressed on empty or blank text, and when Escape cancels. Editing ends with
  no commit. Before, the emptied text stayed in `value`.
- The free `breadcrumb()` draws through `Breadcrumb::show`. Its last segment
  is hover-only (no click, no Tab stop) and marked as the current page, as in
  `Breadcrumb`.
- Data tables read the header height from the theme (`sizes.table_header_height`)
  at show time. They used the built-in default, so a changed value had no
  effect.
- `Typeahead::push` honours the live `keyboard.typeahead_timeout`.
- In a combobox with the list open, Page Down and Page Up move the highlight by a
  page, as the docs said. Home and End stay with the text field's caret.
- `modal`, `Dialog`, `AlertDialog`, `Sheet` and `Drawer` no longer panic on a
  context that never called `theme::apply`. Their titles use the typography
  tokens.
- The `native_select` list is named like its trigger, without icon glyphs.
- `ToggleGroupItem::icon_named` draws only the glyph. Its name is the accessible
  name, the tooltip and the typeahead text. Before, the name showed beside the
  glyph.
- The chat avatar, the message gutter and the aligned marker read
  `kit.avatar_sm`. They used `sizes.control_compact`.
- `ai_helper_rail` is `kit.rail_collapsed_width` or `kit.rail_expanded_width`
  wide, or the room the host leaves if that is less. In a wide host both
  states used to fill it.
- `drag_source` draws the lifted body at `kit.drag_grab_alpha` (0.5 by
  default). It was fully opaque.

[Unreleased]: https://github.com/TokitoAI/ui/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/TokitoAI/ui/releases/tag/v1.0.0
