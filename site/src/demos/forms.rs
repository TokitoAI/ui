//! Forms: fields, validation and the inputs that go in them.
use egui::Ui;
use tokito_ui::components as c;
use tokito_ui::keyboard::Axis;
use tokito_ui::Tokens;

/// What the demo remembers.
pub struct State {
    project: String,
    email: String,
    drafts: bool,
    notify: bool,
    period: usize,
    thickness: f64,
    layers: u64,
    units: Option<u8>,
    code: String,
}

impl Default for State {
    fn default() -> Self {
        State {
            project: "Arduino shield".to_owned(),
            email: "jane.lee".to_owned(),
            drafts: true,
            notify: false,
            period: 1,
            thickness: 1.6,
            layers: 2,
            units: Some(0),
            code: String::new(),
        }
    }
}

/// Draws the demo.
pub fn show(ui: &mut Ui, t: &Tokens, s: &mut State) {
    let id = ui.scope_id().with("forms-demo");
    // snippet:start
    let project = c::Control::new(id.with("project"), "Project name");
    c::field(ui, t, c::FieldOptions::new(project), |ui, control| {
        c::input(ui, t, c::InputOptions::new(control), &mut s.project)
    });
    let invalid = !s.email.contains('@');
    let email = c::Control::new(id.with("email"), "Email");
    let email = if invalid {
        email.validation(c::Validation::Invalid(
            "Enter an email address like name@example.com.",
        ))
    } else {
        email
    };
    c::field(ui, t, c::FieldOptions::new(email), |ui, control| {
        c::input(ui, t, c::InputOptions::new(control), &mut s.email)
    });
    let _ = c::checkbox(ui, t, &mut s.drafts, "Include drafts", None);
    let _ = c::toggle(ui, t, &mut s.notify, "Email me when a build finishes");
    let _ = c::segmented(
        ui,
        t,
        "Period",
        &["Day", "Week", "Month"],
        &mut s.period,
        ui.available_width().min(280.0),
    );
    let thickness = c::Control::new(id.with("thickness"), "Board thickness (mm)");
    c::field(ui, t, c::FieldOptions::new(thickness), |ui, control| {
        c::slider_field(
            ui,
            t,
            c::SliderOptions::new(control, 0.4..=3.2).step(0.1),
            &mut s.thickness,
        )
    });
    let layers = c::Control::new(id.with("layers"), "Layers");
    c::field(ui, t, c::FieldOptions::new(layers), |ui, control| {
        if let Some(value) =
            c::number_field(ui, t, c::NumberOptions::new(control, 1..=16), s.layers).committed
        {
            s.layers = value;
        }
    });
    let units = c::Control::new(id.with("units"), "Units");
    c::field(ui, t, c::FieldOptions::new(units), |ui, control| {
        let choices = [c::Choice::new(0, "mm"), c::Choice::new(1, "mil")];
        c::radio_group(ui, t, control, Axis::Horizontal, &choices, &mut s.units)
    });
    let code = c::Control::new(id.with("code"), "Verification code");
    c::field(ui, t, c::FieldOptions::new(code), |ui, control| {
        let _ = c::input_otp(
            ui,
            t,
            c::OtpOptions::new(control, 6.try_into().unwrap()),
            &mut s.code,
        );
    });
    // snippet:end
}
