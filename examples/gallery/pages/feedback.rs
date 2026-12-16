use super::super::*;
impl Gallery {
    pub(crate) fn feedback(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        c::section_header(ui, t, "Notifications", None);
        for (tone, title, message) in [
            (
                c::BannerKind::Success,
                "Changes saved",
                "Your design is up to date.",
            ),
            (
                c::BannerKind::Warning,
                "Offline",
                "Changes will sync when you reconnect.",
            ),
            (
                c::BannerKind::Danger,
                "Export failed",
                "Choose a writable folder and try again.",
            ),
        ] {
            c::banner(ui, t, tone, icons::ph::INFO, title, message);
        }
        c::inline_notice(
            ui,
            t,
            icons::ph::INFO,
            "Can't move a folder inside itself.",
            true,
        );
        ui.add_space(t.spacing.s5 + t.spacing.half);
    }
}
