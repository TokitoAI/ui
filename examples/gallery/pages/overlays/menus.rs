//! Menu triggers report expansion during sizing and link to the menu once it appears.
//! The menu family: dropdown, context menu and menubar.
use eframe::egui;
use tokito_ui::components::{
    menu_button, menu_item, menu_label, menu_label_with_hint, menu_note, menu_row, menu_scroll,
    menu_separator, org_mark, popup_menu, popup_menu_w, section_header, ActionVariant, Button,
    CheckState, ContextMenu, DropdownMenu, MenuItem, MenuItemVariant, MenuRow, MenuWidth, Menubar,
};
use tokito_ui::icons::ph;
use tokito_ui::Tokens;

/// What the menus on this page have been set to. It lives in egui temp data
/// so the page needs no field on the gallery.
#[derive(Clone)]
struct Choices {
    status_bar: bool,
    activity_bar: CheckState,
    panel: u8,
    bookmarks: bool,
    profile: u8,
    last: &'static str,
}

impl Default for Choices {
    fn default() -> Self {
        Self {
            status_bar: true,
            activity_bar: CheckState::Mixed,
            panel: 1,
            bookmarks: false,
            profile: 0,
            last: "nothing yet",
        }
    }
}

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    let key = egui::Id::unique("gallery_menus");
    let mut s: Choices = ui.data(|d| d.get_temp(key)).unwrap_or_default();
    section_header(ui, t, "Dropdown menu", None);
    ui.horizontal(|ui| {
        let trigger = ui.button("My account");
        let _ = DropdownMenu::new("gallery_account").show(&trigger, t, |m| {
            m.label("My account");
            m.separator();
            m.group(None, |m| {
                if m.item(MenuItem::new("Profile").icon(ph::USER).shortcut("⇧⌘P"))
                    .clicked()
                {
                    s.last = "Profile";
                }
                if m.item(
                    MenuItem::new("Billing")
                        .icon(ph::CREDIT_CARD)
                        .shortcut("⌘B"),
                )
                .clicked()
                {
                    s.last = "Billing";
                }
                m.item(MenuItem::new("Settings").icon(ph::GEAR).shortcut("⌘S"));
            });
            m.separator();
            m.sub_menu(MenuItem::new("Invite users").icon(ph::USER_PLUS), |m| {
                if m.item(MenuItem::new("Email")).clicked() {
                    s.last = "Email";
                }
                m.item(MenuItem::new("Message"));
            });
            m.separator();
            m.checkbox_item("Status bar", &mut s.status_bar);
            m.checkbox_item_with(MenuItem::new("Activity bar"), &mut s.activity_bar);
            m.separator();
            m.label_inset("Panel position");
            m.radio_group(&mut s.panel, |g| {
                g.item(0, "Top");
                g.item(1, "Bottom");
                g.item(2, "Right");
            });
            m.separator();
            m.item(MenuItem::new("API").disabled(true));
            m.item(
                MenuItem::new("Log out")
                    .icon(ph::SIGN_OUT)
                    .shortcut("⇧⌘Q")
                    .variant(MenuItemVariant::Destructive),
            );
        });
        let narrow = ui.button("Matches its trigger");
        let _ = DropdownMenu::new("gallery_matched")
            .width(MenuWidth::MatchAnchor)
            .show(&narrow, t, |m| {
                m.item(MenuItem::new("Same width"));
                m.item(MenuItem::new("As the button"));
            });
    });
    ui.label(format!("Last chosen: {}", s.last));
    section_header(ui, t, "Context menu", None);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(280.0, 96.0), egui::Sense::hover());
    let target = ui.interact(
        rect,
        egui::Id::unique("gallery_ctx_target"),
        egui::Sense::click(),
    );
    tokito_ui::a11y::describe(&target, egui::Role::Button, "Right click here");
    ui.painter().rect_stroke(
        rect,
        t.radius.md,
        egui::Stroke::new(t.sizes.stroke, t.colors.border),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "Right click, long press, or Shift+F10",
        egui::FontId::proportional(t.typography.body),
        t.colors.muted_foreground,
    );
    let _ = ContextMenu::new("gallery_ctx").show(&target, t, |m| {
        m.item(MenuItem::new("Back").shortcut("⌘["));
        m.item(MenuItem::new("Forward").shortcut("⌘]").disabled(true));
        m.item(MenuItem::new("Reload").shortcut("⌘R"));
        m.sub_menu(MenuItem::new("More tools"), |m| {
            m.item(MenuItem::new("Save page as…").shortcut("⇧⌘S"));
            m.item(MenuItem::new("Developer tools"));
        });
        m.separator();
        m.checkbox_item("Show bookmarks", &mut s.bookmarks);
        m.separator();
        m.label_inset("People");
        m.radio_group(&mut s.profile, |g| {
            g.item(0, "Pedro Duarte");
            g.item(1, "Colm Tuite");
        });
    });
    section_header(ui, t, "Menubar", None);
    let _ = Menubar::new("gallery_bar").show(ui, t, |bar| {
        bar.menu("File", |m| {
            m.item(MenuItem::new("New tab").shortcut("⌘T"));
            m.item(MenuItem::new("New window").shortcut("⌘N"));
            m.item(MenuItem::new("New incognito window").disabled(true));
            m.separator();
            m.sub_menu(MenuItem::new("Share"), |m| {
                m.item(MenuItem::new("Email link"));
                m.item(MenuItem::new("Messages"));
            });
            m.separator();
            m.item(MenuItem::new("Print…").shortcut("⌘P"));
        });
        bar.menu("Edit", |m| {
            m.item(MenuItem::new("Undo").shortcut("⌘Z"));
            m.item(MenuItem::new("Redo").shortcut("⇧⌘Z"));
        });
        bar.menu("View", |m| {
            m.checkbox_item("Always show bookmarks", &mut s.bookmarks);
        });
        bar.menu("Profiles", |m| {
            m.radio_group(&mut s.profile, |g| {
                g.item(0, "Andy");
                g.item(1, "Benoit");
                g.item(2, "Luis");
            });
        });
    });
    ui.data_mut(|d| d.insert_temp(key, s));
    classic(ui, t);
}

/// The first-generation menus: a trigger with a bare list of rows.
fn classic(ui: &mut egui::Ui, t: &Tokens) {
    section_header(ui, t, "Classic menus", None);
    ui.horizontal(|ui| {
        let _ = menu_button(
            ui,
            t,
            "gallery_classic_button",
            ph::DOTS_THREE,
            t.sizes.control_md,
            |ui| {
                if menu_item(ui, t, ph::PENCIL_SIMPLE, "Rename") {
                    ui.close();
                }
                if menu_item(ui, t, ph::TRASH, "Delete") {
                    ui.close();
                }
            },
        );
        let trigger = Button::new("Popup menu")
            .variant(ActionVariant::Outline)
            .show(ui, t);
        popup_menu(&trigger, t, "gallery_classic_popup", |ui| {
            menu_label(ui, t, "Workspace");
            let _ = menu_row(
                ui,
                t,
                MenuRow::new("Acme Hardware")
                    .mark("Acme")
                    .caption("Admin · Pro"),
            );
            menu_separator(ui, t);
            let _ = menu_row(
                ui,
                t,
                MenuRow::new("Settings").icon(ph::GEAR).hint("Ctrl+,"),
            );
            menu_label_with_hint(ui, t, "Recent", "3");
            menu_note(ui, t, "Only the last three designs are listed.");
        });
        let wide = Button::new("Wide menu")
            .variant(ActionVariant::Outline)
            .show(ui, t);
        popup_menu_w(
            &wide,
            t,
            t.sizes.panel_width,
            "gallery_classic_wide",
            |ui| {
                let _ = org_mark(ui, t, "Acme Hardware", t.sizes.control_md);
                menu_scroll(ui, t, "gallery_classic_scroll", |ui| {
                    for design in 0..12 {
                        let label = format!("Design {design}");
                        let _ = menu_row(ui, t, MenuRow::new(&label).indent(true));
                    }
                });
            },
        );
    });
}
