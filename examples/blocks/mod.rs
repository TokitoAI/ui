//! The twelve blocks and the list that the example, the gallery and the tests share.
use tokito_ui::{theme, Tokens};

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

/// A row that follows the layout direction. `Ui::horizontal` is always left to right.
pub fn row<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let layout = theme::horizontal(ui.ctx(), egui::Align::Center);
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, layout, add).inner
}

/// The layout of a column of rows that start at the start edge: left aligned, or right
/// aligned in a right-to-left layout.
pub fn start_aligned(ctx: &egui::Context) -> egui::Layout {
    egui::Layout::top_down(if theme::is_rtl(ctx) {
        egui::Align::Max
    } else {
        egui::Align::Min
    })
}

/// The two columns of a page with a side column.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Side,
    Main,
}

/// A fixed-width side column and a main column that takes the rest, top aligned. The side
/// column is at the start edge, so it moves to the right in a right-to-left layout.
/// `content` draws one column per call.
pub fn side_and_main(
    ui: &mut egui::Ui,
    side_width: f32,
    mut content: impl FnMut(&mut egui::Ui, Column),
) {
    let layout = theme::horizontal(ui.ctx(), egui::Align::Min);
    let column = start_aligned(ui.ctx());
    ui.with_layout(layout, |ui| {
        let height = ui.available_height();
        ui.allocate_ui_with_layout(egui::vec2(side_width, height), column, |ui| {
            content(ui, Column::Side);
        });
        ui.allocate_ui_with_layout(ui.available_size(), column, |ui| {
            content(ui, Column::Main);
        });
    });
}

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

/// What a block tells its host app. Each block's own `Action` is its contract.
#[derive(Clone, Debug, PartialEq)]
pub enum BlockAction {
    AppShell(app_shell::Action),
    Dashboard(dashboard::Action),
    Settings(settings::Action),
    CommandPalette(command_palette::Action),
    InspectorSheet(inspector_sheet::Action),
    DataWorkspace(data_workspace::Action),
    DualPane(dual_pane::Action),
    FileTree(file_tree::Action),
    ChartsDashboard(charts_dashboard::Action),
    DateRangeFilter(date_range_filter::Action),
    SignInDialog(sign_in_dialog::Action),
    EmptyStates(empty_states::Action),
}

impl BlockAction {
    /// A short sentence for a toast or a log line.
    pub fn describe(&self) -> String {
        match self {
            BlockAction::AppShell(app_shell::Action::Navigate(route)) => {
                format!("Go to {}", route.title())
            }
            BlockAction::AppShell(app_shell::Action::Command(command))
            | BlockAction::CommandPalette(command_palette::Action::Run(command)) => {
                format!("Run: {}", command.label())
            }
            BlockAction::Dashboard(dashboard::Action::NewDesign) => "New design".to_owned(),
            BlockAction::Dashboard(dashboard::Action::ReviewParts) => {
                "Review end-of-life parts".to_owned()
            }
            BlockAction::Settings(settings::Action::Theme(theme)) => {
                format!("Theme: {theme:?}")
            }
            BlockAction::Settings(settings::Action::Save) => "Save settings".to_owned(),
            BlockAction::Settings(settings::Action::Reset) => "Reset settings".to_owned(),
            BlockAction::InspectorSheet(inspector_sheet::Action::Apply { part, .. }) => {
                format!("Apply changes to part {}", part + 1)
            }
            BlockAction::InspectorSheet(inspector_sheet::Action::Cancel { part }) => {
                format!("Discard changes to part {}", part + 1)
            }
            BlockAction::DataWorkspace(data_workspace::Action::AddPart) => "Add part".to_owned(),
            BlockAction::DualPane(dual_pane::Action::Select { net }) => {
                format!("Select net {net}")
            }
            BlockAction::FileTree(file_tree::Action::Open { file }) => format!("Open {file}"),
            BlockAction::ChartsDashboard(charts_dashboard::Action::Activate { chart, .. }) => {
                format!("Open the {chart:?} chart")
            }
            BlockAction::DateRangeFilter(date_range_filter::Action::Range(range)) => match range {
                Some(_) => "Filter orders by date".to_owned(),
                None => "Show orders from all dates".to_owned(),
            },
            BlockAction::SignInDialog(sign_in_dialog::Action::SignIn { email, .. }) => {
                format!("Sign in as {email}")
            }
            BlockAction::SignInDialog(sign_in_dialog::Action::ContinueWithGitHub) => {
                "Continue with GitHub".to_owned()
            }
            BlockAction::SignInDialog(sign_in_dialog::Action::ForgotPassword) => {
                "Reset password".to_owned()
            }
            BlockAction::EmptyStates(empty_states::Action::NewProject) => "New project".to_owned(),
            BlockAction::EmptyStates(empty_states::Action::ImportProject) => {
                "Import project".to_owned()
            }
            BlockAction::EmptyStates(empty_states::Action::ClearSearch) => {
                "Clear search".to_owned()
            }
            BlockAction::EmptyStates(empty_states::Action::TryAgain) => "Try again".to_owned(),
        }
    }
}

pub fn show(id: BlockId, ui: &mut egui::Ui, t: &Tokens, s: &mut States) -> Option<BlockAction> {
    match id {
        BlockId::AppShell => app_shell::show(ui, t, &mut s.app_shell).map(BlockAction::AppShell),
        BlockId::Dashboard => dashboard::show(ui, t, &mut s.dashboard).map(BlockAction::Dashboard),
        BlockId::Settings => settings::show(ui, t, &mut s.settings).map(BlockAction::Settings),
        BlockId::CommandPalette => {
            command_palette::show(ui, t, &mut s.command_palette).map(BlockAction::CommandPalette)
        }
        BlockId::InspectorSheet => {
            inspector_sheet::show(ui, t, &mut s.inspector_sheet).map(BlockAction::InspectorSheet)
        }
        BlockId::DataWorkspace => {
            data_workspace::show(ui, t, &mut s.data_workspace).map(BlockAction::DataWorkspace)
        }
        BlockId::DualPane => dual_pane::show(ui, t, &mut s.dual_pane).map(BlockAction::DualPane),
        BlockId::FileTree => file_tree::show(ui, t, &mut s.file_tree).map(BlockAction::FileTree),
        BlockId::ChartsDashboard => {
            charts_dashboard::show(ui, t, &mut s.charts_dashboard).map(BlockAction::ChartsDashboard)
        }
        BlockId::DateRangeFilter => date_range_filter::show(ui, t, &mut s.date_range_filter)
            .map(BlockAction::DateRangeFilter),
        BlockId::SignInDialog => {
            sign_in_dialog::show(ui, t, &mut s.sign_in_dialog).map(BlockAction::SignInDialog)
        }
        BlockId::EmptyStates => {
            empty_states::show(ui, t, &mut s.empty_states).map(BlockAction::EmptyStates)
        }
    }
}
