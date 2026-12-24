use egui::{Id, Key, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, keyboard::Axis, testing, theme};

fn control<'a>(key: &str, label: &'a str) -> Control<'a> {
    Control::new(Id::unique(key), label)
}
fn options() -> [Choice<'static, u8>; 4] {
    [
        Choice::new(0, "Alpha").group("Basic"),
        Choice::new(1, "Archived").group("Basic").enabled(false),
        Choice::new(2, "Beta").group("Current"),
        Choice::new(3, "Gamma").group("Current"),
    ]
}
#[test]
fn editor_variants_and_field_states() {
    testing::steps(|case| {
        for status in ["rest", "required", "invalid", "disabled", "read-only"] {
            case.render(&format!("forms/editors-{status}"), [820.0, 890.0], |ui, t| {
                for (column, size) in [FieldSize::Small, FieldSize::Default, FieldSize::Large].into_iter().enumerate() {
                    ui.push_id(column, |ui| {
                        let id = ui.scope_id();
                        let ctl = |key: &str, label: &'static str| {
                            Control::new(id.with(key), label)
                                .size(size).width(170.0).required(status == "required")
                                .enabled(status != "disabled").read_only(status == "read-only")
                                .validation(if status == "invalid" { Validation::Invalid("Check this value.") } else { Validation::Valid })
                        };
                        ui.horizontal(|ui| {
                            for (key, kind) in [("Text", InputKind::Text), ("Search", InputKind::Search), ("Secret", InputKind::Secret)] {
                                ui.vertical(|ui| {
                                    ui.set_width(190.0);
                                    field(ui, t, FieldOptions::new(ctl(key,key)), |ui, c| {
                                        input(ui, t, InputOptions::new(c).kind(kind).hint("Enter value"), &mut "Example".into())
                                    })
                                });
                            }
                        });
                        ui.horizontal(|ui| {
                            for (key, pre, post) in [("Plain", "", ""), ("Leading","$",""), ("Trailing","","kg"), ("Both","$","USD")] {
                                input(ui,t,InputOptions::new(ctl(key,key)).prefix(pre).suffix(post).hint("Amount"), &mut String::new());
                            }
                        });
                        ui.horizontal(|ui| {
                            for (key, height) in [("fixed", TextareaHeight::Fixed(2.try_into().unwrap())), ("auto", TextareaHeight::Auto { min: 1.try_into().unwrap(), max: 3.try_into().unwrap() })] {
                                textarea(ui, t, TextareaOptions::new(ctl(key, "Notes")).height(height), &mut "A line that wraps across the narrow field.\nAnother line.".to_owned());
                            }
                        });
                        ui.horizontal(|ui| {
                            for (key, alphabet, separators, sample) in [("Digits", OtpAlphabet::AsciiDigits, &[][..], "12"), ("Code", OtpAlphabet::AsciiAlphanumeric, &[2][..], "A3")] {
                                let opts = OtpOptions::new(ctl(key,key), 4.try_into().unwrap()).alphabet(alphabet).separators_after(separators);
                                let _ = input_otp(ui, t, opts, &mut sample.to_owned());
                            }
                        });
                    });
                }
            });
        }
    });
}
#[test]
fn field_relationships_on_submission_and_recovery() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([440.0, 220.0])
            .build_ui_state(
                move |ui, st: &mut (String, bool)| {
                    form(
                        ui,
                        &t,
                        FormOptions::new(Id::unique("form"), "Shipping").busy(st.1),
                        |ui| {
                            field_set(ui, &t, Id::unique("set"), "Address", |ui| {
                                let c = control("postal", "Postal code")
                                    .description("Use your billing address.")
                                    .required(true)
                                    .validation(if st.1 && st.0.is_empty() {
                                        Validation::Invalid("Enter a postal code.")
                                    } else {
                                        Validation::Valid
                                    });
                                field(
                                    ui,
                                    &t,
                                    FieldOptions::new(c).layout(FieldLayout::Responsive),
                                    |ui, c| input(ui, &t, InputOptions::new(c), &mut st.0),
                                );
                            });
                            if ui.button("Validate").clicked() {
                                st.1 = true;
                            }
                        },
                    );
                },
                (String::new(), false),
            );
        h.run_steps(3);
        case.snapshot(&mut h, "forms/form-ready");
        h.get_by_label("Validate").click();
        h.run_steps(3);
        {
            let e = h.get_by_role(Role::TextInput).accesskit_node();
            assert!(e.data().is_required());
            assert!(e.data().invalid().is_some());
            assert_eq!(
                e.data().labelled_by(),
                &[control("postal", "Postal code")
                    .id
                    .with("label")
                    .accesskit_id()]
            );
            let has_text_target = |text: &str, id| {
                h.query_all_by_value(text)
                    .any(|node| node.accesskit_node().locate().0 == id)
            };
            assert!(has_text_target(
                "Use your billing address.",
                e.data().described_by()[0]
            ));
            assert!(has_text_target(
                "Enter a postal code.",
                e.data().error_message().unwrap()
            ));
        }
        assert!(h.get_by_role(Role::Form).accesskit_node().data().is_busy());
        case.snapshot(&mut h, "forms/form-invalid");
        h.get_by_role(Role::TextInput).focus();
        h.run_steps(2);
        case.snapshot(&mut h, "forms/form-invalid-focus");
        h.event(egui::Event::Text("AB12".into()));
        h.run_steps(3);
        assert_eq!(h.state().0, "AB12");
        assert!(h
            .get_by_role(Role::TextInput)
            .accesskit_node()
            .data()
            .error_message()
            .is_none());
        case.snapshot(&mut h, "forms/form-corrected");
    });
}
#[test]
fn addon_positions_and_actions() {
    testing::steps(|case| {
        for (name, dir) in [
            ("ltr", theme::Direction::Ltr),
            ("rtl", theme::Direction::Rtl),
        ] {
            case.render(&format!("forms/addons-{name}"), [550.0, 1340.0], |ui, t| {
                if theme::direction(ui.ctx()) != dir {
                    theme::set_direction(ui.ctx(), dir);
                }
                for (i, side) in [
                    AddonAlign::InlineStart,
                    AddonAlign::InlineEnd,
                    AddonAlign::BlockStart,
                    AddonAlign::BlockEnd,
                ]
                .into_iter()
                .enumerate()
                {
                    for (j, size) in [
                        AddonButtonSize::Xs,
                        AddonButtonSize::Sm,
                        AddonButtonSize::IconXs,
                        AddonButtonSize::IconSm,
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let c = Control::new(ui.scope_id().with((i, j)), "Amount").width(360.0);
                        let group = InputGroup::new(c)
                            .text(side, "USD")
                            .icon(side, tokito_ui::icons::ph::MAGNIFYING_GLASS)
                            .button(
                                side,
                                AddonButton::new(c.id.with("action"), "Lookup")
                                    .size(size)
                                    .icon(tokito_ui::icons::ph::MAGNIFYING_GLASS),
                            );
                        let _group = input_group(ui, t, group, |ui, c| {
                            input(ui, t, InputOptions::new(c), &mut "23".into())
                        });
                    }
                }
            });
        }
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([340.0, 130.0])
            .build_ui_state(
                move |ui, s: &mut String| {
                    let c = control("filter", "Filter");
                    let clear = c.id.with("clear");
                    let group = input_group(
                        ui,
                        &t,
                        InputGroup::new(c)
                            .button(AddonAlign::InlineEnd, AddonButton::new(clear, "Clear")),
                        |ui, c| input(ui, &t, InputOptions::new(c), s),
                    );
                    if group.clicked == Some(clear) {
                        s.clear();
                    }
                },
                "Widget".to_owned(),
            );
        h.run_steps(3);
        h.get_by_label("Clear").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "forms/addon-focus");
        h.key_press(Key::Space);
        h.run_steps(2);
        assert!(h.state().is_empty());
        case.snapshot(&mut h, "forms/addon-activated");
    });
}
#[test]
fn otp_paste_and_replace_use_one_editor() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([320.0, 90.0]).build_ui_state(
            move |ui, st: &mut (String, bool, bool, bool)| {
                let r = input_otp(
                    ui,
                    &t,
                    OtpOptions::new(control("otp", "Verification code"), 6.try_into().unwrap())
                        .separators_after(&[3]),
                    &mut st.0,
                );
                st.1 |= r.non_ascii_digits;
                st.2 = r.complete;
                st.3 |= r.submitted;
            },
            (String::new(), false, false, false),
        );
        h.run_steps(3);
        case.snapshot(&mut h, "forms/otp-empty");
        h.get_by_role(Role::TextInput).focus();
        h.run_steps(2);
        case.snapshot(&mut h, "forms/otp-caret");
        h.event(egui::Event::Paste("12-٣3 4567".into()));
        h.run_steps(2);
        assert_eq!(h.state().0, "123456");
        assert!(h.state().1 && h.state().2);
        case.snapshot(&mut h, "forms/otp-paste-complete");
        for _ in 0..3 {
            h.key_press(Key::ArrowLeft);
            h.run_steps(2);
        }
        h.key_press(Key::Backspace);
        h.run_steps(2);
        assert_eq!(h.state().0, "12456");
        case.snapshot(&mut h, "forms/otp-backspace-divider");
        h.event(egui::Event::Paste("8-9".into()));
        h.run_steps(2);
        assert_eq!(h.state().0, "128456");
        assert_eq!(
            h.get_by_role(Role::TextInput).value().as_deref(),
            Some("128456")
        );
        case.snapshot(&mut h, "forms/otp-paste-at-divider");
        h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
        h.run_steps(2);
        case.snapshot(&mut h, "forms/otp-selection");
        h.event(egui::Event::Text("71".into()));
        h.run_steps(2);
        assert_eq!(h.state().0, "71");
        assert!(!h.state().2);
        case.snapshot(&mut h, "forms/otp-partial");
        h.key_press(Key::Enter);
        h.run_steps(2);
        assert!(h.state().3);
        case.snapshot(&mut h, "forms/otp-enter");
    });
}
#[test]
fn select_and_radio_skip_unavailable_choices() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 330.0])
            .build_ui_state(
                move |ui, st: &mut [Option<u8>; 2]| {
                    radio_group(
                        ui,
                        &t,
                        control("units", "Units"),
                        Axis::Horizontal,
                        &options(),
                        &mut st[0],
                    );
                    native_select(
                        ui,
                        &t,
                        NativeSelectOptions::new(control("select", "Format"))
                            .placeholder("Choose format"),
                        &options(),
                        &mut st[1],
                    );
                    ui.button("After").on_hover_text("Next field");
                },
                [Some(0), Some(0)],
            );
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(2);
        case.snapshot(&mut h, "forms/select-focus");
        h.key_press(Key::ArrowDown);
        h.run_steps(2);
        assert_eq!(h.state()[1], Some(2));
        assert_eq!(
            h.get_by_role(Role::ComboBox)
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(false)
        );
        case.snapshot(&mut h, "forms/select-closed-arrow");
        h.event(egui::Event::Text("g".into()));
        h.run_steps(2);
        assert_eq!(h.state()[1], Some(3));
        case.snapshot(&mut h, "forms/select-closed-type");
        h.key_press_modifiers(egui::Modifiers::ALT, Key::ArrowDown);
        h.run_steps(3);
        h.get_by_role(Role::ListBox);
        case.snapshot(&mut h, "forms/select-open");
        h.key_press(Key::Home);
        h.run_steps(2);
        assert_eq!(h.state()[1], Some(3));
        case.snapshot(&mut h, "forms/select-active-first");
        h.key_press(Key::Escape);
        h.run_steps(2);
        assert_eq!(h.state()[1], Some(3));
        case.snapshot(&mut h, "forms/select-cancelled");
        h.get_by_label("Alpha").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "forms/radio-focus");
        h.key_press(Key::ArrowRight);
        h.run_steps(3);
        assert_eq!(h.state()[0], Some(2));
        case.snapshot(&mut h, "forms/radio-next");
    });
}
#[test]
fn check_switch_and_numeric_keys() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([350.0, 230.0])
            .build_ui_state(
                move |ui, st: &mut (CheckState, bool, u64)| {
                    check_field(ui, &t, control("all", "All layers"), &mut st.0);
                    switch_field(
                        ui,
                        &t,
                        control("snap", "Snap"),
                        SwitchLabel::Visible,
                        &mut st.1,
                    );
                    if let Some(n) = number_field(
                        ui,
                        &t,
                        NumberOptions::new(control("qty", "Boards"), 1..=u64::MAX),
                        st.2,
                    )
                    .committed
                    {
                        st.2 = n;
                    }
                },
                (CheckState::Mixed, false, 5),
            );
        h.run_steps(3);
        assert_eq!(
            h.get_by_role(Role::CheckBox)
                .accesskit_node()
                .data()
                .toggled(),
            Some(egui::accesskit::Toggled::Mixed)
        );
        case.snapshot(&mut h, "forms/checkbox-mixed");
        h.get_by_label("All layers").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "forms/checkbox-focus");
        h.key_press(Key::Enter);
        h.run_steps(2);
        assert_eq!(h.state().0, CheckState::Mixed);
        case.snapshot_same(
            &mut h,
            "forms/checkbox-enter",
            "Enter does not toggle a checkbox: the state stays mixed, asserted above, and the focused look stays",
        );
        h.key_press(Key::Space);
        h.run_steps(3);
        assert_eq!(h.state().0, CheckState::On);
        case.snapshot(&mut h, "forms/checkbox-on");
        h.get_by_label("Snap").hover();
        h.run_steps(3);
        case.snapshot(&mut h, "forms/switch-hover");
        h.get_by_label("Snap").click();
        h.run_steps(3);
        assert!(h.state().1);
        case.snapshot(&mut h, "forms/switch-on");
        h.get_by_role(Role::SpinButton).increment_accesskit();
        h.run_steps(2);
        assert_eq!(h.state().2, 6);
        case.snapshot(&mut h, "forms/spin-increment");
        h.get_by_role(Role::SpinButton).focus();
        h.run_steps(2);
        h.key_press(Key::End);
        h.run_steps(2);
        assert_eq!(h.state().2, u64::MAX);
        case.snapshot(&mut h, "forms/spin-max");
    });
}
#[test]
fn range_thumbs_keep_their_identity_and_bounds() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([330.0, 220.0])
            .build_ui_state(
                move |ui, st: &mut (f64, f64, f64)| {
                    let _range = range_slider(
                        ui,
                        &t,
                        SliderOptions::new(control("range", "Range").width(230.0), 0.0..=10.0)
                            .step(1.0),
                        "Minimum",
                        "Maximum",
                        &mut st.0,
                        &mut st.1,
                    );
                    slider_field(
                        ui,
                        &t,
                        SliderOptions::new(control("gain", "Gain").width(135.0), 0.0..=10.0)
                            .axis(Axis::Vertical)
                            .step(2.0),
                        &mut st.2,
                    );
                },
                (2.0, 7.0, 4.0),
            );
        h.run_steps(3);
        case.snapshot(&mut h, "forms/sliders-rest");
        h.get_by_label("Minimum").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "forms/range-lower-focus");
        h.key_press(Key::End);
        h.run_steps(2);
        assert_eq!(h.state().0, 7.0);
        let marker_offset = |h: &egui_kittest::Harness<'_, (f64, f64, f64)>| {
            let mut markers = Vec::new();
            testing::visit_shapes(h.output(), |shape| {
                if let egui::Shape::Circle(circle) = shape {
                    if circle.fill == t.colors.background {
                        markers.push(circle.center);
                    }
                }
            });
            assert_eq!(markers.len(), 1);
            markers[0].x - h.get_by_label("Minimum").rect().center().x
        };
        assert!(marker_offset(&h) < 0.0);
        case.snapshot(&mut h, "forms/range-touching");
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(h.get_by_label("Maximum").is_focused());
        assert!(marker_offset(&h) > 0.0);
        case.snapshot(&mut h, "forms/range-upper-focus");
        h.key_press(Key::ArrowLeft);
        h.run_steps(2);
        assert_eq!(h.state().1, 7.0);
        case.snapshot_same(
            &mut h,
            "forms/range-constrained",
            "the upper thumb cannot pass the lower one, so the value and the picture stay as they were",
        );
        h.get_by_label("Maximum").set_value_accesskit(10.0);
        h.run_steps(2);
        assert_eq!(h.state().1, 10.0);
        case.snapshot(&mut h, "forms/range-at-max");
        h.get_by_label("Gain").increment_accesskit();
        h.run_steps(2);
        assert_eq!(h.state().2, 6.0);
        case.snapshot(&mut h, "forms/vertical-increment");
    });
}

#[test]
fn selection_and_slider_state_matrices() {
    testing::steps(|case| {
        for state in ["rest", "invalid", "disabled", "read-only"] {
            for size in [FieldSize::Small, FieldSize::Default, FieldSize::Large] {
                let name = format!("forms/choices-{size:?}-{state}");
                case.render(&name, [720.0, 770.0], |ui, t| {
                    let id = ui.scope_id();
                    let ctl = |key: &str, name: &'static str| {
                        Control::new(id.with(key), name)
                            .width(165.0)
                            .enabled(state != "disabled")
                            .read_only(state == "read-only")
                            .size(size)
                            .validation(if state == "invalid" {
                                Validation::Invalid("Please check this choice")
                            } else {
                                Validation::Unchecked
                            })
                    };
                    ui.horizontal(|ui| {
                        for (name, mut value) in [
                            ("Off", CheckState::Off),
                            ("On", CheckState::On),
                            ("Mixed", CheckState::Mixed),
                        ] {
                            check_field(ui, t, ctl(name, name), &mut value);
                        }
                    });
                    ui.horizontal(|ui| {
                        for (i, (label, value)) in [
                            (SwitchLabel::Visible, false),
                            (SwitchLabel::Visible, true),
                            (SwitchLabel::External, false),
                            (SwitchLabel::External, true),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let mut value = value;
                            switch_field(
                                ui,
                                t,
                                ctl(&format!("switch-{i}"), "Updates"),
                                label,
                                &mut value,
                            );
                        }
                    });
                    for (key, axis) in [("row", Axis::Horizontal), ("column", Axis::Vertical)] {
                        radio_group(ui, t, ctl(key, "Units"), axis, &options(), &mut Some(2));
                    }
                    ui.horizontal(|ui| {
                        for (key, selected) in [("empty", None), ("chosen", Some(2))] {
                            let mut selected = selected;
                            native_select(
                                ui,
                                t,
                                NativeSelectOptions::new(ctl(key, "File format"))
                                    .placeholder("Choose an option"),
                                &options(),
                                &mut selected,
                            );
                        }
                    });
                    ui.horizontal(|ui| {
                        for (key, style) in [
                            ("inline", NumberInputStyle::Inline),
                            ("field", NumberInputStyle::Field),
                        ] {
                            let _n = number_field(
                                ui,
                                t,
                                NumberOptions::new(ctl(key, "Quantity"), 0..=100).style(style),
                                42,
                            );
                        }
                    });
                    for (i, axis) in [Axis::Horizontal, Axis::Vertical].into_iter().enumerate() {
                        ui.horizontal(|ui| {
                            for stepped in [false, true] {
                                let slider = |tag| {
                                    let mut opts = SliderOptions::new(
                                        ctl(&format!("{tag}-{i}-{stepped}"), "Range").width(128.0),
                                        0.0..=10.0,
                                    )
                                    .axis(axis);
                                    if stepped {
                                        opts = opts.step(1.0);
                                    }
                                    opts
                                };
                                slider_field(ui, t, slider("single"), &mut 3.0);
                                let _r = range_slider(
                                    ui,
                                    t,
                                    slider("dual"),
                                    "Low",
                                    "High",
                                    &mut 3.0,
                                    &mut 8.0,
                                );
                            }
                        });
                    }
                    let stops = [2, 4, 8].map(|value| TierStop {
                        value,
                        label: value.to_string(),
                        detail: format!("{value} units"),
                    });
                    let _tier =
                        tier_field(ui, t, ctl("tier", "Boards"), &stops, 3, "Custom", Some(1));
                });
            }
        }
    });
}
#[test]
fn native_select_opens_commits_and_handles_no_choices() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([320.0, 260.0])
            .build_ui_state(
                move |ui, selected: &mut Option<u8>| {
                    native_select(
                        ui,
                        &t,
                        NativeSelectOptions::new(control("format", "Format")).placeholder("Choose"),
                        &options(),
                        selected,
                    );
                },
                None,
            );
        h.run_steps(3);
        case.snapshot(&mut h, "forms/select-placeholder");
        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(2);
        h.key_press(Key::Space);
        h.run_steps(3);
        case.snapshot(&mut h, "forms/select-space");
        h.key_press(Key::End);
        h.run_steps(2);
        assert!(h.state().is_none());
        case.snapshot(&mut h, "forms/select-end");
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(*h.state(), Some(3));
        case.snapshot(&mut h, "forms/select-committed");
        case.render("forms/select-no-choices", [320.0, 120.0], |ui, t| {
            native_select(
                ui,
                t,
                NativeSelectOptions::new(control("none", "No options")).placeholder("No options"),
                &[] as &[Choice<u8>],
                &mut None,
            );
            native_select(
                ui,
                t,
                NativeSelectOptions::new(control("disabled-choices", "Unavailable"))
                    .placeholder("Unavailable"),
                &[Choice::new(1, "One").enabled(false)],
                &mut None,
            );
        });
    });
}
#[test]
fn textarea_grows_shrinks_and_readonly_accepts_no_edits() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([370.0, 320.0])
            .build_ui_state(
                move |ui, st: &mut (String, String)| {
                    textarea(
                        ui,
                        &t,
                        TextareaOptions::new(control("notes", "Notes").width(180.0)).height(
                            TextareaHeight::Auto {
                                min: 1.try_into().unwrap(),
                                max: 3.try_into().unwrap(),
                            },
                        ),
                        &mut st.0,
                    );
                    input(
                        ui,
                        &t,
                        InputOptions::new(control("readonly", "Reference").read_only(true)),
                        &mut st.1,
                    );
                },
                (String::new(), "ABC".to_owned()),
            );
        h.run_steps(3);
        let start = h.get_by_label("Reference").rect().top();
        case.snapshot(&mut h, "forms/textarea-min");
        h.get_by_role(Role::MultilineTextInput).focus();
        h.run_steps(2);
        h.event(egui::Event::Paste(
            "first\nsecond\nthird\nfourth\nfifth".into(),
        ));
        h.run_steps(3);
        assert!(h.get_by_label("Reference").rect().top() > start);
        case.snapshot(&mut h, "forms/textarea-overflow");
        h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
        h.run_steps(2);
        h.key_press(Key::Backspace);
        h.run_steps(3);
        assert!(h.state().0.is_empty());
        assert_eq!(h.get_by_label("Reference").rect().top(), start);
        case.snapshot(&mut h, "forms/textarea-shrunk");
        h.get_by_label("Reference").focus();
        h.run_steps(2);
        h.event(egui::Event::Text("X".into()));
        h.run_steps(2);
        assert_eq!(h.state().1, "ABC");
        case.snapshot(&mut h, "forms/readonly-focus");
    });
}

#[test]
fn range_pointer_drag_mirrors_in_rtl() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([300.0, 90.0]).build_ui_state(
            move |ui, st: &mut (f64, f64)| {
                let _r = range_slider(
                    ui,
                    &t,
                    SliderOptions::new(control("range-drag", "Levels").width(230.0), 0.0..=10.0)
                        .step(1.0),
                    "Lower",
                    "Upper",
                    &mut st.0,
                    &mut st.1,
                );
            },
            (2.0, 8.0),
        );
        h.run_steps(2);
        theme::set_direction(&h.ctx, theme::Direction::Rtl);
        h.run_steps(2);
        let low = h.get_by_label("Lower").rect().center();
        let high = h.get_by_label("Upper").rect().center();
        assert!(low.x > high.x);
        case.snapshot(&mut h, "forms/range-rtl");
        h.hover_at(low);
        h.run_steps(1);
        case.snapshot(&mut h, "forms/range-hover");
        h.event(egui::Event::PointerButton {
            pos: low,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
        case.snapshot(&mut h, "forms/range-pressed");
        let middle = low.lerp(high, 0.5);
        h.hover_at(middle);
        h.run_steps(2);
        assert!(h.state().0 > 2.0 && h.state().0 < 8.0);
        assert_eq!(h.state().1, 8.0);
        case.snapshot(&mut h, "forms/range-drag");
        h.event(egui::Event::PointerButton {
            pos: middle,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
        case.snapshot(&mut h, "forms/range-release");
    });
}
#[test]
fn addon_textarea_and_field_orientations() {
    testing::steps(|case| {
        let t = case.tokens;
        for (name, width) in [("narrow", 190.0), ("wide", 580.0)] {
            for (mode, layout) in [
                ("stack", FieldLayout::Vertical),
                ("side", FieldLayout::Horizontal),
                ("responsive", FieldLayout::Responsive),
            ] {
                let draw = |ui: &mut egui::Ui, t: &tokito_ui::Tokens| {
                    field_group(ui, t, ui.scope_id().with("group"), "Deployment", |ui| {
                        let c = control("query", "Query")
                            .description("Use at least two characters.")
                            .required(true);
                        field(ui, t, FieldOptions::new(c).layout(layout), |ui, c| {
                            let _r = input_group(
                                ui,
                                t,
                                InputGroup::new(c)
                                    .text(AddonAlign::BlockStart, "Search notes")
                                    .button(
                                        AddonAlign::BlockEnd,
                                        AddonButton::new(c.id.with("copy"), "Copy"),
                                    ),
                                |ui, c| {
                                    textarea(
                                        ui,
                                        t,
                                        TextareaOptions::new(c),
                                        &mut "board\nlayout".into(),
                                    )
                                },
                            );
                        });
                        field_separator(ui, t, ui.scope_id().with("sep"), Some("Settings"));
                    });
                };
                let file = format!("forms/field-{mode}-{name}");
                if mode == "responsive" {
                    let mut h = testing::builder(t)
                        .with_size([width, 270.0])
                        .build_ui(|ui| draw(ui, &t));
                    h.run_steps(3);
                    case.snapshot_same(
                        &mut h,
                        &file,
                        "at this width the label and the control fit side by side, so the responsive field resolves to the side layout",
                    );
                } else {
                    case.render(&file, [width, 270.0], draw);
                }
            }
        }
    });
}

#[test]
fn pointer_and_keyboard_frames_for_individual_controls() {
    testing::steps(|case| {
        let t = case.tokens;
        for kind in [
            "input", "search", "secret", "textarea", "otp", "check", "switch", "radio", "number",
            "select", "slider",
        ] {
            let mut h = testing::builder(t)
                .with_size([260.0, 140.0])
                .build_ui(|ui| {
                    let c = control("tested", "Control").width(200.0);
                    match kind {
                        "input" | "search" | "secret" => {
                            let style = match kind {
                                "search" => InputKind::Search,
                                "secret" => InputKind::Secret,
                                _ => InputKind::Text,
                            };
                            input(
                                ui,
                                &t,
                                InputOptions::new(c).kind(style),
                                &mut "Sample".into(),
                            );
                        }
                        "textarea" => {
                            textarea(ui, &t, TextareaOptions::new(c), &mut "Notes".into());
                        }
                        "otp" => {
                            let _ = input_otp(
                                ui,
                                &t,
                                OtpOptions::new(c, 4.try_into().unwrap()),
                                &mut "42".into(),
                            );
                        }
                        "check" => {
                            check_field(ui, &t, c, &mut CheckState::Mixed);
                        }
                        "switch" => {
                            switch_field(ui, &t, c, SwitchLabel::Visible, &mut false);
                        }
                        "radio" => {
                            radio_group(ui, &t, c, Axis::Vertical, &options(), &mut Some(0));
                        }
                        "number" => {
                            let _ = number_field(ui, &t, NumberOptions::new(c, 1..=20), 5);
                        }
                        "select" => {
                            native_select(
                                ui,
                                &t,
                                NativeSelectOptions::new(c),
                                &options(),
                                &mut Some(0),
                            );
                        }
                        "slider" => {
                            slider_field(ui, &t, SliderOptions::new(c, 0.0..=10.0), &mut 4.0);
                        }
                        _ => unreachable!(),
                    }
                });
            h.run_steps(3);
            let label = if kind == "radio" { "Alpha" } else { "Control" };
            // Hover first, on a control that has no focus, so the frame shows the hover alone.
            h.get_by_label(label).hover();
            h.run_steps(2);
            case.snapshot(&mut h, &format!("forms/{kind}-pointer-hover"));
            let hover = testing::snapshot_image(&mut h, &t);
            h.hover_at(egui::pos2(255.0, 135.0));
            h.get_by_label(label).focus();
            h.run_steps(2);
            assert!(h.get_by_label(label).is_focused(), "{kind} focus");
            case.snapshot(&mut h, &format!("forms/{kind}-keyboard-focus"));
            let pos = h.get_by_label(label).rect().center();
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(1);
            case.snapshot(&mut h, &format!("forms/{kind}-pointer-down"));
            assert!(
                hover != testing::snapshot_image(&mut h, &t),
                "{kind} must visibly distinguish pointer down from hover"
            );
        }
    });
}

#[test]
fn picker_commits_on_tab_and_dismisses_on_outside_click() {
    testing::steps(|case| {
        let t = case.tokens;
        let choices: Vec<_> = (1..=32).map(|n| format!("Preset {n}")).collect();
        let mut h = testing::builder(t)
            .with_size([400.0, 300.0])
            .build_ui_state(
                move |ui, selected| {
                    let rows: Vec<_> = choices
                        .iter()
                        .enumerate()
                        .map(|(i, text)| Choice::new(i, text))
                        .collect();
                    native_select(
                        ui,
                        &t,
                        NativeSelectOptions::new(control("preset", "Preset").width(200.0)),
                        &rows,
                        selected,
                    );
                    let button = ui.button("Continue");
                    tokito_ui::focus::ring(ui, &button);
                },
                Some(0),
            );
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).click();
        h.run_steps(3);
        assert!(h
            .get_by_role(Role::ComboBox)
            .accesskit_node()
            .is_focused_in_tree());
        h.key_press(Key::End);
        h.run_steps(3);
        assert_eq!(*h.state(), Some(0));
        let active = h
            .get_by_role(Role::ComboBox)
            .accesskit_node()
            .data()
            .active_descendant();
        assert!(active.is_some());
        case.snapshot(&mut h, "forms/select-scroll-end");
        h.key_press(Key::Tab);
        h.run_steps(3);
        assert_eq!(*h.state(), Some(31));
        assert!(h.get_by_label("Continue").is_focused());
        assert!(!testing::ring_rects(&h).is_empty());
        case.snapshot(&mut h, "forms/select-tab");
        h.get_by_role(Role::ComboBox).click();
        h.run_steps(3);
        h.key_press(Key::Home);
        h.run_steps(3);
        let outside = egui::pos2(370.0, 265.0);
        h.hover_at(outside);
        h.run_steps(1);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: outside,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(1);
        }
        h.run_steps(3);
        assert_eq!(*h.state(), Some(31));
        assert_eq!(
            h.get_by_role(Role::ComboBox)
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(false)
        );
        case.snapshot(&mut h, "forms/select-click-outside");
    });
}

#[test]
fn boolean_transitions_respect_motion_and_direction() {
    testing::steps(|case| {
        let t = case.tokens;
        for (direction, dir) in [
            ("ltr", theme::Direction::Ltr),
            ("rtl", theme::Direction::Rtl),
        ] {
            for reduced in [true, false] {
                let mode = if reduced { "reduced" } else { "animated" };
                let mut h = testing::builder(t)
                    .with_size([230.0, 125.0])
                    .build_ui_state(
                        move |ui, active: &mut bool| {
                            let mut check = if *active {
                                CheckState::On
                            } else {
                                CheckState::Off
                            };
                            check_field(ui, &t, control("check", "Enabled"), &mut check);
                            switch_field(
                                ui,
                                &t,
                                control("switch", "Switch"),
                                SwitchLabel::Visible,
                                active,
                            );
                        },
                        false,
                    );
                theme::set_direction(&h.ctx, dir);
                if !reduced {
                    testing::enable_motion(&h);
                }
                h.run_steps(3);
                h.get_by_role(Role::Switch).focus();
                h.run_steps(2);
                h.key_press(Key::Space);
                h.run_steps(2);
                assert!(*h.state());
                case.snapshot(
                    &mut h,
                    &format!("forms/switch-{direction}-{mode}-transition"),
                );
                h.run_steps((t.motion.fast / testing::STEP_SECONDS).ceil() as usize + 2);
                let settled = format!("forms/switch-{direction}-{mode}-settled");
                if reduced {
                    case.snapshot_same(
                        &mut h,
                        &settled,
                        "reduced motion switches at once, so the frame after the transition window is the transition frame",
                    );
                } else {
                    case.snapshot(&mut h, &settled);
                }
            }
        }
    });
}

#[test]
fn integer_commit_preserves_precision_and_discards_cancelled_edits() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([310.0, 130.0])
            .build_ui_state(
                move |ui, commits: &mut Vec<u64>| {
                    let value = commits.last().copied().unwrap_or(10);
                    let edit = number_field(
                        ui,
                        &t,
                        NumberOptions::new(control("count", "Count"), 0..=u64::MAX),
                        value,
                    );
                    if let Some(new) = edit.committed {
                        commits.push(new);
                    }
                    let button = ui.button("Apply");
                    tokito_ui::focus::ring(ui, &button);
                },
                Vec::new(),
            );
        h.run_steps(3);
        for (name, input, exit, expected) in [
            ("cancel", "72", Key::Escape, None),
            ("overflow", "18446744073709551616", Key::Enter, None),
            ("empty", "", Key::Tab, None),
            (
                "u64",
                "18446744073709551614",
                Key::Enter,
                Some(u64::MAX - 1),
            ),
            ("blur", "26", Key::Tab, Some(26)),
        ] {
            h.get_by_role(Role::SpinButton).focus();
            h.run_steps(2);
            h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
            h.run_steps(2);
            if input.is_empty() {
                h.key_press(Key::Backspace);
            } else {
                h.event(egui::Event::Paste(input.into()));
            }
            h.run_steps(2);
            let before = h.state().len();
            case.snapshot(&mut h, &format!("forms/number-{name}-editing"));
            h.key_press(exit);
            h.run_steps(3);
            assert_eq!(
                h.state().len(),
                before + usize::from(expected.is_some()),
                "{name}"
            );
            if let Some(value) = expected {
                assert_eq!(h.state().last(), Some(&value));
            }
            if exit == Key::Tab {
                assert!(h.get_by_label("Apply").is_focused());
                assert!(!testing::ring_rects(&h).is_empty());
            }
            case.snapshot(&mut h, &format!("forms/number-{name}-finished"));
        }
    });
}

#[test]
fn rejected_unfocused_step_does_not_create_a_pending_edit() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([270.0, 120.0])
            .build_ui_state(
                move |ui, state: &mut (u64, Vec<u64>)| {
                    let result = number_field(
                        ui,
                        &t,
                        NumberOptions::new(control("qty", "Quantity"), 1..=100),
                        state.0,
                    );
                    if let Some(next) = result.committed {
                        state.1.push(next);
                    }
                    let button = ui.button("Next");
                    tokito_ui::focus::ring(ui, &button);
                },
                (5, Vec::new()),
            );
        h.run_steps(2);
        h.get_by_role(Role::SpinButton).increment_accesskit();
        h.run_steps(2);
        assert_eq!(h.state().1, [6]);
        h.state_mut().0 = 10;
        h.run_steps(2);
        h.get_by_role(Role::SpinButton).focus();
        h.run_steps(2);
        assert_eq!(
            h.get_by_role(Role::SpinButton)
                .accesskit_node()
                .data()
                .numeric_value(),
            Some(10.0)
        );
        case.snapshot(&mut h, "forms/number-rejected-step-focus");
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert_eq!(h.state().1, [6]);
        assert!(h.get_by_label("Next").is_focused());
        assert!(!testing::ring_rects(&h).is_empty());
        case.snapshot(&mut h, "forms/number-rejected-step-blur");
    });
}

#[test]
fn slider_steps_stay_on_grid_and_rtl_keys_follow_the_track() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 180.0])
            .build_ui_state(
                move |ui, state: &mut (f64, f64, Option<u8>)| {
                    slider_field(
                        ui,
                        &t,
                        SliderOptions::new(control("whole", "Whole"), 0.0..=10.0).step(3.0),
                        &mut state.0,
                    );
                    slider_field(
                        ui,
                        &t,
                        SliderOptions::new(control("decimal", "Decimal"), 0.1..=0.4).step(0.1),
                        &mut state.1,
                    );
                    radio_group(
                        ui,
                        &t,
                        control("unit", "Units"),
                        Axis::Horizontal,
                        &options(),
                        &mut state.2,
                    );
                },
                (9.0, 0.2, Some(0)),
            );
        theme::set_direction(&h.ctx, theme::Direction::Rtl);
        h.run_steps(3);
        h.get_by_label("Whole").increment_accesskit();
        h.run_steps(2);
        assert_eq!(h.state().0, 9.0);
        assert_eq!(
            h.get_by_label("Whole")
                .accesskit_node()
                .data()
                .max_numeric_value(),
            Some(9.0)
        );
        case.snapshot(&mut h, "forms/slider-last-whole-step");
        h.get_by_label("Decimal").focus();
        h.run_steps(2);
        for (key, value) in [
            (Key::ArrowLeft, 0.3),
            (Key::End, 0.4),
            (Key::ArrowRight, 0.3),
        ] {
            h.key_press(key);
            h.run_steps(2);
            assert_eq!(h.state().1, value);
            case.snapshot(&mut h, &format!("forms/decimal-rtl-{key:?}"));
        }
        h.get_by_label("Alpha").focus();
        h.run_steps(2);
        h.key_press(Key::ArrowLeft);
        h.run_steps(2);
        assert_eq!(h.state().2, Some(2));
        assert!(h.get_by_label("Beta").is_focused());
        case.snapshot(&mut h, "forms/radio-rtl-forward");
        h.key_press(Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(h.state().2, Some(0));
        case.snapshot(&mut h, "forms/radio-rtl-backward");
    });
}

#[test]
fn drag_direction_separates_stacked_thumbs_at_either_end() {
    testing::steps(|case| {
        let t = case.tokens;
        for (edge, initial, focused) in [("min", 0.0, "Lower"), ("max", 10.0, "Upper")] {
            let mut h = testing::builder(t).with_size([300.0, 90.0]).build_ui_state(
                move |ui, state: &mut (f64, f64)| {
                    let _ = range_slider(
                        ui,
                        &t,
                        SliderOptions::new(control("span", "Span").width(220.0), 0.0..=10.0)
                            .step(1.0),
                        "Lower",
                        "Upper",
                        &mut state.0,
                        &mut state.1,
                    );
                },
                (initial, initial),
            );
            h.run_steps(2);
            h.get_by_label(focused).focus();
            h.run_steps(2);
            let origin = h.get_by_label(focused).rect().center();
            let dest = origin + egui::vec2(if edge == "min" { 80.0 } else { -80.0 }, 0.0);
            h.hover_at(origin);
            h.run_steps(1);
            h.event(egui::Event::PointerButton {
                pos: origin,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(1);
            h.hover_at(dest);
            h.run_steps(2);
            let (lo, hi) = *h.state();
            if edge == "min" {
                assert_eq!(lo, 0.0);
                assert!(hi > lo);
            } else {
                assert_eq!(hi, 10.0);
                assert!(lo < hi);
            }
            case.snapshot(&mut h, &format!("forms/range-unstack-{edge}"));
        }
    });
}

#[test]
fn invalid_controls_use_their_outer_border_and_fixed_rows_fit() {
    testing::steps(|case| {
        let t = case.tokens;
        let edges = std::cell::RefCell::new(Vec::new());
        let view_heights = std::cell::Cell::new([0.0; 2]);
        let line_height = std::cell::Cell::new(0.0);
        let mut h = testing::builder(t)
            .with_size([320.0, 740.0])
            .with_pixels_per_point(2.0)
            .build_ui(|ui| {
                let invalid = |key, label| {
                    control(key, label)
                        .width(220.0)
                        .validation(Validation::Invalid("Check the value"))
                };
                let group = input_group(
                    ui,
                    &t,
                    InputGroup::new(invalid("currency", "Amount"))
                        .text(AddonAlign::InlineEnd, "USD"),
                    |ui, c| input(ui, &t, InputOptions::new(c), &mut "12".to_owned()),
                );
                let number = ui.scope(|ui| {
                    number_field(
                        ui,
                        &t,
                        NumberOptions::new(invalid("boards", "Boards"), 1..=30),
                        5,
                    )
                });
                let mut edges = edges.borrow_mut();
                edges.clear();
                edges.push(("input group", group.response.rect.left_center()));
                edges.push(("number field", number.response.rect.left_center()));
                let input = input(
                    ui,
                    &t,
                    InputOptions::new(invalid("text", "Text")),
                    &mut String::new(),
                );
                edges.push(("text field", input.rect.left_center()));
                let otp = input_otp(
                    ui,
                    &t,
                    OtpOptions::new(invalid("code", "Code"), 2.try_into().unwrap()),
                    &mut String::new(),
                );
                edges.push(("first OTP cell", otp.response.rect.left_center()));
                edges.push(("second OTP cell", otp.response.rect.center()));
                let checkbox =
                    check_field(ui, &t, invalid("check", "Confirm"), &mut CheckState::Off);
                edges.push(("checkbox", checkbox.rect.left_center()));
                let switch = switch_field(
                    ui,
                    &t,
                    invalid("switch", "Updates"),
                    SwitchLabel::External,
                    &mut false,
                );
                edges.push(("switch track", switch.rect.left_center()));
                radio_group(
                    ui,
                    &t,
                    invalid("radios", "Units"),
                    Axis::Horizontal,
                    &[Choice::new(0, "Metric")],
                    &mut None,
                );
                let select = native_select(
                    ui,
                    &t,
                    NativeSelectOptions::new(invalid("select", "Mode")),
                    &options(),
                    &mut Some(0),
                );
                edges.push(("select trigger", select.rect.left_center()));
                let slider = slider_field(
                    ui,
                    &t,
                    SliderOptions::new(invalid("slider", "Opacity"), 0.0..=10.0),
                    &mut 5.0,
                );
                let radius = t.sizes.slider_thumb_radius;
                let left_edge = |thumb: egui::Rect| thumb.center() - egui::vec2(radius, 0.0);
                edges.push(("slider thumb", left_edge(slider.rect)));
                let range = range_slider(
                    ui,
                    &t,
                    SliderOptions::new(invalid("range", "Range"), 0.0..=10.0),
                    "Lower",
                    "Upper",
                    &mut 2.0,
                    &mut 8.0,
                );
                edges.push(("lower range thumb", left_edge(range.lower.rect)));
                edges.push(("upper range thumb", left_edge(range.upper.rect)));
                let stops = [1, 2].map(|value| TierStop {
                    value,
                    label: value.to_string(),
                    detail: String::new(),
                });
                let tier = tier_field(ui, &t, invalid("tier", "Tier"), &stops, 1, "", None);
                edges.push((
                    "tier thumb",
                    tier.response.rect.left_top()
                        + egui::vec2(t.spacing.half, radius + t.spacing.s1 / 2.0),
                ));
                line_height.set(ui.text_style_height(&egui::TextStyle::Body));
                let heights = [(2, "Two rows"), (3, "Three rows")].map(|(rows, label)| {
                    let area = ui
                        .scope(|ui| {
                            textarea(
                                ui,
                                &t,
                                TextareaOptions::new(invalid(label, label).size(FieldSize::Large))
                                    .height(TextareaHeight::Fixed(rows.try_into().unwrap())),
                                &mut "first\nsecond\nthird\nfourth".to_owned(),
                            )
                        })
                        .response
                        .rect;
                    edges.push((label, area.left_center()));
                    area.height()
                });
                view_heights.set(heights);
            });
        h.run_steps(3);
        let [two, three] = view_heights.get();
        assert!(
            (three - two - line_height.get()).abs() <= 1.0,
            "two rows {two}, three rows {three}, line {}",
            line_height.get()
        );
        let image = h.render().unwrap();
        let scale = h.ctx.pixels_per_point();
        let ink = t.colors.destructive.to_array();
        let stroke = (t.sizes.stroke * scale).ceil() as u32;
        let mut samples = edges.borrow().clone();
        samples.push((
            "radio indicator",
            h.get_by_label("Metric").rect().left_center(),
        ));
        for (name, edge) in samples {
            let x = (edge.x * scale).round() as u32;
            let y = (edge.y * scale).floor() as u32;
            let start = x.saturating_sub(stroke);
            let end = x + stroke;
            assert!(
                (start..=end).any(|column| image.get_pixel(column, y).0 == ink),
                "{name}: missing invalid border at {edge:?}",
            );
            assert!(
                (x + 3 * stroke..x + 5 * stroke).all(|column| image.get_pixel(column, y).0 != ink),
                "{name}: unexpected second border inside {edge:?}",
            );
        }
        let select = h.get_by_role(Role::ComboBox).rect().left_center();
        let x = (select.x * scale).round() as u32;
        let y = (select.y * scale).floor() as u32;
        let assert_select_outline = |image: &image::RgbaImage| {
            assert!(
                (x - stroke..x).any(|column| image.get_pixel(column, y).0 == ink),
                "invalid select outline must be outside the trigger at {select:?}",
            );
            assert!(
                (x + 1..x + 3 * stroke).all(|column| image.get_pixel(column, y).0 != ink),
                "unexpected inner select outline at {select:?}",
            );
        };
        assert_select_outline(&image);
        case.snapshot(&mut h, "forms/invalid-outer-borders-fixed-rows");

        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::ALT, Key::ArrowDown);
        h.run_steps(3);
        assert!(h.query_by_role(Role::ListBox).is_some());
        assert_select_outline(&h.render().unwrap());
        case.snapshot(&mut h, "forms/invalid-outer-borders-select-open");
    });
}

#[test]
fn slider_configuration_errors_use_caller_messages() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([330.0, 230.0])
            .build_ui(|ui| {
                let c = control("opacity", "Opacity").configuration_error("Intervalle incorrect");
                slider_field(
                    ui,
                    &t,
                    SliderOptions::new(c, 0.0..=10.0).step(0.0),
                    &mut 4.0,
                );
                let c = control("tiers", "Order").configuration_error("Paliers incorrects");
                let stops = [TierStop {
                    value: 0,
                    label: "0".into(),
                    detail: String::new(),
                }];
                let _ = tier_field(ui, &t, c, &stops, 0, "", None);
            });
        h.run_steps(3);
        for (label, error) in [
            ("Opacity", "Intervalle incorrect"),
            ("Order", "Paliers incorrects"),
        ] {
            let node = h.get_by_label(label).accesskit_node();
            assert_eq!(node.data().description(), Some(error));
            assert!(node.data().invalid().is_some());
            assert!(h
                .query_all_by_value(error)
                .any(|n| n.accesskit_node().role() == Role::Label));
        }
        case.snapshot(&mut h, "forms/localized-slider-errors");
    });
}

/// The list is named like the trigger: the control's name without icon
/// glyphs, as `Control::decorate` names the trigger.
#[test]
fn native_select_list_is_named_from_the_trigger() {
    let t = tokito_ui::Tokens::dark();
    let name = format!("{} Format", tokito_ui::icons::ph::TRASH);
    let mut h = testing::builder(t)
        .with_size([320.0, 260.0])
        .build_ui_state(
            move |ui, selected: &mut Option<u8>| {
                native_select(
                    ui,
                    &t,
                    NativeSelectOptions::new(control("format", &name)).placeholder("Choose"),
                    &options(),
                    selected,
                );
            },
            None,
        );
    h.run_steps(3);
    h.get_by_role_and_label(Role::ComboBox, "Format").click();
    h.run_steps(4);
    h.get_by_role_and_label(Role::ListBox, "Format");
}

#[test]
fn field_parts_follow_the_layout_direction() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in [theme::Direction::Ltr, theme::Direction::Rtl] {
            for (layout, name) in [
                (FieldLayout::Vertical, "vertical"),
                (FieldLayout::Horizontal, "horizontal"),
            ] {
                let mut h = testing::builder(t)
                    .with_size([460.0, 190.0])
                    .build_ui_state(
                        move |ui, value: &mut String| {
                            theme::set_direction(ui.ctx(), dir);
                            let c = control("project", "Project name")
                                .description("Shown in the sidebar.")
                                .validation(Validation::Invalid("Name is taken."))
                                .width(220.0);
                            field(ui, &t, FieldOptions::new(c).layout(layout), |ui, c| {
                                input(ui, &t, InputOptions::new(c), value)
                            });
                        },
                        String::from("tokito"),
                    );
                h.run_steps(3);

                let label = testing::text_span(&h, "Project name");
                let description = testing::text_span(&h, "Shown in the sidebar.");
                let error = testing::text_span(&h, "Name is taken.");
                let editor = h.get_by_role(Role::TextInput).rect();
                let same = |a: f32, b: f32| (a - b).abs() < 1.0;
                let sides = format!("{label:?} {description:?} {error:?} {editor:?}");
                match (dir, layout) {
                    (theme::Direction::Rtl, FieldLayout::Vertical) => {
                        assert!(
                            same(label.1, editor.right())
                                && same(label.1, description.1)
                                && same(label.1, error.1),
                            "RTL field parts share the right edge: {sides}"
                        );
                    }
                    (theme::Direction::Ltr, FieldLayout::Vertical) => {
                        assert!(
                            same(label.0, editor.left())
                                && same(label.0, description.0)
                                && same(label.0, error.0),
                            "LTR field parts share the left edge: {sides}"
                        );
                    }
                    (theme::Direction::Rtl, FieldLayout::Horizontal) => {
                        assert!(
                            editor.right() < label.0
                                && same(editor.right(), description.1)
                                && same(editor.right(), error.1),
                            "RTL label sits at the start with the control column after it: {sides}"
                        );
                    }
                    _ => {
                        assert!(
                            editor.left() > label.1
                                && same(editor.left(), description.0)
                                && same(editor.left(), error.0),
                            "LTR label sits at the start with the control column after it: {sides}"
                        );
                    }
                }
                if dir == theme::Direction::Rtl {
                    case.snapshot(&mut h, &format!("forms/field-parts-rtl-{name}"));
                }
            }
        }
    });
}

#[test]
fn search_choices_and_groups_start_at_the_inline_start_edge() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in [theme::Direction::Ltr, theme::Direction::Rtl] {
            let mut h = testing::builder(t)
                .with_size([320.0, 330.0])
                .build_ui_state(
                    move |ui, state: &mut (String, Option<u8>)| {
                        theme::set_direction(ui.ctx(), dir);
                        ui.with_layout(theme::vertical(ui.ctx()), |ui| {
                            search_field(ui, &t, "parts", &mut state.0, "Search parts", 240.0);
                            radio_group(
                                ui,
                                &t,
                                control("units", "Units"),
                                Axis::Vertical,
                                &options(),
                                &mut state.1,
                            );
                            field_set(ui, &t, Id::unique("set"), "Identity", |ui| {
                                field_separator(ui, &t, Id::unique("sep"), Some("Other settings"));
                            });
                        });
                    },
                    (String::new(), Some(0)),
                );
            h.run_steps(3);

            let glyph = testing::text_span(&h, tokito_ui::icons::ph::MAGNIFYING_GLASS);
            let hint = testing::text_span(&h, "Search parts");
            let alpha = testing::text_span(&h, "Alpha");
            let beta = testing::text_span(&h, "Beta");
            let gamma = testing::text_span(&h, "Gamma");
            let legend = testing::text_span(&h, "Identity");
            let caption = testing::text_span(&h, "Other settings");
            let same = |a: f32, b: f32| (a - b).abs() < 1.0;
            if dir == theme::Direction::Rtl {
                assert!(
                    hint.1 < glyph.0 && glyph.0 - hint.1 < t.spacing.s6,
                    "RTL search icon sits at the start (right) edge, text beside it: {glyph:?} {hint:?}"
                );
                assert!(
                    same(alpha.1, beta.1) && same(alpha.1, gamma.1),
                    "RTL choices share the right edge: {alpha:?} {beta:?} {gamma:?}"
                );
                assert!(
                    same(legend.1, caption.1) && legend.1 > 160.0,
                    "RTL legend and caption start at the right edge: {legend:?} {caption:?}"
                );
                case.snapshot(&mut h, "forms/search-choices-groups-rtl");
            } else {
                assert!(
                    glyph.1 < hint.0 && hint.0 - glyph.1 < t.spacing.s6,
                    "LTR search icon sits at the start (left) edge, text beside it: {glyph:?} {hint:?}"
                );
                assert!(
                    same(alpha.0, beta.0) && same(alpha.0, gamma.0),
                    "LTR choices share the left edge: {alpha:?} {beta:?} {gamma:?}"
                );
                assert!(
                    same(legend.0, caption.0) && legend.0 < 160.0,
                    "LTR legend and caption start at the left edge: {legend:?} {caption:?}"
                );
            }
        }
    });
}

/// The first text galley that is the label "RENAME NET" (any case): its
/// size and first colour, and the size `caption_job` gives for the same text.
fn label_galley(caption: bool) -> (egui::Vec2, egui::Color32, egui::Vec2) {
    let mut h = testing::builder(tokito_ui::Tokens::dark())
        .with_size(egui::vec2(400.0, 160.0))
        .build_ui_state(
            move |ui, state: &mut (String, egui::Vec2)| {
                let t = tokito_ui::Tokens::dark();
                state.1 = ui
                    .painter()
                    .layout_job(testing::inspect::caption_job(
                        &t,
                        "Rename net",
                        t.colors.subtle_foreground,
                    ))
                    .size();
                let c = control("rename", "Rename net");
                field(
                    ui,
                    &t,
                    FieldOptions::new(c).caption_label(caption),
                    |ui, c| input(ui, &t, InputOptions::new(c), &mut state.0),
                );
            },
            (String::new(), egui::Vec2::ZERO),
        );
    h.run_steps(3);
    let expected = h.state().1;
    let label = h.get_by_role_and_label(Role::Label, "Rename net");
    assert_eq!(label.accesskit_node().data().value(), Some("Rename net"));
    let input = h.get_by_role(Role::TextInput);
    assert_eq!(
        input.accesskit_node().data().labelled_by(),
        &[control("rename", "Rename net")
            .id
            .with("label")
            .accesskit_id()]
    );
    let mut found = None;
    testing::visit_shapes(h.output(), |s| {
        if let egui::Shape::Text(tx) = s {
            if tx.galley.text().eq_ignore_ascii_case("Rename net") {
                found = Some((tx.galley.size(), tx.galley.job.sections[0].format.color));
            }
        }
    });
    let (size, color) = found.expect("the label was not painted");
    (size, color, expected)
}

#[test]
fn a_caption_label_keeps_its_name_and_is_smaller() {
    let t = tokito_ui::Tokens::dark();
    let (body, ..) = label_galley(false);
    let (caption, color, expected) = label_galley(true);
    assert!(
        caption.y < body.y,
        "caption {caption:?} is not below body {body:?}"
    );
    assert_eq!(color, t.colors.subtle_foreground, "caption colour");
    assert!(
        (caption - expected).abs().max_elem() < 0.01,
        "caption {caption:?} is not the caption_job size {expected:?}"
    );
}
