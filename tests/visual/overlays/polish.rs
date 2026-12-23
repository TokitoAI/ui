//! Geometry checks for the overlay polish pass: rings, separators, widths,
//! gaps, scroll offsets and RTL placement. Each test names the thing a
//! reader can see go wrong, and fails on the code that drew it wrong.
use egui::{accesskit::Role, pos2, vec2, Key, Rect, Shape};
use egui_kittest::{kittest::Queryable, Harness};
use tokito_ui::{
    components::{
        overlays::{Calendar, CalendarSelection, CaptionLayout, CivilDate},
        *,
    },
    icons::ph,
    testing, theme, Tokens,
};

const PALETTES: [fn() -> Tokens; 2] = [Tokens::dark, Tokens::light];

/// The outer rect of every rectangle stroked in `colour`, in paint order:
/// the frames of the surfaces and fields that were painted.
pub(super) fn frames<S>(h: &Harness<'_, S>, colour: egui::Color32) -> Vec<Rect> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::Rect(r) = shape {
            if r.stroke.color == colour {
                out.push(r.rect);
            }
        }
    });
    out
}

/// The largest of [`frames`]: a surface's frame as it was painted.
pub(super) fn frame_rect<S>(h: &Harness<'_, S>, colour: egui::Color32) -> Rect {
    frames(h, colour)
        .into_iter()
        .max_by(|a, b| a.area().total_cmp(&b.area()))
        .expect("a stroked frame was painted")
}

/// Every horizontal line segment in `colour`, as (left, right, y).
fn hlines<S>(h: &Harness<'_, S>, colour: egui::Color32) -> Vec<(f32, f32, f32)> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::LineSegment { points, stroke } = shape {
            if stroke.color == colour && points[0].y == points[1].y {
                out.push((
                    points[0].x.min(points[1].x),
                    points[0].x.max(points[1].x),
                    points[0].y,
                ));
            }
        }
    });
    out
}

// V38 -- a focused menu row's ring stays inside the menu's padding.
fn dropdown(t: Tokens) -> Harness<'static, ()> {
    let mut h = testing::builder(t)
        .with_size([360.0, 320.0])
        .build_ui(move |ui| {
            ui.add_space(8.0);
            let trigger = ui.button("Open");
            let _ = DropdownMenu::new("polish_menu").show(&trigger, &t, |m| {
                m.item(MenuItem::new("Profile").shortcut("⇧⌘P"));
                m.separator();
                m.item(MenuItem::new("Billing"));
                m.sub_menu(MenuItem::new("Share"), |m| {
                    m.item(MenuItem::new("Email"));
                });
                m.separator();
                m.item(MenuItem::new("Log out"));
            });
        });
    h.get_by_label("Open").click();
    h.run_steps(8);
    h
}

#[test]
fn a_focused_menu_row_rings_inside_the_menu_and_off_the_separators() {
    for palette in PALETTES {
        let t = palette();
        let mut h = dropdown(t);
        let menu = h.get_by_role(Role::Menu).rect();
        let inner = menu.shrink(t.sizes.stroke + t.spacing.s1);
        let lines = hlines(&h, t.colors.border);
        for label in ["Profile", "Billing", "Log out"] {
            h.get_by_label(label).focus();
            h.run_steps(3);
            let rings = testing::ring_rects(&h);
            assert_eq!(rings.len(), 1, "{label}: one ring");
            let ring = rings[0].0;
            assert!(
                inner.expand(0.5).contains_rect(ring),
                "{label}: ring {ring:?} inside the menu's content {inner:?}"
            );
            for &(_, _, y) in lines
                .iter()
                .filter(|l| menu.contains(pos2(menu.center().x, l.2)))
            {
                let clear = if y < ring.top() {
                    ring.top() - y
                } else if y > ring.bottom() {
                    y - ring.bottom()
                } else {
                    -1.0
                };
                assert!(
                    clear >= t.spacing.s1 - 0.5,
                    "{label}: ring {ring:?} sits {clear} from the separator at {y}"
                );
            }
        }
    }
}

// V58 -- a submenu chevron ends where a shortcut ends.
#[test]
fn a_submenu_chevron_lines_up_with_the_shortcut_column() {
    for palette in PALETTES {
        let t = palette();
        for rtl in [false, true] {
            let mut h = testing::builder(t)
                .with_size([360.0, 260.0])
                .build_ui(move |ui| {
                    if rtl {
                        theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                    }
                    ui.add_space(8.0);
                    let layout = if rtl {
                        egui::Layout::right_to_left(egui::Align::TOP)
                    } else {
                        egui::Layout::left_to_right(egui::Align::TOP)
                    };
                    ui.with_layout(layout, |ui| {
                        let trigger = ui.button("Open");
                        let _ = DropdownMenu::new("chevron_menu").show(&trigger, &t, |m| {
                            m.item(MenuItem::new("Copy").shortcut("⌘C"));
                            m.sub_menu(MenuItem::new("Share"), |m| {
                                m.item(MenuItem::new("Email"));
                            });
                        });
                    });
                });
            h.get_by_label("Open").click();
            h.run_steps(8);
            let chevron = testing::ink_rect(&h, if rtl { ph::CARET_LEFT } else { ph::CARET_RIGHT });
            let shortcut = testing::ink_rect(&h, "⌘C");
            let (a, b) = if rtl {
                (chevron.left(), shortcut.left())
            } else {
                (chevron.right(), shortcut.right())
            };
            assert!(
                (a - b).abs() <= 1.0,
                "rtl={rtl}: chevron ink ends at {a}, shortcut ink ends at {b}"
            );
        }
    }
}

// V40 -- a separator in the command list stops at the surface.
#[test]
fn a_command_separator_does_not_overshoot_the_surface() {
    for palette in PALETTES {
        let t = palette();
        let mut query = String::new();
        let mut h = testing::builder(t)
            .with_size([420.0, 380.0])
            .build_ui(move |ui| {
                let _ = Command::new("polish_palette", &mut query)
                    .label("Commands")
                    .width(380.0)
                    .show(ui, &t, |c| {
                        c.group("File", |c| {
                            c.item(CommandItem::new("new", "New file"));
                        });
                        c.separator();
                        c.group("Edit", |c| {
                            c.item(CommandItem::new("undo", "Undo"));
                        });
                    });
            });
        h.run_steps(4);
        let surface = frame_rect(&h, t.colors.border).shrink(t.sizes.stroke);
        let lines = hlines(&h, t.colors.border);
        assert!(!lines.is_empty());
        for (left, right, y) in lines {
            assert!(
                left >= surface.left() - 0.01 && right <= surface.right() + 0.01,
                "line {left}..{right} at {y} leaves the surface {surface:?}"
            );
        }
    }
}

// V59 -- the month and year selects of a calendar caption are s2 apart.
#[test]
fn the_calendar_caption_selects_are_s2_apart() {
    for palette in PALETTES {
        let t = palette();
        let mut value = None;
        let today = CivilDate::new(2026, 12, 16).expect("a real date");
        let mut h = testing::builder(t)
            .with_size([360.0, 380.0])
            .build_ui(move |ui| {
                let _ = Calendar::new("polish_cal", CalendarSelection::Single(&mut value), today)
                    .caption(CaptionLayout::Dropdown)
                    .year_range(2020, 2030)
                    .show(ui, &t);
            });
        h.run_steps(4);
        let combos: Vec<Rect> = h
            .query_all_by_role(Role::ComboBox)
            .map(|n| n.rect())
            .collect();
        assert_eq!(combos.len(), 2, "a month and a year select");
        let (a, b) = if combos[0].left() < combos[1].left() {
            (combos[0], combos[1])
        } else {
            (combos[1], combos[0])
        };
        let gap = b.left() - a.right();
        assert!(
            (gap - t.spacing.s2).abs() <= 0.5,
            "caption selects {gap} apart"
        );
    }
}

// V41, V42, V43 -- the select popup: its width, its highlight, its scroll.
struct Pick {
    value: Option<usize>,
}

fn long_select(t: Tokens, selected: Option<usize>) -> Harness<'static, Pick> {
    let mut h = testing::builder(t)
        .with_size([340.0, 300.0])
        .build_ui_state(
            move |ui, s: &mut Pick| {
                ui.set_width(220.0);
                let _ = Select::new("polish_long", &mut s.value)
                    .label("Option")
                    .placeholder("Pick one")
                    .position(SelectPosition::Popper)
                    .search(SelectSearch::Never)
                    .show(ui, &t, |list| {
                        for i in 0..60 {
                            list.option(i, &format!("Option {i}"));
                        }
                    });
            },
            Pick { value: selected },
        );
    h.run_steps(4);
    h
}

fn open_select(h: &mut Harness<'_, Pick>) {
    h.get_by_role(Role::ComboBox).click();
    h.run_steps(8);
}

/// The viewport of the open list: its surface less the frame's padding.
fn list_viewport<S>(h: &Harness<'_, S>, t: &Tokens) -> Rect {
    h.get_by_role(Role::ListBox)
        .rect()
        .shrink(t.sizes.stroke + t.spacing.s1)
}

fn option_rect<S>(h: &Harness<'_, S>, i: usize) -> Rect {
    h.get_by_role_and_label(Role::ListBoxOption, &format!("Option {i}"))
        .rect()
}

#[test]
fn the_select_popup_is_as_wide_as_its_trigger() {
    for palette in PALETTES {
        let t = palette();
        let mut h = long_select(t, None);
        let trigger = h.get_by_role(Role::ComboBox).rect();
        open_select(&mut h);
        let popup = h.get_by_role(Role::ListBox).rect();
        assert!(
            (popup.width() - trigger.width()).abs() <= 0.5,
            "popup {} wide under a trigger {} wide",
            popup.width(),
            trigger.width()
        );
    }
}

#[test]
fn the_highlight_follows_the_keyboard_without_lagging_a_row() {
    for palette in PALETTES {
        let t = palette();
        let mut h = long_select(t, Some(0));
        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(3);
        // Down opens on the selected option.
        h.key_press(Key::ArrowDown);
        h.run_steps(4);
        for step in 1..=14 {
            h.key_press(Key::ArrowDown);
            h.run_steps(2);
            let view = list_viewport(&h, &t);
            let row = option_rect(&h, step);
            assert!(
                view.expand(0.5).contains_rect(row),
                "after {step} presses Option {step} at {row:?} is outside the list {view:?}"
            );
        }
    }
}

#[test]
fn a_long_select_opens_without_blank_bands() {
    for palette in PALETTES {
        let t = palette();
        for (selected, near_start) in [(1, true), (58, false)] {
            let mut h = long_select(t, Some(selected));
            open_select(&mut h);
            let view = list_viewport(&h, &t);
            let (first, last) = (option_rect(&h, 0), option_rect(&h, 59));
            if near_start {
                assert!(
                    (first.top() - view.top()).abs() <= 0.5,
                    "a blank band of {} above Option 0",
                    first.top() - view.top()
                );
            } else {
                assert!(
                    (last.bottom() - view.bottom()).abs() <= 0.5,
                    "a blank band of {} below Option 59",
                    view.bottom() - last.bottom()
                );
            }
        }
    }
}

// V43 -- the item-aligned list scrolled to a mid-list selection starts on a
// whole row, so no cut-off row at the top reads as a blank band.
#[test]
fn an_item_aligned_long_select_fills_its_viewport() {
    for palette in PALETTES {
        let t = palette();
        let mut h = testing::builder(t)
            .with_size([340.0, 420.0])
            .build_ui_state(
                move |ui, v: &mut Option<usize>| {
                    ui.set_width(240.0);
                    let _ = Select::new("zones", v)
                        .label("Time zone")
                        .search(SelectSearch::Never)
                        .show(ui, &t, |s| {
                            for i in 0..60 {
                                s.option(i, &format!("Zone {i:02}"));
                            }
                        });
                },
                Some(45),
            );
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).click();
        // Long enough for any scroll animation to settle.
        h.run_steps(40);
        let view = list_viewport(&h, &t);
        let rows: Vec<Rect> = h
            .query_all_by_role(Role::ListBoxOption)
            .map(|n| n.rect())
            .filter(|r| r.intersect(view).height() > 0.5)
            .collect();
        let top = rows.iter().map(|r| r.top()).fold(f32::INFINITY, f32::min);
        let bottom = rows
            .iter()
            .map(|r| r.bottom())
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            (top - view.top()).abs() <= 0.5 || (bottom - view.bottom()).abs() <= 0.5,
            "rows {top}..{bottom} start and end off the edges of the viewport {view:?}"
        );
    }
}

// V48 -- a popup stands clear of its trigger's focus ring.
#[test]
fn popups_stand_clear_of_the_focus_ring() {
    for palette in PALETTES {
        let t = palette();
        let clear = t.spacing.s1 + tokito_ui::focus::reach(&t) - 0.5;

        let mut h = long_select(t, None);
        let trigger = h.get_by_role(Role::ComboBox).rect();
        open_select(&mut h);
        let gap = h.get_by_role(Role::ListBox).rect().top() - trigger.bottom();
        assert!(gap >= clear, "select popup {gap} below its trigger");

        let mut h = dropdown(t);
        let trigger = h.get_by_role_and_label(Role::Button, "Open").rect();
        let gap = h.get_by_role(Role::Menu).rect().top() - trigger.bottom();
        assert!(gap >= clear, "menu {gap} below its trigger");
        h.run_steps(1);

        let mut h = testing::builder(t)
            .with_size([360.0, 300.0])
            .build_ui(move |ui| {
                ui.add_space(8.0);
                let trigger = ui.button("Details");
                popover(&trigger, "polish_popover", 200.0, |ui| {
                    ui.label("Hello");
                });
            });
        h.get_by_label("Details").click();
        h.run_steps(8);
        let trigger = h.get_by_role_and_label(Role::Button, "Details").rect();
        let card = frames(&h, t.colors.border)
            .into_iter()
            .filter(|r| {
                r.top() > trigger.top() && r.contains(h.get_by_label("Hello").rect().center())
            })
            .min_by(|a, b| a.area().total_cmp(&b.area()))
            .expect("the popover card");
        let gap = card.top() - trigger.bottom();
        assert!(gap >= clear, "popover {gap} below its trigger");
    }
}

// V57 -- the legacy popover card pads its text.
#[test]
fn a_popover_card_pads_its_text_by_s3() {
    for palette in PALETTES {
        let t = palette();
        let mut h = testing::builder(t)
            .with_size([360.0, 300.0])
            .build_ui(move |ui| {
                ui.add_space(8.0);
                let trigger = ui.button("Credits");
                popover_card(&trigger, &t, "polish_card", 220.0, |ui| {
                    ui.label("412 credits left");
                });
            });
        h.get_by_label("Credits").click();
        h.run_steps(8);
        let card = frame_rect(&h, t.colors.border);
        let text = testing::text_span(&h, "412 credits left").0;
        assert!(
            text - card.left() >= t.spacing.s3 - 0.5,
            "text starts {} in from the card",
            text - card.left()
        );
        assert!(
            (card.width() - 220.0).abs() <= 0.5,
            "the card stays 220 wide, not {}",
            card.width()
        );
    }
}

// V54 -- a nested submenu that flips lies over its parent, not the root.
#[test]
fn a_flipped_nested_submenu_leaves_the_root_menu_uncovered() {
    for palette in PALETTES {
        let t = palette();
        let size = vec2(640.0, 300.0);
        let mut h = testing::builder(t).with_size(size).build_ui(move |ui| {
            ui.add_space(8.0);
            let trigger = ui.button("Open");
            let _ = DropdownMenu::new("polish_nested").show(&trigger, &t, |m| {
                m.item(MenuItem::new("Profile"));
                m.sub_menu(MenuItem::new("Share with the whole team"), |m| {
                    m.item(MenuItem::new("Email a link to everyone"));
                    m.sub_menu(MenuItem::new("More places to share"), |m| {
                        m.item(MenuItem::new("Slack workspace channel"));
                        m.item(MenuItem::new("A long and winding label for width"));
                    });
                });
            });
        });
        h.get_by_label("Open").click();
        h.run_steps(8);
        h.get_by_label("Share with the whole team").focus();
        h.run_steps(2);
        h.key_press(Key::ArrowRight);
        h.run_steps(8);
        h.get_by_label("More places to share").focus();
        h.run_steps(2);
        h.key_press(Key::ArrowRight);
        h.run_steps(8);
        let menus: Vec<Rect> = h.query_all_by_role(Role::Menu).map(|n| n.rect()).collect();
        assert_eq!(menus.len(), 3, "three menus open");
        let holding = |label: &str| {
            let row = h.get_by_label(label).rect();
            // The menus are listed outermost first; a row belongs to the
            // innermost menu that holds it.
            *menus
                .iter()
                .rev()
                .find(|m| m.contains_rect(row))
                .expect("a menu holds the row")
        };
        let (root, level3) = (holding("Profile"), holding("Slack workspace channel"));
        let shared = root.intersect(level3);
        assert!(
            shared.width() <= 0.0 || shared.height() <= 0.0,
            "level 3 at {level3:?} covers the root menu {root:?}"
        );
    }
}

/// Every narrow, tall filled rectangle: the handles of the scroll bars that
/// were painted.
fn thumbs<S>(h: &Harness<'_, S>, t: &Tokens) -> Vec<Rect> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::Rect(r) = shape {
            let narrow = r.rect.width() <= t.sizes.stroke * 12.0;
            if narrow && r.rect.height() >= t.spacing.s5 && r.fill != egui::Color32::TRANSPARENT {
                out.push(r.rect);
            }
        }
    });
    out
}

fn handle_inside<S>(h: &Harness<'_, S>, t: &Tokens, what: &str) {
    let surface = frame_rect(h, t.colors.border);
    let room = surface.shrink(t.sizes.stroke + t.spacing.s1);
    let handles = thumbs(h, t);
    assert!(!handles.is_empty(), "{what}: no scroll bar was painted");
    for handle in handles {
        assert!(
            room.expand(0.5).contains_rect(handle),
            "{what}: handle {handle:?} leaves {room:?} (surface {surface:?})"
        );
    }
}

// V51 -- a scroll bar stays off the surface's border and out of its corner.
#[test]
fn a_scroll_bar_handle_stays_inside_the_padding_of_its_surface() {
    for palette in PALETTES {
        let t = palette();
        let mut h = long_select(t, None);
        open_select(&mut h);
        handle_inside(&h, &t, "select");

        let mut h = testing::builder(t)
            .with_size([360.0, 460.0])
            .build_ui(move |ui| {
                ui.add_space(8.0);
                let trigger = ui.button("Open");
                let _ = DropdownMenu::new("polish_scroll").show(&trigger, &t, |m| {
                    m.scroll("rows", |m| {
                        for i in 0..40 {
                            m.item(MenuItem::new(&format!("Row {i}")));
                        }
                    });
                });
            });
        h.get_by_label("Open").click();
        h.run_steps(8);
        handle_inside(&h, &t, "menu");

        let mut query = String::new();
        let names: Vec<(String, String)> = (0..40)
            .map(|i| (format!("c{i}"), format!("Command {i}")))
            .collect();
        let h = testing::builder(t)
            .with_size([420.0, 460.0])
            .build_ui(move |ui| {
                let _ = Command::new("polish_scroll_palette", &mut query)
                    .label("Commands")
                    .width(380.0)
                    .show(ui, &t, |c| {
                        for (id, label) in &names {
                            c.item(CommandItem::new(id, label));
                        }
                    });
            });
        let mut h = h;
        h.run_steps(4);
        handle_inside(&h, &t, "command list");
    }
}
