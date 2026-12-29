# TokitoUI

Themeable components for [egui](https://github.com/emilk/egui), the immediate-mode GUI library for Rust.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.png">
  <img alt="The dashboard block: four stat tiles, an alert about end-of-life parts and a table of recent builds with status badges" src="docs/images/hero-light.png">
</picture>

TokitoUI targets egui 0.38. It has buttons, form fields, menus, dialogs, sheets, tables, charts, toasts and date pickers. Every component takes its colours and sizes from one theme. Each interactive component works with the keyboard and tells screen readers what it is.

In Cargo and in code, TokitoUI is the `tokito_ui` crate.

## Part of Tokito

TokitoUI is part of [Tokito](https://tokito.dev), a desktop app for designing circuit boards. The app draws its panels, dialogs, menus and settings with TokitoUI. We add new controls here before the app uses them. We keep the library open so that other egui apps can use the same parts.

The optional `studio` feature holds controls that only make sense inside Tokito: the chat panel, account and billing controls, and the settings screens. They are public because the app uses them. Read or borrow them if they help, but expect them to change when Tokito does.

## Decorative borders

On the development branch, call `Tokens::dark().with_quiet_surfaces()` or
`Tokens::light().with_quiet_surfaces()` for quieter cards, tables and panels.
The gallery offers both under Quiet dark and Quiet light. High-contrast presets
and explicit `colors.surface_edges` settings stay unchanged. Without an override,
surfaces follow your existing `border` and `border_strong` colours.

## Install

Run `cargo add tokito_ui` to install [TokitoUI from crates.io](https://crates.io/crates/tokito_ui), or add this to `Cargo.toml`.

```toml
[dependencies]
tokito_ui = "2.0.0"
```

It depends on egui-phosphor 0.15. If your app runs on eframe, use eframe 0.38. Upgrade egui, eframe and TokitoUI together.

| Feature | What it adds |
|---|---|
| `serde` | Saving and loading a theme as JSON |
| `testing` | The screenshot test harness, with the Inter font bundled |
| `studio` | Tokito's own controls, in the `studio` module |
| `splash` | Animated startup screen with OpenGL. Enables `studio`. |
| `chrono`, `jiff` | Conversions between the date pickers' `CivilDate` and those crates' dates |

None of them is on by default.

## Quick start

```rust,no_run
use eframe::egui;
use tokito_ui::{components as c, icons::ph, theme, Tokens};

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Hello TokitoUI",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            theme::add_phosphor(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            theme::apply(&cc.egui_ctx, &Tokens::dark());
            Ok(Box::new(Hello::default()))
        }),
    )
}

#[derive(Default)]
struct Hello {
    name: String,
    notify: bool,
}

impl eframe::App for Hello {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());
        egui::CentralPanel::default().show(ui, |ui| {
            c::page_header(ui, &t, "New project", "You can rename it later.");
            let name = c::Control::new(ui.scope_id().with("name"), "Project name");
            c::field(ui, &t, c::FieldOptions::new(name), |ui, control| {
                c::input(ui, &t, c::InputOptions::new(control), &mut self.name)
            });
            let _ = c::toggle(ui, &t, &mut self.notify, "Email me when a build finishes");
            if c::Button::new("Create project").leading_icon(ph::PLUS).show(ui, &t).clicked() {
                println!("Creating {}", self.name);
            }
        });
    }
}
```

This opens a window with a page header, a text field with a label, a toggle and a button, in the dark theme. `theme::add_phosphor` installs the icon font that the components use.

To see every component, clone this repository and run the gallery:

```sh
cargo run --example gallery
cargo run --example gallery --features studio
```

The second command adds Tokito's own controls.

## Documentation

Every public item has API docs, and most have an example. Read the [API documentation on docs.rs](https://docs.rs/tokito_ui) or build it locally from a clone or a project that depends on TokitoUI.

```sh
cargo doc --open --all-features -p tokito_ui
```

## Theming

A theme is a `Tokens` value. Install it on the egui context, and components read it from there:

```rust
use tokito_ui::{theme, Tokens};

let ctx = egui::Context::default();
let mut tokens = Tokens::light();
tokens.colors.primary = egui::Color32::from_rgb(0xd9, 0x48, 0x1c);
tokens.radius.md = 10.0;
theme::apply(&ctx, &tokens);
assert_eq!(theme::tokens(&ctx).colors.primary, tokens.colors.primary);
```

![The same panel, with a switch, a checkbox, two buttons and a badge, in the dark, light, high-contrast dark and high-contrast light presets](docs/images/themes.png)

- The four presets are `Tokens::dark()`, `light()`, `high_contrast_dark()` and `high_contrast_light()`. `Tokens::from_name("light")` picks one by name, and an unknown name gives the dark preset.
- `theme::follow_system(&ctx, &dark, &light)` applies your dark or light theme to match the operating system's setting, and switches when that setting changes.
- A `Tokens` value has these groups: `colors`, `spacing`, `sizes`, `radius`, `typography`, `elevation`, `opacity`, `motion`, `keyboard` and `feedback`, plus `studio` with the `studio` feature. Components take every colour and size from them, so one change reaches every component that uses that token.

With the `serde` feature, a saved theme names a base preset and lists only what differs from it:

```rust
let saved = r#"{ "base": "light", "sizes": { "menu_width": 280 } }"#;
let tokens: tokito_ui::Tokens = serde_json::from_str(saved).unwrap();
assert!(!tokens.colors.dark);
assert_eq!(tokens.sizes.menu_width, 280.0);
```

## Components

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/components-dark.png">
  <img alt="Six cards, one per family: stat tiles and a bar chart; buttons, badges and a progress bar; form fields and a switch; an alert, a banner and a status card; a calendar and a select; tabs, a breadcrumb and pagination" src="docs/images/components-light.png">
</picture>

Every family except Studio is in the `components` module. Each family links to its source and to the screenshots that show its states in both themes. Most components follow a shadcn/ui counterpart and share its name.

| Family | Components | Screenshots |
|---|---|---|
| [Actions](src/components/actions/) | `Button`, `ButtonGroup`, `ToggleButton`, `ToggleGroup`, `Link`, `Badge`, `status_badge`, `status_dot`, `chip`, `filter_chip`, `Avatar`, `AvatarGroup`, `icon_avatar`, `Kbd`, `kbd_row`, `Separator`, `TypeText`, `Progress`, `LoadingSpinner`, `SkeletonView`, `AspectRatio`, and the fixed-size `text_button`, `icon_button`, `icon_text_button` and `ghost_icon_button` | [actions](tests/snapshots/actions/) |
| [Forms](src/components/forms/) | `form`, `field`, `field_set`, `input`, `textarea`, `input_group`, `input_otp`, `number_field`, `native_select`, `radio_group`, `checkbox`, `switch`, `toggle`, `segmented`, `slider_field`, `range_slider` and `tier_field` | [forms](tests/snapshots/forms/) |
| [Overlays](src/components/overlays/) | `Dialog`, `AlertDialog`, `Sheet`, `Drawer`, `Popover`, `HoverCard`, `Tooltip`, `DropdownMenu`, `ContextMenu`, `Menubar`, `NavigationMenu`, `Select`, `Combobox`, `Command`, `CommandDialog`, `Calendar`, `DatePicker` and `DateRangePicker` | [overlays](tests/snapshots/overlays/) |
| [Layout](src/components/layout/) | `Sidebar`, `AppHeader`, `PageHeader`, `SectionHeader`, `Breadcrumb`, `Tabs`, `tab_bar`, `Toolbar`, `Card`, `Item`, `Accordion`, `Collapsible`, `Carousel`, `Pagination`, `ResizableGroup`, `ScrollArea`, `Empty`, `empty_panel` and `docked_footer` | [layout](tests/snapshots/layout/) |
| [Data](src/components/data/) | `data_grid`, `data_table`, `Table`, `tree_view`, `chart` (area, bar, line, pie, donut, radar and radial), `StatTile`, `ResultRow`, `CodeBlock` and `cell_text` | [data](tests/snapshots/data/) |
| [Feedback](src/components/feedback/) | `Alert`, `toaster` with `ToastStack`, `banner`, `action_banner_with`, `status_card`, `status_overlay`, `inline_notice` and `Gate` | [feedback](tests/snapshots/feedback/) |
| [Studio](src/studio/) | With the `studio` feature: the chat kit, account and billing controls, settings screens, licence notices, the save status, the Tokito header, presence avatars and the canvas parts (name tags, hints, the follow frame and the canvas bar) | [studio](tests/snapshots/studio/) |

## Blocks

Blocks are whole screens built only from the components above. They live in [`examples/blocks/`](examples/blocks/), one file each. A block's `show` returns `Some(Action)` when the user presses one of its buttons, and your app decides what happens. Copy one into your app and change what you need.

<table>
  <tr>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/blocks/app-shell-dark.png"><img alt="App shell: a sidebar, a header with a breadcrumb and a list of recent designs" src="docs/images/blocks/app-shell-light.png"></picture><br>App shell</td>
    <td width="50%"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/blocks/settings-dark.png"><img alt="Settings: a section list beside an Appearance card with a System, Light and Dark picker, a Reduce motion switch and a Density select" src="docs/images/blocks/settings-light.png"></picture><br>Settings</td>
  </tr>
  <tr>
    <td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/blocks/command-palette-dark.png"><img alt="Command palette: with 'export' typed in the search field, the list shows two actions over a dimmed page" src="docs/images/blocks/command-palette-light.png"></picture><br>Command palette</td>
    <td><picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/blocks/data-workspace-dark.png"><img alt="Data workspace: a parts table with a search field, stock filter chips and paging controls" src="docs/images/blocks/data-workspace-light.png"></picture><br>Data workspace</td>
  </tr>
</table>

All twelve blocks are in [docs/blocks.md](docs/blocks.md). To run them:

```sh
cargo run --example blocks
cargo run --example blocks -- dashboard
```

The first command opens a picker. The second opens one block by name.

## Accessibility

Each interactive component reports an AccessKit role, a name and its state (checked, expanded, selected, disabled, invalid or busy) to screen readers. It follows the [WAI-ARIA Authoring Practices](https://www.w3.org/WAI/ARIA/apg/) keyboard pattern for its kind. Arrow keys move through menus, lists and grids. Escape closes the topmost overlay. Focus goes back to the control that opened it. Every interactive component draws the same focus ring and keeps a hit target of at least 24 by 24 points.

- `tokens.motion.reduced = true` makes every transition jump to its end.
- `theme::set_direction(&ctx, theme::Direction::Rtl)` mirrors the layout of every component for right-to-left languages, the studio controls included. For your own screens, `theme::horizontal` and `theme::vertical` return layouts that follow the same direction.
- The two high-contrast presets raise the contrast of text, borders and focus rings.

Our tests check roles, names and keyboard behaviour in the accessibility tree, not only in pixels. If something doesn't work with your screen reader or keyboard, please open an issue.

## Testing your own screens

The `testing` feature gives you the harness we use. It renders a screen in the dark and the light theme and compares each picture with a PNG in your repository. Between snapshots, you can press keys or click, as this example does with Tab:

```rust,no_run
use tokito_ui::{components as c, testing};

testing::steps(|case| {
    let t = case.tokens;
    let mut h = testing::builder(t)
        .with_size([240.0, 80.0])
        .build_ui(move |ui| {
            let _ = c::Button::new("Save").show(ui, &t);
        });
    h.run_steps(3);
    case.snapshot(&mut h, "my-app/save");
    h.key_press(egui::Key::Tab);
    h.run_steps(3);
    case.snapshot(&mut h, "my-app/save-focused");
});
```

The pictures go to `tests/snapshots/my-app/`, one file for each snapshot in each theme. Run the tests with `UPDATE_SNAPSHOTS=1` to write new ones. The comparison is exact, so render on the same graphics stack every time. Without a GPU, use Mesa's lavapipe driver. [CONTRIBUTING.md](CONTRIBUTING.md#screenshot-tests) shows how.

## Supported Rust and platforms

TokitoUI needs Rust 1.95 or newer. CI runs on Linux and runs `just ci`, which [CONTRIBUTING.md](CONTRIBUTING.md#commands) describes.

egui runs on Windows, macOS, Linux and the web. TokitoUI has no platform-specific code apart from the macOS shortcut labels in `studio`. We only test on Linux, so reports from other platforms are welcome.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) covers setup, the tests and what a pull request needs. Please follow our [code of conduct](CODE_OF_CONDUCT.md). To report a security problem, follow [SECURITY.md](SECURITY.md) instead of opening an issue. Changes are listed in [CHANGELOG.md](CHANGELOG.md).

## Licence and trademark

TokitoUI is released under the [MIT licence](LICENSE). The fonts and icons it bundles keep their own licences, which are in [`licenses/`](licenses/).

Tokito and the Tokito logo are trademarks of TokitoAI. The licence covers the code, not the name or the logo. `brand_mark` and `brand_tile` draw the Tokito logo. Don't use them, or the Tokito name, to brand your own app or to suggest that Tokito endorses it. The Google and GitHub sign-in marks in `src/assets/` belong to their owners.
