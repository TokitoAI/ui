use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{vec2, Response, Sense, Stroke, TextStyle, Ui};
use std::hash::Hash;

use super::*;

// ---------------------------------------------------------------------------
// app_header
// ---------------------------------------------------------------------------

/// Actions emitted by [`app_header`] in a single frame.
#[derive(Clone, Debug, Default)]
#[must_use]
pub struct AppHeaderActions {
    /// User clicked the back chevron.
    pub back: bool,
    /// The person chose something in the header's account slot (the gear
    /// reports [`AccountAction::OpenSettings`]).
    pub account: Option<AccountAction>,
    /// User committed an inline rename (Enter on a non-empty trimmed string).
    /// The new name is already written into the `project_name` buffer the
    /// caller passed in; this is just the signal to persist.
    pub renamed: bool,
    /// The [`save_status()`] widget's response when a status was passed —
    /// `status_response.clicked()` is the "popover requested" signal, and
    /// the response is the trigger to hand to [`popover`].
    pub status_response: Option<Response>,
    /// The account menu's plan line was clicked ([`app_header_with`]).
    pub open_billing: bool,
    /// The usage ring's response, when it was drawn ([`app_header_with`]).
    pub usage_response: Option<Response>,
}

/// The room the project name is given before anything else shrinks. Below it
/// the name keeps shrinking, but only after the chip and the status label
/// have; under [`NAME_HIDE`] it is not drawn at all.
const NAME_MIN: f32 = 80.0;
const NAME_HIDE: f32 = 24.0;

/// A shorter form of a status label, cut only at an explicit break (a comma,
/// a colon, an en or em dash): "Offline, your work is safe" becomes
/// "Offline". With no break the short form is the label itself, because
/// cutting at a space would change the meaning ("Saved on this computer"
/// must not become "Saved"). Fixed per label, so a resize never changes the
/// text mid-fade.
fn short_status_label(label: &str) -> &str {
    match label.find([',', ':', '–', '—']) {
        Some(cut) if !label[..cut].trim().is_empty() => label[..cut].trim(),
        _ => label,
    }
}

/// How much of the save status the header shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StatusStep {
    Full,
    Short,
    GlyphOnly,
    Hidden,
}

/// What the header gives each part, decided from settled widths only (so the
/// choice is stable while a status fades).
#[derive(Clone, Copy, Debug)]
struct HeaderBudget {
    step: StatusStep,
    /// Width kept for the account slot.
    account_w: f32,
}

/// Decide the header's shrink order for `avail` px: the project name is
/// elided down to [`NAME_MIN`]; then the account chip collapses; then the
/// status label shortens, then goes; then the name shrinks below its minimum
/// down to hidden; then the status glyph goes. The slot's room is reserved
/// first, and every other part is clamped to what remains.
fn header_budget(
    avail: f32,
    gap: f32,
    account_full: f32,
    account_least: f32,
    status_widths: Option<[f32; 3]>, // full, short, glyph-only
) -> HeaderBudget {
    let status_w = |step: StatusStep| match (step, status_widths) {
        (StatusStep::Full, Some(w)) => w[0] + gap,
        (StatusStep::Short, Some(w)) => w[1] + gap,
        (StatusStep::GlyphOnly, Some(w)) => w[2] + gap,
        _ => 0.0,
    };
    let need = |step: StatusStep, account: f32| NAME_MIN + gap + status_w(step) + account;
    let mut step = if status_widths.is_some() {
        StatusStep::Full
    } else {
        StatusStep::Hidden
    };
    let mut account_w = account_full;
    let mut deficit = need(step, account_w) - avail;
    if deficit > 0.0 {
        account_w = (account_full - deficit).max(account_least);
        deficit = need(step, account_w) - avail;
    }
    while deficit > 0.0 && matches!(step, StatusStep::Full | StatusStep::Short) {
        // A label with no short form goes straight from full to the glyph.
        step = match (step, status_widths) {
            (StatusStep::Full, Some(w)) if w[1] < w[0] => StatusStep::Short,
            _ => StatusStep::GlyphOnly,
        };
        deficit = need(step, account_w) - avail;
    }
    // The name may now shrink below its minimum, down to nothing; only if
    // that is still not enough does the status glyph go.
    deficit -= NAME_MIN;
    if deficit > 0.0 && step != StatusStep::Hidden {
        step = StatusStep::Hidden;
    }
    HeaderBudget { step, account_w }
}

/// The top studio header: back chevron · brand · `|` · project name · save
/// status · account slot.
///
/// The project name is **inline-editable**: pass `&mut project_name` and a
/// `&mut is_editing` flag. Click the name to enter edit mode, Enter to commit
/// (returns `renamed: true`), Esc to cancel (caller restores the previous
/// name from its own copy if needed).
/// `status` optionally renders a [`save_status()`] beside the name (its
/// response comes back in [`AppHeaderActions::status_response`]).
///
/// `account` is the top-right slot: [`AccountSlot::SignedIn`] shows the avatar
/// and org chip with its menu, [`AccountSlot::SignedOut`] a "Sign in" button,
/// and [`AccountSlot::Gear`] the plain settings gear for a host with no
/// account. `account_id` keys the account menu's open state.
///
/// **Narrow windows.** The row is budgeted before it is drawn and the account
/// slot's room is reserved first and every other part is clamped to what
/// remains. Order of giving way: the project name is
/// elided down to 80 px; then the account chip collapses (its name, then the
/// org); then the status label shortens ("Offline, your work is safe" becomes
/// "Offline") and then goes, leaving the glyph; then the project name shrinks
/// below 80 px, and is not drawn at all under 24 px; last, the status glyph
/// goes. The label is cut at fixed steps from settled widths, so resizing
/// never restarts its fade; the full text stays the accessible label.
///
/// The brand block paints the Tokito mark (via [`crate::brand_mark`]); the
/// mark itself carries the wordmark, so no system-font label is rendered.
pub fn app_header(
    ui: &mut Ui,
    t: &Tokens,
    project_name: &mut String,
    is_editing: &mut bool,
    status: Option<&SaveStatusView<'_>>,
    account_id: impl Hash + std::fmt::Debug,
    account: &AccountSlot<'_>,
) -> AppHeaderActions {
    app_header_with(
        ui,
        t,
        project_name,
        is_editing,
        status,
        account_id,
        account,
        &crate::studio::account::AccountExtras::default(),
    )
}

/// [`app_header`] whose account slot carries the billing extras: the usage
/// ring left of the chip, the plan line in the menu, the attention dot.
pub fn app_header_with(
    ui: &mut Ui,
    t: &Tokens,
    project_name: &mut String,
    is_editing: &mut bool,
    status: Option<&SaveStatusView<'_>>,
    account_id: impl Hash + std::fmt::Debug,
    account: &AccountSlot<'_>,
    extras: &crate::studio::account::AccountExtras<'_>,
) -> AppHeaderActions {
    let mut actions = AppHeaderActions::default();
    let height = t.header_height;
    let account_width = std::cell::Cell::new(0.0);
    crate::components::layout::app_header(
        ui,
        t,
        &account_id,
        |ui| {
            let back = icon_button(
                ui,
                t,
                crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_LEFT),
                t.space_6,
                t.text_2,
            );
            crate::a11y::describe(&back, egui::Role::Button, "Back");
            if back.clicked() {
                actions.back = true;
            }
            ui.add_space(t.space_2);

            // Brand block: the "App icon" lockup (dark tile + mark).
            // The mark itself carries the wordmark in the design, so
            // no system-font label is rendered alongside.
            crate::brand::brand_tile(ui, t.control_md);

            // Divider `|`.
            ui.add_space(t.space_3);
            let (sep_rect, _) =
                ui.allocate_exact_size(vec2(t.stroke, height - t.space_5), Sense::hover());
            ui.painter().line_segment(
                [sep_rect.center_top(), sep_rect.center_bottom()],
                Stroke::new(t.stroke, t.border),
            );
            ui.add_space(t.space_3);
        },
        |ui| {
            // Budget the row before drawing it (see `header_budget` for the
            // shrink order). The slot keeps its room, so it is never
            // overlapped or pushed off; the name and status give way.
            let sp = ui.spacing().item_spacing.x;
            let avail = ui.available_width();
            let (acct_full, acct_least) =
                crate::studio::account::slot_widths_with(ui, t, account, sp, extras);
            let status_gap = t.space_2 + sp;
            let full_label = status.and_then(|v| v.label);
            let short_label = full_label.map(short_status_label);
            let status_widths = status.map(|v| {
                let w = |label: Option<&str>| {
                    save_status_target_width(ui, t, &SaveStatusView { label, ..*v })
                };
                [w(full_label), w(short_label), w(None)]
            });
            let budget = header_budget(avail, status_gap, acct_full, acct_least, status_widths);
            account_width.set(budget.account_w);
            let shown: Option<SaveStatusView<'_>> = status.and_then(|v| match budget.step {
                StatusStep::Full => Some(*v),
                StatusStep::Short => Some(SaveStatusView {
                    label: short_label,
                    ..*v
                }),
                StatusStep::GlyphOnly => Some(SaveStatusView { label: None, ..*v }),
                StatusStep::Hidden => None,
            });
            // What the status will occupy this frame: the larger of its
            // settled width and what it drew last frame (it fades).
            let status_budget = shown.as_ref().map_or(0.0, |v| {
                let target = save_status_target_width(ui, t, v);
                let drawn =
                    save_status_drawn_width(ui, t, "app_header_status", v.tone).unwrap_or(target);
                target.max(drawn) + status_gap
            });
            let name_cap =
                (avail - status_budget - budget.account_w - sp).clamp(0.0, t.panel_width);
            // Too little room for even "a…": the name is not drawn.
            let show_name = name_cap >= NAME_HIDE;
            if !show_name {
                // nothing to draw
            } else if *is_editing {
                let resp = ui.add(
                    crate::keyboard::guard_enter(
                        ui.ctx(),
                        egui::TextEdit::singleline(project_name),
                    )
                    .clip_text(true)
                    .desired_width(name_cap.min(260.0))
                    .margin(egui::Margin::symmetric(
                        (t.space_2) as i8,
                        (t.space_1) as i8,
                    )),
                );
                crate::a11y::node(&resp, |n| n.set_label("Project name"));
                crate::focus::ring(ui, t, &resp);
                if resp.lost_focus() {
                    *is_editing = false;
                    if !crate::keyboard::composing(ui.ctx())
                        && ui.input(|i| i.key_pressed(egui::Key::Enter))
                        && !project_name.trim().is_empty()
                    {
                        actions.renamed = true;
                    }
                } else if !resp.has_focus() {
                    resp.request_focus();
                }
            } else {
                let galley = crate::studio::account::elided_galley(
                    ui,
                    project_name.as_str(),
                    TextStyle::Body.resolve(ui.style()),
                    t.text_2,
                    name_cap,
                );
                let (rect, resp) =
                    ui.allocate_exact_size(crate::focus::target(t, galley.size()), Sense::click());
                crate::focus::ring(ui, t, &resp);
                resp.widget_info(|| {
                    crate::a11y::labeled(egui::Role::Button, true, project_name.as_str())
                });
                ui.painter().galley(rect.min, galley, t.text_2);
                if resp.clicked() {
                    *is_editing = true;
                }
            }

            if let Some(view) = shown.as_ref() {
                ui.add_space(t.space_2);
                // What is left once the slot's room is kept: the status
                // is clamped to it, so a sharp resize mid-fade cannot push
                // it over the slot or out of the window. Under the glyph's
                // own width it is not drawn this frame.
                let room = ui.available_width() - budget.account_w - sp;
                if room >= save_status_width(t, view.tone, 0.0, 0.0) {
                    actions.status_response = Some(save_status_with(
                        ui,
                        t,
                        "app_header_status",
                        view,
                        full_label,
                        room,
                    ));
                }
            }
        },
        |ui| {
            let out = crate::studio::account::account_slot_with(
                ui,
                t,
                &account_id,
                account,
                account_width.get(),
                extras,
            );
            actions.account = out.action;
            actions.open_billing = out.open_billing;
            actions.usage_response = out.usage;
        },
    );

    actions
}

#[cfg(all(test, feature = "testing"))]
mod short_status_label_tests {
    use super::short_status_label;

    /// Real labels: cut only at an explicit break; otherwise the full label
    /// is the short form (a word cut must not change the meaning).
    #[test]
    fn only_an_explicit_break_shortens_a_label() {
        crate::testing::both(|| {
            for full in [
                "Saved on this computer",
                "Not saving to your account",
                "A change wasn't added",
                "Saved",
            ] {
                assert_eq!(short_status_label(full), full, "{full}");
            }
            assert_eq!(short_status_label("Offline, your work is safe"), "Offline");
            assert_eq!(short_status_label("Sync paused: sign in"), "Sync paused");
            assert_eq!(short_status_label("Offline — your work is safe"), "Offline");
            assert_eq!(
                short_status_label(", odd"),
                ", odd",
                "an empty head is no short form"
            );
            crate::testing::picture(
                "studio/only_an_explicit_break_shortens_a_label",
                [360.0, 100.0],
                |ui, t| {
                    crate::studio::save_status(
                        ui,
                        t,
                        "status",
                        &crate::studio::SaveStatusView {
                            glyph: crate::icons::ph::CLOUD_CHECK,
                            label: Some(short_status_label("Offline, your work is safe")),
                            tone: crate::studio::SaveTone::Neutral,
                            busy: false,
                        },
                    );
                },
            );
        });
    }
}
