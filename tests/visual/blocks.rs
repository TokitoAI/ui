//! Every block renders, and each block's interaction test lives beside it.
#[path = "../../examples/blocks/mod.rs"]
mod catalog;
use catalog::{BlockId, States};
use tokito_ui::testing;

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
                move |ui, s: &mut States| catalog::show(id, ui, &t, s),
                States::default(),
            );
            h.run_steps(3);
            case.snapshot(&mut h, &format!("blocks/{}", id.slug()));
        }
    });
}
