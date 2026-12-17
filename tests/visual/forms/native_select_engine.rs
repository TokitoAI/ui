use egui::{vec2, Id, Rect, Role};
use egui_kittest::kittest::Queryable;
use tokito_ui::{components::*, testing};

struct S {
    open: bool,
    selected: Option<u8>,
    dialog: Option<Rect>,
}

const LIST: &str = "list";
const COUNT: u8 = 4;

/// The native select list runs on the overlay engine: inside a dialog it
/// draws above the dialog, the overlay queries see it, and Escape closes only
/// the list.
#[test]
fn native_select_list_runs_on_the_overlay_engine() {
    testing::steps(|case| {
        let t = case.tokens;
        let id = Id::unique("fmt_dialog");
        let names = ["Alpha", "Bravo", "Charlie", "Delta"];
        let choices: Vec<Choice<'static, u8>> = names
            .iter()
            .enumerate()
            .map(|(i, n)| Choice::new(i as u8, n))
            .collect();
        let mut h = testing::builder(t)
            .with_size(vec2(520.0, 520.0))
            .build_ui_state(
                move |ui, s: &mut S| {
                    let S {
                        open,
                        selected,
                        dialog,
                    } = s;
                    let out = Dialog::new("native_dialog", "Export")
                        .size(DialogSize::Sm)
                        .open(open)
                        .show(ui.ctx(), &t, |ui| {
                            native_select(
                                ui,
                                &t,
                                NativeSelectOptions::new(Control::new(id, "Format"))
                                    .placeholder("Choose"),
                                &choices,
                                selected,
                            );
                        });
                    *dialog = out.rect;
                },
                S {
                    open: true,
                    selected: None,
                    dialog: None,
                },
            );
        h.run_steps(4);
        assert!(overlays::any_open(&h.ctx), "the dialog is open");
        assert!(!overlays::is_open(&h.ctx, id.with(LIST)));
        let rows =
            |h: &egui_kittest::Harness<'_, S>| h.query_all_by_role(Role::ListBoxOption).count();

        h.get_by_role(Role::ComboBox).click();
        h.run_steps(4);
        assert_eq!(rows(&h), usize::from(COUNT), "the list is open");
        assert!(
            overlays::is_open(&h.ctx, id.with(LIST)),
            "the overlay engine sees the list"
        );
        case.snapshot(&mut h, "forms/native-select-in-dialog-open");

        let dialog = h.state().dialog.expect("the dialog is drawn");
        let last = h.get_by_role_and_label(Role::ListBoxOption, "Delta");
        assert!(
            last.rect().top() > dialog.bottom(),
            "the last option lies below the dialog: {:?} vs {dialog:?}",
            last.rect()
        );
        last.click();
        h.run_steps(4);
        assert_eq!(
            h.state().selected,
            Some(3),
            "a click below the dialog registers"
        );
        assert_eq!(rows(&h), 0, "a pick closes the list");
        assert!(h.state().open, "a pick keeps the dialog open");

        h.get_by_role(Role::ComboBox).click();
        h.run_steps(4);
        assert_eq!(rows(&h), usize::from(COUNT));
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
        assert_eq!(rows(&h), 0, "Escape closed the list");
        assert!(
            h.state().open,
            "Escape closed only the list, not the dialog"
        );
        assert_eq!(h.state().selected, Some(3), "Escape keeps the value");

        h.get_by_role(Role::ComboBox).click();
        h.run_steps(4);
        assert_eq!(rows(&h), usize::from(COUNT));
        overlays::close_all(&h.ctx);
        h.run_steps(4);
        assert_eq!(rows(&h), 0, "close_all reaches the list");
        assert!(!overlays::is_open(&h.ctx, id.with(LIST)));
    });
}
