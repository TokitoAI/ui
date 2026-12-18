//! Geometry regressions for the forms polish pass (ui#80). Each test names the V-id it guards and
//! asserts positions the renderer painted, not pixels.
use egui::{Id, Rect};
use egui_kittest::{kittest::Queryable, Harness};
use tokito_ui::{components::*, testing, theme, Tokens};

fn palettes() -> [Tokens; 2] {
    [Tokens::dark(), Tokens::light()]
}
fn ctl<'a>(key: &str, label: &'a str) -> Control<'a> {
    Control::new(Id::unique(key), label)
}
/// Every rectangle stroked in `colour`, in paint order.
fn stroked<S>(h: &Harness<'_, S>, colour: egui::Color32) -> Vec<Rect> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Rect(r) = shape {
            if r.stroke.color == colour && r.stroke.width > 0.0 {
                out.push(r.rect);
            }
        }
    });
    out
}
/// The first painted text equal to `text`, as the rectangle its galley covers.
#[track_caller]
fn galley_rect<S>(h: &Harness<'_, S>, text: &str) -> Rect {
    let mut found = None;
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Text(t) = shape {
            if found.is_none() && t.galley.text() == text {
                found = Some(t.galley.rect.translate(t.pos.to_vec2()));
            }
        }
    });
    found.unwrap_or_else(|| panic!("`{text}` was not painted"))
}
fn textarea_harness(t: Tokens, rtl: bool, enabled: bool, text: &str) -> Harness<'static, String> {
    let mut h = testing::builder(t)
        .with_size([300.0, 140.0])
        .build_ui_state(
            move |ui, value: &mut String| {
                textarea(
                    ui,
                    &t,
                    TextareaOptions::new(ctl("notes", "Notes").width(220.0).enabled(enabled)),
                    value,
                );
            },
            text.to_owned(),
        );
    if rtl {
        theme::set_direction(&h.ctx, theme::Direction::Rtl);
    }
    h.run_steps(3);
    h
}

/// V17: textarea text sits one `s2` pad inside the border on both axes.
#[test]
fn v17_textarea_text_is_padded_on_every_side() {
    for t in palettes() {
        let h = textarea_harness(t, false, true, "Hello");
        let field = stroked(&h, t.colors.border)[0];
        let text = galley_rect(&h, "Hello");
        let pad = t.spacing.s2 + t.sizes.stroke;
        assert!(
            (text.top() - field.top() - pad).abs() <= 0.5,
            "top pad {} vs {pad}",
            text.top() - field.top()
        );
        assert!(
            (text.left() - field.left() - pad).abs() <= 0.5,
            "left pad {} vs {pad}",
            text.left() - field.left()
        );
    }
}

/// V18: in RTL the textarea text is anchored at the right edge.
#[test]
fn v18_textarea_text_is_right_aligned_in_rtl() {
    for t in palettes() {
        let h = textarea_harness(t, true, true, "Hello");
        let field = stroked(&h, t.colors.border)[0];
        let (_, right) = testing::text_span(&h, "Hello");
        let gap = field.right() - right;
        assert!(
            gap <= t.spacing.s2 + t.sizes.stroke + 0.5,
            "text ends {gap} from the right edge"
        );
    }
}

/// V19: a disabled textarea fades its border like a disabled input.
#[test]
fn v19_disabled_textarea_border_matches_a_disabled_input() {
    for t in palettes() {
        let area = textarea_harness(t, false, false, "x");
        let mut input_h = testing::builder(t).with_size([300.0, 80.0]).build_ui_state(
            move |ui, v: &mut String| {
                input(
                    ui,
                    &t,
                    InputOptions::new(ctl("name", "Name").width(220.0).enabled(false)),
                    v,
                );
            },
            "x".to_owned(),
        );
        input_h.run_steps(3);
        let faded = |h: &Harness<'_, String>| {
            let mut out = None;
            testing::visit_shapes(h.output(), |s| {
                if let egui::Shape::Rect(r) = s {
                    if out.is_none() && r.stroke.width > 0.0 {
                        out = Some(r.stroke.color);
                    }
                }
            });
            out.expect("a stroked rect")
        };
        assert_ne!(faded(&area), t.colors.border, "the border is not faded");
        assert_eq!(faded(&area), faded(&input_h));
    }
}

/// Every painted shape with the clip rectangle it was painted under, groups flattened.
fn clipped<S>(h: &Harness<'_, S>) -> Vec<(egui::Shape, Rect)> {
    fn walk(shape: &egui::Shape, clip: Rect, out: &mut Vec<(egui::Shape, Rect)>) {
        match shape {
            egui::Shape::Vec(parts) => parts.iter().for_each(|p| walk(p, clip, out)),
            other => out.push((other.clone(), clip)),
        }
    }
    let mut out = Vec::new();
    for c in &h.output().shapes {
        walk(&c.shape, c.clip_rect, &mut out);
    }
    out
}
fn circles<S>(h: &Harness<'_, S>) -> Vec<egui::epaint::CircleShape> {
    clipped(h)
        .into_iter()
        .filter_map(|(s, _)| match s {
            egui::Shape::Circle(c) => Some(c),
            _ => None,
        })
        .collect()
}
/// The left edge of the last painted text equal to `text`: the popup is painted after the page.
#[track_caller]
fn last_text_left<S>(h: &Harness<'_, S>, text: &str) -> f32 {
    clipped(h)
        .into_iter()
        .filter_map(|(s, _)| match s {
            egui::Shape::Text(t) if t.galley.text() == text => {
                Some(t.galley.rect.translate(t.pos.to_vec2()).left())
            }
            _ => None,
        })
        .last()
        .unwrap_or_else(|| panic!("`{text}` was not painted"))
}
fn field_centre<S>(h: &Harness<'_, S>, role: egui::Role) -> f32 {
    h.get_by_role(role).rect().center().y
}

/// V20: the number field's caret stays inside its clip and clear of the digits.
#[test]
fn v20_number_caret_is_not_clipped_and_clears_the_digits() {
    for t in palettes() {
        let mut h = testing::builder(t).with_size([220.0, 80.0]).build_ui_state(
            move |ui, v: &mut u64| {
                let _ = number_field(
                    ui,
                    &t,
                    NumberOptions::new(ctl("count", "Count").width(160.0), 0..=999),
                    *v,
                );
            },
            42,
        );
        h.run_steps(3);
        h.get_by_role(egui::Role::SpinButton).focus();
        h.run_steps(4);
        let digits = testing::ink_rect(&h, "42");
        let caret = clipped(&h)
            .into_iter()
            .find_map(|(s, clip)| match s {
                egui::Shape::LineSegment { points, stroke }
                    if stroke.color == t.colors.foreground
                        && (stroke.width - t.sizes.stroke_heavy).abs() < 1e-3 =>
                {
                    Some((points, stroke.width, clip))
                }
                _ => None,
            })
            .expect("a caret is painted");
        let (points, width, clip) = caret;
        let x = points[0].x;
        assert!(
            x - width / 2.0 >= clip.left() && x + width / 2.0 <= clip.right(),
            "caret x {x} (width {width}) leaves its clip {clip:?}"
        );
        assert!(
            x >= digits.right(),
            "caret {x} touches digits ending {}",
            digits.right()
        );
    }
}

/// V21: the text in a single-line field is centred on its capitals.
#[test]
fn v21_single_line_text_is_centred_in_the_field() {
    let mut off = Vec::new();
    for t in palettes() {
        for size in [FieldSize::Small, FieldSize::Default, FieldSize::Large] {
            let mut h = testing::builder(t).with_size([260.0, 80.0]).build_ui_state(
                move |ui, v: &mut String| {
                    input(
                        ui,
                        &t,
                        InputOptions::new(ctl("name", "Name").size(size).width(200.0)),
                        v,
                    );
                },
                "HELLO".to_owned(),
            );
            h.run_steps(3);
            let field = stroked(&h, t.colors.border)[0];
            let cap = testing::ink_rect(&h, "HELLO").center().y;
            let miss = cap - field.center().y;
            if miss.abs() > 0.75 {
                off.push(format!(
                    "{size:?}: cap {cap} field {} ({miss:+})",
                    field.center().y
                ));
            }
            let mut number = testing::builder(t)
                .with_size([260.0, 80.0])
                .build_ui(move |ui| {
                    let _ = number_field(
                        ui,
                        &t,
                        NumberOptions::new(
                            ctl("count", "Count").size(size).width(200.0),
                            0..=99999,
                        ),
                        12345,
                    );
                });
            number.run_steps(3);
            let field = stroked(&number, t.colors.border)[0];
            let cap = testing::ink_rect(&number, "12345").center().y;
            let miss = cap - field.center().y;
            if miss.abs() > 0.75 {
                off.push(format!(
                    "number {size:?}: cap {cap} field {} ({miss:+})",
                    field.center().y
                ));
            }
        }
    }
    assert!(
        off.is_empty(),
        "cap centre is off the field centre: {off:?}"
    );
}

fn otp_harness(t: Tokens, value: &str) -> Harness<'static, String> {
    let mut h = testing::builder(t)
        .with_size([360.0, 100.0])
        .build_ui_state(
            move |ui, v: &mut String| {
                let _ = input_otp(
                    ui,
                    &t,
                    OtpOptions::new(ctl("code", "Code").width(240.0), 4.try_into().unwrap())
                        .alphabet(OtpAlphabet::AsciiDigits),
                    v,
                );
            },
            value.to_owned(),
        );
    h.run_steps(3);
    h
}

/// V22: the OTP caret sits in the middle of the active cell, selections stay inside the cells,
/// and the focus ring is the same distance from both ends of the group.
#[test]
fn v22_otp_caret_selection_and_ring_follow_the_cells() {
    for t in palettes() {
        let mut h = otp_harness(t, "12");
        let group = stroked(&h, t.colors.border)[0];
        let side = group.width() / 4.0;
        h.get_by_role(egui::Role::TextInput).focus();
        h.run_steps(4);
        let caret_x = clipped(&h)
            .into_iter()
            .find_map(|(s, _)| match s {
                egui::Shape::LineSegment { points, stroke }
                    if stroke.color == t.colors.foreground
                        && (stroke.width - t.sizes.stroke_heavy).abs() < 1e-3 =>
                {
                    Some(points[0].x)
                }
                _ => None,
            })
            .expect("a caret is painted");
        let centre = group.left() + 2.5 * side;
        assert!(
            (caret_x - centre).abs() <= 0.5,
            "caret {caret_x} vs the centre of cell 2 {centre}"
        );
        let rings = testing::ring_rects(&h);
        let (ring, _) = rings.first().expect("the ring is painted");
        let (left, right) = (group.left() - ring.left(), ring.right() - group.right());
        assert!(
            (left - right).abs() <= 0.5 && left > 0.0,
            "ring gaps {left} vs {right}"
        );
        // Select all: every filled cell is selected, and nothing leaks past a cell.
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.run_steps(3);
        let fills: Vec<Rect> = clipped(&h)
            .into_iter()
            .filter_map(|(s, _)| match s {
                egui::Shape::Rect(r) if r.fill == t.colors.primary_soft => Some(r.rect),
                _ => None,
            })
            .collect();
        assert_eq!(fills.len(), 2, "two selected cells: {fills:?}");
        for (i, fill) in fills.iter().enumerate() {
            let cell = Rect::from_min_size(
                egui::pos2(group.left() + i as f32 * side, group.top()),
                egui::vec2(side, group.height()),
            );
            assert!(
                cell.contains_rect(*fill),
                "selection {fill:?} outside cell {cell:?}"
            );
        }
    }
}

fn select_harness(t: Tokens, size: FieldSize, picked: Option<u8>) -> Harness<'static, Option<u8>> {
    let mut h = testing::builder(t)
        .with_size([260.0, 360.0])
        .build_ui_state(
            move |ui, v: &mut Option<u8>| {
                let choices: Vec<Choice<'static, u8>> = (0..16u8)
                    .map(|n| {
                        Choice::new(
                            n,
                            Box::leak(format!("Item {n:02}").into_boxed_str()) as &str,
                        )
                        .group(if n < 8 { "First" } else { "Second" })
                    })
                    .collect();
                native_select(
                    ui,
                    &t,
                    NativeSelectOptions::new(ctl("pick", "Pick").size(size).width(200.0)),
                    &choices,
                    v,
                );
            },
            picked,
        );
    h.run_steps(3);
    h
}

/// V23: the first row of a group scrolls its heading into view, and every row keeps one label
/// column whether or not it is picked.
#[test]
fn v23_native_select_heading_is_visible_and_labels_align() {
    for t in palettes() {
        let mut h = select_harness(t, FieldSize::Default, Some(15));
        h.get_by_role(egui::Role::ComboBox).click();
        h.run_steps(30);
        let picked = last_text_left(&h, "Item 15");
        let other = last_text_left(&h, "Item 14");
        assert!(
            (picked - other).abs() <= 0.5,
            "labels at {picked} and {other}"
        );
        for _ in 0..7 {
            h.key_press(egui::Key::ArrowUp);
            h.run_steps(30);
        }
        let heading = testing::ink_rect(&h, "Second");
        let clip = clipped(&h)
            .into_iter()
            .find_map(|(s, clip)| match s {
                egui::Shape::Text(text) if text.galley.text() == "Second" => Some(clip),
                _ => None,
            })
            .expect("the heading is painted");
        assert!(
            clip.contains_rect(heading),
            "heading ink {heading:?} is cut by its clip {clip:?}"
        );
    }
}

/// V24: in RTL the radio circle sits to the right of its label.
#[test]
fn v24_radio_circle_is_on_the_start_side_in_rtl() {
    for t in palettes() {
        let mut h = testing::builder(t)
            .with_size([300.0, 120.0])
            .build_ui_state(
                move |ui, v: &mut Option<u8>| {
                    radio_group(
                        ui,
                        &t,
                        ctl("units", "Units"),
                        tokito_ui::keyboard::Axis::Vertical,
                        &[Choice::new(0, "Metric"), Choice::new(1, "Imperial")],
                        v,
                    );
                },
                Some(0),
            );
        theme::set_direction(&h.ctx, theme::Direction::Rtl);
        h.run_steps(3);
        let label = testing::text_span(&h, "Metric");
        let circle = circles(&h)
            .into_iter()
            .find(|c| (c.radius - t.sizes.icon_button / 2.0).abs() < 1.0)
            .expect("a radio circle");
        assert!(
            circle.center.x > label.1,
            "circle at {} should be right of the label ending {}",
            circle.center.x,
            label.1
        );
    }
}

fn field_harness(
    t: Tokens,
    width: f32,
    layout: FieldLayout,
    multiline: bool,
    invalid: bool,
    spacing: Option<f32>,
) -> Harness<'static, String> {
    let mut h = testing::builder(t)
        .with_size([width, 260.0])
        .build_ui_state(
            move |ui, v: &mut String| {
                if let Some(y) = spacing {
                    ui.spacing_mut().item_spacing.y = y;
                }
                let c = ctl("project", "Label").validation(if invalid {
                    Validation::Invalid("Name is taken.")
                } else {
                    Validation::Unchecked
                });
                field(ui, &t, FieldOptions::new(c).layout(layout), |ui, c| {
                    if multiline {
                        textarea(ui, &t, TextareaOptions::new(c), v);
                    } else {
                        input(ui, &t, InputOptions::new(c), v);
                    }
                });
            },
            "Hello".to_owned(),
        );
    h.run_steps(4);
    h
}

/// V25: a label beside a control is centred on the control's first line.
#[test]
fn v25_horizontal_label_is_centred_on_the_first_line() {
    for t in palettes() {
        let h = field_harness(t, 420.0, FieldLayout::Horizontal, false, false, None);
        let label = testing::ink_rect(&h, "L").center().y;
        let editor = field_centre(&h, egui::Role::TextInput);
        assert!(
            (label - editor).abs() <= 0.75,
            "label {label} vs input {editor}"
        );
        let h = field_harness(t, 420.0, FieldLayout::Horizontal, true, false, None);
        let label = testing::ink_rect(&h, "L").center().y;
        let first = testing::ink_rect(&h, "H").center().y;
        assert!(
            (label - first).abs() <= 0.75,
            "label {label} vs first line {first}"
        );
    }
}

/// V26: the error sits one `s1` under the input whatever spacing the parent uses.
#[test]
fn v26_field_spacing_does_not_leak_from_the_parent() {
    for t in palettes() {
        let h = field_harness(
            t,
            320.0,
            FieldLayout::Vertical,
            false,
            true,
            Some(t.spacing.s3),
        );
        let input_bottom = h.get_by_role(egui::Role::TextInput).rect().bottom();
        let error = galley_rect(&h, "Name is taken.").top();
        assert!(
            (error - input_bottom - t.spacing.s1).abs() <= 0.5,
            "gap {} vs {}",
            error - input_bottom,
            t.spacing.s1
        );
    }
}

/// V27: a responsive field stacks when the control column would be narrower than `column_narrow`.
#[test]
fn v27_responsive_field_stacks_at_narrow_widths() {
    for t in palettes() {
        let h = field_harness(t, 190.0, FieldLayout::Responsive, false, false, None);
        let label = galley_rect(&h, "Label");
        let input_top = h.get_by_role(egui::Role::TextInput).rect().top();
        assert!(
            label.bottom() <= input_top,
            "label {label:?} vs input top {input_top}"
        );
    }
}

/// V28 and V29: a group is as tall as an input, and its addon ring stays inside the border.
#[test]
fn v28_v29_input_group_matches_an_input_and_rings_stay_inside() {
    for t in palettes() {
        for size in [FieldSize::Small, FieldSize::Default, FieldSize::Large] {
            let plain = testing::builder(t).with_size([320.0, 80.0]).build_ui_state(
                move |ui, v: &mut String| {
                    input(
                        ui,
                        &t,
                        InputOptions::new(ctl("plain", "Plain").size(size).width(240.0)),
                        v,
                    );
                },
                String::new(),
            );
            let mut plain = plain;
            plain.run_steps(3);
            let mut group = testing::builder(t).with_size([320.0, 80.0]).build_ui_state(
                move |ui, v: &mut String| {
                    let _ = input_group(
                        ui,
                        &t,
                        InputGroup::new(ctl("grouped", "Grouped").size(size).width(240.0)).button(
                            AddonAlign::InlineEnd,
                            AddonButton::new(Id::unique("copy"), "Copy"),
                        ),
                        |ui, c| input(ui, &t, InputOptions::new(c), v),
                    );
                },
                String::new(),
            );
            group.run_steps(3);
            let want = stroked(&plain, t.colors.border)[0];
            let got = stroked(&group, t.colors.border)[0];
            assert!(
                (want.height() - got.height()).abs() <= 0.5,
                "{size:?}: group {} vs input {}",
                got.height(),
                want.height()
            );
            group.get_by_label("Copy").focus();
            group.run_steps(3);
            let rings = testing::ring_rects(&group);
            assert!(!rings.is_empty(), "the addon ring is painted");
            let allowed = got.shrink(t.sizes.stroke);
            for (ring, _) in rings {
                assert!(
                    allowed.contains_rect(ring),
                    "ring {ring:?} outside {allowed:?}"
                );
            }
        }
    }
}

/// V30: a slider thumb is ringed with a circle centred on it.
#[test]
fn v30_slider_thumb_ring_is_a_circle_on_the_thumb() {
    for t in palettes() {
        let mut h = testing::builder(t).with_size([320.0, 80.0]).build_ui_state(
            move |ui, v: &mut f64| {
                let _ = slider_field(
                    ui,
                    &t,
                    SliderOptions::new(ctl("level", "Level").width(240.0), 0.0..=100.0),
                    v,
                );
            },
            40.0,
        );
        h.run_steps(3);
        let thumb = h.get_by_role(egui::Role::Slider).rect().center();
        h.get_by_role(egui::Role::Slider).focus();
        h.run_steps(3);
        let ring = circles(&h)
            .into_iter()
            .find(|c| c.stroke.color == t.colors.ring)
            .expect("a circular ring is painted");
        assert!(
            (ring.center - thumb).length() <= 0.75,
            "ring at {:?} vs thumb {thumb:?}",
            ring.center
        );
    }
}

/// V31: the focus ring of a segment stays inside the container border.
#[test]
fn v31_segmented_ring_is_inside_the_border() {
    for t in palettes() {
        let mut h = testing::builder(t).with_size([360.0, 80.0]).build_ui_state(
            move |ui, v: &mut usize| {
                segmented(ui, &t, "Mode", &["One", "Two", "Three"], v, 300.0);
            },
            0,
        );
        h.run_steps(3);
        let container = stroked(&h, t.colors.border)[0];
        h.get_by_label("One").focus();
        h.run_steps(3);
        let rings = testing::ring_rects(&h);
        let (ring, _) = rings.first().expect("the segment ring is painted");
        assert!(
            container.shrink(t.sizes.stroke).contains_rect(*ring),
            "ring {ring:?} touches the container border {container:?}"
        );
    }
}

/// V32: the switch track and its label share one centre line.
#[test]
fn v32_switch_track_is_centred_on_its_label() {
    for t in palettes() {
        let mut h = testing::builder(t).with_size([240.0, 80.0]).build_ui_state(
            move |ui, v: &mut bool| {
                toggle(ui, &t, v, "Notifications");
            },
            false,
        );
        h.run_steps(3);
        let track_size = egui::vec2(
            t.sizes.control_lg - t.spacing.half,
            t.spacing.s5 - t.spacing.half,
        );
        let track = clipped(&h)
            .into_iter()
            .find_map(|(s, _)| match s {
                egui::Shape::Rect(r) if (r.rect.size() - track_size).abs().max_elem() < 0.5 => {
                    Some(r.rect)
                }
                _ => None,
            })
            .expect("the track is painted");
        let label = galley_rect(&h, "Notifications");
        assert!(
            (track.center().y - label.center().y).abs() <= 0.5,
            "track {} vs label {}",
            track.center().y,
            label.center().y
        );
    }
}

/// V33: the checkbox sits on the title line, not between the title and the description.
#[test]
fn v33_checkbox_is_centred_on_the_title() {
    for t in palettes() {
        let mut h = testing::builder(t)
            .with_size([320.0, 100.0])
            .build_ui_state(
                move |ui, v: &mut bool| {
                    checkbox(ui, &t, v, "Notify me", Some("A weekly digest of changes."));
                },
                false,
            );
        h.run_steps(3);
        let boxes = stroked(&h, t.colors.border);
        let b = boxes
            .iter()
            .find(|r| (r.width() - t.sizes.icon_button).abs() < 0.5)
            .expect("the box is painted");
        let cap = testing::ink_rect(&h, "N").center().y;
        assert!(
            (b.center().y - cap).abs() <= 0.75,
            "box {} vs title {cap}",
            b.center().y
        );
    }
}

/// V35: the fade at the end of a scrolling multi-line field blends into the field's own fill.
#[test]
fn v35_scroll_fade_uses_the_field_fill() {
    for t in palettes() {
        let mut value = (0..40)
            .map(|n| format!("Line {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut h = testing::builder(t)
            .with_size([360.0, 160.0])
            .build_ui(move |ui| {
                text_input_with_rows(ui, &t, "notes", &mut value, "Notes", 300.0, 4);
            });
        h.run_steps(3);
        let fill = t.colors.popover;
        let mut faded = 0;
        for (shape, _) in clipped(&h) {
            if let egui::Shape::Mesh(mesh) = shape {
                for v in &mesh.vertices {
                    let [r, g, b, a] = v.color.to_srgba_unmultiplied();
                    if a == 0 {
                        continue;
                    }
                    faded += 1;
                    let close = |x: u8, y: u8| x.abs_diff(y) <= 1;
                    assert!(
                        close(r, fill.r()) && close(g, fill.g()) && close(b, fill.b()),
                        "fade vertex {:?} is not the field fill {fill:?}",
                        v.color
                    );
                }
            }
        }
        assert!(
            faded > 0,
            "a fade is painted at the end of the overflowing text"
        );
    }
}

/// V36: `search_field` and `input(Search)` place the magnifier the same distance from the border.
#[test]
fn v36_search_field_matches_the_search_input() {
    for t in palettes() {
        let glyph = tokito_ui::icons::ph::MAGNIFYING_GLASS;
        let mut quick = testing::builder(t)
            .with_size([300.0, 80.0])
            .build_ui(move |ui| {
                let mut q = String::new();
                let _ = search_field(ui, &t, "q", &mut q, "Search parts", 240.0);
            });
        quick.run_steps(3);
        let mut full = testing::builder(t)
            .with_size([300.0, 80.0])
            .build_ui(move |ui| {
                let mut q = String::new();
                let _ = input(
                    ui,
                    &t,
                    InputOptions::new(ctl("q", "Search parts").width(240.0))
                        .kind(InputKind::Search),
                    &mut q,
                );
            });
        full.run_steps(3);
        let inset = |h: &Harness<'_, ()>| {
            let field = stroked(h, t.colors.border)[0];
            let ink = testing::ink_rect(h, glyph);
            (ink.left() - field.left(), ink.height(), field.height())
        };
        let (a, b) = (inset(&quick), inset(&full));
        assert!((a.0 - b.0).abs() <= 0.5, "glyph inset {} vs {}", a.0, b.0);
        assert!((a.1 - b.1).abs() <= 0.5, "glyph size {} vs {}", a.1, b.1);
        assert!((a.2 - b.2).abs() <= 0.5, "field height {} vs {}", a.2, b.2);
    }
}

/// V37: at Small a select and a number field are the same height.
#[test]
fn v37_small_select_and_number_field_have_one_height() {
    for t in palettes() {
        let mut h = testing::builder(t)
            .with_size([320.0, 120.0])
            .build_ui_state(
                move |ui, v: &mut Option<u8>| {
                    ui.horizontal(|ui| {
                        native_select(
                            ui,
                            &t,
                            NativeSelectOptions::new(
                                ctl("pick", "Pick").size(FieldSize::Small).width(120.0),
                            ),
                            &[Choice::new(0, "Alpha")],
                            v,
                        );
                        let _ = number_field(
                            ui,
                            &t,
                            NumberOptions::new(
                                ctl("count", "Count").size(FieldSize::Small).width(80.0),
                                0..=99,
                            ),
                            7,
                        );
                    });
                },
                Some(0),
            );
        h.run_steps(3);
        let select = h.get_by_role(egui::Role::ComboBox).rect().height();
        // The number field is drawn after the select, and its frame is the last border painted.
        let number = stroked(&h, t.colors.border)
            .last()
            .expect("the number field's border is painted")
            .height();
        assert!(
            (select - number).abs() <= 0.5,
            "select {select} vs number {number}"
        );
    }
}
