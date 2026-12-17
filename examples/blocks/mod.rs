//! The twelve blocks and the list that the example, the gallery and the tests share.
use tokito_ui::Tokens;

pub mod app_shell;
pub mod charts_dashboard;
pub mod command_palette;
pub mod dashboard;
pub mod data_workspace;
pub mod date_range_filter;
pub mod dual_pane;
pub mod empty_states;
pub mod file_tree;
pub mod inspector_sheet;
pub mod settings;
pub mod sign_in_dialog;

/// One block of the catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockId {
    AppShell,
    Dashboard,
    Settings,
    CommandPalette,
    InspectorSheet,
    DataWorkspace,
    DualPane,
    FileTree,
    ChartsDashboard,
    DateRangeFilter,
    SignInDialog,
    EmptyStates,
}

impl BlockId {
    pub const ALL: [BlockId; 12] = [
        BlockId::AppShell,
        BlockId::Dashboard,
        BlockId::Settings,
        BlockId::CommandPalette,
        BlockId::InspectorSheet,
        BlockId::DataWorkspace,
        BlockId::DualPane,
        BlockId::FileTree,
        BlockId::ChartsDashboard,
        BlockId::DateRangeFilter,
        BlockId::SignInDialog,
        BlockId::EmptyStates,
    ];

    /// The name used on the command line and in snapshot names.
    pub fn slug(self) -> &'static str {
        match self {
            BlockId::AppShell => "app-shell",
            BlockId::Dashboard => "dashboard",
            BlockId::Settings => "settings",
            BlockId::CommandPalette => "command-palette",
            BlockId::InspectorSheet => "inspector-sheet",
            BlockId::DataWorkspace => "data-workspace",
            BlockId::DualPane => "dual-pane",
            BlockId::FileTree => "file-tree",
            BlockId::ChartsDashboard => "charts-dashboard",
            BlockId::DateRangeFilter => "date-range-filter",
            BlockId::SignInDialog => "sign-in-dialog",
            BlockId::EmptyStates => "empty-states",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            BlockId::AppShell => "App shell",
            BlockId::Dashboard => "Dashboard",
            BlockId::Settings => "Settings",
            BlockId::CommandPalette => "Command palette",
            BlockId::InspectorSheet => "Inspector sheet",
            BlockId::DataWorkspace => "Data workspace",
            BlockId::DualPane => "Dual pane",
            BlockId::FileTree => "File tree",
            BlockId::ChartsDashboard => "Charts dashboard",
            BlockId::DateRangeFilter => "Date range filter",
            BlockId::SignInDialog => "Sign-in dialog",
            BlockId::EmptyStates => "Empty states",
        }
    }

    /// The window size the block is designed for.
    pub fn size(self) -> [f32; 2] {
        match self {
            BlockId::AppShell => [960.0, 600.0],
            BlockId::Dashboard => [960.0, 640.0],
            BlockId::Settings => [880.0, 600.0],
            BlockId::CommandPalette => [720.0, 480.0],
            BlockId::InspectorSheet => [880.0, 560.0],
            BlockId::DataWorkspace => [960.0, 640.0],
            BlockId::DualPane => [960.0, 560.0],
            BlockId::FileTree => [720.0, 520.0],
            BlockId::ChartsDashboard => [960.0, 800.0],
            BlockId::DateRangeFilter => [760.0, 560.0],
            BlockId::SignInDialog => [640.0, 600.0],
            BlockId::EmptyStates => [800.0, 560.0],
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.slug() == slug)
    }
}

/// The state of every block, so one picker can switch between them without losing any.
#[derive(Default)]
pub struct States {
    pub app_shell: app_shell::State,
    pub dashboard: dashboard::State,
    pub settings: settings::State,
    pub command_palette: command_palette::State,
    pub inspector_sheet: inspector_sheet::State,
    pub data_workspace: data_workspace::State,
    pub dual_pane: dual_pane::State,
    pub file_tree: file_tree::State,
    pub charts_dashboard: charts_dashboard::State,
    pub date_range_filter: date_range_filter::State,
    pub sign_in_dialog: sign_in_dialog::State,
    pub empty_states: empty_states::State,
}

pub fn show(id: BlockId, ui: &mut egui::Ui, t: &Tokens, s: &mut States) {
    match id {
        BlockId::AppShell => app_shell::show(ui, t, &mut s.app_shell),
        BlockId::Dashboard => dashboard::show(ui, t, &mut s.dashboard),
        BlockId::Settings => settings::show(ui, t, &mut s.settings),
        BlockId::CommandPalette => command_palette::show(ui, t, &mut s.command_palette),
        BlockId::InspectorSheet => inspector_sheet::show(ui, t, &mut s.inspector_sheet),
        BlockId::DataWorkspace => data_workspace::show(ui, t, &mut s.data_workspace),
        BlockId::DualPane => dual_pane::show(ui, t, &mut s.dual_pane),
        BlockId::FileTree => file_tree::show(ui, t, &mut s.file_tree),
        BlockId::ChartsDashboard => charts_dashboard::show(ui, t, &mut s.charts_dashboard),
        BlockId::DateRangeFilter => date_range_filter::show(ui, t, &mut s.date_range_filter),
        BlockId::SignInDialog => sign_in_dialog::show(ui, t, &mut s.sign_in_dialog),
        BlockId::EmptyStates => empty_states::show(ui, t, &mut s.empty_states),
    }
}
