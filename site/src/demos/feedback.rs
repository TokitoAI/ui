//! Feedback: toasts, alerts, banners and status cards.
use egui::Ui;
use tokito_ui::{components as c, icons::ph, Tokens};

/// Draws the demo. The page draws the toast stack once, with `c::toaster`.
pub fn show(ui: &mut Ui, t: &Tokens, toasts: &mut c::ToastStack) {
    // snippet:start
    if c::Button::new("Show a toast")
        .variant(c::ActionVariant::Outline)
        .show(ui, t)
        .clicked()
    {
        toasts.push_success("Design saved");
    }
    ui.add_space(t.spacing.s3);
    let _ = c::alert(
        ui,
        t,
        "demo-alert",
        c::Alert::new("Autosave is on.")
            .title("Heads up")
            .icon(ph::INFO),
    );
    ui.add_space(t.spacing.s3);
    c::banner(
        ui,
        t,
        c::BannerKind::Warning,
        ph::WARNING,
        "End-of-life parts",
        "2 parts are end of life.",
    );
    ui.add_space(t.spacing.s3);
    let _ = c::status_card(
        ui,
        t,
        c::BannerKind::Success,
        ph::CHECK_CIRCLE,
        "Build passed",
        None,
        |ui| ui.label("All checks finished."),
    );
    ui.add_space(t.spacing.s3);
    let _ = c::inline_notice(ui, t, ph::INFO, "Boards ship in 5 working days.", false);
    // snippet:end
}
