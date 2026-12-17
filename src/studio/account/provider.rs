//! The "Continue with ..." provider buttons of a sign-in dialog.
use crate::Tokens;
use egui::{pos2, vec2, Pos2, Rect, Response, Ui};

/// Which brand mark a [`provider_button`] carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProviderMark {
    /// The official multicolour Google "G".
    Google,
    /// The GitHub mark (Octicons), white on dark themes and near-black on light.
    Github,
}

/// Paint a provider's mark, `size` pt, centred on `center`.
pub(crate) fn paint_provider_mark(
    ui: &Ui,
    t: &Tokens,
    mark: ProviderMark,
    center: Pos2,
    size: f32,
) {
    match mark {
        ProviderMark::Google => {
            let tex = mark_texture(ui.ctx(), "google_mark", GOOGLE_MARK_PNG);
            ui.painter().image(
                tex.id(),
                Rect::from_center_size(center, vec2(size, size)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                crate::tokens::TEXTURE_TINT,
            );
        }
        ProviderMark::Github => {
            let (name, png) = if t.colors.dark {
                ("github_mark_white", GITHUB_MARK_WHITE_PNG)
            } else {
                ("github_mark_dark", GITHUB_MARK_DARK_PNG)
            };
            let tex = mark_texture(ui.ctx(), name, png);
            ui.painter().image(
                tex.id(),
                Rect::from_center_size(center, vec2(size, size)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                crate::tokens::TEXTURE_TINT,
            );
        }
    }
}

const GOOGLE_MARK_PNG: &[u8] = include_bytes!("../../assets/google-g.png");

/// The GitHub mark (Octicons `mark-github`, MIT, GitHub Inc.), white for dark
/// themes and near-black for light ones.
const GITHUB_MARK_WHITE_PNG: &[u8] = include_bytes!("../../assets/github-mark-white.png");

const GITHUB_MARK_DARK_PNG: &[u8] = include_bytes!("../../assets/github-mark-dark.png");

#[derive(Clone)]
struct CachedMark(egui::TextureHandle);

/// A bundled PNG as a cached texture, keyed by `name`.
fn mark_texture(ctx: &egui::Context, name: &'static str, png: &[u8]) -> egui::TextureHandle {
    let id = egui::Id::unique(("tokito_ui::mark", name));
    if let Some(cached) = ctx.data(|d| d.get_temp::<CachedMark>(id).map(|c| c.0)) {
        return cached;
    }
    let image = image::load_from_memory(png)
        .expect("tokito_ui: a bundled mark is not a valid PNG")
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    let handle = ctx.load_texture(name, color, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, CachedMark(handle.clone())));
    handle
}

/// A full-width "Continue with …" button: the provider's mark and `label`,
/// centred, on the standard card fill and border with the same hover ease
/// as a secondary [`crate::components::text_button`]. With `enabled` false it
/// is dimmed, inert, and reported disabled to assistive tech.
///
/// `width` and `height` are in points; a side under the minimum target size
/// is raised to it.
///
/// ```
/// # use tokito_ui::{studio::{provider_button, ProviderMark}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if provider_button(ui, &t, ProviderMark::Google, "Continue with Google", 280.0, 40.0, true)
///     .clicked()
/// {
///     // Start the Google sign-in.
/// }
/// # });
/// ```
///
/// # Keyboard
///
/// The button takes Tab focus and draws the focus ring; a focused one is
/// activated like any egui click target (Enter or Space). While `enabled` is
/// false it takes neither.
///
/// # Accessibility
///
/// Reported as an [`egui::Role::Button`] named by `label`, with its real
/// enabled state.
pub fn provider_button(
    ui: &mut Ui,
    t: &Tokens,
    mark: ProviderMark,
    label: &str,
    width: f32,
    height: f32,
    enabled: bool,
) -> Response {
    ui.add_enabled_ui(enabled, |ui| {
        provider_button_inner(ui, t, mark, label, width, height)
    })
    .inner
}

fn provider_button_inner(
    ui: &mut Ui,
    t: &Tokens,
    mark: ProviderMark,
    label: &str,
    width: f32,
    height: f32,
) -> Response {
    let resp = crate::components::card(ui, t, label, vec2(width, height), |_| {});
    crate::a11y::button(&resp, label);
    crate::focus::ring(ui, &resp);
    let icon_size = t.typography.lead;
    let gap = t.spacing.s2 + t.sizes.stroke;
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(t.typography.label),
        t.colors.foreground,
    );
    let total = icon_size + gap + galley.size().x;
    let left = resp.rect.center().x - total / 2.0;
    let cy = resp.rect.center().y;
    paint_provider_mark(ui, t, mark, pos2(left + icon_size / 2.0, cy), icon_size);
    ui.painter().galley(
        pos2(left + icon_size + gap, cy - galley.size().y / 2.0),
        galley,
        t.colors.foreground,
    );
    resp
}
