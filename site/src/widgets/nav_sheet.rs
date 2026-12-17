//! The phone menu: a sheet holding the navigation.
use egui::Context;
use tokito_ui::components as c;

use super::rich_text::follow;
use crate::content::{NavItem, NAV};
use crate::layout::Cx;

/// Shows the menu while `open`. Choosing a link closes it and scrolls to its section.
pub fn nav_sheet(ctx: &Context, cx: &Cx, open: &mut bool) {
    let t = cx.t;
    let _ = c::Sheet::new("site-nav", c::SheetSide::End)
        .title("Menu")
        .size(c::SheetSize::Sm)
        .open(open)
        .show(ctx, t, |ui| {
            for NavItem { id, label } in NAV {
                let go = c::Button::new(label)
                    .variant(c::ActionVariant::Ghost)
                    .size(c::ActionSize::Lg)
                    .min_width(ui.available_width())
                    .show(ui, t);
                if go.clicked() {
                    follow(ctx, &format!("#{id}"));
                    ui.close();
                }
            }
        });
}
