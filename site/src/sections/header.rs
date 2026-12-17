//! The bar at the top: the brand, the navigation, the text version, the theme and GitHub.
use egui::{Align, Layout, Margin, Ui};
use tokito_ui::{brand_mark, components as c, icons::ph};

use crate::config::REPO;
use crate::content::{NAV, THEME_CHOICES};
use crate::layout::Cx;
use crate::widgets::focus_exit::End;
use crate::widgets::{focus_exit, follow};

/// What the header changes.
#[derive(Default)]
pub struct Out {
    /// The reader chose a theme: an index into `THEME_CHOICES`.
    pub theme: Option<usize>,
    /// The reader asked for the phone menu.
    pub menu: bool,
}

/// Draws the header panel. `theme` is the current choice.
pub fn show(ui: &mut Ui, cx: &Cx, theme: usize) -> Out {
    let t = cx.t;
    let mut out = Out::default();
    egui::Panel::top("site-header")
        .exact_size(cx.l.header())
        .frame(
            egui::Frame::new()
                .fill(t.colors.background)
                .inner_margin(Margin::symmetric(cx.l.gutter as i8, 0)),
        )
        .show(ui, |ui| {
            let width = cx.l.width.min(ui.available_width());
            let left = (ui.available_width() - width) / 2.0;
            ui.add_space(0.0);
            let row = egui::Rect::from_min_size(
                ui.max_rect().min + egui::vec2(left, 0.0),
                egui::vec2(width, cx.l.header()),
            );
            let mut ui = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("site-header-row")
                    .max_rect(row)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            let ui = &mut ui;
            ui.spacing_mut().item_spacing.x = t.spacing.s2;
            focus_exit(ui, End::Start);
            let _ = brand_mark(ui, 24.0);
            ui.label(tokito_ui::theme::weight(
                egui::RichText::new("TokitoUI")
                    .size(t.typography.subtitle)
                    .color(t.colors.foreground),
                t.typography.weight_semibold,
            ));
            if cx.l.desktop() {
                ui.add_space(t.spacing.s6);
                for item in NAV {
                    if c::Button::new(item.label)
                        .variant(c::ActionVariant::Ghost)
                        .show(ui, t)
                        .clicked()
                    {
                        follow(ui.ctx(), &format!("#{}", item.id));
                    }
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = t.spacing.s2;
                if cx.l.phone() {
                    if c::Button::icon(ph::LIST)
                        .variant(c::ActionVariant::Ghost)
                        .name("Open menu")
                        .show(ui, t)
                        .clicked()
                    {
                        out.menu = true;
                    }
                } else {
                    let github = c::Button::icon(ph::GITHUB_LOGO)
                        .variant(c::ActionVariant::Ghost)
                        .name("TokitoUI on GitHub")
                        .show(ui, t);
                    if github.clicked() {
                        follow(ui.ctx(), REPO);
                    }
                    c::Tooltip::new("TokitoUI on GitHub").show(&github, t);
                    if c::Button::new("Text version")
                        .variant(c::ActionVariant::Ghost)
                        .show(ui, t)
                        .clicked()
                    {
                        follow(ui.ctx(), "?view=text");
                    }
                }
                let choices: Vec<_> = THEME_CHOICES
                    .iter()
                    .enumerate()
                    .map(|(i, name)| c::Choice::new(i, name))
                    .collect();
                let mut chosen = Some(theme);
                let control = c::Control::new(ui.scope_id().with("theme"), "Theme")
                    .width(if cx.l.phone() { 150.0 } else { 188.0 });
                if c::native_select(
                    ui,
                    t,
                    c::NativeSelectOptions::new(control),
                    &choices,
                    &mut chosen,
                )
                .changed()
                {
                    out.theme = chosen;
                }
            });
        });
    out
}
