//! An open Combobox and an open CommandDialog mirror under RTL. Each test
//! builds the same view in both directions and checks the mirrored geometry,
//! so that a direction the component ignores fails.
use egui::accesskit::Role;
use egui::{Key, Pos2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use tokito_ui::components::*;
use tokito_ui::theme::{self, Direction};
use tokito_ui::{testing, Tokens};

/// Left edge and width of the painted text `label`, and its mirrored side.
fn text<S>(h: &Harness<'_, S>, label: &str) -> (Pos2, f32) {
    testing::painted_text(h)
        .into_iter()
        .find(|(s, _, _)| s == label)
        .map(|(_, pos, width)| (pos, width))
        .unwrap_or_else(|| panic!("{label:?} is not painted"))
}

fn combobox(t: Tokens, rtl: bool) -> Harness<'static, Option<&'static str>> {
    let mut h = testing::builder(t)
        .with_size([420.0, 260.0])
        .build_ui_state(
            move |ui, value: &mut Option<&'static str>| {
                ui.set_width(280.0);
                let items = [ComboItem::new("rust", "Rust"), ComboItem::new("go", "Go")];
                let _ = Combobox::single("rtl", value)
                    .items(&items)
                    .label("Language")
                    .placeholder("Select language")
                    .show(ui, &t);
            },
            None,
        );
    if rtl {
        theme::set_direction(&h.ctx, Direction::Rtl);
    }
    h.run_steps(3);
    h.get_by_role(Role::ComboBox).focus();
    h.run_steps(2);
    h.key_press(Key::ArrowDown);
    h.run_steps(4);
    h
}

#[test]
fn an_open_combobox_mirrors_under_rtl() {
    testing::steps(|case| {
        let t = case.tokens;
        let ltr = combobox(t, false);
        let chevron = "\u{e136}";
        let (ltr_chevron, w) = text(&ltr, chevron);
        let (ltr_rust, _) = text(&ltr, "Rust");
        let ltr_field = ltr.get_by_role(Role::ComboBox).rect();
        let ltr_list = ltr.get_by_role(Role::ListBox).rect();
        assert!(ltr_chevron.x > ltr_field.center().x, "the chevron trails");
        assert!(
            ltr_rust.x < ltr_list.center().x,
            "options start on the left"
        );

        let mut h = combobox(t, true);
        let field = h.get_by_role(Role::ComboBox).rect();
        let list = h.get_by_role(Role::ListBox).rect();
        let (chevron_at, _) = text(&h, chevron);
        assert!(
            chevron_at.x + w < field.center().x,
            "the chevron moves to the left edge: {chevron_at:?} in {field:?}"
        );
        for option in ["Rust", "Go"] {
            let (pos, width) = text(&h, option);
            assert!(
                pos.x + width > list.center().x,
                "{option} starts at the right edge: {pos:?} in {list:?}"
            );
        }
        case.snapshot(&mut h, "overlays/combobox-rtl");
    });
}

fn palette(t: Tokens, rtl: bool) -> Harness<'static, (bool, String)> {
    let mut h = testing::builder(t)
        .with_size([640.0, 460.0])
        .build_ui_state(
            move |ui, s: &mut (bool, String)| {
                ui.label("Page behind");
                let (open, query) = s;
                let _ = CommandDialog::new("rtl", open, query)
                    .title("Command palette")
                    .placeholder("Type a command or search")
                    .show(ui.ctx(), &t, |c| {
                        c.group("File", |c| {
                            c.item(CommandItem::new("new", "New file").shortcut("Ctrl+N"));
                            c.item(CommandItem::new("open", "Open folder"));
                        });
                    });
            },
            (true, String::new()),
        );
    if rtl {
        theme::set_direction(&h.ctx, Direction::Rtl);
    }
    h.run_steps(6);
    h
}

#[test]
fn an_open_command_dialog_mirrors_under_rtl() {
    testing::steps(|case| {
        let t = case.tokens;
        let search = "\u{e30c}";
        let ltr = palette(t, false);
        let dialog = ltr
            .get_by_role_and_label(Role::Dialog, "Command palette")
            .rect();
        assert!(text(&ltr, search).0.x < dialog.center().x, "the icon leads");
        assert!(
            text(&ltr, "Ctrl+N").0.x > dialog.center().x,
            "the shortcut trails"
        );

        let mut h = palette(t, true);
        let dialog = h
            .get_by_role_and_label(Role::Dialog, "Command palette")
            .rect();
        let (icon, icon_width) = text(&h, search);
        assert!(
            icon.x + icon_width > dialog.center().x,
            "the search icon moves to the right edge: {icon:?} in {dialog:?}"
        );
        let (shortcut, shortcut_width) = text(&h, "Ctrl+N");
        assert!(
            shortcut.x + shortcut_width < dialog.center().x,
            "the shortcut moves to the left edge: {shortcut:?} in {dialog:?}"
        );
        let (_, hint_right) = testing::text_span(&h, "Type a command or search");
        assert!(
            (hint_right - (icon.x - t.spacing.s2)).abs() <= 1.0,
            "the hint starts at the right, next to the icon: ends at {hint_right}, icon at {}",
            icon.x
        );
        let (heading, heading_width) = text(&h, "File");
        assert!(
            heading.x + heading_width > dialog.center().x,
            "headings start right"
        );
        case.snapshot(&mut h, "overlays/command-rtl");
    });
}
