# Blocks

Blocks are whole screens built from TokitoUI components. Each is one file that you can copy into your app and change. Each block's `show` returns `Option<Action>`. It returns `Some` when the user presses one of its buttons, and your app decides what happens. Run one with `cargo run --example blocks -- <name>`, or leave out the name to pick from a list.

## App shell

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/app-shell-dark.png">
  <img alt="App shell: a sidebar, a header with a breadcrumb and a list of recent designs" src="images/blocks/app-shell-light.png">
</picture>

A sidebar that collapses to an icon rail, a header with a breadcrumb and a page of items.

Actions: `Navigate(Route)`, `Command(Command)`.

[Source](../examples/blocks/app_shell.rs), [tests](../tests/visual/blocks/app_shell.rs) and `cargo run --example blocks -- app-shell`.

## Dashboard

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/dashboard-dark.png">
  <img alt="Dashboard: four stat tiles, an alert about end-of-life parts and a table of recent builds with status badges" src="images/blocks/dashboard-light.png">
</picture>

Key figures, an alert to act on and a sortable table of recent builds.

Actions: `NewDesign`, `ReviewParts`.

[Source](../examples/blocks/dashboard.rs), [tests](../tests/visual/blocks/dashboard.rs) and `cargo run --example blocks -- dashboard`.

## Settings

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/settings-dark.png">
  <img alt="Settings: a section list beside an Appearance card with a System, Light and Dark picker, a Reduce motion switch and a Density select" src="images/blocks/settings-light.png">
</picture>

A section list on one side, cards of controls on the other.

Actions: `Theme(Theme)`, `Save`, `Reset`.

[Source](../examples/blocks/settings.rs), [tests](../tests/visual/blocks/settings.rs) and `cargo run --example blocks -- settings`.

## Command palette

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/command-palette-dark.png">
  <img alt="Command palette: with 'export' typed in the search field, the list shows two actions over a dimmed page" src="images/blocks/command-palette-light.png">
</picture>

Ctrl+K or a button opens a searchable list of actions.

Actions: `Run(Command)`.

[Source](../examples/blocks/command_palette.rs), [tests](../tests/visual/blocks/command_palette.rs) and `cargo run --example blocks -- command-palette`.

## Inspector sheet

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/inspector-sheet-dark.png">
  <img alt="Inspector sheet: a parts list with a side sheet open on one part's details" src="images/blocks/inspector-sheet-light.png">
</picture>

A parts list whose rows open a side sheet with that part's details.

Actions: `Apply { part, details }`, `Cancel { part }`.

[Source](../examples/blocks/inspector_sheet.rs), [tests](../tests/visual/blocks/inspector_sheet.rs) and `cargo run --example blocks -- inspector-sheet`.

## Data workspace

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/data-workspace-dark.png">
  <img alt="Data workspace: a parts table with a search field, stock filter chips and paging controls" src="images/blocks/data-workspace-light.png">
</picture>

A filterable parts table: search, stock chips, row selection and a result count.

Actions: `AddPart`.

[Source](../examples/blocks/data_workspace.rs), [tests](../tests/visual/blocks/data_workspace.rs) and `cargo run --example blocks -- data-workspace`.

## Dual pane

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/dual-pane-dark.png">
  <img alt="Dual pane: a list of nets beside the details of the selected net" src="images/blocks/dual-pane-light.png">
</picture>

A resizable two-pane view: a list of nets and the selected net's details.

Actions: `Select { net }`.

[Source](../examples/blocks/dual_pane.rs), [tests](../tests/visual/blocks/dual_pane.rs) and `cargo run --example blocks -- dual-pane`.

## File tree

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/file-tree-dark.png">
  <img alt="File tree: a project's files and folders beside a details card for the opened file" src="images/blocks/file-tree-light.png">
</picture>

A project file tree with keyboard navigation and a details card for the opened file.

Actions: `Open { file }`.

[Source](../examples/blocks/file_tree.rs), [tests](../tests/visual/blocks/file_tree.rs) and `cargo run --example blocks -- file-tree`.

## Charts dashboard

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/charts-dashboard-dark.png">
  <img alt="Charts dashboard: four cards, each with one chart (area, bar, line and donut)" src="images/blocks/charts-dashboard-light.png">
</picture>

Four charts that you can explore with the keyboard. Click a legend entry to hide or show its series.

Actions: `Activate { chart, point }`.

[Source](../examples/blocks/charts_dashboard.rs), [tests](../tests/visual/blocks/charts_dashboard.rs) and `cargo run --example blocks -- charts-dashboard`.

## Date range filter

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/date-range-filter-dark.png">
  <img alt="Date range filter: a range calendar open over a table of orders, with a preset menu and the chosen days highlighted" src="images/blocks/date-range-filter-light.png">
</picture>

A table of orders with a result count. A preset menu and a two-month calendar open over it.

Actions: `Range(Option<DateRange>)`.

[Source](../examples/blocks/date_range_filter.rs), [tests](../tests/visual/blocks/date_range_filter.rs) and `cargo run --example blocks -- date-range-filter`.

## Sign-in dialog

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/sign-in-dialog-dark.png">
  <img alt="Sign-in dialog: a dialog with email and password fields, each with an error message under it" src="images/blocks/sign-in-dialog-light.png">
</picture>

A sign-in dialog with inline validation. When the fields are valid, the block shows its busy state and returns `SignIn`. Your app then sends the request.

Actions: `SignIn { email, password, remember }`, `ContinueWithGitHub`, `ForgotPassword`.

[Source](../examples/blocks/sign_in_dialog.rs), [tests](../tests/visual/blocks/sign_in_dialog.rs) and `cargo run --example blocks -- sign-in-dialog`.

## Empty states

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/blocks/empty-states-dark.png">
  <img alt="Empty states: a welcome checklist with a progress bar, under tabs for the no-projects, no-results and offline screens" src="images/blocks/empty-states-light.png">
</picture>

A setup checklist, and screens for no projects, no search results and no connection.

Actions: `NewProject`, `ImportProject`, `ClearSearch`, `TryAgain`.

[Source](../examples/blocks/empty_states.rs), [tests](../tests/visual/blocks/empty_states.rs) and `cargo run --example blocks -- empty-states`.
