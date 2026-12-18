use egui::{vec2, Rect, Sense, Ui};
use tokito_ui::studio::*;
use tokito_ui::{icons, testing, Tokens};

use egui::pos2;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use tokito_ui::components::{breadcrumb, inline_notice, tree_row, TreeRowView};

struct State {
    selected: usize,
    toggled: usize,
    caret: Rect,
    row: Rect,
    crumbs: Vec<Rect>,
    crumb_clicks: Vec<usize>,
    notice: Rect,
    dismissed: bool,
    card_clicks: usize,
    card: Rect,
    target: Rect,
    dropped: Option<u32>,
    restored: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            selected: 0,
            toggled: 0,
            caret: Rect::NOTHING,
            row: Rect::NOTHING,
            crumbs: Vec::new(),
            crumb_clicks: Vec::new(),
            notice: Rect::NOTHING,
            dismissed: false,
            card_clicks: 0,
            card: Rect::NOTHING,
            target: Rect::NOTHING,
            dropped: None,
            restored: 0,
        }
    }
}

fn harness(palette: Tokens) -> Harness<'static, State> {
    testing::builder(palette)
        .with_size(vec2(360.0, 400.0))
        .build_ui_state(
            move |ui: &mut Ui, state: &mut State| {
                let t = palette;
                let row = tree_row(ui, &t, "row", &{
                    let mut options = TreeRowView::new(icons::ph::FOLDER_SIMPLE, "Power supplies");
                    options.depth = 2;
                    options.expanded = Some(false);
                    options.selected = false;
                    options
                });
                state.row = row.response.rect;
                state.caret = Rect::from_min_size(
                    pos2(
                        row.response.rect.left() + t.spacing.s2 + t.sizes.tree_indent * 2.0,
                        row.response.rect.top(),
                    ),
                    vec2(16.0, t.sizes.tree_row_height),
                );
                if row.toggled {
                    state.toggled += 1;
                } else if row.response.clicked() {
                    state.selected += 1;
                }
                let crumbs = breadcrumb(ui, &t, "crumbs", &["Projects", "Hardware", "Power"]);
                state.crumbs = crumbs.iter().map(|r| r.rect).collect();
                for (index, crumb) in crumbs.iter().enumerate() {
                    if crumb.clicked() {
                        state.crumb_clicks.push(index);
                    }
                }
                let top = ui.cursor().top();
                if inline_notice(
                    ui,
                    &t,
                    icons::ph::INFO,
                    "Can't move a folder inside itself.",
                    true,
                ) {
                    state.dismissed = true;
                }
                state.notice =
                    Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=ui.min_rect().bottom());
                if action_row(
                    ui,
                    &t,
                    icons::ph::TRASH,
                    "Bench supply",
                    "Moved to the trash just now",
                    "Restore",
                )
                .clicked()
                {
                    state.restored += 1;
                }
                ui.horizontal(|ui| {
                    let card = drag_source(ui, "card", 7u32, |ui| {
                        tokito_ui::components::card(
                            ui,
                            &t,
                            "Bench supply",
                            vec2(80.0, 40.0),
                            |_| {},
                        )
                    });
                    state.card = card.response.rect;
                    if card.inner.clicked() {
                        state.card_clicks += 1;
                    }
                    let (target, response) =
                        ui.allocate_exact_size(vec2(80.0, 40.0), Sense::hover());
                    state.target = target;
                    if let Some(value) = response.dnd_release_payload::<u32>() {
                        state.dropped = Some(*value);
                    }
                });
            },
            State::default(),
        )
}

fn click(h: &mut Harness<'static, State>, at: egui::Pos2) {
    h.hover_at(at);
    h.run_steps(1);
    h.drag_at(at);
    h.run_steps(1);
    h.drop_at(at);
    h.run_steps(2);
}

#[test]
fn a_draggable_card_still_clicks_and_drops_its_payload() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "studio/a_draggable_card_still_clicks_and_drops_its_payload-1-rest",
        );
        let card = h.state().card.center();
        click(&mut h, card);
        assert_eq!(h.state().card_clicks, 1);
        assert_eq!(h.state().dropped, None);
        let target = h.state().target.center();
        h.hover_at(card);
        h.run_steps(1);
        case.snapshot(
            &mut h,
            "studio/a_draggable_card_still_clicks_and_drops_its_payload-2-hover",
        );
        h.drag_at(card);
        h.hover_at(card + (target - card) / 6.0);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "studio/a_draggable_card_still_clicks_and_drops_its_payload-3-drag",
        );
        for step in 1..=6 {
            h.hover_at(card + (target - card) * (step as f32 / 6.0));
            h.run_steps(1);
        }
        h.drop_at(target);
        h.run_steps(2);
        assert_eq!(h.state().dropped, Some(7));
        assert_eq!(h.state().card_clicks, 1, "a drag is not a click");
        case.snapshot(
            &mut h,
            "studio/a_draggable_card_still_clicks_and_drops_its_payload",
        );
    });
}

#[test]
fn the_action_row_button_clicks() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette);
        h.run_steps(2);
        let restore = h.get_by_label_contains("Restore").rect().center();
        click(&mut h, restore);
        assert_eq!(h.state().restored, 1);
        case.snapshot(&mut h, "studio/the_action_row_button_clicks");
    });
}

#[test]
fn the_caret_toggles_and_the_rest_of_the_row_selects() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette);
        h.run_steps(2);
        let caret = h.state().caret.center();
        let label = h.state().row.right_center() - vec2(40.0, 0.0);
        click(&mut h, caret);
        assert_eq!((h.state().toggled, h.state().selected), (1, 0));
        click(&mut h, label);
        assert_eq!((h.state().toggled, h.state().selected), (1, 1));
        case.snapshot(
            &mut h,
            "studio/the_caret_toggles_and_the_rest_of_the_row_selects",
        );
    });
}

#[test]
fn breadcrumb_segments_click_separately_and_the_notice_dismisses() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette);
        h.run_steps(2);
        assert_eq!(h.state().crumbs.len(), 3);
        let hardware = h.state().crumbs[1].center();
        click(&mut h, hardware);
        assert_eq!(h.state().crumb_clicks, vec![1]);
        // The ✕ sits at the notice's right edge, inside its margin.
        let notice = h.state().notice;
        let dismiss = pos2(
            notice.right() - palette.spacing.s3 - 11.0,
            notice.center().y,
        );
        click(&mut h, dismiss);
        assert!(h.state().dismissed);
        case.snapshot(
            &mut h,
            "studio/breadcrumb_segments_click_separately_and_the_notice_dismisses",
        );
    });
}
