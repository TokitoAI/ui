use egui::{vec2, Rect, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, testing};

struct S {
    open: bool,
    sidebar: SidebarState,
    dialog: Option<Rect>,
    sheet: Option<Rect>,
}

/// The mobile sheet runs on the overlay engine: a narrow sidebar inside a
/// dialog opens a sheet that draws above the dialog, the overlay queries see
/// it, and Escape closes only the sheet.
#[test]
fn sidebar_mobile_sheet_runs_on_the_overlay_engine() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(640.0, 360.0))
            .build_ui_state(
                move |ui, s: &mut S| {
                    let S {
                        open,
                        sidebar,
                        dialog,
                        sheet,
                    } = s;
                    let out = Dialog::new("sidebar_dialog", "Navigate")
                        .size(DialogSize::Sm)
                        .open(open)
                        .show(ui.ctx(), &t, |ui| {
                            ui.set_height(120.0);
                            let r = Sidebar::new(ui, "dlg_sb")
                                .mobile_breakpoint(600.0)
                                .sheet_labels({
                                    let mut labels = DialogLabels::default();
                                    labels.close = "Fermer le menu".to_owned();
                                    labels
                                })
                                .show(
                                    ui,
                                    &t,
                                    sidebar,
                                    |s| {
                                        s.content(|c| {
                                            c.group(Some("Menu"), |g| {
                                                g.menu(|m| {
                                                    let _ = m.item(SidebarMenuItem::new("Home"));
                                                });
                                            });
                                        });
                                    },
                                    |ui, state| {
                                        let _ = sidebar_trigger(ui, &t, state);
                                    },
                                );
                            *sheet = r.sidebar_response.map(|r| r.rect);
                        });
                    *dialog = out.rect;
                },
                S {
                    open: true,
                    sidebar: SidebarState::new(true),
                    dialog: None,
                    sheet: None,
                },
            );
        h.run_steps(4);
        assert!(h.state().sidebar.is_mobile, "the sidebar is in mobile mode");
        assert!(!h.state().sidebar.open_mobile);
        let sheet_open =
            |h: &egui_kittest::Harness<'_, S>| h.query_all_by_label("Home").count() > 0;
        assert!(!sheet_open(&h));

        h.get_by_label("Toggle sidebar").click();
        h.run_steps(5);
        assert!(
            h.query_by_role_and_label(Role::Button, "Fermer le menu")
                .is_some(),
            "the caller's label names the sheet's close button"
        );
        assert!(h.state().sidebar.open_mobile);
        assert!(sheet_open(&h), "the sheet shows its menu");
        assert!(
            h.get_by_role_and_label(Role::Dialog, "Sidebar navigation")
                .accesskit_node()
                .data()
                .is_modal(),
            "the sheet is a modal dialog"
        );
        let dialog = h.state().dialog.expect("the dialog is drawn");
        let sheet = h.state().sheet.expect("the sheet is drawn");
        assert!(
            sheet.top() < dialog.top() && sheet.bottom() > dialog.bottom(),
            "the sheet overlaps the dialog edges: {sheet:?} vs {dialog:?}"
        );
        case.snapshot(&mut h, "layout/sidebar-in-dialog-sheet-open");

        h.key_press(egui::Key::Escape);
        h.run_steps(5);
        assert!(!h.state().sidebar.open_mobile, "Escape closed the sheet");
        assert!(!sheet_open(&h));
        assert!(
            h.state().open,
            "Escape closed only the sheet, not the dialog"
        );

        h.get_by_label("Toggle sidebar").click();
        h.run_steps(5);
        assert!(h.state().sidebar.open_mobile);
        assert!(overlays::any_open(&h.ctx));
        overlays::close_all(&h.ctx);
        h.run_steps(5);
        assert!(
            !h.state().sidebar.open_mobile,
            "close_all reaches the sheet"
        );
        assert!(h.state().open, "the dialog is controlled and stays open");
    });
}
