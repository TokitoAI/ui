use egui::{vec2, Id, Rect, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use std::num::NonZeroUsize;
use tokito_ui::{components::*, testing};

struct S {
    open: bool,
    grid: GridState,
    dialog: Option<Rect>,
}

/// The page-size picker runs on the overlay engine: inside a dialog its list
/// draws above the dialog, the overlay queries see it, and Escape closes only
/// the list.
#[test]
fn grid_page_size_picker_runs_on_the_overlay_engine() {
    testing::steps(|case| {
        let t = case.tokens;
        let keys: Vec<Id> = (0..12).map(Id::unique).collect();
        let sizes = [
            NonZeroUsize::new(5).unwrap(),
            NonZeroUsize::new(10).unwrap(),
            NonZeroUsize::new(25).unwrap(),
            NonZeroUsize::new(50).unwrap(),
            NonZeroUsize::new(100).unwrap(),
        ];
        let mut grid = GridState::default();
        grid.page_size = NonZeroUsize::new(5);
        let mut h = testing::builder(t)
            .with_size(vec2(760.0, 520.0))
            .build_ui_state(
                move |ui, s: &mut S| {
                    let S { open, grid, dialog } = s;
                    let cols = [GridColumn::new(
                        Id::unique("name"),
                        DataColumn::new("Name", ColumnWidth::Flex(100.0)),
                    )];
                    let out = Dialog::new("grid_dialog", "Parts")
                        .size(DialogSize::Sm)
                        .open(open)
                        .show(ui.ctx(), &t, |ui| {
                            ui.allocate_ui(vec2(320.0, t.sizes.control_md * 9.0), |ui| {
                                let _ = data_grid(
                                    ui,
                                    &t,
                                    "parts",
                                    &cols,
                                    grid,
                                    GridOptions::new("Parts", &keys, 1).page_sizes(&sizes),
                                    |ui, i, _| {
                                        ui.label(format!("R{i}"));
                                    },
                                );
                            });
                        });
                    *dialog = out.rect;
                },
                S {
                    open: true,
                    grid,
                    dialog: None,
                },
            );
        h.run_steps(4);
        assert!(overlays::any_open(&h.ctx), "the dialog is open");
        // V10: the close button sits on the dialog's end edge, though the body made the
        // dialog wider than the header row was first laid out.
        let dialog = h.state().dialog.expect("the dialog is open");
        let close = h.get_by_label("Close").rect();
        let inner = dialog.right() - t.sizes.stroke - t.spacing.s5;
        assert!(
            (inner - close.right()).abs() <= 0.5,
            "the dialog's inner edge is {inner}, the close button ends at {}",
            close.right()
        );
        // V78: the allocation fits a whole page, so the fifth row is on screen.
        testing::assert_all_visible(&h, &["R4"]);
        let rows =
            |h: &egui_kittest::Harness<'_, S>| h.query_all_by_role(Role::ListBoxOption).count();
        assert_eq!(rows(&h), 0);

        h.get_by_role(Role::ComboBox).click();
        h.run_steps(4);
        assert_eq!(rows(&h), 6, "five sizes and All rows");
        let picker = h
            .get_by_role(Role::ComboBox)
            .accesskit_node()
            .data()
            .clone();
        assert_eq!(picker.value(), Some("5 rows"));
        assert!(
            h.query_all_by_role(Role::ListBox).count() > 0,
            "the list is a listbox the engine drew"
        );
        case.snapshot(&mut h, "data/grid-page-size-in-dialog-open");

        // The dialog now holds a whole page, so the list opens inside its bounds; the click
        // below still proves it draws above the dialog and takes the pointer.
        let all = h.get_by_role_and_label(Role::ListBoxOption, "All rows");
        all.click();
        h.run_steps(4);
        assert_eq!(
            h.state().grid.page_size,
            None,
            "a click on the list registers"
        );
        assert_eq!(rows(&h), 0, "a pick closes the list");
        assert!(h.state().open, "a pick keeps the dialog open");

        h.get_by_role(Role::ComboBox).click();
        h.run_steps(4);
        assert_eq!(rows(&h), 6);
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
        assert_eq!(rows(&h), 0, "Escape closed the list");
        assert!(
            h.state().open,
            "Escape closed only the list, not the dialog"
        );

        h.get_by_role(Role::ComboBox).click();
        h.run_steps(4);
        assert_eq!(rows(&h), 6);
        overlays::close_all(&h.ctx);
        h.run_steps(4);
        assert_eq!(rows(&h), 0, "close_all reaches the picker");
        assert!(h.state().open);
    });
}
