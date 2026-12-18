//! Visual polish wave 2, workstream D: geometry regressions for the layout blocks.
//!
//! Each test asserts positions that were wrong before the fix, so none of them rely on a pixel diff.
use super::catalog::app_shell::show as shell_show;
use super::catalog::dual_pane::show as dual_pane_show;
use super::catalog::empty_states::show as empty_show;
use super::catalog::file_tree::show as tree_show;
use super::catalog::settings::show as settings_show;
use super::catalog::BlockId;
use super::harness;
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use tokito_ui::theme::{self, Direction};
use tokito_ui::{icons::ph, testing, Tokens};

fn themes() -> [Tokens; 2] {
    [Tokens::light(), Tokens::dark()]
}

/// V115, V93: the brand row of the sidebar follows the direction, so in a right-to-left shell the
/// product name sits beside the logo at the start edge instead of at the far left.
#[test]
fn the_sidebar_brand_row_mirrors_v115() {
    for t in themes() {
        let mut h = harness(t, BlockId::AppShell, shell_show);
        h.run_steps(3);
        h.get_by_label("Toggle sidebar").click();
        h.run_steps(3);
        theme::set_direction(&h.ctx, Direction::Rtl);
        h.run_steps(4);
        let home = h.get_by_role_and_label(Role::Button, "Home").rect();
        assert!(h.ctx.content_rect().contains_rect(home));
        let logo = testing::ink_rect(&h, ph::CIRCUITRY);
        let brand = h.get_by_role_and_label(Role::Label, "Workbench").rect();
        assert!(
            brand.right() < logo.left()
                && brand.center().y <= logo.bottom()
                && brand.center().y >= logo.top(),
            "brand {brand:?}, logo {logo:?}"
        );
    }
}

/// V115: the header bar insets match at both ends. The trigger has an invisible hit box around
/// its glyph, and the trailing slot now leaves the same room.
#[test]
fn header_insets_match_at_both_ends_v115() {
    for t in themes() {
        let mut h = harness(t, BlockId::AppShell, shell_show);
        h.run_steps(3);
        h.get_by_label("Toggle sidebar").click();
        h.run_steps(3);
        let trigger = testing::ink_rect(&h, ph::SIDEBAR);
        let avatar = h.get_by_role_and_label(Role::Image, "Jane Lee").rect();
        let shortcut = h.get_by_role_and_label(Role::Label, "Ctrl+K").rect();
        assert!(
            shortcut.left() > h.ctx.content_rect().center().x && shortcut.right() < avatar.left()
        );
        let mut bar = None;
        testing::visit_shapes(h.output(), |shape| {
            let egui::Shape::Rect(r) = shape else { return };
            if r.fill == t.colors.popover
                && r.rect.contains_rect(trigger)
                && r.rect.contains_rect(avatar)
            {
                bar = Some(r.rect);
            }
        });
        let bar = bar.expect("header background");
        let start = trigger.left() - bar.left();
        let end = bar.right() - avatar.right();
        assert!(
            (start - end).abs() <= 1.5,
            "start inset {start} and end inset {end} agree"
        );
    }
}

/// V115, V108: the footer buttons of the settings page sit `s2` apart, like the inspector sheet.
#[test]
fn settings_footer_buttons_sit_s2_apart_v115() {
    for t in themes() {
        let mut h = harness(t, BlockId::Settings, settings_show);
        h.run_steps(4);
        let save = h.get_by_role_and_label(Role::Button, "Save changes").rect();
        let reset = h.get_by_role_and_label(Role::Button, "Reset").rect();
        let gap = reset.left() - save.right();
        assert!(
            (gap - t.spacing.s2).abs() <= 1.0,
            "the gap is {gap}, not {}",
            t.spacing.s2
        );
    }
}

/// V115: the no-results screen is an `Empty` like its siblings, so its heading and description
/// are the same distance apart.
#[test]
fn no_results_uses_the_empty_spacing_v115() {
    let gap = |t: Tokens, screen: usize, title: &str, description: &str, query: &str| {
        let mut h = harness(t, BlockId::EmptyStates, empty_show);
        h.state_mut().screen = screen;
        h.state_mut().query = query.to_owned();
        h.run_steps(4);
        let heading = h.get_by_role_and_label(Role::Heading, title).rect();
        let text = h.get_by_label(description).rect();
        text.top() - heading.bottom()
    };
    for t in themes() {
        let offline = gap(
            t,
            3,
            "You're offline",
            "Changes stay on this computer and sync when you reconnect.",
            "",
        );
        let none = gap(
            t,
            2,
            "No parts match \"zzz\"",
            "Check the spelling or clear the search.",
            "zzz",
        );
        assert!(
            (offline - none).abs() <= 1.0,
            "heading to description: {none} against {offline}"
        );
    }
}

/// V115: selecting an item in the list does not move its text, because every state reserves the
/// stroke.
#[test]
fn a_selected_item_keeps_its_text_v115() {
    for t in themes() {
        let mut h = harness(t, BlockId::DualPane, dual_pane_show);
        h.run_steps(4);
        for dir in [Direction::Ltr, Direction::Rtl] {
            theme::set_direction(&h.ctx, dir);
            h.state_mut().selected = 1;
            h.run_steps(3);
            let before = testing::ink_rect(&h, "VIN");
            h.state_mut().selected = 0;
            h.run_steps(3);
            let after = testing::ink_rect(&h, "VIN");
            assert_eq!(before, after, "{dir:?}: selection moved the label");
        }
    }
}

/// V115: the file details card has the same room above its title as below its last row.
#[test]
fn the_details_card_has_even_padding_v115() {
    for t in themes() {
        let mut h = harness(t, BlockId::FileTree, tree_show);
        h.run_steps(3);
        h.get_by_role(Role::Tree).focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(4);
        let last = h.get_by_role_and_label(Role::Definition, "184 KB").rect();
        let mut card = None::<egui::Rect>;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                if r.stroke.width > 0.0
                    && r.rect.contains_rect(last)
                    && card.is_none_or(|c| r.rect.area() < c.area())
                {
                    card = Some(r.rect);
                }
            }
        });
        let card = card.expect("the card border");
        let title = h
            .get_by_role_and_label(Role::Heading, "buck.kicad_sch")
            .rect();
        let top_gap = title.top() - card.top();
        let bottom_gap = card.bottom() - last.bottom();
        assert!(
            (top_gap - bottom_gap).abs() <= 3.0,
            "{top_gap} above, {bottom_gap} below"
        );
    }
}
