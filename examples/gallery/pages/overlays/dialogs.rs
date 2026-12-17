//! Gallery: Dialog, Alert Dialog, Sheet and Drawer, each live with its variant
//! controls. Page state lives in egui temp data, because the `Gallery` struct
//! belongs to the foundation.
use super::super::super::*;
use c::{
    ActionTone, AlertDialog, AlertDialogSize, Dialog, DialogChrome, DialogSize, Drawer, Sheet,
    SheetSide, SheetSize,
};

#[derive(Clone, Copy)]
struct Page {
    dialog: bool,
    dialog_size: DialogSize,
    dialog_bar: bool,
    dialog_closable: bool,
    alert: bool,
    alert_destructive: bool,
    alert_small: bool,
    alert_media: bool,
    alert_busy_since: Option<f64>,
    sheet: Option<SheetSide>,
    sheet_modal: bool,
    sheet_size: SheetSize,
    drawer: bool,
    drawer_side: SheetSide,
    drawer_snaps: usize,
    drawer_handle: bool,
    notify: bool,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            dialog: false,
            dialog_size: DialogSize::Md,
            dialog_bar: false,
            dialog_closable: true,
            alert: false,
            alert_destructive: true,
            alert_small: false,
            alert_media: false,
            alert_busy_since: None,
            sheet: None,
            sheet_modal: true,
            sheet_size: SheetSize::Md,
            drawer: false,
            drawer_side: SheetSide::Bottom,
            drawer_snaps: 1,
            drawer_handle: true,
            notify: true,
        }
    }
}

const SNAPS: [&[f32]; 3] = [&[1.0], &[0.4, 1.0], &[0.25, 0.5, 1.0]];

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    let id = egui::Id::unique("gallery_overlay_dialogs");
    let mut p: Page = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    dialog(ui, t, &mut p);
    alert(ui, t, &mut p);
    sheet(ui, t, &mut p);
    drawer(ui, t, &mut p);
    classic(ui, t);
    ui.data_mut(|d| d.insert_temp(id, p));
}

fn open_button(ui: &mut egui::Ui, t: &Tokens, label: &str) -> bool {
    c::text_button_sized(ui, t, c::ButtonKind::Primary, c::ButtonSize::Md, label).clicked()
}

fn dialog(ui: &mut egui::Ui, t: &Tokens, p: &mut Page) {
    c::section_header(ui, t, "Dialog", None);
    ui.horizontal(|ui| {
        for (size, label) in [
            (DialogSize::Sm, "Sm"),
            (DialogSize::Md, "Md"),
            (DialogSize::Lg, "Lg"),
            (DialogSize::Xl, "Xl"),
            (DialogSize::Full, "Full"),
        ] {
            ui.selectable_value(&mut p.dialog_size, size, label);
        }
        ui.checkbox(&mut p.dialog_bar, "Title bar");
        ui.checkbox(&mut p.dialog_closable, "Closable");
    });
    if open_button(ui, t, "Open dialog") {
        p.dialog = true;
    }
    let chrome = if p.dialog_bar {
        DialogChrome::Bar
    } else {
        DialogChrome::Padded
    };
    let Page {
        dialog,
        dialog_size,
        dialog_closable,
        notify,
        ..
    } = p;
    let mut name = ui.data(|d| d.get_temp::<String>(egui::Id::unique("gallery_dialog_name")));
    let mut value = name.take().unwrap_or_else(|| "Arduino Shield".to_owned());
    let _ = Dialog::new("gallery_dialog", "Edit project")
        .description("Rename it and choose how it notifies you.")
        .size(*dialog_size)
        .chrome(chrome)
        .closable(*dialog_closable)
        .open(dialog)
        .footer(|ui| {
            if c::text_button_sized(ui, t, c::ButtonKind::Secondary, c::ButtonSize::Md, "Cancel")
                .clicked()
            {
                ui.close();
            }
            if c::text_button_sized(ui, t, c::ButtonKind::Primary, c::ButtonSize::Md, "Save")
                .clicked()
            {
                ui.close();
            }
        })
        .show(ui.ctx(), t, |ui| {
            ui.label("Name");
            ui.text_edit_singleline(&mut value);
            ui.checkbox(notify, "Notify me about changes");
        });
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("gallery_dialog_name"), value));
    ui.add_space(t.spacing.s4);
}

fn alert(ui: &mut egui::Ui, t: &Tokens, p: &mut Page) {
    c::section_header(ui, t, "Alert Dialog", None);
    ui.horizontal(|ui| {
        ui.checkbox(&mut p.alert_destructive, "Destructive");
        ui.checkbox(&mut p.alert_small, "Small");
        ui.checkbox(&mut p.alert_media, "With media");
    });
    if open_button(ui, t, "Delete project") {
        p.alert = true;
        p.alert_busy_since = None;
    }
    let now = ui.input(|i| i.time);
    let busy = p.alert_busy_since.is_some_and(|since| now - since < 2.0);
    if p.alert_busy_since.is_some() && !busy {
        p.alert = false;
        p.alert_busy_since = None;
    }
    if busy {
        ui.ctx().request_repaint();
    }
    let tone = if p.alert_destructive {
        ActionTone::Destructive
    } else {
        ActionTone::Default
    };
    let size = if p.alert_small {
        AlertDialogSize::Sm
    } else {
        AlertDialogSize::Default
    };
    let mut alert = AlertDialog::new("gallery_alert", "Delete this project?")
        .description("This removes every file in it. The work runs for two seconds.")
        .action("Delete", tone)
        .size(size)
        .busy(busy)
        .close_on_confirm(false)
        .open(&mut p.alert);
    if p.alert_media {
        alert = alert.media(tokito_ui::icons::ph::TRASH);
    }
    if alert.show(ui.ctx(), t).confirmed {
        p.alert_busy_since = Some(now);
    }
    ui.add_space(t.spacing.s4);
}

fn sheet(ui: &mut egui::Ui, t: &Tokens, p: &mut Page) {
    c::section_header(ui, t, "Sheet", None);
    ui.horizontal(|ui| {
        ui.checkbox(&mut p.sheet_modal, "Modal");
        for (size, label) in [
            (SheetSize::Sm, "Sm"),
            (SheetSize::Md, "Md"),
            (SheetSize::Lg, "Lg"),
            (SheetSize::Full, "Full"),
        ] {
            ui.selectable_value(&mut p.sheet_size, size, label);
        }
    });
    ui.horizontal(|ui| {
        for (side, label) in [
            (SheetSide::Top, "Top"),
            (SheetSide::Right, "Right"),
            (SheetSide::Bottom, "Bottom"),
            (SheetSide::Left, "Left"),
            (SheetSide::Start, "Start"),
            (SheetSide::End, "End"),
        ] {
            if c::text_button_sized(ui, t, c::ButtonKind::Secondary, c::ButtonSize::Md, label)
                .clicked()
            {
                p.sheet = Some(side);
            }
        }
    });
    let mut open = p.sheet.is_some();
    let side = p.sheet.unwrap_or(SheetSide::End);
    let _ = Sheet::new("gallery_sheet", side)
        .title("Filters")
        .description("Narrow the list of results.")
        .size(p.sheet_size)
        .modal(p.sheet_modal)
        .open(&mut open)
        .footer(|ui| {
            if c::text_button_sized(ui, t, c::ButtonKind::Primary, c::ButtonSize::Md, "Apply")
                .clicked()
            {
                ui.close();
            }
        })
        .show(ui.ctx(), t, |ui| {
            ui.checkbox(&mut true, "Active only");
            ui.checkbox(&mut false, "Include archived");
        });
    if !open {
        p.sheet = None;
    }
    ui.add_space(t.spacing.s4);
}

fn drawer(ui: &mut egui::Ui, t: &Tokens, p: &mut Page) {
    c::section_header(ui, t, "Drawer", None);
    ui.horizontal(|ui| {
        for (side, label) in [
            (SheetSide::Bottom, "Bottom"),
            (SheetSide::Top, "Top"),
            (SheetSide::Left, "Left"),
            (SheetSide::Right, "Right"),
        ] {
            ui.selectable_value(&mut p.drawer_side, side, label);
        }
        ui.checkbox(&mut p.drawer_handle, "Handle");
    });
    ui.horizontal(|ui| {
        for (i, label) in ["One point", "0.4 and 1.0", "0.25, 0.5 and 1.0"]
            .iter()
            .enumerate()
        {
            ui.selectable_value(&mut p.drawer_snaps, i, *label);
        }
    });
    if open_button(ui, t, "Open drawer") {
        p.drawer = true;
    }
    let _ = Drawer::new("gallery_drawer")
        .direction(p.drawer_side)
        .title("Move goal")
        .description("Set your daily activity goal.")
        .handle(p.drawer_handle)
        .snap_points(SNAPS[p.drawer_snaps])
        .open(&mut p.drawer)
        .show(ui.ctx(), t, |ui| {
            ui.label("Drag the handle to resize it, or fling it away.");
        });
}

/// The first-generation modal and side panel.
fn classic(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Classic modal", None);
    let id = egui::Id::unique("gallery_classic_modal");
    let (mut closable, mut bar, mut side) = ui
        .data(|d| d.get_temp::<(bool, bool, bool)>(id))
        .unwrap_or_default();
    ui.horizontal(|ui| {
        if open_button(ui, t, "Closable modal") {
            closable = true;
        }
        if open_button(ui, t, "Bar modal") {
            bar = true;
        }
        let _ = c::checkbox(ui, t, &mut side, "Side sheet", None);
    });
    c::modal_closable(
        ui.ctx(),
        t,
        &mut closable,
        "Rename design",
        t.sizes.panel_width,
        true,
        |ui| {
            ui.label("Closing works from the button and from Escape.");
        },
    );
    c::modal_with(
        ui.ctx(),
        t,
        &mut bar,
        "Design history",
        t.sizes.panel_width,
        true,
        c::ModalChrome::Bar,
        |ui| {
            ui.label("Three saved versions.");
        },
    );
    let _ = c::side_sheet(
        ui,
        t,
        "gallery_classic_side_sheet",
        side,
        t.sizes.panel_width,
        |ui| {
            ui.label("Selected row");
        },
    );
    ui.data_mut(|d| d.insert_temp(id, (closable, bar, side)));
}
