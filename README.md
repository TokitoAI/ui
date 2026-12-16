# tokito_ui — an egui component library for Rust desktop apps

**Ready-made [egui](https://github.com/emilk/egui) components — cards, modals,
buttons, inputs, menus, toggles — plus light/dark theming and Phosphor icons.
A small, opinionated UI component library and design system for Rust GUI apps.**

`tokito_ui` is an **egui 0.38 component library**: a flat colour-token palette,
a theme applier, icon helpers, and a set of composable widget primitives. It is
the shared design layer of the
[Tokito](https://github.com/TokitoAI/tokito) desktop schematic studio, and
drops into any [`egui`](https://github.com/emilk/egui) /
[`eframe`](https://github.com/emilk/egui/tree/master/crates/eframe)
application.

Think of it as a lightweight, native-Rust take on a shadcn-style component
set for egui — you own the look, the components compose.

It is not a framework. Every component is a free function; there is no global
state. Keywords: egui components, egui widgets, egui ui library, Rust GUI,
eframe, immediate-mode UI, design system, dark mode.

## Gallery

| Dark | Light |
|---|---|
| ![tokito_ui — dark](docs/gallery-dark.png) | ![tokito_ui — light](docs/gallery-light.png) |

Run `cargo run --example gallery` to browse the generic families. Add
`--features studio` for the product page. Product widgets such as
`chat_activity`, the account controls and the save indicator are exported
from `tokito_ui::studio` with this opt-in feature.

Use `theme::apply(ctx, &tokens)` to switch presets. Pass a dark and a light
palette to `theme::follow_system(ctx, &dark, &light)` to follow the OS with
custom colours or high contrast. Read the active palette with `theme::tokens(ctx)`.
Both functions preserve the host's interaction size and animation time.
Tokito controls use `focus::target` for the 24-point minimum.
With `serde`, themes store their `base` preset (`dark`, `light`,
`high-contrast-dark` or `high-contrast-light`). Missing groups and nested
fields inherit that preset. For example, `{"base":"light","sizes":{"menu_width":280}}`
keeps the light palette. Older documents without a base use `colors.dark`
when present and otherwise default to dark.

Run `just ci` to compare dark and light PNGs under `tests/snapshots/<family>/`.
The `testing` feature bundles Inter Variable under the SIL Open Font License
in `licenses/inter.OFL.txt`. The harness compares every pixel at zero YIQ
distance tolerance. On Linux without a GPU, install Mesa lavapipe. The test
recipe sources `~/.local/lavapipe/env.sh` when it exists. Use `just snapshots`
to regenerate changed images and inspect the diff before committing.
A grid can cover a variant and size matrix if every combination is visible.
Use `testing::steps` to capture each interaction separately, including hover,
focus, pressed, open, invalid and keypress states. Keep each theme in its own PNG.
The harness trims unused transparent space on the right and bottom after rendering.
This preserves widget positions and takes no extra input steps. Full-bleed panels
and blank frames after dismissal keep the original viewport.

Each `testing::steps` case gets its own theme and a 1/60-second input step.
Use `testing::enable_motion(&h)` after building to sample a transition.

```rust
use tokito_ui::testing;

testing::steps(|case| {
    let mut h = testing::builder(case.tokens)
        .with_size([240.0, 100.0])
        .build_ui(|ui| { let _ = ui.button("Save"); });
    h.run_steps(3);
    case.snapshot(&mut h, "actions/save-rest");
    h.key_press(egui::Key::Tab);
    h.run_steps(3);
    case.snapshot(&mut h, "actions/save-focused");
});
```

---

## Install

```toml
[dependencies]
tokito_ui = { git = "https://github.com/TokitoAI/ui" }
```

`tokito_ui` pins `egui` **0.38** and `egui-phosphor` **0.15.x**. Bump both
together — check crates.io for the `egui-phosphor` release that depends on
your target `egui` version before bumping either.

## Setup — once, at startup

```rust
// 1. fonts — register your text fonts, then the icon font.
let mut fonts = egui::FontDefinitions::default();
// ... insert your proportional + monospace fonts ...
tokito_ui::theme::add_phosphor(&mut fonts);
ctx.set_fonts(fonts);

// 2. theme — apply tokens to the egui context.
let tokens = tokito_ui::Tokens::dark();   // or ::light(), or ::from_name("dark")
tokito_ui::theme::apply(ctx, &tokens);
```

`theme::apply` sets the visuals, a named type scale (`Heading`, `h2`, `h3`,
`Body`, `Small`, …) and spacing. Re-call it whenever the theme changes.

## Use

```rust
use tokito_ui::components as c;
let t = tokito_ui::Tokens::dark();

c::page_header(ui, &t, "Projects", "Open a recent project.");

let card = c::card(ui, &t, "Open Arduino Shield v2", egui::vec2(300.0, 134.0), |ui| {
    ui.label("Arduino Shield v2");
});
if card.clicked() { /* open it */ }
```

---

## Tokens

Start with `Tokens::dark()`, `light()`, `high_contrast_dark()` or
`high_contrast_light()`. The structs are `Copy` and non-exhaustive.

```rust
let mut t = tokito_ui::Tokens::dark();
t.colors.primary = egui::Color32::from_rgb(0xff, 0x6b, 0x35);
t.sizes.control_md = 36.0;
t.motion.reduced = true;
```

Use `colors.primary` and `colors.primary_soft` for the old teal `accent`
and `accent_soft`. Purple uses `colors.violet` and `colors.violet_soft`.
Use `opacity` for alpha and blend strengths, `spacing` for gaps, `sizes` for
control dimensions, `radius` for corners, `typography` for type and `elevation`
for shadows. The `motion`, `keyboard` and `feedback` groups set interaction
timing. The optional `studio` group holds product dimensions, opacity, palettes and timing.

## Components

Generic families are re-exported from `tokito_ui::components`. Enable `studio`
and import `tokito_ui::studio` for account, code input, billing, settings, chat,
save status and other product controls. `components::app_header` takes a label
and three slots. `studio::studio_header` supplies the desktop content.
Use constructors or `Default` for non-exhaustive options and assign overrides.

| Component | Signature (abbreviated) | What it is |
|---|---|---|
| `card` | `card(ui, t, label, size, \|ui\| …) -> Response` | Animated, clickable fixed-size container. Compose domain cards from it. |
| `new_tile` | `new_tile(ui, t, label, sublabel, size) -> Response` | A dashed "create new …" tile. |
| `icon_button` | `icon_button(ui, t, glyph, side) -> Response` | A square, frameless icon button. |
| `text_button` | `text_button(ui, t, kind, label, height) -> Response` | A text button — `ButtonKind::Primary` / `Secondary`. |
| `icon_text_button` | `icon_text_button(ui, t, kind, icon, label, height) -> Response` | `text_button` with a leading Phosphor glyph. An empty `label` makes it a square `height × height` glyph-only button (a toolbar's "⋯"). |
| `link` | `link(ui, t, label) -> Response` | An inline accent-coloured text link. |
| `badge` | `badge(ui, t, text) -> Response` | A small bordered count / status pill. |
| `list_row` | `list_row(ui, t, job, selected) -> Response` | A full-width, left-aligned, hover-highlighted row. |
| `text_input` | `text_input(ui, t, id_source, &mut String, hint, width) -> Response` | A bordered single-line input. |
| `text_input_with_rows` | `text_input_with_rows(ui, t, id_source, &mut String, hint, width, rows) -> Response` | The same input chrome with bounded multiline editing and scrollable overflow; no content truncation. |
| `search_field` | `search_field(ui, t, id_source, &mut String, hint, width) -> Response` | `text_input` with a leading magnifier. |
| `secret_input` | `secret_input(ui, t, id_source, &mut String, hint, width) -> Response` | `text_input` that masks its content (API keys, secrets). |
| `toggle` | `toggle(ui, t, &mut bool, label) -> Response` | An animated switch with a trailing label. |
| `menu_button` | `menu_button(ui, t, id_source, glyph, side, \|ui\| …)` | A kebab trigger that opens a popup of `menu_item`s. |
| `menu_item` | `menu_item(ui, t, glyph, label) -> bool` | One row of a `menu_button` popup (a `menu_row` with an icon). |
| `popup_menu` | `popup_menu(&trigger, t, id_source, \|ui\| …)` | Attach a popup menu to any trigger response: at least 256 pt wide (`sizes.menu_width`), growing to a long row's label up to `sizes.menu_max_width` (430 pt), then cutting it with "…", `card` fill, hairline border, shadow, flush rows. Right-aligned when the trigger is in the right half of the window. `popup_menu_w(&trigger, t, width, id_source, …)` sets another width. |
| `menu_row` | `menu_row(ui, t, MenuRow { icon, mark, indent, label, hint, checked, interactive }) -> Response` | A 30 pt menu row: `row_hover` on hover, `row_selected` pressed, an optional shortcut hint and check; a label past the menu's cap is cut with "…" and shown in full on hover. A checked row reports as selected. `interactive: false` makes a display-only row. |
| `menu_separator` / `menu_label` / `menu_note` | `menu_separator(ui, t)` · `menu_label(ui, t, text)` · `menu_note(ui, t, text)` | A full-bleed hairline (9 pt), a sentence-case section label, and a wrapping note. |
| `org_mark` | `org_mark(ui, t, name, side) -> Response` | A small rounded square with an organization's initial. |
| `popover` | `popover(&trigger, id_source, width, \|ui\| …)` | A click-to-toggle panel under a trigger that **stays open** while its contents are clicked; closes on click outside, Escape, or the trigger again. Modal-aware like `popup_menu`. |
| `save_status` | `save_status(ui, t, id_source, &SaveStatusView { glyph, label, tone, busy }) -> Response` | The header save status: a glyph, optional short label and optional attention dot (`SaveTone::Attention`), always in calm `text_2` ink. Pure view: the app passes state in each frame. The label cross-fades over 300 ms with its width easing; `busy` spins the glyph. `response.clicked()` means "popover requested" — pair with `popover`. |
| `action_banner_with` | `action_banner_with(ui, t, kind, glyph, title, body, actions: BannerActions) -> BannerResponse` | `action_banner` with up to two actions and an optional dismiss ✕ (accessible label "Dismiss"). The actions are laid out from the right edge first and the text wraps in what is left, so a narrow window never pushes a button out of the banner. `action_banner` delegates to it. |
| `avatar` · `avatar_named` | `avatar(ui, t, seed, diameter) -> Response` · `avatar_named(ui, t, colour_seed, initials_of, diameter)` | A round avatar with the initials of a name or email (`avatar_named` takes the colour from an email and the initials from a display name) on one of eight fixed colours (white text at 4.5:1 or better) picked from it (`initials`, `avatar_color`). |
| `account_slot` | `account_slot(ui, t, id_source, &AccountSlot) -> Option<AccountAction>` | The header's top-right slot: a settings gear, "Sign in" + a gear, or the avatar + org chip (`account_chip`) opening the account menu (`account_menu`: identity, organizations, Account, Settings, Sign out). `studio_header` takes one. |
| `menu_item_with_hint` | `menu_item_with_hint(ui, t, glyph, label, hint) -> bool` | A `menu_item` with a right-aligned muted shortcut hint. |
| `provider_button` | `provider_button(ui, t, ProviderMark, label, width, height, enabled) -> Response` | A full-width "Continue with Google / GitHub" button; dimmed and inert when not `enabled`. |
| `or_divider` | `or_divider(ui, t, label, width)` | A rule with a centred "or". |
| `code_input` | `code_input(ui, t, id_source, &mut String, width) -> CodeInputResponse` | One field for an 8-digit sign-in code; a paste with spaces or hyphens is normalised (`normalize_code`) and reports `complete` / `submitted`. |
| `toolbar` | `toolbar(ui, t, height, \|ui\| left…, \|ui\| right…) -> Response` | One full-width row, every control on one centre line: a left group (chips, a filter field that shrinks first) and a right-to-left action group. |
| `tab_bar` | `tab_bar(ui, t, label, items, selected) -> Option<usize>` | Labeled navigation with icons when there is room. Narrow strips preserve labels, omit decorative icons and dividers, and wrap as needed. |
| `modal` | `modal(ctx, t, &mut bool, title, width, \|ui\| …)` | A centred dialog over a dimmed backdrop; the title and a close button, then the content in a 16 pt inset. `modal_with(…, ModalChrome::Bar, …)` is a 48 pt title bar over a hairline with an unpadded body, for a dialog with a full-height sidebar (Settings). Escape is left to a focused `inline_text_field`. |
| `modal_closable` | `modal_closable(ctx, t, &mut bool, title, width, closable, \|ui\| …)` | `modal` that can be locked: with `closable` false, Escape, the scrim and the close button do nothing. |
| `any_modal_open` | `any_modal_open(ctx) -> bool` | Whether a `modal` was on screen last frame; global shortcuts check it before acting. |
| `page_header` | `page_header(ui, t, title, subtitle)` | A large title over a muted subtitle. |
| `section_header` | `section_header(ui, t, title, action) -> Option<Response>` | An `h2` with an optional right-aligned action link. |
| `nav_item` | `nav_item(ui, t, label, selected) -> Response` | A 30 pt sidebar nav row; selection is quiet (a `row_selected` fill and a medium-weight label), hover is `row_hover`. `nav_item_icon(ui, t, glyph, label, selected)` adds a leading icon; `nav_account_item(ui, t, Option<&AccountInfo>, selected)` is the person row at the top of a settings sidebar; `nav_group_label` labels a group. |
| `settings_page` / `settings_section` / `settings_card` / `settings_row` / `settings_footnote` | `settings_row(ui, t, SettingsRow { label, description, clickable, leading, prominent, error }, \|ui\| control) -> Response` | A settings page: a title, section labels, cards of label-left / control-right rows (at least 56 pt, hairlines between, `Leading` avatar / glyph / provider mark / brand tile), footnotes. `settings_shell` lays out the sidebar and the scrolling body. |
| `pill` · `switch` | `pill(ui, t, text)` · `switch(ui, t, &mut bool, label)` | A neutral round pill (a plan); a bare 32 × 18 switch. |
| `inline_text_field` + `FieldStatus` | `inline_text_field(ui, t, id_source, &mut String, hint, width, FieldStatus) -> Response` | A single-line field that saves itself: focus ring, trailing Saving / Saved / failed state, `Invalid` ring; the caller commits on Enter or blur and reverts on Escape. The message goes in the row (`FieldStatus::message`). |
| `notices_view` + `Notice` | `notices_view(ui, t, notices)` | A licence-notices page: a section per `Notice { name, summary, text }`. `tokito_ui::THIRD_PARTY_NOTICES` lists this crate's (Phosphor Icons, egui-phosphor, the GitHub mark); each text is an upstream file vendored unmodified under `licenses/`. |
| `ghost_icon_button` · `text_button_sized` | `ghost_icon_button(ui, t, glyph, side, ink)` · `text_button_sized(ui, t, kind, ButtonSize::Sm \| Md, label)` | A frameless icon button with a `row_hover` hover; a button at a named size (`Sm` is 30 pt with 13 pt text). |
| `checkbox` | `checkbox(ui, t, &mut bool, label, description) -> Response` | A square checkbox with a label and optional description line. |
| `segmented` | `segmented(ui, t, label, options, &mut usize, width) -> Response` | A horizontal segmented control (mutually-exclusive options). |
| `tier_slider` + `TierStop` | `tier_slider(ui, t, id_source, caption, &stops, current, current_detail, marked) -> TierSliderResponse` | A full-width log-scaled slider that snaps to fixed stops (price tiers): caption + value, ticks with compact labels (skipped when they'd collide), one detail line that previews the stop under a drag / hover. Commits only on release, click, or ←/→ / Home / End while focused; Escape cancels a drag. Named `caption` with a slider role for accessibility. |
| `select` | `select(ui, t, id_source, current, width, \|ui\| …) -> Response` | A dropdown — trigger box + popup of `select_option`s. |
| `select_option` | `select_option(ui, t, label, selected) -> bool` | One option row inside a `select` popup. |
| `banner` | `banner(ui, t, kind, glyph, title, body) -> Response` | A status callout — `BannerKind::Success` / `Danger` / `Warning` / `Info`. |
| `status_overlay` | `status_overlay(ctx, t, id, offset, width, kind, glyph, title, action, \|ui\| …)` | A compact floating status panel with an optional header action and an always-visible dismiss button. |
| `status_card` | `status_card(ui, t, kind, glyph, title, action, \|ui\| …)` | The inline/docked counterpart to `status_overlay`; participates in panel layout and never covers adjacent controls. |
| `docked_footer` / `scrollable_content` | `docked_footer(ui, t, id, height, content)` then `scrollable_content(ui, t, id, content)` | Persistent bounded footer plus independently scrolling inspector body. |
| `collapsing` | `collapsing(ui, t, id_source, label, \|ui\| …)` | A collapsible "Advanced options" disclosure section. |
| `cad_tool_button` + `paint_phosphor_glyph` | `cad_tool_button(ui, t, side, selected, tooltip, \|p, r, ink\| …)` | A square, toggleable CAD tool-rail button. Caller paints the icon via the closure — pass `paint_phosphor_glyph(GLYPH)` for Phosphor, or paint hand-drawn schematic strokes. |
| `data_table` + `DataColumn` / `DataTable` | `data_table(ui, t, id, &cols, &mut SortState, DataTable::new(n, 48.0).selected(sel).tones(&tones).footer(52.0, \|ui\| …), \|row, i\| row.col(\|ui\| …))` | A full-width grid with caption headers (click-to-sort), fixed/flex columns, vertically centred clipped cells, attention row tones, a selected row, an optional footer; returns the clicked row. |
| `toast_overlay` + `ToastStack` | `toast_overlay(ctx, t, &mut ToastStack)` | Transient bottom-right notifications. `ToastStack` is the owned queue; push from anywhere, paint once per frame. `push_with_action` adds a button to a card toast; `push_action_line(key, msg, kind, label, tag)` is a compact one-row toast (message + inline button, ~38 px) that replaces a showing toast with the same key (timer reset) — read its payload first with `live_action_tag(key)` to merge runs. `toast_overlay` returns the action clicks. `set_keyed_with_cooldown(key, msg, kind, cooldown)` upserts a keyed toast in place and ignores the key for `cooldown` after it goes away; `count()` / `count_for_prefix("sync:")` are test helpers. Cards have no "Error"/"Warning" header: the message is the title. |
| `chip` | `chip(ui, t, label, selected) -> bool` | A small toggleable pill — filter chip / tag. Returns `true` on click. |
| `content_card` | `content_card(ui, t, \|ui\| …)` | A bordered, padded panel for grouping content. Grows to fit; not clickable. |
| `inspector_row` | `inspector_row(ui, t, label, value)` | Label-on-left, value-on-right key/value row for inspector / property panels. |
| `list_section_label` | `list_section_label(ui, t, label, count)` | "Symbols (24)" style group label for dense side-panel lists. |
| `empty_state` | `empty_state(ui, t, message)` | Centred "nothing here" placeholder card. |
| `gate_overlay` | `gate_overlay(ui, t, badge_icon, heading, body, button_icon, button_label) -> bool` | Full-bleed gated/locked state — heavy scrim, brand tile + corner badge, display heading, subline, primary CTA. Returns `true` when the CTA is clicked. |
| `inline_gate` | `inline_gate(ui, t, glyph, title, body, note, button_label) -> bool` | A compact card asking for something (sign-in) above the control it came from, without covering it. |
| `chat_activity` | `chat_activity(ui, t, id_source, label, detail)` | Assistant loading/activity bubble with subtle dots and status copy for slow background work. |
| `suggestion_card` | `suggestion_card(ui, t, header, status, ops, state)` | Reviewable operations; `ApplyBlocked` is read-only without claiming document drift. Host recovery owns retry/correction. |

### Icons

```rust
use tokito_ui::icons;
icons::icon(icons::ph::FOLDER, 16.0, t.colors.subtle_foreground);              // RichText
icons::icon_text(icons::ph::PLUS, 14.0, "New", 13.0, t.colors.foreground); // LayoutJob
```

`icons::ph` re-exports the Phosphor Regular glyph constants. Icons render
through a dedicated font family so their codepoints never collide with a
text font.

---

## Design rules

- **Context-scoped theme.** Pass the installed palette to controls that take `&Tokens`.
- **Primitives, not finished widgets.** `card` is a container; a "project
  card" is something *you* compose.
- **Hover animates** via `motion::hover`, respecting reduced motion.
- **Stable ids.** Anything with internal state (`text_input`, `search_field`,
  `menu_button`) takes an explicit `id_source` — never derive a widget id
  from layout position.

See `AGENTS.md` for the full contributor guide.

## Building the docs

`tokito_ui` is fully rustdoc-commented:

```sh
cargo doc --no-deps --open
```

## License

MIT.
