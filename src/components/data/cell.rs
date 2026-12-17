//! Stacked text for table cells.
//!
//! Use [`cell_text`] inside a [`data_table`](super::data_table) or
//! [`data_grid`](super::data_grid) cell when it needs more than one line, such as
//! a part number over a manufacturer, or a pill after the text.
use super::*;
use crate::components::*;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Align, Color32, Rect, Response, Sense, Ui, Vec2};

/// One line of a [`cell_text`] stack.
#[derive(Clone, Copy)]
#[non_exhaustive]
#[must_use]
pub struct CellText<'a> {
    text: &'a str,
    size: f32,
    color: Color32,
    mono: bool,
    badge: Option<(&'a str, PillColors)>,
}

impl<'a> CellText<'a> {
    /// A 13 px proportional line in `color`.
    pub fn new(text: &'a str, color: Color32) -> Self {
        Self {
            text,
            size: crate::tokens::Typography::default().label,
            color,
            mono: false,
            badge: None,
        }
    }

    /// A pill after the text on this line ("Best", "USD only"). The pill is
    /// never elided — the text gives way first — and it sits on this line
    /// only, so it can't squeeze a neighbouring line (a SKU under a
    /// distributor name) into `…`.
    pub fn badge(mut self, t: &Tokens, text: &'a str, style: PillStyle) -> Self {
        self.badge = Some((text, PillColors::of(t, style)));
        self
    }

    /// Set the point size (the secondary line of a two-line cell is ~11.5).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Render in the monospace family (part numbers, designators).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
}

/// One or more stacked lines of text as a single block, vertically centred
/// in the cell / row it is placed in and elided with `…` at the available
/// width — a table cell's "MPN over manufacturer". Senses hover so callers
/// can attach a tooltip.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// cell_text(ui,&[CellText::new("C42",t.colors.foreground).mono()]);
/// # });
/// ```
pub fn cell_text(ui: &mut Ui, lines: &[CellText<'_>]) -> Response {
    let t = &crate::theme::tokens(ui.ctx());
    let max_w = ui.available_width();
    let laid: Vec<CellLine> = lines
        .iter()
        .map(|l| {
            let font = if l.mono {
                egui::FontId::monospace(l.size)
            } else {
                egui::FontId::proportional(l.size)
            };
            let pill = l
                .badge
                .map(|(text, colors)| (pill_galley(ui, text), colors));
            let pill_w = pill
                .as_ref()
                .map_or(0.0, |(g, _)| pill_size(t, g).x + t.spacing.s1_5);
            let text = elided(ui, l.text, font, l.color, (max_w - pill_w).max(0.0));
            CellLine { text, pill }
        })
        .collect();
    let gap = t.spacing.half;
    let w = laid
        .iter()
        .map(|l| l.size(t).x)
        .fold(0.0_f32, f32::max)
        .min(max_w);
    let h =
        laid.iter().map(|l| l.size(t).y).sum::<f32>() + gap * laid.len().saturating_sub(1) as f32;
    let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let name = lines
        .iter()
        .map(|l| match l.badge {
            Some((badge, _)) => format!("{} {badge}", l.text),
            None => l.text.into(),
        })
        .collect::<Vec<String>>()
        .join("\n");
    crate::a11y::describe(&response, egui::Role::Label, &name);
    let rtl = crate::theme::is_rtl(ui.ctx());
    let truncated = laid.iter().any(|l| l.text.elided);
    let right_aligned = ui.layout().horizontal_placement() == Align::Max;
    let mut y = rect.top();
    for (line, l) in laid.into_iter().zip(lines) {
        let size = line.size(t);
        let x = if right_aligned {
            rect.right() - size.x
        } else {
            rect.left()
        };
        let cy = y + size.y / 2.0;
        let text_w = line.text.size().x;
        let text_h = line.text.size().y;
        ui.painter().galley(
            pos2(if rtl { x + size.x - text_w } else { x }, cy - text_h / 2.0),
            line.text,
            l.color,
        );
        if let Some((g, colors)) = line.pill {
            let s = pill_size(t, &g);
            let r = Rect::from_min_size(
                pos2(
                    if rtl { x } else { x + text_w + t.spacing.s1_5 },
                    cy - s.y / 2.0,
                ),
                s,
            );
            paint_pill(t, ui, r, g, colors);
        }
        y += size.y + gap;
    }
    if truncated {
        response.on_hover_text(name)
    } else {
        response
    }
}

/// One laid-out [`cell_text`] line: its text and optional trailing pill.
struct CellLine {
    text: std::sync::Arc<egui::Galley>,
    pill: Option<(std::sync::Arc<egui::Galley>, PillColors)>,
}

impl CellLine {
    fn size(&self, t: &Tokens) -> Vec2 {
        match &self.pill {
            Some((g, _)) => {
                let s = pill_size(t, g);
                vec2(
                    self.text.size().x + t.spacing.s1_5 + s.x,
                    self.text.size().y.max(s.y),
                )
            }
            None => self.text.size(),
        }
    }
}
