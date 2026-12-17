//! The twelve blocks: the sentence, the picture text and the source file for each.
use crate::catalog::BlockId;

/// What the site says about one block. The sentences repeat `docs/blocks.md`.
#[derive(Clone, Copy, Debug)]
pub struct BlockInfo {
    /// The block.
    pub id: BlockId,
    /// One sentence on what the block is.
    pub description: &'static str,
    /// Alt text for the block's picture.
    pub alt: &'static str,
}

/// The info for `id`.
pub fn info(id: BlockId) -> BlockInfo {
    let (description, alt) = match id {
        BlockId::AppShell => (
            "A sidebar that collapses to an icon rail, a header with a breadcrumb and a page of items.",
            "App shell: a sidebar, a header with a breadcrumb and a list of recent designs",
        ),
        BlockId::Dashboard => (
            "Key figures, an alert to act on and a sortable table of recent builds.",
            "Dashboard: four stat tiles, an alert about end-of-life parts and a table of recent builds with status badges",
        ),
        BlockId::Settings => (
            "A section list on one side, cards of controls on the other.",
            "Settings: a section list beside an Appearance card with a System, Light and Dark picker, a Reduce motion switch and a Density select",
        ),
        BlockId::CommandPalette => (
            "Ctrl+K or a button opens a searchable list of actions.",
            "Command palette: with 'export' typed in the search field, the list shows two actions over a dimmed page",
        ),
        BlockId::InspectorSheet => (
            "A parts list whose rows open a side sheet with that part's details.",
            "Inspector sheet: a parts list with a side sheet open on one part's details",
        ),
        BlockId::DataWorkspace => (
            "A filterable parts table: search, stock chips, row selection and a result count.",
            "Data workspace: a parts table with a search field, stock filter chips and paging controls",
        ),
        BlockId::DualPane => (
            "A resizable two-pane view: a list of nets and the selected net's details.",
            "Dual pane: a list of nets beside the details of the selected net",
        ),
        BlockId::FileTree => (
            "A project file tree with keyboard navigation and a details card for the opened file.",
            "File tree: a project's files and folders beside a details card for the opened file",
        ),
        BlockId::ChartsDashboard => (
            "Four charts that you can explore with the keyboard. Click a legend entry to hide or show its series.",
            "Charts dashboard: four cards, each with one chart (area, bar, line and donut)",
        ),
        BlockId::DateRangeFilter => (
            "A table of orders with a result count. A preset menu and a two-month calendar open over it.",
            "Date range filter: a range calendar open over a table of orders, with a preset menu and the chosen days highlighted",
        ),
        BlockId::SignInDialog => (
            "A sign-in dialog with inline validation. When the fields are valid, the block shows its busy state and returns `SignIn`. Your app then sends the request.",
            "Sign-in dialog: a dialog with email and password fields, each with an error message under it",
        ),
        BlockId::EmptyStates => (
            "A setup checklist, and screens for no projects, no search results and no connection.",
            "Empty states: a welcome checklist with a progress bar, under tabs for the no-projects, no-results and offline screens",
        ),
    };
    BlockInfo {
        id,
        description,
        alt,
    }
}

/// The file name of a block under `examples/blocks`, such as `app_shell.rs`.
pub fn file(id: BlockId) -> String {
    format!("{}.rs", id.slug().replace('-', "_"))
}
