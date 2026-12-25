//! The suggestion card: an AI-proposed batch of edits the reader approves.
//!
//! Reach for [`suggestion_card`] when an assistant proposes several changes and
//! the reader must choose which to apply. The card draws the batch, a status
//! badge and the Apply and Discard buttons. It never applies anything itself:
//! it reports a [`SuggestionCardAction`] and the host decides. The host owns
//! the [`SuggestionCardStatus`]; the card owns only the per-row selection in
//! [`SuggestionCardState`].
use crate::components::*;
use crate::studio::labels::{fill, StudioLabels};
use crate::tokens::Tokens;
use egui::{Align, Response, RichText, Sense, Stroke, Ui};

// ---------------------------------------------------------------------------
// suggestion_card
// ---------------------------------------------------------------------------

/// Lifecycle of a [`suggestion_card`], drives status badge styling + which
/// footer buttons are enabled.
///
/// The caller owns this state and updates it in response to user interaction
/// (Apply / Discard) and to drift events from the document layer (stale-on-
/// apply rejection).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum SuggestionCardStatus {
    /// User has not acted yet; Apply / Discard buttons are live.
    Pending,
    /// Every op in the batch applied successfully.
    AppliedAll,
    /// Some ops applied, others were unchecked before apply.
    AppliedPartial {
        /// How many ops were applied.
        applied: usize,
        /// How many ops the batch held.
        total: usize,
    },
    /// User dismissed the proposal without applying any op.
    Discarded,
    /// Apply was attempted but the underlying document had drifted since
    /// the batch was proposed. The card is now read-only.
    StaleRejected,
    /// Application was refused without document drift. Recovery belongs to
    /// the host's durable failure card; this proposal must not offer Apply.
    ApplyBlocked,
}

/// Per-row state for [`suggestion_card`]. The caller initialises one entry
/// per op (typically `vec![true; ops.len()]`) and the card mutates the
/// selected flag in place as the user toggles per-op checkboxes.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
#[must_use]
pub struct SuggestionCardState {
    /// One entry per op in the batch. `true` means the op will be applied
    /// when the user clicks "Apply selected".
    pub op_selected: Vec<bool>,
    /// Last-hovered op index, reported back to the caller via
    /// [`SuggestionCardAction::HoverOp`] so the host can mirror the hover
    /// state into a canvas highlight without a second pass.
    pub last_hover: Option<usize>,
}

impl SuggestionCardState {
    /// Default state for a batch of `n` ops: all selected, no hover.
    pub fn all_selected(n: usize) -> Self {
        Self {
            op_selected: vec![true; n],
            last_hover: None,
        }
    }
}

/// One op row inside a [`suggestion_card`].
///
/// `summary` is the human-readable description (e.g. `"Add U3 (LM2596) at
/// (120, 140)"`), usually `SchematicEditOp::summary()` upstream.
/// `provenance_label` is the short chip text (e.g. `"AI model"`, `"BOM"`,
/// `"ERC fix"`), typically derived from `EditProvenance` via the host's
/// own label function.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct SuggestionOpRow<'a> {
    /// The text shown on the row, and the accessible name of its checkbox
    /// ("Select {summary}").
    pub summary: &'a str,
    /// The chip text at the end of the row. The chips are drawn only when the
    /// rows of a card do not all share the same non-empty label.
    pub provenance_label: &'a str,
}

impl<'a> SuggestionOpRow<'a> {
    /// A row showing `summary` with the chip text `provenance_label`.
    pub fn new(summary: &'a str, provenance_label: &'a str) -> Self {
        Self {
            summary,
            provenance_label,
        }
    }
}

/// Options for [`suggestion_card_with`].
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
#[must_use]
pub struct SuggestionCardOptions {
    /// The host is applying the batch: both buttons are disabled and the
    /// card reports `busy` to assistive technology.
    pub busy: bool,
}

impl SuggestionCardOptions {
    /// The default options: the host is not applying anything.
    pub fn new() -> Self {
        Self::default()
    }
    /// Set whether the host is applying the batch, which disables both
    /// buttons and marks the card busy.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
}

impl SuggestionCardState {
    /// A batch whose rows start with the given selection.
    pub fn from_selected(selected: Vec<bool>) -> Self {
        Self {
            op_selected: selected,
            last_hover: None,
        }
    }
}

/// Events emitted by [`suggestion_card`] in a single frame. The card never
/// mutates host state beyond the per-row selection flags; everything else
/// is reported back via this enum so the host can decide what to do.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum SuggestionCardAction {
    /// Hover landed on a different op row (or left the card). The host
    /// uses this to highlight the affected element on the canvas.
    HoverOp(Option<usize>),
    /// "Apply selected" pressed. The host reads `state.op_selected` for
    /// the accepted subset.
    ApplySelected,
    /// "Discard all" pressed.
    DiscardAll,
}

/// The "AI proposes, you approve" surface, one bordered card showing a
/// proposed batch of typed edit operations with per-op accept/reject
/// checkboxes and a footer of bulk actions.
///
/// Rendered inline in chat (when the editor agent emits a Suggestion event)
/// and also in the Build review panel. The card is the single primitive
/// every AI mutation surface in Tokito routes through, keeping the apply
/// gate consistent with the spec.
///
/// **Status semantics.** The Apply and Discard buttons are drawn only while
/// `status` is [`SuggestionCardStatus::Pending`]. Other states render as
/// a read-only badge ("Applied", "Applied 2/3", "Discarded", "Stale:
/// schematic changed", "Apply blocked"). The words come from
/// [`StudioLabels`].
///
/// **Per-row vs bulk.** The footer's "Apply selected" applies only the ops
/// whose `state.op_selected[i]` is `true`. The Discard button always
/// discards the whole batch regardless of per-row state.
///
/// **Hover or focus → canvas highlight.** When the user hovers or
/// keyboard-focuses a row, the function
/// returns [`SuggestionCardAction::HoverOp`] with `Some(i)`; when hover
/// leaves every row, the variant carries `None`. Host surfaces use this
/// to flash the affected refdes / net on the canvas, a light substitute for a
/// full ghost preview.
///
/// See [`suggestion_card_with`] for the keys and the accessibility tree.
///
/// ```
/// use tokito_ui::studio::{
///     suggestion_card, SuggestionCardAction, SuggestionCardState, SuggestionCardStatus,
///     SuggestionOpRow,
/// };
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let ops = [
///     SuggestionOpRow::new("Add U3 (LM2596) at (120, 140)", "BOM"),
///     SuggestionOpRow::new("Add C7 (100 nF) at (160, 140)", "ERC fix"),
/// ];
/// // Keep this state between frames: it holds which rows are ticked.
/// let mut state = SuggestionCardState::all_selected(ops.len());
/// match suggestion_card(ui, &t, "Add a regulator", SuggestionCardStatus::Pending, &ops, &mut state) {
///     Some(SuggestionCardAction::ApplySelected) => { /* apply the rows ticked in `state` */ }
///     Some(SuggestionCardAction::DiscardAll) => { /* drop the whole batch */ }
///     _ => {}
/// }
/// # });
/// ```
pub fn suggestion_card(
    ui: &mut Ui,
    t: &Tokens,
    header: &str,
    status: SuggestionCardStatus,
    ops: &[SuggestionOpRow<'_>],
    state: &mut SuggestionCardState,
) -> Option<SuggestionCardAction> {
    suggestion_card_with(
        ui,
        t,
        header,
        status,
        ops,
        state,
        SuggestionCardOptions::default(),
    )
}

/// [`suggestion_card`] with [`SuggestionCardOptions`].
///
/// With `options.busy` set, both buttons are disabled and Apply shows its busy
/// state.
///
/// # Keyboard
///
/// Tab moves between the row checkboxes and then the Apply and Discard buttons;
/// Space toggles a focused checkbox and Space or Enter presses a focused button.
/// These are egui's own keys. Applying is only ever a button press: no
/// shortcut applies a batch (the approval gate in the AI harness). Focusing a
/// row checkbox reports `HoverOp` as hovering does, so a keyboard user sees the
/// same canvas highlight.
///
/// # Accessibility
///
/// The card is a `Role::Group` named by `header` and described by its status
/// text, and it reports busy while `options.busy` is set. The rows are a
/// `Role::List` named "Proposed changes" ([`StudioLabels`]).
/// While the status is `Pending`, each row checkbox is named "Select
/// {summary}" and reports checked or not; it is disabled while busy. Once the
/// status is anything else the rows are read-only: they draw no checkbox and
/// report a plain label named by the summary. The rows then start under the
/// title; after a partial apply they keep the checkbox's width, where an
/// applied row draws its check mark. Only after a partial apply
/// (`AppliedPartial`) do the rows differ: a selected row (one that applied) is
/// drawn in the foreground colour and an unselected one (not applied) in the
/// muted colour. In every other status all rows use the foreground colour.
/// So that colour is not the only cue, an applied row also draws a check mark
/// where the checkbox was, and each row of a partial apply is described as
/// "Applied" or "Not applied" ([`StudioLabels`]).
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let ops = [SuggestionOpRow::new("Add U3 (LM2596)", "BOM")];
/// let mut state = SuggestionCardState::all_selected(1);
/// let action = suggestion_card_with(
///     ui, &t, "Add a regulator", SuggestionCardStatus::Pending, &ops, &mut state,
///     SuggestionCardOptions::new().busy(false),
/// );
/// assert!(action.is_none() || matches!(action, Some(SuggestionCardAction::HoverOp(_))));
/// # });
/// ```
pub fn suggestion_card_with(
    ui: &mut Ui,
    t: &Tokens,
    header: &str,
    status: SuggestionCardStatus,
    ops: &[SuggestionOpRow<'_>],
    state: &mut SuggestionCardState,
    options: SuggestionCardOptions,
) -> Option<SuggestionCardAction> {
    // Defensive: keep per-row state in sync with the ops slice the caller
    // passed this frame. Callers that mutate the batch shouldn't have to
    // reach into op_selected manually.
    if state.op_selected.len() != ops.len() {
        state.op_selected.resize(ops.len(), true);
    }

    let mut action: Option<SuggestionCardAction> = None;
    let interactive = matches!(status, SuggestionCardStatus::Pending);
    let mut hover_this_frame: Option<usize> = None;

    let card_id = ui.scope_id().with(("suggestion_card", header));
    let labels = StudioLabels::get(ui.ctx());
    let status_text = status_text(&status, &labels);
    let busy = options.busy;
    egui::Frame::new()
        .fill(t.colors.card)
        .corner_radius(t.radius.rounding_md())
        .inner_margin(egui::Margin::same((t.spacing.s4) as i8))
        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
        .show(ui, |ui| {
            crate::a11y::group(ui, card_id, egui::Role::Group, header, |ui| {
                let node = ui.unique_id();
                crate::a11y::node_by_id(ui.ctx(), node, |n| {
                    n.set_description(status_text.clone());
                    if busy {
                        n.set_busy();
                    }
                });
                // Header row: the status badge at the end, then the title in
                // what is left, cut with "…" on a narrow card so the badge
                // never draws over it.
                crate::theme::row(ui, |ui| {
                    ui.with_layout(
                        crate::theme::horizontal_end(ui.ctx(), Align::Center),
                        |ui| {
                            suggestion_status_badge(ui, t, &status, &labels);
                            ui.with_layout(
                                crate::theme::horizontal(ui.ctx(), Align::Center),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(header)
                                                .strong()
                                                .color(t.colors.foreground),
                                        )
                                        .truncate(),
                                    );
                                },
                            );
                        },
                    );
                });
                ui.add_space(t.spacing.s2);

                // Per-row chips only earn their place when they DIFFER across rows
                // (e.g. a partial apply: some "Applied", some "Skipped"). When every
                // row carries the same label it just parrots the header status badge
                // in a noisy, far-floating column, drop it entirely.
                let distinct_labels: std::collections::HashSet<&str> = ops
                    .iter()
                    .map(|o| o.provenance_label)
                    .filter(|s| !s.is_empty())
                    .collect();
                let show_row_badges = distinct_labels.len() > 1;

                // Op rows.
                crate::a11y::group(
                    ui,
                    card_id.with("ops"),
                    egui::Role::List,
                    &labels.proposed_changes,
                    |ui| {
                        for (i, op) in ops.iter().enumerate() {
                            let (row_resp, focused) = render_op_row(
                                ui,
                                t,
                                i,
                                op,
                                &mut state.op_selected[i],
                                interactive,
                                interactive && !busy,
                                matches!(status, SuggestionCardStatus::AppliedPartial { .. }),
                                show_row_badges,
                                &labels,
                            );
                            if row_resp.hovered() || focused {
                                hover_this_frame = Some(i);
                            }
                        }
                    },
                );

                if interactive && !ops.is_empty() {
                    ui.add_space(t.spacing.s2);
                    ui.separator();
                    ui.add_space(t.spacing.s2);
                }

                // Footer: Apply selected / Discard all.
                if interactive {
                    crate::theme::row(ui, |ui| {
                        let applied_count = state.op_selected.iter().filter(|b| **b).count();
                        let apply_enabled = applied_count > 0;

                        let apply_label = if applied_count == ops.len() || applied_count == 0 {
                            labels.apply_selected.clone()
                        } else {
                            fill(
                                &labels.apply_selected_count,
                                &[
                                    ("n", &applied_count.to_string()),
                                    ("total", &ops.len().to_string()),
                                ],
                            )
                        };

                        let apply_kind = if apply_enabled {
                            ButtonKind::Primary
                        } else {
                            ButtonKind::Secondary
                        };
                        let apply_state = ButtonState {
                            enabled: apply_enabled && !busy,
                            busy,
                            ..ButtonState::default()
                        };
                        let apply = text_button_state(
                            ui,
                            t,
                            apply_kind,
                            ButtonSize::Sm,
                            &apply_label,
                            apply_state,
                        );
                        if apply.clicked() && apply_enabled {
                            action = Some(SuggestionCardAction::ApplySelected);
                        }

                        let discard_state = ButtonState {
                            enabled: !busy,
                            ..ButtonState::default()
                        };
                        let discard = text_button_state(
                            ui,
                            t,
                            ButtonKind::Secondary,
                            ButtonSize::Sm,
                            &labels.discard_all,
                            discard_state,
                        );
                        if discard.clicked() {
                            action = Some(SuggestionCardAction::DiscardAll);
                        }
                    });
                }
            })
        });

    // Report hover change.
    if hover_this_frame != state.last_hover {
        state.last_hover = hover_this_frame;
        if action.is_none() {
            action = Some(SuggestionCardAction::HoverOp(hover_this_frame));
        }
    }

    action
}

/// One op row: checkbox + summary, and, only when `show_badge` is set, a
/// right-justified provenance/status chip. The chip uses the existing
/// [`badge`] primitive so it picks up the same border / fill / typography as
/// elsewhere. `show_badge` is false when every row shares the same label, so
/// the card doesn't repeat the header status on every line.
fn render_op_row(
    ui: &mut Ui,
    t: &Tokens,
    _index: usize,
    op: &SuggestionOpRow<'_>,
    selected: &mut bool,
    draw_checkbox: bool,
    enabled: bool,
    partial_apply: bool,
    show_badge: bool,
    labels: &StudioLabels,
) -> (Response, bool) {
    // Reserve a horizontal row, allocate the whole strip as a hoverable
    // sense rect so we can report hover even when the user moves between
    // the checkbox and the label.
    let row_height = t.sizes.control_compact;
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), row_height), Sense::hover());

    let mut focused = false;
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        crate::theme::row(ui, |ui| {
            let inset_row = draw_checkbox || partial_apply;
            if inset_row {
                ui.add_space(t.spacing.half);
            }
            if draw_checkbox {
                // Per-row checkbox (egui's native, cheap; the bespoke
                // tokito_ui::checkbox is heavier-weight than needed here).
                let cb = ui.add_enabled(enabled, egui::Checkbox::new(selected, ""));
                crate::a11y::node(&cb, |n| {
                    n.set_label(crate::a11y::name(&fill(
                        &labels.select_change,
                        &[("summary", op.summary)],
                    )))
                });
                crate::focus::ring(ui, &cb);
                focused = cb.has_focus();
            } else {
                // A read-only row starts at the card's text edge, under the
                // title. After a partial apply it keeps the checkbox's width
                // for the check mark.
                if partial_apply {
                    // An egui checkbox is at least `interact_size.y` square,
                    // and the row puts `item_spacing.x` after each widget.
                    let spacing = ui.spacing();
                    let side = spacing.interact_size.y.max(spacing.icon_width);
                    let (inset, _) = ui.allocate_exact_size(
                        egui::vec2(side, spacing.interact_size.y),
                        Sense::hover(),
                    );
                    // A row that applied carries a check mark, so the state
                    // is not carried by colour alone.
                    if *selected {
                        ui.painter().text(
                            inset.center(),
                            egui::Align2::CENTER_CENTER,
                            crate::icons::ph::CHECK,
                            crate::icons::font(t.sizes.icon_sm),
                            t.colors.success,
                        );
                    }
                }
            }
            if inset_row {
                ui.add_space(t.spacing.s2);
            }
            // After a partial apply, the selected rows are the ones that
            // applied and the others turn muted. No other status dims a row.
            let ink = if !partial_apply || *selected {
                t.colors.foreground
            } else {
                t.colors.muted_foreground
            };
            let summary = ui.label(RichText::new(op.summary).color(ink));
            if partial_apply {
                let state = if *selected {
                    &labels.row_applied
                } else {
                    &labels.row_not_applied
                };
                crate::a11y::node(&summary, |n| n.set_description(state.clone()));
            }
            if show_badge && !op.provenance_label.is_empty() {
                ui.with_layout(
                    crate::theme::horizontal_end(ui.ctx(), Align::Center),
                    |ui| {
                        badge(ui, t, op.provenance_label);
                    },
                );
            }
        });
    });

    (response, focused)
}

fn status_text(status: &SuggestionCardStatus, labels: &StudioLabels) -> String {
    match status {
        SuggestionCardStatus::Pending => labels.status_pending.clone(),
        SuggestionCardStatus::AppliedAll => labels.status_applied.clone(),
        SuggestionCardStatus::AppliedPartial { applied, total } => fill(
            &labels.status_applied_count,
            &[("n", &applied.to_string()), ("total", &total.to_string())],
        ),
        SuggestionCardStatus::Discarded => labels.status_discarded.clone(),
        SuggestionCardStatus::StaleRejected => labels.status_stale.clone(),
        SuggestionCardStatus::ApplyBlocked => labels.status_blocked.clone(),
    }
}

fn suggestion_status_badge(
    ui: &mut Ui,
    t: &Tokens,
    status: &SuggestionCardStatus,
    labels: &StudioLabels,
) {
    let text = match status {
        SuggestionCardStatus::AppliedPartial { applied, total } => fill(
            &labels.status_applied_fraction,
            &[("n", &applied.to_string()), ("total", &total.to_string())],
        ),
        other => status_text(other, labels),
    };
    status_badge(ui, t, status_kind(status), None, &text);
}

/// The tone of the status pill: success once applied, a warning when the
/// batch went stale, danger when applying is blocked, and info otherwise.
fn status_kind(status: &SuggestionCardStatus) -> BannerKind {
    match status {
        SuggestionCardStatus::Pending | SuggestionCardStatus::Discarded => BannerKind::Info,
        SuggestionCardStatus::AppliedAll | SuggestionCardStatus::AppliedPartial { .. } => {
            BannerKind::Success
        }
        SuggestionCardStatus::StaleRejected => BannerKind::Warning,
        SuggestionCardStatus::ApplyBlocked => BannerKind::Danger,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_status_has_its_own_tone() {
        for (status, kind) in [
            (SuggestionCardStatus::Pending, BannerKind::Info),
            (SuggestionCardStatus::AppliedAll, BannerKind::Success),
            (
                SuggestionCardStatus::AppliedPartial {
                    applied: 1,
                    total: 2,
                },
                BannerKind::Success,
            ),
            (SuggestionCardStatus::Discarded, BannerKind::Info),
            (SuggestionCardStatus::StaleRejected, BannerKind::Warning),
            (SuggestionCardStatus::ApplyBlocked, BannerKind::Danger),
        ] {
            assert_eq!(status_kind(&status), kind, "{status:?}");
        }
    }
}
