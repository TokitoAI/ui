use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{Align, Layout, RichText, Stroke, Ui};

/// Actions emitted by the [`conversation_sidebar`] header / chrome (not the
/// individual rows — those return their own `Response`).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum SidebarAction {
    /// User hit "+ New conversation".
    NewConversation,
    /// User collapsed the sidebar.
    Collapse,
}

/// The Chat-tab conversation sidebar.
///
/// Chrome only — the caller paints the rows inside `body` by calling
/// [`thread_row`](crate::studio::thread_row). The expected layout is: design-scoped threads, then
/// [`sidebar_divider`], then the pinned Workshop row.
pub fn conversation_sidebar(
    ui: &mut Ui,
    t: &Tokens,
    body: impl FnOnce(&mut Ui),
) -> Option<SidebarAction> {
    let mut out = None;
    egui::Frame::new()
        .fill(t.colors.popover)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
        .inner_margin(egui::Margin::same((t.spacing.s2) as i8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Conversations")
                        .small()
                        .strong()
                        .color(t.colors.subtle_foreground),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = t.spacing.s1;
                    if icon_button(
                        ui,
                        t,
                        icons::ph::CARET_DOUBLE_LEFT,
                        t.spacing.s5 + t.spacing.half,
                        t.colors.subtle_foreground,
                    )
                    .on_hover_text("Collapse sidebar")
                    .clicked()
                    {
                        out = Some(SidebarAction::Collapse);
                    }
                    if icon_button(
                        ui,
                        t,
                        icons::ph::PLUS,
                        t.spacing.s5 + t.spacing.half,
                        t.colors.subtle_foreground,
                    )
                    .on_hover_text("New conversation")
                    .clicked()
                    {
                        out = Some(SidebarAction::NewConversation);
                    }
                });
            });
            // Ground the title + buttons as a header band with a hairline,
            // so the controls stop reading as floating glyphs.
            ui.add_space(t.spacing.s1);
            ui.separator();
            ui.add_space(t.spacing.s2);

            egui::ScrollArea::vertical()
                .id_salt("sidebar_threads")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    body(ui);
                });
        });
    out
}
