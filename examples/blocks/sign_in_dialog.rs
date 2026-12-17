//! A sign-in dialog with inline validation. The block ends at the busy state, where an app starts its request.
use egui::{Id, Key};
use tokito_ui::components::*;
use tokito_ui::icons::ph;
use tokito_ui::Tokens;

/// What the dialog tells its host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// The form is valid and was submitted; the host starts its request.
    SignIn {
        email: String,
        password: String,
        remember: bool,
    },
    ContinueWithGitHub,
    ForgotPassword,
}

pub struct State {
    pub open: bool,
    pub email: String,
    pub password: String,
    pub remember: bool,
    pub submitted: bool,
    pub busy: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: true,
            email: String::new(),
            password: String::new(),
            remember: false,
            submitted: false,
            busy: false,
        }
    }
}

fn email_is_valid(email: &str) -> bool {
    email
        .split_once('@')
        .is_some_and(|(name, domain)| !name.is_empty() && domain.contains('.'))
}

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    let mut action = None;
    egui::Frame::new()
        .fill(t.colors.background)
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            page_header(ui, t, "Workbench", "Sign in to sync your designs.");
            if Button::new("Sign in").show(ui, t).clicked() {
                s.open = true;
            }
        });
    let email_id = Id::unique("sign_in_email");
    let password_id = Id::unique("sign_in_password");
    let State {
        open,
        email,
        password,
        remember,
        submitted,
        busy,
    } = s;
    let _ = Dialog::new("sign_in", "Sign in")
        .description("Use your work email to continue.")
        .size(DialogSize::Sm)
        .initial_focus(InitialFocus::Widget(email_id))
        .open(open)
        .show(ui.ctx(), t, |ui| {
            ui.spacing_mut().item_spacing.y = t.spacing.s3;
            let mut address = Control::new(email_id, "Email").required(true);
            if *submitted && !email_is_valid(email) {
                address = address.validation(Validation::Invalid(
                    "Enter an email address like name@example.com",
                ));
            }
            let _ = field(ui, t, FieldOptions::new(address), |ui, control| {
                input(ui, t, InputOptions::new(control), email)
            });
            let mut secret = Control::new(password_id, "Password").required(true);
            if *submitted && password.is_empty() {
                secret = secret.validation(Validation::Invalid("Enter your password"));
            }
            let entered = field(ui, t, FieldOptions::new(secret), |ui, control| {
                input(
                    ui,
                    t,
                    InputOptions::new(control).kind(InputKind::Secret),
                    password,
                )
            })
            .inner;
            let enter = entered.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let _ = checkbox(ui, t, remember, "Keep me signed in", None);
            let click = Button::new("Sign in")
                .name("Sign in to Workbench")
                .busy(*busy)
                .min_width(ui.available_width())
                .show(ui, t)
                .clicked();
            if click || enter {
                *submitted = true;
                *busy = email_is_valid(email) && !password.is_empty();
                if *busy {
                    action = Some(Action::SignIn {
                        email: email.clone(),
                        password: password.clone(),
                        remember: *remember,
                    });
                }
            }
            let _ = Separator::new().label("or").show(ui, t);
            if Button::new("Continue with GitHub")
                .variant(ActionVariant::Outline)
                .leading_icon(ph::GITHUB_LOGO)
                .min_width(ui.available_width())
                .show(ui, t)
                .clicked()
            {
                action = Some(Action::ContinueWithGitHub);
            }
            if link(ui, t, "Forgot password?").clicked() {
                action = Some(Action::ForgotPassword);
            }
        });
    action
}
