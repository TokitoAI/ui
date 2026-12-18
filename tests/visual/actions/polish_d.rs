//! Visual polish wave 2, workstream D: geometry regressions for the action components.
use egui::{vec2, Key, Modifiers, Rect};
use egui_kittest::kittest::Queryable;
use tokito_ui::{components::*, testing};

fn themes() -> [tokito_ui::Tokens; 2] {
    [tokito_ui::Tokens::light(), tokito_ui::Tokens::dark()]
}

/// V162: a toggle group is one Tab stop, on the selected item.
#[test]
fn toggle_group_is_a_single_tab_stop_v162() {
    for t in themes() {
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 160.0))
            .build_ui_state(
                |ui, selected: &mut usize| {
                    let _ =
                        text_button(ui, &t, ButtonKind::Secondary, "Before", t.sizes.control_sm);
                    let items = [
                        ToggleGroupItem::new("Day"),
                        ToggleGroupItem::new("Week"),
                        ToggleGroupItem::new("Month"),
                    ];
                    let _ = ToggleGroup::new("single_stop", "Range", &items)
                        .show_single(ui, &t, selected);
                    let _ = text_button(ui, &t, ButtonKind::Secondary, "After", t.sizes.control_sm);
                },
                1,
            );
        h.run_steps(3);
        h.get_by_label("Before").focus();
        h.run_steps(3);
        h.key_press(Key::Tab);
        h.run_steps(3);
        assert!(
            h.get_by_label("Week").is_focused(),
            "Tab from before the group lands on the selected item"
        );
        h.key_press(Key::Tab);
        h.run_steps(3);
        assert!(
            h.get_by_label("After").is_focused(),
            "the next Tab leaves the group"
        );
        h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
        h.run_steps(3);
        assert!(
            h.get_by_label("Week").is_focused(),
            "Shift+Tab re-enters on the selection"
        );
        h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
        h.run_steps(3);
        assert!(h.get_by_label("Before").is_focused());
    }
}

/// V111: the pill sits inside the group's border on both axes, and a disabled selected item
/// stays readable.
#[test]
fn toggle_group_pill_inset_and_disabled_ink_v111() {
    for t in themes() {
        let mut insets = Vec::new();
        for orientation in [Orientation::Horizontal, Orientation::Vertical] {
            let mut h = testing::builder(t)
                .with_size(vec2(360.0, 200.0))
                .build_ui_state(
                    move |ui, selected: &mut usize| {
                        let items = [ToggleGroupItem::new("Day"), ToggleGroupItem::new("Week")];
                        let _ = ToggleGroup::new("inset", "Range", &items)
                            .orientation(orientation)
                            .show_single(ui, &t, selected);
                    },
                    0,
                );
            h.run_steps(3);
            let group = h.get_by_label("Range").rect();
            let mut pill = Rect::NOTHING;
            testing::visit_shapes(h.output(), |shape| {
                if let egui::Shape::Rect(r) = shape {
                    if r.fill == t.colors.primary {
                        pill = r.rect;
                    }
                }
            });
            assert!(pill.is_positive(), "the selected pill is painted");
            assert!(
                group.shrink(t.sizes.stroke).contains_rect(pill),
                "{orientation:?}: pill {pill:?} lies inside the group {group:?} shrunk by the stroke"
            );
            insets.push(match orientation {
                Orientation::Horizontal => pill.top() - group.top(),
                _ => pill.left() - group.left(),
            });
        }
        assert!(
            (insets[0] - insets[1]).abs() <= 0.5,
            "cross-axis inset is {} horizontal and {} vertical",
            insets[0],
            insets[1]
        );

        let mut h = testing::builder(t)
            .with_size(vec2(360.0, 100.0))
            .build_ui(|ui| {
                let items = [
                    ToggleGroupItem::new("Chosen").disabled(true),
                    ToggleGroupItem::new("Other"),
                ];
                let mut selected = 0;
                let _ = ToggleGroup::new("disabled_on", "Range", &items).show_single(
                    ui,
                    &t,
                    &mut selected,
                );
            });
        h.run_steps(3);
        let mut pill = None;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                if r.fill.a() > 0 && r.fill.a() < 255 {
                    pill = Some(r.fill);
                }
            }
        });
        let pill = pill.expect("the disabled selected pill is painted translucent");
        let ink = testing::ink_rect(&h, "Chosen");
        assert!(ink.is_positive());
        let ink_colour = {
            let mut c = None;
            testing::visit_shapes(h.output(), |shape| {
                if let egui::Shape::Text(tx) = shape {
                    if tx.galley.text() == "Chosen" {
                        c = tx.override_text_color.or(Some(tx.fallback_color));
                    }
                }
            });
            c.expect("label colour")
        };
        let ratio = testing::contrast(ink_colour, t.colors.background.blend(pill));
        assert!(
            ratio >= 3.0,
            "disabled selected label reads on its pill: {ratio}"
        );
    }
}

/// V111: a long label is ellipsised inside its segment.
#[test]
fn toggle_group_ellipsises_narrow_labels_v111() {
    for t in themes() {
        let mut h = testing::builder(t)
            .with_size(vec2(260.0, 100.0))
            .build_ui(|ui| {
                let items = [
                    ToggleGroupItem::new("A rather long first label"),
                    ToggleGroupItem::new("An equally long second one"),
                ];
                let mut selected = 0;
                let _ = ToggleGroup::new("narrow", "Range", &items)
                    .width(160.0)
                    .show_single(ui, &t, &mut selected);
            });
        h.run_steps(3);
        let group = h.get_by_label("Range").rect();
        let mut ellipsised = 0;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Text(tx) = shape {
                let elided = tx
                    .galley
                    .rows
                    .iter()
                    .any(|row| row.glyphs.last().is_some_and(|g| g.chr == '…'));
                if elided {
                    ellipsised += 1;
                    let rect = tx.galley.rect.translate(tx.pos.to_vec2());
                    assert!(
                        group.expand(0.5).contains_rect(rect),
                        "ellipsised label {rect:?} stays inside the group {group:?}"
                    );
                }
            }
        });
        assert_eq!(ellipsised, 2, "both labels are ellipsised");
    }
}

/// V112: an avatar's initials are not covered by the next avatar in a group.
#[test]
fn avatar_group_overlap_follows_the_ratio_v112() {
    for t in themes() {
        let d = 60.0;
        let mut h = testing::builder(t)
            .with_size(vec2(320.0, 100.0))
            .build_ui(|ui| {
                let people = [
                    AvatarMember::new("Ada Byron"),
                    AvatarMember::new("Cy Dune"),
                    AvatarMember::new("Eli Fox"),
                ];
                let _ = AvatarGroup::new("Team", &people).diameter(d).show(ui, &t);
            });
        h.run_steps(3);
        let step = d * (1.0 - t.sizes.avatar_overlap_ratio);
        for (i, initials) in ["AB", "CD", "EF"].iter().enumerate().take(2) {
            let ink = testing::ink_rect(&h, initials);
            let next_left = 8.0 + step * (i as f32 + 1.0);
            assert!(
                ink.right() <= next_left,
                "initials {initials} {ink:?} are clear of the next disc at {next_left}"
            );
        }
        let group = h.get_by_label("Team").rect();
        assert!(
            (group.width() - (d + step * 2.0)).abs() <= 1.0,
            "the group is as wide as the ratio says: {}",
            group.width()
        );
    }
}

/// V113: a standalone key cap takes the same slot as a cap in a row.
#[test]
fn standalone_kbd_matches_the_row_v113() {
    for t in themes() {
        let slots = std::cell::RefCell::new((0.0_f32, 0.0_f32));
        let mut h = testing::builder(t)
            .with_size(vec2(260.0, 120.0))
            .build_ui(|ui| {
                let y0 = ui.cursor().min.y;
                let _ = Kbd::new("Esc").show(ui, &t);
                let y1 = ui.cursor().min.y;
                let _ = kbd_row(ui, &t, &["Esc"]);
                let y2 = ui.cursor().min.y;
                *slots.borrow_mut() = (y1 - y0, y2 - y1);
            });
        h.run_steps(3);
        let (alone, row) = *slots.borrow();
        assert!(
            (alone - row).abs() <= 0.5,
            "standalone cap takes {alone} of height, the row's cap {row}"
        );
    }
}

/// V114: a link badge keeps its own size in the layout, and only its hit area grows.
#[test]
fn link_badge_layout_is_its_own_size_v114() {
    for t in themes() {
        let hit = std::cell::Cell::new(Rect::NOTHING);
        let mut h = testing::builder(t)
            .with_size(vec2(160.0, 80.0))
            .build_ui(|ui| {
                hit.set(
                    Badge::new("1")
                        .variant(BadgeVariant::Link)
                        .show(ui, &t)
                        .rect,
                );
            });
        h.run_steps(3);
        let hit = hit.get();
        assert!(
            hit.width() >= t.sizes.target_size - 0.01 && hit.height() >= t.sizes.target_size - 0.01,
            "the hit area is a full target: {hit:?}"
        );
        let mut visual = Rect::NOTHING;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                if r.fill == egui::Color32::TRANSPARENT && r.rect.height() > 4.0 {
                    visual = r.rect;
                }
            }
        });
        assert!(visual.is_positive(), "the badge pill is painted");
        assert!(
            visual.width() < hit.width() - 0.2,
            "the pill {visual:?} is its own size, not the enlarged hit area {hit:?}"
        );
    }
}
