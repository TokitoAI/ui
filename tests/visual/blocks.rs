//! Every block renders, each block's interaction test lives beside it, and the
//! images under `docs/images` are rendered here from the same blocks.
#[path = "../../examples/blocks/mod.rs"]
mod catalog;
use catalog::{BlockId, States};
use egui_kittest::Harness;
use tokito_ui::{testing, Tokens};

/// A block's state with every action the block has returned so far.
pub struct Run<S, A> {
    pub state: S,
    pub actions: Vec<A>,
}

impl<S, A> std::ops::Deref for Run<S, A> {
    type Target = S;
    fn deref(&self) -> &S {
        &self.state
    }
}

impl<S, A> std::ops::DerefMut for Run<S, A> {
    fn deref_mut(&mut self) -> &mut S {
        &mut self.state
    }
}

impl<S, A> Run<S, A> {
    /// The actions returned since the last call.
    pub fn take(&mut self) -> Vec<A> {
        std::mem::take(&mut self.actions)
    }
}

/// A harness at the block's own size that keeps every action `show` returns.
pub fn harness<'a, S: Default + 'a, A: 'a>(
    t: Tokens,
    id: BlockId,
    show: fn(&mut egui::Ui, &Tokens, &mut S) -> Option<A>,
) -> Harness<'a, Run<S, A>> {
    testing::builder(t).with_size(id.size()).build_ui_state(
        move |ui, run: &mut Run<S, A>| {
            if let Some(action) = show(ui, &t, &mut run.state) {
                run.actions.push(action);
            }
        },
        Run {
            state: S::default(),
            actions: Vec::new(),
        },
    )
}

/// `labels` sorted by how far down the screen each one is drawn.
pub fn top_to_bottom<S>(h: &Harness<'_, S>, labels: &[&str]) -> Vec<String> {
    use egui_kittest::kittest::Queryable;
    let mut found: Vec<_> = labels
        .iter()
        .map(|label| (h.get_by_label(label).rect().top(), (*label).to_owned()))
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, label)| label).collect()
}

#[path = "blocks/app_shell.rs"]
mod app_shell;
#[path = "blocks/charts_dashboard.rs"]
mod charts_dashboard;
#[path = "blocks/command_palette.rs"]
mod command_palette;
#[path = "blocks/dashboard.rs"]
mod dashboard;
#[path = "blocks/data_workspace.rs"]
mod data_workspace;
#[path = "blocks/date_range_filter.rs"]
mod date_range_filter;
#[path = "blocks/dual_pane.rs"]
mod dual_pane;
#[path = "blocks/empty_states.rs"]
mod empty_states;
#[path = "blocks/file_tree.rs"]
mod file_tree;
#[path = "blocks/inspector_sheet.rs"]
mod inspector_sheet;
#[path = "blocks/polish_d.rs"]
mod polish_d;
#[path = "screenshots.rs"]
mod screenshots;
#[path = "blocks/settings.rs"]
mod settings;
#[path = "blocks/sign_in_dialog.rs"]
mod sign_in_dialog;

#[test]
fn every_block_renders() {
    testing::steps(|case| {
        let t = case.tokens;
        for id in BlockId::ALL {
            assert_eq!(BlockId::from_slug(id.slug()), Some(id), "{}", id.title());
            let mut h = testing::builder(t).with_size(id.size()).build_ui_state(
                move |ui, s: &mut States| {
                    let _ = catalog::show(id, ui, &t, s);
                },
                States::default(),
            );
            h.run_steps(3);
            case.snapshot(&mut h, &format!("blocks/{}", id.slug()));
        }
    });
}

/// The catalog hands the host the block's action, and the host can say it in words.
#[test]
fn the_catalog_forwards_actions_to_its_host() {
    use catalog::{dashboard, BlockAction};
    use egui_kittest::kittest::Queryable;
    let t = Tokens::dark();
    let id = BlockId::Dashboard;
    let mut h = testing::builder(t).with_size(id.size()).build_ui_state(
        move |ui, run: &mut Run<States, BlockAction>| {
            if let Some(action) = catalog::show(id, ui, &t, &mut run.state) {
                run.actions.push(action);
            }
        },
        Run {
            state: States::default(),
            actions: Vec::new(),
        },
    );
    h.run_steps(3);
    h.get_by_label("New design").click();
    h.run_steps(3);
    let actions = h.state_mut().take();
    assert_eq!(
        actions,
        [BlockAction::Dashboard(dashboard::Action::NewDesign)]
    );
    assert_eq!(actions[0].describe(), "New design");
}
