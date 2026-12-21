use super::super::*;
use c::{Choice, Control, FieldOptions, FieldSize, InputOptions, SliderOptions};
use tokito_ui::keyboard::Axis;

#[derive(Clone, Default)]
struct Examples {
    notes: String,
    net: String,
    secret: String,
    code: String,
    submitted: bool,
    size: usize,
    disabled: bool,
    readonly: bool,
    mixed: Option<c::CheckState>,
    units: Option<u8>,
    format: Option<u8>,
    quantity: u64,
    range: Option<(f64, f64)>,
    opacity: f64,
}
impl Gallery {
    pub(crate) fn forms(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let id = ui.scope_id().with("forms-gallery");
        let mut state = ui
            .data(|d| d.get_temp::<Examples>(id))
            .unwrap_or_else(|| Examples {
                size: 1,
                quantity: 1,
                ..Default::default()
            });
        c::segmented(
            ui,
            t,
            "Control size",
            &["Small", "Default", "Large"],
            &mut state.size,
            t.sizes.menu_width,
        );
        ui.horizontal(|ui| {
            c::checkbox(ui, t, &mut state.disabled, "Disabled", None);
            c::checkbox(ui, t, &mut state.readonly, "Read only", None);
        });
        ui.horizontal(|ui| {
            let mut rtl = tokito_ui::theme::is_rtl(ui.ctx());
            if c::checkbox(ui, t, &mut rtl, "Right to left", None).changed() {
                tokito_ui::theme::set_direction(
                    ui.ctx(),
                    if rtl {
                        tokito_ui::theme::Direction::Rtl
                    } else {
                        tokito_ui::theme::Direction::Ltr
                    },
                );
            }
            let mut theme = tokito_ui::theme::tokens(ui.ctx());
            if c::checkbox(ui, t, &mut theme.motion.reduced, "Reduce motion", None).changed() {
                tokito_ui::theme::apply(ui.ctx(), &theme);
            }
        });
        let size = [FieldSize::Small, FieldSize::Default, FieldSize::Large][state.size];
        let control = |key: &str, name: &'static str| {
            Control::new(id.with(key), name)
                .enabled(!state.disabled)
                .read_only(state.readonly)
                .size(size)
        };
        c::form(
            ui,
            t,
            c::FormOptions::new(id.with("project"), "Project settings"),
            |ui| {
                c::field_set(ui, t, id.with("details"), "Project details", |ui| {
                    let mut name = control("name", "Project name").required(true);
                    if state.submitted && self.project_name.trim().is_empty() {
                        name = name.validation(c::Validation::Invalid("Enter a project name."));
                    }
                    c::field(ui, t, FieldOptions::new(name), |ui, c| {
                        c::input(ui, t, InputOptions::new(c), &mut self.project_name)
                    });
                    c::field(
                        ui,
                        t,
                        FieldOptions::new(
                            control("notes", "Description").description("Wraps as you type."),
                        ),
                        |ui, c| c::textarea(ui, t, c::TextareaOptions::new(c), &mut state.notes),
                    );
                    c::field(
                        ui,
                        t,
                        FieldOptions::new(control("net", "Rename net")).caption_label(true),
                        |ui, c| c::input(ui, t, InputOptions::new(c), &mut state.net),
                    );
                    let clear = id.with("clear");
                    c::field(
                        ui,
                        t,
                        FieldOptions::new(control("search", "Find a project")),
                        |ui, c| {
                            let group = c::input_group(
                                ui,
                                t,
                                c::InputGroup::new(c).button(
                                    c::AddonAlign::InlineEnd,
                                    c::AddonButton::new(clear, "Clear search"),
                                ),
                                |ui, c| {
                                    c::input(
                                        ui,
                                        t,
                                        InputOptions::new(c).kind(c::InputKind::Search),
                                        &mut self.search,
                                    )
                                },
                            );
                            if group.clicked == Some(clear) && !c.read_only {
                                self.search.clear();
                            }
                        },
                    );
                });
                c::field_separator(ui, t, id.with("sep"), Some("Access"));
                c::field_group(ui, t, id.with("auth"), "Access credentials", |ui| {
                    c::field(
                        ui,
                        t,
                        FieldOptions::new(control("secret", "Password")),
                        |ui, c| {
                            c::input(
                                ui,
                                t,
                                InputOptions::new(c).kind(c::InputKind::Secret),
                                &mut state.secret,
                            )
                        },
                    );
                    c::field(
                        ui,
                        t,
                        FieldOptions::new(control("otp", "Verification code")),
                        |ui, c| {
                            let _out = c::input_otp(
                                ui,
                                t,
                                c::OtpOptions::new(c, 6.try_into().unwrap()).separators_after(&[3]),
                                &mut state.code,
                            );
                        },
                    );
                });
                c::check_field(
                    ui,
                    t,
                    control("layers", "All layers"),
                    state.mixed.get_or_insert(c::CheckState::Mixed),
                );
                c::switch_field(
                    ui,
                    t,
                    control("notify", "Enable notifications"),
                    c::SwitchLabel::Visible,
                    &mut self.notify,
                );
                let choices = [Choice::new(0, "Millimetres"), Choice::new(1, "Inches")];
                c::field(
                    ui,
                    t,
                    FieldOptions::new(control("units", "Units")),
                    |ui, c| c::radio_group(ui, t, c, Axis::Horizontal, &choices, &mut state.units),
                );
                c::field(
                    ui,
                    t,
                    FieldOptions::new(control("format", "Export format")),
                    |ui, c| {
                        c::native_select(
                            ui,
                            t,
                            c::NativeSelectOptions::new(c).placeholder("Choose a format"),
                            &[
                                Choice::new(0, "PNG"),
                                Choice::new(1, "SVG"),
                                Choice::new(2, "PDF").enabled(false),
                            ],
                            &mut state.format,
                        )
                    },
                );
                for (key, style) in [
                    ("quantity", c::NumberInputStyle::Field),
                    ("cell", c::NumberInputStyle::Inline),
                ] {
                    c::field(
                        ui,
                        t,
                        FieldOptions::new(control(key, "Quantity")),
                        |ui, c| {
                            if let Some(v) = c::number_field(
                                ui,
                                t,
                                c::NumberOptions::new(c, 0..=1000).style(style),
                                state.quantity,
                            )
                            .committed
                            {
                                state.quantity = v;
                            }
                        },
                    );
                }
                let stops = [1, 10, 100, 1000].map(|v| c::TierStop {
                    value: v,
                    label: v.to_string(),
                    detail: format!("{v} boards"),
                });
                if let Some(i) = c::tier_field(
                    ui,
                    t,
                    control("tier", "Order tier"),
                    &stops,
                    state.quantity,
                    "Current order",
                    None,
                )
                .committed
                {
                    state.quantity = stops[i].value;
                }
                ui.label(format!("Committed quantity: {}", state.quantity));
                for (key, axis) in [
                    ("contrast", Axis::Horizontal),
                    ("vertical-contrast", Axis::Vertical),
                ] {
                    c::field(
                        ui,
                        t,
                        FieldOptions::new(control(key, "Contrast")),
                        |ui, c| {
                            c::slider_field(
                                ui,
                                t,
                                SliderOptions::new(c, 0.0..=100.0).axis(axis).step(1.0),
                                &mut state.opacity,
                            )
                        },
                    );
                }
                let (lo, hi) = state.range.get_or_insert((10.0, 80.0));
                let _range = c::range_slider(
                    ui,
                    t,
                    SliderOptions::new(control("range", "Brightness range"), 0.0..=100.0),
                    "Minimum brightness",
                    "Maximum brightness",
                    lo,
                    hi,
                );
                if ui
                    .add_enabled(!state.disabled, egui::Button::new("Save settings"))
                    .clicked()
                {
                    state.submitted = true;
                    if self.project_name.trim().is_empty() {
                        ui.memory_mut(|m| m.request_focus(id.with("name")));
                    }
                }
            },
        );
        ui.data_mut(|d| d.insert_temp(id, state));
        classic_inputs(ui, t);
    }
}

#[derive(Clone)]
struct Classic {
    name: String,
    notes: String,
    secret: String,
    query: String,
    on: bool,
    boards: u64,
    tier: u64,
}

impl Default for Classic {
    fn default() -> Self {
        Self {
            name: "Arduino Shield".to_owned(),
            notes: String::new(),
            secret: String::new(),
            query: String::new(),
            on: true,
            boards: 5,
            tier: 1_000,
        }
    }
}

fn classic_inputs(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Classic inputs", None);
    let id = egui::Id::unique("gallery-forms-classic");
    let mut s = ui.data(|d| d.get_temp::<Classic>(id)).unwrap_or_default();
    let width = t.sizes.menu_width;
    let name = Control::new(egui::Id::unique("gallery-classic-name"), "Project name");
    let _ = c::field_label(ui, t, &name);
    let _ = c::text_input(ui, t, "classic-name", &mut s.name, "Project name", width);
    let _ = c::text_input_with_rows(ui, t, "classic-notes", &mut s.notes, "Notes", width, 3);
    let _ = c::secret_input(ui, t, "classic-secret", &mut s.secret, "API key", width);
    let _ = c::search_field(ui, t, "classic-search", &mut s.query, "Search parts", width);
    let _ = c::toggle(ui, t, &mut s.on, "Notify me about builds");
    let boards = c::number_input(
        ui,
        t,
        "classic-boards",
        "Boards",
        s.boards,
        1,
        100,
        t.sizes.control_lg * 2.0,
        c::NumberInputStyle::Field,
    );
    if let Some(value) = boards.committed {
        s.boards = value;
    }
    let stops = [
        c::TierStop {
            value: 1_000,
            label: "1k".to_owned(),
            detail: "$0.40 per board".to_owned(),
        },
        c::TierStop {
            value: 10_000,
            label: "10k".to_owned(),
            detail: "$0.25 per board".to_owned(),
        },
        c::TierStop {
            value: 100_000,
            label: "100k".to_owned(),
            detail: "$0.12 per board".to_owned(),
        },
    ];
    let detail = stops
        .iter()
        .find(|stop| stop.value == s.tier)
        .map_or("", |stop| stop.detail.as_str());
    let marked = stops.iter().position(|stop| stop.value == s.tier);
    let slider = c::tier_slider(
        ui,
        t,
        "classic-tier",
        "Order size",
        &stops,
        s.tier,
        detail,
        marked,
    );
    if let Some(i) = slider.committed {
        s.tier = stops[i].value;
    }
    ui.data_mut(|d| d.insert_temp(id, s));
}
