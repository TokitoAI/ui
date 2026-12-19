//! The studio header bar: back button, brand mark, project name, save status
//! and account slot.
//!
//! Reach for [`studio_header`] at the top of an editor window. It budgets its
//! row so a narrow window drops the least important part first, and it
//! reports what happened as an [`AppHeaderActions`] value. Use
//! [`studio_header_with`] when the account slot also shows billing extras, and
//! [`studio_header_with_presence`] to show who else is in the design.
use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{vec2, Response, Sense, Stroke, TextStyle, Ui};
use std::hash::Hash;

use super::*;

// ---------------------------------------------------------------------------
// studio_header
// ---------------------------------------------------------------------------

/// Actions emitted by [`studio_header`] in a single frame.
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
    /// The [`save_status()`] widget's response when a status was passed:
    /// `status_response.clicked()` is the "popover requested" signal, and
    /// the response is the trigger to hand to [`popover`].
    pub status_response: Option<Response>,
    /// The account menu's plan line was clicked ([`studio_header_with`]).
    pub open_billing: bool,
    /// The usage ring's response, when it was drawn ([`studio_header_with`]).
    pub usage_response: Option<Response>,
    /// What was chosen in the presence stack, when one was passed
    /// ([`studio_header_with_presence`]).
    pub presence: Option<PresenceAction>,
}

/// A shorter form of a status label, cut only at an explicit break (a comma,
/// a colon, an en or em dash): "Offline, your work is safe" becomes
/// "Offline". With no break the short form is the label itself, because
/// cutting at a space would change the meaning ("Saved on this computer"
/// must not become "Saved"). Fixed per label, so a resize never changes the
/// text mid-fade.
pub(crate) fn short_status_label(label: &str) -> &str {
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

/// How much of the presence stack the header shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PresenceStep {
    /// Up to `presence.max_visible` avatars, then "+N".
    Full,
    /// One avatar, then "+N".
    Compact,
}

/// What the header gives each part, decided from settled widths only (so the
/// choice is stable while a status fades).
#[derive(Clone, Copy, Debug)]
struct HeaderBudget {
    step: StatusStep,
    /// Width kept for the account slot.
    account_w: f32,
    /// How much of the presence stack is shown.
    presence: PresenceStep,
    /// Width kept for the stack and its gap (0.0 with no stack).
    presence_w: f32,
}

/// Decide the header's shrink order for `avail` points: the project name is
/// elided down to `studio.project_name_min_width`; then the presence stack
/// goes compact (one avatar and "+N"); then the account chip collapses; then
/// the status label shortens, then goes; then the name shrinks below its
/// minimum down to hidden; then the status glyph goes. The presence stack
/// never goes below compact. The slot's room is reserved first, and every
/// other part is clamped to what remains.
fn header_budget(
    t: &Tokens,
    avail: f32,
    gap: f32,
    account_full: f32,
    account_least: f32,
    status_widths: Option<[f32; 3]>,   // full, short, glyph-only
    presence_widths: Option<[f32; 2]>, // full, compact; each with its gap
) -> HeaderBudget {
    let status_w = |step: StatusStep| match (step, status_widths) {
        (StatusStep::Full, Some(w)) => w[0] + gap,
        (StatusStep::Short, Some(w)) => w[1] + gap,
        (StatusStep::GlyphOnly, Some(w)) => w[2] + gap,
        _ => 0.0,
    };
    let presence_w = |p: PresenceStep| match (p, presence_widths) {
        (PresenceStep::Full, Some(w)) => w[0],
        (PresenceStep::Compact, Some(w)) => w[1],
        _ => 0.0,
    };
    let need = |step: StatusStep, account: f32, p: PresenceStep| {
        t.studio.project_name_min_width + gap + status_w(step) + account + presence_w(p)
    };
    let mut step = if status_widths.is_some() {
        StatusStep::Full
    } else {
        StatusStep::Hidden
    };
    let mut presence = PresenceStep::Full;
    let mut account_w = account_full;
    let mut deficit = need(step, account_w, presence) - avail;
    if deficit > 0.0 && presence_widths.is_some() {
        presence = PresenceStep::Compact;
        deficit = need(step, account_w, presence) - avail;
    }
    if deficit > 0.0 {
        account_w = (account_full - deficit).max(account_least);
        deficit = need(step, account_w, presence) - avail;
    }
    while deficit > 0.0 && matches!(step, StatusStep::Full | StatusStep::Short) {
        // A label with no short form goes straight from full to the glyph.
        step = match (step, status_widths) {
            (StatusStep::Full, Some(w)) if w[1] < w[0] => StatusStep::Short,
            _ => StatusStep::GlyphOnly,
        };
        deficit = need(step, account_w, presence) - avail;
    }
    // The name may now shrink below its minimum, down to nothing; only if
    // that is still not enough does the status glyph go.
    deficit -= t.studio.project_name_min_width;
    if deficit > 0.0 && step != StatusStep::Hidden {
        step = StatusStep::Hidden;
    }
    HeaderBudget {
        step,
        account_w,
        presence,
        presence_w: presence_w(presence),
    }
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
/// elided down to 80 pt; then the account chip collapses (its name, then the
/// org); then the status label shortens ("Offline, your work is safe" becomes
/// "Offline") and then goes, leaving the glyph; then the project name shrinks
/// below 80 pt, and is not drawn at all under 24 pt; last, the status glyph
/// goes. The label is cut at fixed steps from settled widths, so resizing
/// never restarts its fade; the full text stays the accessible label.
///
/// The brand block paints the Tokito mark (via [`crate::brand_mark`]); the
/// mark itself carries the wordmark, so no system-font label is rendered.
///
/// # Keyboard
///
/// Tab visits the back button, the project name, the save status and the
/// account controls in that order. Space or Enter on the project name starts
/// editing, as a click does; in the field Enter commits a non-empty name
/// (not while an input method is composing) and Escape leaves the field, so
/// `renamed` stays `false`. The other controls take Space or Enter as any
/// egui button does.
///
/// # Accessibility
///
/// The bar is a `Role::Banner` named "Project controls" (a
/// [`StudioLabels`] entry). The back button is a
/// `Role::Button` named "Back". The project name is a `Role::Button` named by
/// the project name; while editing it is a text field labelled "Project name".
/// The save status is described on [`save_status()`].
///
/// ```
/// use tokito_ui::{icons, studio::{studio_header, AccountSlot, SaveStatusView, SaveTone}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// // Keep these between frames.
/// let mut name = String::from("Bench supply");
/// let mut editing = false;
/// let status = SaveStatusView::new(icons::ph::CLOUD_CHECK, Some("Saved"), SaveTone::Neutral, false);
/// let actions = studio_header(
///     ui, &t, &mut name, &mut editing, Some(&status), "header", &AccountSlot::SignedOut,
/// );
/// if actions.back {
///     // leave the project
/// }
/// if actions.renamed {
///     // persist `name`
/// }
/// # });
/// ```
pub fn studio_header(
    ui: &mut Ui,
    t: &Tokens,
    project_name: &mut String,
    is_editing: &mut bool,
    status: Option<&SaveStatusView<'_>>,
    account_id: impl Hash + std::fmt::Debug,
    account: &AccountSlot<'_>,
) -> AppHeaderActions {
    studio_header_with(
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

/// [`studio_header`] whose account slot carries the billing extras: the usage
/// ring left of the chip, the plan line in the menu, the attention dot.
///
/// The keys and the accessibility tree are those of [`studio_header`].
///
/// ```
/// use tokito_ui::studio::{
///     studio_header_with, AccountExtras, AccountSlot, UsageRing,
/// };
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let mut name = String::from("Bench supply");
/// let mut editing = false;
/// let mut extras = AccountExtras::default();
/// extras.usage = Some(UsageRing::for_window(58, false, false));
/// let actions = studio_header_with(
///     ui, &t, &mut name, &mut editing, None, "header", &AccountSlot::Gear, &extras,
/// );
/// if let Some(ring) = &actions.usage_response {
///     let _usage_clicked = ring.clicked();
/// }
/// # });
/// ```
pub fn studio_header_with(
    ui: &mut Ui,
    t: &Tokens,
    project_name: &mut String,
    is_editing: &mut bool,
    status: Option<&SaveStatusView<'_>>,
    account_id: impl Hash + std::fmt::Debug,
    account: &AccountSlot<'_>,
    extras: &crate::studio::account::AccountExtras<'_>,
) -> AppHeaderActions {
    studio_header_with_presence(
        ui,
        t,
        project_name,
        is_editing,
        status,
        account_id,
        account,
        extras,
        &PresenceStack::new(&[]),
    )
}

/// [`studio_header_with`] with the people in the design: a presence stack
/// left of the account slot (and left of its usage ring). The person's choice
/// comes back in [`AppHeaderActions::presence`]. A narrow header shows one
/// avatar and "+N" before the account chip collapses. An empty stack takes
/// no room, and the header is then exactly [`studio_header_with`]'s.
///
/// ```
/// use tokito_ui::studio::{
///     studio_header_with_presence, AccountExtras, AccountSlot, PresenceMember,
///     PresenceStack,
/// };
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let s = t.studio.presence.slots;
/// let members = [
///     PresenceMember::person(1, "Afnan Khan", s[1]),
///     PresenceMember::person(2, "Ada Lovelace", s[0]),
/// ];
/// let mut name = String::from("Bench supply");
/// let mut editing = false;
/// let actions = studio_header_with_presence(
///     ui, &t, &mut name, &mut editing, None, "header", &AccountSlot::Gear,
///     &AccountExtras::default(), &PresenceStack::new(&members),
/// );
/// if let Some(action) = actions.presence {
///     // Jump or follow the person it names.
///     let _ = action;
/// }
/// # });
/// ```
pub fn studio_header_with_presence(
    ui: &mut Ui,
    t: &Tokens,
    project_name: &mut String,
    is_editing: &mut bool,
    status: Option<&SaveStatusView<'_>>,
    account_id: impl Hash + std::fmt::Debug,
    account: &AccountSlot<'_>,
    extras: &crate::studio::account::AccountExtras<'_>,
    presence: &PresenceStack<'_>,
) -> AppHeaderActions {
    let mut actions = AppHeaderActions::default();
    let presence_room = std::cell::Cell::new(0.0_f32);
    let presence_step = std::cell::Cell::new(PresenceStep::Full);
    let height = t.sizes.header_height;
    let account_width = std::cell::Cell::new(0.0);
    let labels = crate::studio::labels::StudioLabels::get(ui.ctx());
    crate::components::layout::app_header(
        ui,
        t,
        &account_id,
        &labels.project_controls,
        |ui| {
            let back = icon_button(
                ui,
                t,
                crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_LEFT),
                t.spacing.s6,
                t.colors.subtle_foreground,
            );
            crate::a11y::describe(&back, egui::Role::Button, &labels.back);
            if back.clicked() {
                actions.back = true;
            }
            ui.add_space(t.spacing.s2);

            // Brand block: the "App icon" lockup (dark tile + mark).
            // The mark itself carries the wordmark in the design, so
            // no system-font label is rendered alongside.
            crate::brand::brand_tile(ui, t.sizes.control_md);

            // Divider `|`.
            ui.add_space(t.spacing.s3);
            let (sep_rect, _) =
                ui.allocate_exact_size(vec2(t.sizes.stroke, height - t.spacing.s5), Sense::hover());
            ui.painter().line_segment(
                [sep_rect.center_top(), sep_rect.center_bottom()],
                Stroke::new(t.sizes.stroke, t.colors.border),
            );
            ui.add_space(t.spacing.s3);

            // The name and status share the leading row with the brand. Budget
            // from the divider to the far edge, reserving the account slot
            // before drawing either label (see `header_budget`).
            let sp = ui.spacing().item_spacing.x;
            let avail = ui.available_width();
            let (acct_full, acct_least) =
                crate::studio::account::slot_widths_with(ui, t, account, sp, extras);
            let status_gap = t.spacing.s2 + sp;
            let full_label = status.and_then(|v| v.label);
            let short_label = full_label.map(short_status_label);
            let status_widths = status.map(|v| {
                let w = |label: Option<&str>| {
                    save_status_target_width(ui, t, &SaveStatusView { label, ..*v })
                };
                [w(full_label), w(short_label), w(None)]
            });
            let presence_gap = t.studio.presence.header_gap + sp;
            let compact_w = presence_stack_width(t, presence, 1);
            let presence_widths = (compact_w > 0.0).then(|| {
                [
                    presence_stack_width(t, presence, t.studio.presence.max_visible) + presence_gap,
                    compact_w + presence_gap,
                ]
            });
            let budget = header_budget(
                t,
                avail,
                status_gap,
                acct_full,
                acct_least,
                status_widths,
                presence_widths,
            );
            account_width.set(budget.account_w);
            presence_room.set(budget.presence_w);
            presence_step.set(budget.presence);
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
                let drawn = save_status_drawn_width(ui, t, "studio_header_status", v.tone)
                    .unwrap_or(target);
                target.max(drawn) + status_gap
            });
            let name_cap = (avail - status_budget - budget.account_w - budget.presence_w - sp)
                .clamp(0.0, t.sizes.panel_width);
            // Too little room for three glyphs and the ellipsis: a fragment like
            // "A v…" says nothing, so the name is not drawn at all.
            let hide_width = {
                let font = TextStyle::Body.resolve(ui.style());
                let widest = ui.fonts_mut(|f| {
                    f.layout_no_wrap("MMM…".to_owned(), font, egui::Color32::PLACEHOLDER)
                        .size()
                        .x
                });
                widest.max(t.studio.project_name_hide_width)
            };
            let show_name = name_cap >= hide_width;
            if !show_name {
                // nothing to draw
            } else if *is_editing {
                let resp = ui.add(
                    crate::keyboard::guard_enter(
                        ui.ctx(),
                        egui::TextEdit::singleline(project_name),
                    )
                    .clip_text(true)
                    .desired_width(name_cap.min(t.studio.project_name_max_width))
                    .margin(egui::Margin::symmetric(
                        (t.spacing.s2) as i8,
                        (t.spacing.s1) as i8,
                    )),
                );
                crate::a11y::node(&resp, |n| n.set_label(labels.project_name.clone()));
                crate::focus::ring(ui, &resp);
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
                // The editor pads its text by this much; the label does the
                // same, so starting a rename moves nothing.
                let pad = vec2(t.spacing.s2, t.spacing.s1);
                let galley = crate::studio::account::elided_galley(
                    ui,
                    project_name.as_str(),
                    TextStyle::Body.resolve(ui.style()),
                    t.colors.subtle_foreground,
                    (name_cap - 2.0 * pad.x).max(0.0),
                );
                let (rect, resp) = ui.allocate_exact_size(
                    crate::focus::target(t, galley.size() + 2.0 * pad),
                    Sense::click(),
                );
                crate::focus::ring(ui, &resp);
                resp.widget_info(|| {
                    crate::a11y::labelled(egui::Role::Button, true, project_name.as_str())
                });
                let pos = rect.center() - galley.size() / 2.0;
                ui.painter().galley(pos, galley, t.colors.subtle_foreground);
                if resp.clicked() {
                    *is_editing = true;
                }
            }

            if let Some(view) = shown.as_ref() {
                ui.add_space(t.spacing.s2);
                // What is left once the slot's room is kept: the status
                // is clamped to it, so a sharp resize mid-fade cannot push
                // it over the slot or out of the window. Under the glyph's
                // own width it is not drawn this frame.
                let room = ui.available_width() - budget.account_w - budget.presence_w - sp;
                if room >= save_status_width(t, view.tone, 0.0, 0.0) {
                    actions.status_response = Some(save_status_with(
                        ui,
                        t,
                        "studio_header_status",
                        view,
                        full_label,
                        room,
                    ));
                }
            }
        },
        |_| {},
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
            if presence_room.get() > 0.0 {
                ui.add_space(t.studio.presence.header_gap);
                let max_visible = match presence_step.get() {
                    PresenceStep::Full => t.studio.presence.max_visible,
                    PresenceStep::Compact => 1,
                };
                let id = ui.make_persistent_id((&account_id, "presence"));
                actions.presence = presence_stack_limited(ui, t, id, presence, max_visible).action;
            }
        },
    );

    actions
}
