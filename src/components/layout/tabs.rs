use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Color32, Sense, Stroke, TextStyle, Ui};

/// One entry in a [`tab_bar`]: either a tab with an icon + label, or a
/// vertical divider for visual grouping.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum TabItem<'a> {
    Tab {
        icon: &'a str,
        label: &'a str,
    },
    /// A thin vertical separator. Visually groups tabs (e.g.
    /// `Chat · Plan · Artifacts | Schematic · PCB · BOM · …`).
    Divider,
}

/// Flat top-of-page tab strip.
///
/// `items` is the ordered slice of tabs / dividers. `selected` is the **index
/// into `items`** of the active tab (dividers count as positions for
/// counting purposes; they're never selected).
///
/// Returns the clicked tab's index in `items`, or `None` if no tab was
/// clicked this frame.
///
/// Visual: selected tab is a filled accent pill; unselected tabs render an
/// icon + label in muted ink with a subtle hover wash.
/// When the full strip does not fit, retain the labels, omit decorative
/// icons and dividers, and wrap only if the text-only strip still needs room.
pub fn tab_bar(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    items: &[TabItem<'_>],
    selected: usize,
) -> Option<usize> {
    let mut clicked = None;
    let group = ui.next_auto_id();
    let tabs: Vec<_> = items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| match item {
            TabItem::Tab { label, .. } => Some((i, *label)),
            TabItem::Divider => None,
        })
        .collect();
    if let Some(active) = ui
        .memory(|m| m.focused())
        .and_then(|id| tabs.iter().position(|(index, _)| group.with(*index) == id))
    {
        let labels: Vec<_> = tabs.iter().map(|(_, s)| *s).collect();
        if let Some(next) = crate::keyboard::Roving::new(crate::keyboard::Axis::Horizontal)
            .navigate_labels(ui.ctx(), group, &labels, active)
        {
            clicked = Some(tabs[next].0);
            ui.memory_mut(|m| m.request_focus(group.with(tabs[next].0)));
        }
    }
    crate::a11y::group(ui, group, egui::Role::TabList, label, |ui| {
        egui::Frame::new()
            .fill(t.colors.popover)
            .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
            .inner_margin(egui::Margin::symmetric(
                (t.spacing.s3) as i8,
                (t.spacing.s1) as i8,
            ))
            .show(ui, |ui| {
                let full_width = items
                    .iter()
                    .map(|item| match item {
                        TabItem::Tab { label, .. } => tab_pill_width(ui, t, label, true),
                        TabItem::Divider => t.spacing.s2 * 2.0 + 1.0,
                    })
                    .sum::<f32>()
                    + items.len().saturating_sub(1) as f32 * t.spacing.s1;
                let compact = full_width > ui.available_width();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = t.spacing.s1;
                    for (i, item) in items.iter().enumerate() {
                        match item {
                            TabItem::Tab { icon, label } => {
                                if tab_pill(
                                    ui,
                                    t,
                                    group.with(i),
                                    (!compact).then_some(*icon),
                                    label,
                                    selected == i,
                                ) {
                                    clicked = Some(i);
                                }
                            }
                            TabItem::Divider if !compact => {
                                ui.add_space(t.spacing.s2);
                                let (rect, _) = ui.allocate_exact_size(
                                    vec2(t.sizes.stroke, t.sizes.icon_button),
                                    Sense::hover(),
                                );
                                ui.painter().line_segment(
                                    [rect.center_top(), rect.center_bottom()],
                                    Stroke::new(t.sizes.stroke, t.colors.border),
                                );
                                ui.add_space(t.spacing.s2);
                            }
                            // Keep the tab IDs (and keyboard focus) unchanged
                            // when crossing the compact breakpoint.
                            TabItem::Divider => ui.skip_ahead_auto_ids(1),
                        }
                    }
                });
            });
    });
    clicked
}

fn tab_pill_width(ui: &Ui, t: &Tokens, label: &str, with_icon: bool) -> f32 {
    let text = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            TextStyle::Body.resolve(ui.style()),
            crate::tokens::TEXTURE_TINT,
        )
        .size()
        .x;
    2.0 * t.spacing.s3
        + text
        + if with_icon {
            t.sizes.icon_button + t.spacing.s1_5
        } else {
            0.0
        }
}

fn tab_pill(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    icon: Option<&str>,
    label: &str,
    selected: bool,
) -> bool {
    let h = t.sizes.control_sm;
    let w = tab_pill_width(ui, t, label, icon.is_some());

    let (rect, _) = ui.allocate_exact_size(crate::focus::target(t, vec2(w, h)), Sense::hover());
    let response = ui.interact(rect, id, Sense::click());
    if !selected && !response.has_focus() {
        ui.memory_mut(|m| m.ignore_focus(id));
    }
    crate::a11y::selected(&response, selected);
    crate::focus::ring(ui, &response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Tab, ui.is_enabled(), selected, label)
    });
    let hv = crate::motion::hover(ui, response.id, response.hovered());

    // Active tab reads as a *defined* tinted pill (soft accent wash + 1px
    // accent border + accent ink), not a solid-mint slab. Keeps mint as a
    // hierarchy signal instead of flooding it across the chrome — the same
    // "soft tint + border" language the active thread row uses.
    let fill = if selected {
        t.colors.primary_soft
    } else {
        lerp_color(Color32::TRANSPARENT, t.colors.card_hover, hv)
    };
    let ink = if selected {
        t.colors.primary
    } else {
        lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
    };

    ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    if selected {
        ui.painter().rect_stroke(
            rect.shrink(t.sizes.stroke * 0.5),
            t.radius.rounding_sm(),
            Stroke::new(t.sizes.stroke, t.colors.primary),
            egui::StrokeKind::Outside,
        );
    }

    let mut x = rect.left() + t.spacing.s3;
    let center_y = rect.center().y;
    if let Some(icon) = icon {
        ui.painter().text(
            pos2(x + t.sizes.icon_button * 0.5, center_y),
            egui::Align2::CENTER_CENTER,
            icon,
            icons::font(t.typography.lead),
            ink,
        );
        x += t.sizes.icon_button + t.spacing.s1_5;
    }
    ui.painter().text(
        pos2(x, center_y),
        egui::Align2::LEFT_CENTER,
        label,
        TextStyle::Body.resolve(ui.style()),
        ink,
    );

    response.clicked()
}
