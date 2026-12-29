# Changelog

All notable changes to TokitoUI are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

## [2.0.0] - 2026-12-29

### Upgrading from 1.0

Replace `account_menu_with` with `account_menu`. Remove the plan line and billing callbacks from Studio account menus. Keep the wildcard arm for non-exhaustive enums. To customize the new behavior, handle `ButtonKind::Ghost` and the `AccountAction` variants `CreateOrg`, `HideMyCursor(bool)` and `AskToFollow`. Update struct literals for the new fields listed below. The default feature set remains empty.

### Changes

- A pressed `ToggleButton` is a soft accent wash with accent ink, not the solid accent fill. (#150)
- Presence stack: `PresenceMember::followed` marks the person you follow. Their menu row and people-list eye read "Stop following" and send `PresenceAction::StopFollowing`, still enabled when their view is private, and a double-click on them only jumps. `StudioLabels` gains `presence_stop_following_name`.
- `suggestion_card` cuts a long title with "…" before the status badge on a narrow card, instead of drawing the badge over it. Hovering the title shows all of it.
- The splash keeps its wordmark when the host calls `set_fonts` after it started: it registers Kode Mono again whenever the font is missing.
- `list_row` wraps its text to the row's width, as `list_row_static` does.
- `list_row_detail`: the explanation under a list row, aligned with the row's text.
- `list_row_detail_indent(t)`: the indent of a row's detail text, for anything else placed under it.
- `list_row_static`: a list row that is not a control, with `list_row`'s geometry and wrapping text, for an item that leads nowhere beside clickable rows.
- `inspector_row` no longer justifies a wrapped label, which spread a long key such as "Blocking findings" letter by letter across its column.
- `studio::chat_event_action` draws a `chat_event` row with one small ghost action after the line, such as Retry on a failed run, and returns true when it is clicked. The line stays a label; the action is its own button, described by the line.
- `studio::canvas_top_bar_text` draws the words in a canvas bar's leading slot: label size, foreground, one line, cut to fit.
- `DataRow::rect` returns the visible rect of a table row, for anchoring a hint or popover to it.
- `FieldOptions::caption_label(true)` draws a field's label in the caption style (small, upper-case, tracked), the same as `caption_label`. The label still names the control.
- `studio::name_tag_size` measures a name tag without painting it, so a host can place one above an item or keep it inside a canvas.
- `BannerActions::secondary_tooltip` adds hover text to a banner's secondary button.
- `Popover::owns_keys` lets a passive popover leave the keyboard to the host; the canvas hint uses it.
- Presence avatars in `studio`: `presence_avatar` shows a person or the AI with a colour ring and its state, `presence_note` names a teammate beside a field, and `t.studio.presence` holds the six person colours and sizes. The colours are tested for contrast and for colour-blind separation. `StudioLabels` gains the avatar's state words.
- Presence stack in `studio`: `presence_stack` shows who is in a design as overlapping avatars with a "+N" disc that opens a people list. Clicking an avatar or a list row jumps to that person, a double click or the eye follows them, and right-click opens a Jump/Follow menu. `StudioLabels` gains the stack's words.
- Header with people in `studio`: `studio_header_with_presence` shows the presence stack left of the account slot and returns the choice beside the header's actions, as `(AppHeaderActions, Option<PresenceAction>)`. A narrow header shows one avatar and "+N" before the account chip collapses, and a header with nobody else in the design is unchanged.
- Canvas parts in `studio`: `name_tag` paints a name pill for a cursor or selection, `canvas_hint` shows a self-closing hint beside a canvas item, `follow_frame` draws the follow frame and pill (following, stopped, left, invite) and `canvas_top_bar` marks a mode such as an old version. `StudioLabels` gains the follow pill's words.
- Presence rows in the Studio account menu: `AccountExtras::presence` (an `AccountPresence`) adds "Hide my cursor" with a caption and "Ask everyone to follow me" after the org rows, and the slot reports `AccountAction::HideMyCursor(bool)` and `AccountAction::AskToFollow`. Without it the menu is unchanged. `StudioLabels` gains the three words.
- Version history parts in `studio`: `history_list` (one Tab stop, arrow keys, a named list box with each row's place in the set), `history_row`, `history_day`, `compare_legend` and `t.studio.history`. `StudioLabels` gains the row marks' words and the Compare key's.
- History tokens: `t.studio.history` gains `swatch`, `swatch_stroke`, `swatch_dash` and `swatch_gap` for the Compare-with-now key, and `removed` is now 54% (dark) or 69% (light) of `muted_foreground`, the lowest that reaches 3:1 against the background. The high-contrast presets derive it from their ink.
- `Link::focusable(false)` keeps an enabled link out of the Tab order while it still takes clicks.
- `studio::labels::fill` is public, so apps can fill label templates.
- `studio::history_list_window` draws only the rows of a long version list that show, from one `HistoryItem` per entry, and keeps the list's keys and screen reader places across the whole list: Up, Down, Home, End, PageUp and PageDown reach rows that are not drawn yet. A clicked history row now takes keyboard focus, and a row whose title is cut short shows the whole title in a tooltip.
- `status_card_title` and `status_card_title_with_id` draw a docked status card with a title and no body. Use them for a one-line notice: `status_card` with an empty body leaves a band under the title.

- The suggestion card draws no checkboxes once it is no longer pending. After a partial apply, rows that applied stay in the foreground colour and rows that did not turn muted; in every other status all rows keep the foreground colour. Screen readers read each row as plain text. After a partial apply, an applied row also draws a check mark, and each row is described as "Applied" or "Not applied" (`StudioLabels::row_applied` and `row_not_applied`), so the state is not carried by colour alone. Read-only rows start under the title, except after a partial apply, where they keep the checkbox's width for the check mark.

- The suggestion card's status pill takes a tone: success when applied, a warning when stale, danger when blocked, and info otherwise. Applied and stale no longer share one grey pill.

- A settings row's label no longer truncates: a badge that doesn't fit beside it moves under the label, and a label too long for the row wraps.

- `Avatar::square(true)` paints a rounded square instead of a disc, for the initials and the picture, with the corner radius of the account menu's org mark tile.

- Removed the account menu's plan line and the account pill link: `AccountPlanLine`, `AccountExtras::plan_line`, `account_menu_with` (use `account_menu`), `SlotOutcome::open_billing`, `AppHeaderActions::open_billing`, `pill_link`, `PillLink`, `PillTone` and the `pill_hover_gain` opacity token.

- Tooltips are now a dark popover with an edge in the dark theme (and a light one in the light theme), not an inverted bubble, and every tooltip (tokito's and egui's `on_hover_text`) opens after 0.3 s instead of 0.5 to 0.7 s.

- The account menu offers "Create organization" (the org-list heading turns plural when `can_create_org` is set; `AccountInfo::can_create_org`, `AccountAction::CreateOrg`, `StudioLabels::create_organization`), and an org row can show a logo (`AccountOrg::logo`, `MenuRow::mark_picture`).

- Stacked field labels (`FieldLayout::Vertical`, and `Responsive` when it stacks, and `field_label`) are now the small text size (12 pt by default), medium weight, in muted ink; side labels are unchanged; stacked fields are about 8 pt shorter.

- Field descriptions and error lines are now the small text size.

- `Button::kind` takes a `ButtonKind`; `Button::flush` lines a Ghost or Link button's text up with the column edge.

- `ButtonKind::Ghost`: a text button with no fill or border, in muted ink, for quiet inline actions.

- `studio::settings_section_info` adds an info icon after a settings section label; its tooltip shows on hover and keyboard focus.

- `studio::settings_section_info_first` is that heading with nothing above it, for the first section under a page title.

- `studio::price_value_large` shows a dialog's total price at the title size.

- Added optional decorative edge colours and `Tokens::with_quiet_surfaces()`. Preview Quiet dark or Quiet light in the gallery. Existing themes keep their default borders.

- Added the `splash` feature: `studio::SplashIntro` plays the animated Tokito loading screen, a circuit fly-out that ends in the lockup, and docks it into the app's brand tile when the host is ready. It draws its 3D opening with `egui_glow`, so run the host on the glow renderer. `brand_tile` now keeps the position of its mark for the dock, and the brand mark is a sharper 225 by 240 image with its ring, drawn with mipmaps.

- Set accessibility relationships after drawing their targets. The helpers now omit targets missing from the current frame, and `set_controls` requires an existing trigger.

- Fixed a Windows crash when opening menus and other popups. Tabs and disclosures now identify their visible panels to screen readers.

- Studio account menus can show read-only memberships with `AccountInfo::allow_org_switching(false)`. The active organization stays checked and the menu hides switching shortcuts.

- A `Select` with more than eight options opens with a search field that lists the best matches first, so typing "mah" finds Maharashtra. `Select::search` with `SelectSearch` turns it on or off, and `Select::search_placeholder` and `Select::empty_text` set its words. Searchable lists open below the trigger. A click on a `Select` now gives it the keyboard, and the key that opens a searchable `Select` starts its search.

## [1.0.0] - 2026-12-18

The first public release. It has buttons, forms, overlays, layout, data views and feedback components. They share one theme and work with the keyboard and screen readers. From here on, the public API outside the `studio` feature changes only in a major version.

### Added

- `focus::reach`, `focus::ring_inset` and `focus::ring_circle` are public, for rings that must stay inside a clipped or bordered container or wrap a round control. `theme::row` and `theme::horizontal_end` are library layout helpers, and a row is never shorter than the control target.
- The test harness fills every snapshot with the background colour, so no snapshot shows black outside its content. It also refuses two consecutive snapshots that are byte for byte the same, unless the test says why through `Steps::snapshot_same`. `testing::ink_rect`, `testing::ring_rects` and `testing::assert_all_visible` measure what is painted.
- By pull request:
  - Foundation ([#89](https://github.com/TokitoAI/ui/pull/89)): egui 0.38 and egui-phosphor 0.15, with egui_kittest 0.38 for tests. It adds the `Tokens` theme with four presets (`dark`, `light`, `high_contrast_dark` and `high_contrast_light`), `theme::apply`, `theme::follow_system` and `theme::set_direction`. It also adds the shared focus ring, the keyboard and accessibility helpers, the `testing` harness and the `studio` feature.
  - Actions ([#90](https://github.com/TokitoAI/ui/pull/90)): builders for `Button` with its variants and sizes, `ButtonGroup`, `ToggleButton`, `ToggleGroup`, `Kbd`, `Badge`, `Separator`, `TypeText`, `Progress`, `LoadingSpinner`, `SkeletonView` and `AspectRatio`. The existing free functions stay.
  - Forms ([#91](https://github.com/TokitoAI/ui/pull/91)): `form`, `field` with validation messages that screen readers announce, `input`, `textarea`, `input_group`, `input_otp`, `checkbox` with a mixed state, `switch`, `radio_group`, `number_field`, `slider_field`, `range_slider` and `native_select`.
  - Layout and navigation ([#94](https://github.com/TokitoAI/ui/pull/94)): `Sidebar`, `AppHeader`, `Breadcrumb`, `Tabs`, `Card`, `Accordion`, `Carousel`, `Pagination`, `ResizableGroup`, `Toolbar` and `Empty`.
  - Data and feedback ([#95](https://github.com/TokitoAI/ui/pull/95)): `data_grid`, `tree_view`, `chart` in seven kinds (area, bar, line, pie, donut, radar and radial), `StatTile`, `toaster` with `ToastStack`, `Alert` and `banner`.
  - Studio kit ([#96](https://github.com/TokitoAI/ui/pull/96)): the chat parts `message`, `bubble`, `attachment`, `MessageScroller`, `Questionnaire`, `trace` and `marker`. `drag_source_named` and `drop_zone` let you drag files with the keyboard. `StudioLabels` sets the text that the parts draw on their own.
  - Overlays ([#98](https://github.com/TokitoAI/ui/pull/98)): one engine for every overlay. See Changed below.
  - Blocks and full gallery coverage ([#100](https://github.com/TokitoAI/ui/pull/100)): twelve example screens (`cargo run --example blocks -- <name>`) and every public component in the gallery. `just ci` runs `scripts/check-gallery-coverage.py`, which fails when a public component is missing from the gallery.
  - API docs ([#101](https://github.com/TokitoAI/ui/pull/101)): documentation for every public item, with `missing_docs` denied crate-wide. `just ci` also builds the library on the oldest supported Rust, builds it for `wasm32-unknown-unknown`, and checks that `cargo package` succeeds.
  - The README and its images ([#102](https://github.com/TokitoAI/ui/pull/102)): a rewritten README, `docs/blocks.md` and generated screenshots in `docs/images/`. The same change adds the licence, a contributor guide, the code of conduct, a security policy, and issue and pull request templates. `just docs-check` checks links, naming and style in every Markdown file.
- The studio account menu switches organisations.
  - Each `AccountOrg` row shows a caption under its name (`.caption()`).
  - A click on another row, or Ctrl+1 to Ctrl+9 while the menu is open, returns `AccountAction::SelectOrg(id)`.
  - The active row is checked for screen readers.
  - A row marked `.switching(true)` reads "Switching…", shows a spinner and takes no input. `StudioLabels::switching` replaces the text.
  - With two or more organisations, rows and the header show shortcut hints (`org_row_shortcut_hint`, `org_menu_shortcut_hint`). The hints are platform-specific: ⌃n and ⌘⇧O on macOS, Ctrl+n and Ctrl+Shift+O elsewhere.
  - `open_account_menu(ctx, id)` opens the menu from code.
- `MenuRow::caption`, `menu_label_with_hint` and `Sizes::menu_row_caption_height` for two-line menu rows, and the studio `quiet_line` for a muted line of wrapped text.
- `SettingsRow::new(label)` starts a settings row from its label.
- `ChartOptions::paint_label` paints each label of a chart set to `LabelMode::Custom`. Without a painter, `Custom` prints like `Value`, using `label_format`.
- `PaginationLabels` holds every word of a `Pagination`, including the accessible names of its buttons and the "Page n of m" summary. The defaults are the previous English text.
- `status_card_with_id` takes an explicit id, so two docked status cards in one parent can share a title. `status_card` keeps using the title as the id.
- Each block's `show` returns `Some(Action)` when a button is pressed, and the blocks example shows each one as a toast. Ctrl+K in the app shell opens the command palette, and the settings theme picker changes the theme at once.
- `Separator::label` draws its text in the middle of the line. The line is decorative only when it has no label.
- `theme::vertical`, a column layout that follows the text direction, and `testing::text_span`, which measures the width of painted text.
- `Sizes::column_narrow`, `column_medium` and `column_wide` for table column widths.

### Changed

- Overlays run on one engine. Popovers, menus, selects, comboboxes, the command palette, date pickers, dialogs, sheets and drawers share one stack for Escape, outside presses, focus and layering.
  - An overlay opened inside a dialog draws above it.
  - Escape and an outside press reach only the topmost overlay.
  - A dialog opened from a popover or menu keeps that popover open beneath it.
  - A dialog belongs to the overlay whose control opened it, by a click or from keyboard focus. A dialog opened from code belongs to no overlay, wherever the pointer rests.
- The breadcrumb ellipsis menu, the native select list, the data grid page-size picker and the mobile sidebar sheet now use the overlay engine. They draw above a dialog that contains them. Escape closes only them.
- The mobile sidebar sheet shows its `accessible_label` as a title and focuses its first item on open. `Sidebar::sheet_labels` replaces the text of its controls. The close button is still named "Close sidebar".
- `modal`, `modal_with` and `modal_closable` still move no focus on open. A `Dialog` focuses its first control on open.
- Info banners, action banners and info status cards use the `info` colour instead of grey. Status chips, pills and dots stay grey.
- The default `StudioLabels::status_stale` text is "Stale: schematic changed" (it was the same words with a dash instead of a colon).
- The `radio_group` docs say it follows the WAI-ARIA radio group pattern: the arrow keys on both axes move the selection.
- The `stat_tile` docs name the real colours of its caption and value.

### Upgrading from a pre-1.0 revision

- Studio widgets are behind the `studio` feature and live in `tokito_ui::studio`.
- Public enums and option structs are `#[non_exhaustive]`. Build options with a constructor or `Default`, then set their public fields. Add a fallback arm to a `match` on an enum.
- `colors.accent` and `colors.accent_soft` are now `colors.primary` and `colors.primary_soft`. For purple, use `colors.violet` and `colors.violet_soft`.
- Overlays no longer write egui popup memory, so `egui::Popup::is_any_open`, `egui::Popup::is_id_open` and `egui::Popup::open_id` no longer see them. Use `tokito_ui::components::overlays::any_open`, `is_open` and `set_open` instead. `close_all` closes every uncontrolled overlay. A controlled overlay closes through its caller's flag.
- An open popover's accessible name now comes from its trigger, so look it up by the trigger's label.
- Overlay text that TokitoUI writes on its own can now be replaced. `DialogLabels` covers dialogs, sheets and drawers. `PickerLabels` covers comboboxes and the command palette. `MenuLabels` covers menus. Each has a `.labels(...)` setter. The defaults are the previous English strings.
- `AccountAction` and `AccountOrg` are no longer `Copy`, because `AccountAction::SelectOrg` carries the organisation id. Clone them where you copied them before.
- `Pagination::labels(prev, next)` becomes `Pagination::labels(PaginationLabels { previous, next, .. })`. Start from `PaginationLabels::english()` and set the fields you want.
- `number_input(ui, t, id, value, ...)` becomes `number_input(ui, t, id, label, value, ...)`. The accessible name is no longer a fixed "Quantity".
- `Typeahead::push(text, now)` becomes `Typeahead::push(ctx, text, now)`.
- `DataTable::header_height` is now `Option<f32>`. Read it as `table.header_height.unwrap_or(t.sizes.table_header_height)`. The setter call is unchanged.
- `AttachmentState::Idle` is removed. It drew exactly like `Done`. Use `Done`.
- Removed token fields that nothing read: `colors.success_foreground`, `colors.warning_foreground`, `colors.info_foreground`, `Radius::xl`, `Layers::BASE`, `Layers::SURFACE`, `KitMetrics::avatar_lg` and `KitMetrics::scroller_row_estimate`. Saved themes that name the colour fields still load. Use `egui::Order::Background` or `egui::Order::Middle` in place of the two layers.
- `KitMetrics::avatar_sm` defaults to 28 (was an unread 24). The chat avatar now reads it.
- `ToggleGroupItem` gains a public `icon_only` field. Build the item with `ToggleGroupItem::new` and set the field, as the struct is `#[non_exhaustive]`.
- `column_widths` and `header_min_widths` are no longer public. They stay reachable through `testing::inspect`.

### Fixed

- Code blocks keep the file name and Copy button, hiding the language badge when the file name has an extension. Syntax highlighting and the accessible description still use the language.
- Forms distinguish hover from press and show which overlapping range handle has keyboard focus. Menus and dialogs leave room for focus rings, including inside narrow layouts.
- Charts keep additional rings visible and ignore clicks on axis labels and slice gaps. Data grids and workspace controls keep focus visible.
- Studio preserves line breaks in licence notices, keeps one-line toasts compact and leaves room for keyboard focus in chat.
- Horizontal and vertical scrollbars follow the theme in blocks, Studio and the live demos. The Dual pane list leaves room for the resize grip, and the Dashboard no longer scrolls sideways just to fit its frame.

- A focused command palette or combobox search field no longer shows a second line under its focus ring. The row's hairline stuck out past the ring's rounded corners; it is now drawn only while the ring is not.
- The library no longer panics in the browser. It read the clock through `std::time::Instant`, which panics on `wasm32-unknown-unknown`, so the first toast or settings status crashed a web app. It now uses `web_time::Instant`, which is std's type on native, so no signature changes there. `just ci` fails when `src/` names std's `Instant` or `SystemTime::now`.
- Tab no longer wraps back to the top of the page when it lands on a slider, a range slider, a `segmented` control or a field label. These widgets asked egui to ignore focus after egui had already handed it to them, which dropped focus, so nothing after them could be reached with the keyboard. Each of them now takes clicks and drags without being a Tab stop. Only the selected `segmented` segment is a Tab stop, as its documentation says. This also changes what opens focused: a sheet, dialog, drawer or popover whose first focusable item is a field label, a slider rail or an unselected segment now focuses that control when it opens, where before it opened with nothing focused. Clicking an enabled field label now reliably moves focus to its control, as its documentation says, and the label keeps its accessible bounds and click action.
- Visual polish, part one, the shared foundation. Every snapshot changes once, because of three of these fixes (the icon centring, the opaque snapshot canvas and the stroke rule):
  - Icons are centred on the point they are painted at. egui-phosphor draws every glyph a tenth of its size low, and an icon beside a label now shares the centre of the label's capitals.
  - egui's own buttons and menu rows use the token fills on hover, press and open, and a focused field shows focus only through the ring. The text caret is the foreground colour. A pressed control has its own fill, where it used to look the same as hover. The light card hover fill is now visible on a card.
  - The dialog, sheet, drawer and alert dialog share one header: the close button is centred on the title, the description and body mirror in right-to-left text, and the close button stays at the end edge when the body widens the dialog. A narrow footer gives equal-width buttons, and the small alert dialog centres its footer.
  - Bordered controls draw their stroke inside the allocated rectangle, where it used to sit half a point outside.
  - A small icon button keeps a legible glyph, and an icon-size button with a label is as wide as its label.
  - `warning_soft` is opaque in both palettes.
- After the toaster's hotkey moves focus to a notification, a click elsewhere on the page clears the saved focus position. If you then tab into a notification and press Tab on its last button, focus moves to the next control on the page. It no longer jumps back to where focus was before the hotkey.
- Every component, studio controls included, follows `theme::set_direction`.
  - In a right-to-left layout, text, labels, descriptions and error messages start at the right edge. They stuck to the left before.
  - The studio settings screen mirrors from end to end. The chat puts the assistant at the start edge and the user at the end edge.
- A category axis on a bar or line chart labels every category that fits. It showed only the first label, or dropped the labels of a bar chart.
- A resize handle keeps focus across arrow presses. egui moved focus away after the first press, so a keyboard resize took one step.
- A `Dialog` body taller than egui's default area size grows to the room the dialog has. It was cut off at that size.
- With reduced motion on, popovers, menus, pickers, tooltips, dialogs, sheets and drawers appear at full opacity at once. egui's own area fade-in, which ignored the preference, is off.
- Sheet and drawer bodies show under their header. They had no room, so their content was clipped away.
- Toasts and the floating status card draw above an open dialog, and their buttons stay clickable.
  - A press on a card no longer counts as a press outside the dialog or a popover. A press between two cards still does.
  - Tab stays inside the dialog. The toaster's hotkey (Alt+T by default) moves focus to the notifications, with or without a dialog open. It goes to the toasts first, then the floating status card. Each further press of the hotkey moves focus to the next one and wraps after the last. Inside a notification, Tab and Shift+Tab move between its buttons. If you reached a notification with the hotkey, three things return focus to where it was before: tabbing past its first or last button, pressing Escape, or closing it.
  - Their buttons' tooltips are overlay tooltips that draw above the card. Like every overlay tooltip, they also open on keyboard focus.
- A tooltip is as tall as its text. It used to fill the room between its trigger and the window edge.
- A focus ring on a control at the edge of a dialog, sheet or drawer body is drawn whole. The body's scroll area clipped it, along with the bottom row of the controls' borders.
- The account chip draws its open state while its menu is open. It now reads the overlay engine instead of egui popup memory.
- `editable_title` puts the previous title back in `value` when Enter is pressed on empty or blank text, and when Escape cancels. Editing ends with no commit. Before, the emptied text stayed in `value`.
- The free `breadcrumb()` draws through `Breadcrumb::show`. Its last segment is hover-only (no click, no Tab stop) and marked as the current page, as in `Breadcrumb`.
- Data tables read the header height from the theme (`sizes.table_header_height`) at show time. They used the built-in default, so a changed value had no effect.
- `Typeahead::push` honours the live `keyboard.typeahead_timeout`.
- In a combobox with the list open, Page Down and Page Up move the highlight by a page, as the docs said. Home and End stay with the text field's caret.
- `modal`, `Dialog`, `AlertDialog`, `Sheet` and `Drawer` no longer panic on a context that never called `theme::apply`. Their titles use the typography tokens.
- The `native_select` list is named like its trigger, without icon glyphs.
- `ToggleGroupItem::icon_named` draws only the glyph. Its name is the accessible name, the tooltip and the typeahead text. Before, the name showed beside the glyph.
- The chat avatar, the message gutter and the aligned marker read `kit.avatar_sm`. They used `sizes.control_compact`.
- `ai_helper_rail` is `kit.rail_collapsed_width` or `kit.rail_expanded_width` wide, or the room the host leaves if that is less. In a wide host both states used to fill it.
- `drag_source` draws the lifted body at `kit.drag_grab_alpha` (0.5 by default). It was fully opaque.

[2.0.0]: https://crates.io/crates/tokito_ui/2.0.0
[1.0.0]: https://crates.io/crates/tokito_ui/1.0.0
