# Blocks

Blocks are whole screens built from TokitoUI components. Each is one file that you can copy into your app and change.

To run them:

```sh
cargo run --example blocks
cargo run --example blocks -- dashboard
```

The first command opens a picker. The second opens one block by name.

## App shell

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/app-shell-dark.png">
  <img alt="A sidebar and a header above a list of recent designs. The sidebar is open here, with its labels." src="images/blocks/app-shell-light.png">
</picture>

A sidebar that collapses to an icon rail, a header with a breadcrumb and a page of items.

Actions: `Navigate(Route)`, `Command(Command)`.

[Source](../examples/blocks/app_shell.rs) and [tests](../tests/visual/blocks/app_shell.rs).

Run it:

```sh
cargo run --example blocks -- app-shell
```

## Dashboard

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/dashboard-dark.png">
  <img alt="The dashboard block: four stat tiles, an alert about end-of-life parts and a table of recent builds with status badges" src="images/blocks/dashboard-light.png">
</picture>

Key figures, an alert to act on and a sortable table of recent builds.

Actions: `NewDesign`, `ReviewParts`.

[Source](../examples/blocks/dashboard.rs) and [tests](../tests/visual/blocks/dashboard.rs).

Run it:

```sh
cargo run --example blocks -- dashboard
```

## Settings

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/settings-dark.png">
  <img alt="Settings: a section list beside an Appearance card with a theme switch, a toggle and a density select" src="images/blocks/settings-light.png">
</picture>

A section list on one side, cards of controls on the other.

Actions: `Theme(Theme)`, `Save`, `Reset`.

[Source](../examples/blocks/settings.rs) and [tests](../tests/visual/blocks/settings.rs).

Run it:

```sh
cargo run --example blocks -- settings
```

## Command palette

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/command-palette-dark.png">
  <img alt="Command palette: a searchable list of actions over a dimmed page" src="images/blocks/command-palette-light.png">
</picture>

Ctrl+K or a button opens a searchable list of actions.

Actions: `Run(Command)`.

[Source](../examples/blocks/command_palette.rs) and [tests](../tests/visual/blocks/command_palette.rs).

Run it:

```sh
cargo run --example blocks -- command-palette
```

## Inspector sheet

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/inspector-sheet-dark.png">
  <img alt="Inspector sheet: a parts list with a side sheet open on one part's details" src="images/blocks/inspector-sheet-light.png">
</picture>

A parts list whose rows open a side sheet with that part's details.

Actions: `Apply { part, details }`, `Cancel { part }`.

[Source](../examples/blocks/inspector_sheet.rs) and [tests](../tests/visual/blocks/inspector_sheet.rs).

Run it:

```sh
cargo run --example blocks -- inspector-sheet
```

## Data workspace

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/data-workspace-dark.png">
  <img alt="Data workspace: a parts table with a search field, stock filter chips and paging controls" src="images/blocks/data-workspace-light.png">
</picture>

A filterable parts table: search, stock chips, row selection and a result count.

Actions: `AddPart`.

[Source](../examples/blocks/data_workspace.rs) and [tests](../tests/visual/blocks/data_workspace.rs).

Run it:

```sh
cargo run --example blocks -- data-workspace
```

## Dual pane

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/dual-pane-dark.png">
  <img alt="Dual pane: a list of nets beside the details of the selected net" src="images/blocks/dual-pane-light.png">
</picture>

A resizable two-pane view: a list of nets and the selected net's details.

Actions: `Select { net }`.

[Source](../examples/blocks/dual_pane.rs) and [tests](../tests/visual/blocks/dual_pane.rs).

Run it:

```sh
cargo run --example blocks -- dual-pane
```

## File tree

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/file-tree-dark.png">
  <img alt="File tree: a project's files and folders beside a details card for the opened file" src="images/blocks/file-tree-light.png">
</picture>

A project file tree with keyboard navigation and a details card for the opened file.

Actions: `Open { file }`.

[Source](../examples/blocks/file_tree.rs) and [tests](../tests/visual/blocks/file_tree.rs).

Run it:

```sh
cargo run --example blocks -- file-tree
```

## Charts dashboard

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/charts-dashboard-dark.png">
  <img alt="Charts dashboard: four charts, an area, a bar, a line and a donut chart, each in a card" src="images/blocks/charts-dashboard-light.png">
</picture>

Four charts, each explorable with the keyboard, with legends that hide a series.

Actions: `Activate { chart, point }`.

[Source](../examples/blocks/charts_dashboard.rs) and [tests](../tests/visual/blocks/charts_dashboard.rs).

Run it:

```sh
cargo run --example blocks -- charts-dashboard
```

## Date range filter

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/date-range-filter-dark.png">
  <img alt="Date range filter: a range calendar open over a table of orders, with a preset menu and the chosen days highlighted" src="images/blocks/date-range-filter-light.png">
</picture>

Presets and a two-month calendar above a table, with a result count.

Actions: `Range(Option<DateRange>)`.

[Source](../examples/blocks/date_range_filter.rs) and [tests](../tests/visual/blocks/date_range_filter.rs).

Run it:

```sh
cargo run --example blocks -- date-range-filter
```

## Sign-in dialog

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/sign-in-dialog-dark.png">
  <img alt="Sign-in dialog: a dialog with email and password fields, each with an error message under it" src="images/blocks/sign-in-dialog-light.png">
</picture>

A sign-in dialog with inline validation. It stops at the busy state, where your app starts its request.

Actions: `SignIn { email, password, remember }`, `ContinueWithGitHub`, `ForgotPassword`.

[Source](../examples/blocks/sign_in_dialog.rs) and [tests](../tests/visual/blocks/sign_in_dialog.rs).

Run it:

```sh
cargo run --example blocks -- sign-in-dialog
```

## Empty states

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/empty-states-dark.png">
  <img alt="Empty states: a welcome checklist with a progress bar, under tabs for the no-projects, no-results and offline screens" src="images/blocks/empty-states-light.png">
</picture>

A setup checklist, and screens for no projects, no search results and being offline.

Actions: `NewProject`, `ImportProject`, `ClearSearch`, `TryAgain`.

[Source](../examples/blocks/empty_states.rs) and [tests](../tests/visual/blocks/empty_states.rs).

Run it:

```sh
cargo run --example blocks -- empty-states
```
