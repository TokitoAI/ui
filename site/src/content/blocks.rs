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
            "A sidebar and a header above a list of recent designs. The sidebar is open here, with its labels.",
        ),
        BlockId::Dashboard => (
            "Key figures, an alert to act on and a sortable table of recent builds.",
            "The dashboard block: four stat tiles, an alert about end-of-life parts and a table of recent builds with status badges",
        ),
        BlockId::Settings => (
            "A section list on one side, cards of controls on the other.",
            "Settings: a section list beside an Appearance card with a theme switch, a toggle and a density select",
        ),
        BlockId::CommandPalette => (
            "Ctrl+K or a button opens a searchable list of actions.",
            "Command palette: a searchable list of actions over a dimmed page",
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
            "Four charts, each explorable with the keyboard, with legends that hide a series.",
            "Charts dashboard: four charts, an area, a bar, a line and a donut chart, each in a card",
        ),
        BlockId::DateRangeFilter => (
            "Presets and a two-month calendar above a table, with a result count.",
            "Date range filter: a range calendar open over a table of orders, with a preset menu and the chosen days highlighted",
        ),
        BlockId::SignInDialog => (
            "A sign-in dialog with inline validation. It stops at the busy state, where your app starts its request.",
            "Sign-in dialog: a dialog with email and password fields, each with an error message under it",
        ),
        BlockId::EmptyStates => (
            "A setup checklist, and screens for no projects, no search results and being offline.",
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
