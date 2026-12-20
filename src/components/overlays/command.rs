//! Command: a search field over a filtered, grouped list of commands, in the
//! manner of cmdk. [`Command`] is the inline panel, [`CommandDialog`] puts it
//! in a palette dialog opened with [`command_shortcut_pressed`].
//!
//! The field keeps keyboard focus. The list is a listbox whose highlight is
//! virtual: Up and Down move it, Enter runs the highlighted command.
use super::engine::modal::{ModalPlacement, ModalSurface};
use super::engine::{surface_frame, DismissReason, InitialFocus, MaxHeight, Open, Surface};
use super::listbox::{self, Flow, NavKeys, OptionSpec};
use super::*;
use crate::a11y;
use crate::icons;
use crate::tokens::Tokens;
use egui::{
    accesskit::Live, pos2, vec2, Align, Color32, Context, Id, Key, Margin, Modifiers, Role, Sense,
    Ui, UiBuilder,
};
use std::hash::Hash;

/// How a [`Command`] or [`Combobox`] narrows its items to a query.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ComboFilter {
    /// Keep items whose label or keywords contain the query, in their order.
    Contains,
    /// Keep items whose label or keywords start with the query, in their order.
    Prefix,
    /// Score items (exact, then prefix, then word start, then substring, then
    /// subsequence) and sort best first.
    Fuzzy,
    /// Keep every item. The caller filters.
    None,
}

/// Weight of a keyword match against the same match on the label.
const KEYWORD_WEIGHT: f32 = 0.9;

/// How well `query` matches `label` or one of `keywords`, or `None` for no
/// match. An empty query matches everything.
pub(super) fn match_score(
    filter: ComboFilter,
    query: &str,
    label: &str,
    keywords: &[&str],
) -> Option<f32> {
    let query = query.trim().to_lowercase();
    if query.is_empty() || filter == ComboFilter::None {
        return Some(1.0);
    }
    std::iter::once(label)
        .chain(keywords.iter().copied())
        .enumerate()
        .filter_map(|(i, text)| {
            let text = text.to_lowercase();
            let score = match filter {
                ComboFilter::Contains => text.contains(&query).then_some(1.0),
                ComboFilter::Prefix => text.starts_with(&query).then_some(1.0),
                _ => fuzzy(&query, &text),
            };
            score.map(|s| if i == 0 { s } else { s * KEYWORD_WEIGHT })
        })
        .reduce(f32::max)
}

fn word_start(chars: &[char], i: usize) -> bool {
    i == 0 || !chars[i - 1].is_alphanumeric()
}

/// Exact 1.0; prefix above 0.9; a match at a word start above 0.7; any
/// substring above 0.5; a subsequence below 0.5, better when dense and
/// when it lands on word starts (initials).
fn fuzzy(query: &str, text: &str) -> Option<f32> {
    if query == text {
        return Some(1.0);
    }
    let q: Vec<char> = query.chars().collect();
    let s: Vec<char> = text.chars().collect();
    if q.len() > s.len() {
        return None;
    }
    if text.starts_with(query) {
        return Some(0.9 + 0.09 * q.len() as f32 / s.len() as f32);
    }
    let at = (0..=s.len() - q.len()).find(|&i| s[i..i + q.len()] == q[..] && word_start(&s, i));
    if let Some(i) = at {
        return Some(0.8 - 0.1 * i as f32 / s.len() as f32);
    }
    if let Some(i) = (0..=s.len() - q.len()).find(|&i| s[i..i + q.len()] == q[..]) {
        return Some(0.6 - 0.1 * i as f32 / s.len() as f32);
    }
    let mut hits = Vec::with_capacity(q.len());
    let mut next = 0;
    for (i, c) in s.iter().enumerate() {
        if next < q.len() && *c == q[next] {
            hits.push(i);
            next += 1;
        }
    }
    if next < q.len() {
        return None;
    }
    let span = hits[hits.len() - 1] - hits[0] + 1;
    let density = q.len() as f32 / span as f32;
    let initials = hits.iter().filter(|&&i| word_start(&s, i)).count() as f32 / q.len() as f32;
    Some(0.1 + 0.25 * density + 0.15 * initials)
}

/// One command in a [`Command`] list.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct CommandItem<'a> {
    /// What [`CommandResponse::selected`] reports. Stable and unique.
    pub key: &'a str,
    /// The row's text. It is also the accessible name and what the query
    /// matches.
    pub label: &'a str,
    /// A Phosphor glyph before the label.
    pub icon: Option<&'a str>,
    /// A muted shortcut hint at the end of the row.
    pub shortcut: Option<&'a str>,
    /// Extra words the query can match.
    pub keywords: &'a [&'a str],
    /// Dim the row and make it impossible to choose.
    pub disabled: bool,
}

impl<'a> CommandItem<'a> {
    /// A command reported as `key` and listed as `label`.
    pub fn new(key: &'a str, label: &'a str) -> Self {
        Self {
            key,
            label,
            icon: None,
            shortcut: None,
            keywords: &[],
            disabled: false,
        }
    }
    /// Set a Phosphor glyph to draw before the label.
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }
    /// Set a muted shortcut hint to draw at the end of the row. It only
    /// displays the text; it does not bind the key.
    pub fn shortcut(mut self, text: &'a str) -> Self {
        self.shortcut = Some(text);
        self
    }
    /// Set extra words that the query can match besides the label.
    pub fn keywords(mut self, words: &'a [&'a str]) -> Self {
        self.keywords = words;
        self
    }
    /// Set whether the command is disabled.
    pub fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
}

#[derive(Clone, Debug)]
struct Rec {
    key: String,
    label: String,
    icon: Option<String>,
    shortcut: Option<String>,
    keywords: Vec<String>,
    disabled: bool,
    group: Option<usize>,
}

#[derive(Clone, Debug)]
enum Entry {
    Item(Rec),
    Separator,
}

/// Collects the groups and commands of a [`Command`]. The closure that fills
/// it runs every pass, before anything is drawn, so a filtered list never
/// shows an unfiltered frame.
#[derive(Default)]
pub struct CommandUi {
    entries: Vec<Entry>,
    headings: Vec<String>,
    group: Option<usize>,
}

impl CommandUi {
    /// A labelled group of commands. Groups that match nothing are hidden.
    pub fn group(&mut self, heading: &str, add: impl FnOnce(&mut CommandUi)) {
        let outer = self.group;
        self.headings.push(heading.to_owned());
        self.group = Some(self.headings.len() - 1);
        add(self);
        self.group = outer;
    }

    /// A command. It is chosen by Enter while highlighted, or by a click, and
    /// reported through [`CommandResponse::selected`].
    pub fn item(&mut self, item: CommandItem<'_>) {
        self.entries.push(Entry::Item(Rec {
            key: item.key.to_owned(),
            label: item.label.to_owned(),
            icon: item.icon.map(str::to_owned),
            shortcut: item.shortcut.map(str::to_owned),
            keywords: item.keywords.iter().map(|k| (*k).to_owned()).collect(),
            disabled: item.disabled,
            group: self.group,
        }));
    }

    /// A hairline between groups. Hidden while a query narrows the list.
    pub fn separator(&mut self) {
        self.entries.push(Entry::Separator);
    }
}

/// What a [`Command`] did this pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub struct CommandResponse {
    /// The key of the command chosen this pass.
    pub selected: Option<String>,
    /// The key of the highlighted command.
    pub highlighted: Option<String>,
    /// The query changed this pass, by typing or by Escape.
    pub query_changed: bool,
}

/// An inline command palette: a search field and a list of commands.
///
/// The `show` closure adds groups and commands through a [`CommandUi`] every
/// frame. The query is the caller's `String`, so it can be read, preset or
/// cleared from outside. Matching uses [`ComboFilter::Fuzzy`] unless set, and
/// while the query narrows the list, the best matches come first.
///
/// # Keyboard
///
/// The search field keeps focus and the list highlight is virtual.
///
/// - Down and Up move the highlight. Ctrl+N and Ctrl+J also move down, Ctrl+P
///   and Ctrl+K move up. Home, End, Page Up and Page Down jump. The highlight
///   stops at the ends unless [`Command::loop_navigation`] is on, and skips
///   disabled commands.
/// - Enter chooses the highlighted command and reports its key in
///   [`CommandResponse::selected`].
/// - Escape clears a non-empty query and keeps focus in the field.
///
/// # Accessibility
///
/// The field has role `ComboBox`, named by the placeholder. It reports a
/// listbox popup, that it is expanded, the list it controls and the
/// highlighted command as its active descendant. The list has role `ListBox`,
/// named by [`Command::label`] ("Suggestions" by default), and is busy while
/// [`Command::loading`] is on. Each command is a `ListBoxOption`, and each
/// group is a `Group` named by its heading. When nothing matches, the empty
/// text is announced politely.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::{Command, CommandItem};
/// let t = tokito_ui::Tokens::dark();
/// let mut query = String::new();
/// let response = Command::new("palette", &mut query)
///     .placeholder("Type a command")
///     .show(ui, &t, |c| {
///         c.group("File", |c| {
///             c.item(CommandItem::new("new", "New file").shortcut("Ctrl+N"));
///             c.item(CommandItem::new("open", "Open"));
///         });
///     });
/// assert!(response.selected.is_none());
/// # });
/// ```
#[must_use]
pub struct Command<'a> {
    id: Id,
    query: &'a mut String,
    placeholder: &'a str,
    label: &'a str,
    filter: ComboFilter,
    wrap: bool,
    empty_text: &'a str,
    loading: bool,
    max_height: Option<MaxHeight>,
    width: Option<f32>,
    framed: bool,
    labels: PickerLabels,
}

impl<'a> Command<'a> {
    /// A palette keyed by `id`, which must be stable and unique, with the
    /// search text kept in `query`.
    pub fn new(id: impl Hash + std::fmt::Debug, query: &'a mut String) -> Self {
        Self {
            id: Id::unique(id),
            query,
            placeholder: "Search",
            label: "Suggestions",
            filter: ComboFilter::Fuzzy,
            wrap: false,
            empty_text: "No results.",
            loading: false,
            max_height: None,
            width: None,
            framed: true,
            labels: PickerLabels::default(),
        }
    }
    /// The words the list shows and announces. Defaults to English.
    pub fn labels(mut self, labels: PickerLabels) -> Self {
        self.labels = labels;
        self
    }
    /// Set the text shown in the empty field. `"Search"` by default.
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = text;
        self
    }
    /// The accessible name of the list.
    pub fn label(mut self, text: &'a str) -> Self {
        self.label = text;
        self
    }
    /// Set how the query narrows the commands. [`ComboFilter::Fuzzy`] unless
    /// set.
    pub fn filter(mut self, filter: ComboFilter) -> Self {
        self.filter = filter;
        self
    }
    /// Wrap from the last command to the first and back (cmdk `loop`).
    pub fn loop_navigation(mut self, yes: bool) -> Self {
        self.wrap = yes;
        self
    }
    /// Set the text shown when no command matches. `"No results."` by
    /// default.
    pub fn empty_text(mut self, text: &'a str) -> Self {
        self.empty_text = text;
        self
    }
    /// Show a spinner row and mark the list busy.
    pub fn loading(mut self, yes: bool) -> Self {
        self.loading = yes;
        self
    }
    /// The tallest the list grows before it scrolls.
    pub fn max_height(mut self, height: MaxHeight) -> Self {
        self.max_height = Some(height);
        self
    }
    /// Set the panel width in points. By default the panel fills the width it is
    /// given.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    /// Draw the panel's own border and fill (on by default; a dialog turns it off).
    pub fn framed(mut self, yes: bool) -> Self {
        self.framed = yes;
        self
    }

    /// The id of the search field, so a surface can focus it on open.
    pub(super) fn input_id(&self) -> Id {
        self.id.with("input")
    }

    /// Draw the panel. `add` adds the groups and commands through the
    /// [`CommandUi`] it is given, and runs every pass.
    pub fn show(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add: impl FnOnce(&mut CommandUi),
    ) -> CommandResponse {
        if let Some(w) = self.width {
            ui.set_width(w);
        }
        if !self.framed {
            return self.panel(ui, t, add);
        }
        let frame = egui::Frame::new()
            .fill(t.colors.popover)
            .stroke(egui::Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
            .corner_radius(t.radius.rounding_md());
        frame.show(ui, |ui| self.panel(ui, t, add)).inner
    }

    fn panel(self, ui: &mut Ui, t: &Tokens, add: impl FnOnce(&mut CommandUi)) -> CommandResponse {
        let ctx = ui.ctx().clone();
        let input_id = self.input_id();
        let list_id = self.id.with("list");
        let mut out = CommandResponse::default();

        // Take the keys the field would otherwise read.
        let owns = ctx.memory(|m| m.has_focus(input_id));
        let (mut nav, mut activate) = (None, false);
        if owns {
            nav = listbox::take_nav(
                &ctx,
                NavKeys {
                    home_end: true,
                    page: true,
                    vim: true,
                },
            );
            if !crate::keyboard::composing(&ctx) {
                activate = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            }
        }
        let had = owns || ctx.memory(|m| m.had_focus_last_frame(input_id));
        if had
            && !self.query.is_empty()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.query.clear();
            out.query_changed = true;
            ctx.memory_mut(|m| m.request_focus(input_id));
        }

        let before = self.query.clone();
        let field = input_row(ui, t, input_id, self.query, self.placeholder);
        if *self.query != before {
            out.query_changed = true;
        }
        if out.query_changed {
            listbox::reset(&ctx, list_id);
        }

        let mut ui_rec = CommandUi::default();
        add(&mut ui_rec);
        let rows = visible(&ui_rec, self.query, self.filter);
        let max_h = match self.max_height {
            Some(MaxHeight::Px(h)) => h,
            _ => super::overlay_tokens(&ctx).command_list_height,
        };
        let list = listbox::begin(&ctx, list_id, nav, activate);
        let mut flat: Vec<&Rec> = Vec::new();
        let node = ui
            .scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                a11y::group(ui, list_id.with("node"), Role::ListBox, self.label, |ui| {
                    let node = ui.unique_id();
                    ui.add_space(t.spacing.s1);
                    // The rows, and the scroll bar with them, keep off the border.
                    egui::Frame::new()
                        .inner_margin(Margin::symmetric(t.spacing.s1 as i8, 0))
                        .show(ui, |ui| {
                            list.surface(ui, t, max_h, |ui| {
                                draw_rows(
                                    ui,
                                    t,
                                    list,
                                    list_id,
                                    &rows,
                                    &ui_rec,
                                    &mut flat,
                                    !self.query.is_empty(),
                                );
                                if self.loading {
                                    loading_row(ui, t, &self.labels.loading);
                                } else if flat.is_empty() {
                                    empty_state(ui, t, self.empty_text);
                                }
                            });
                        });
                    ui.add_space(t.spacing.s1);
                    node
                })
                .inner
            })
            .inner;
        let empty = flat.is_empty() && !self.loading;
        a11y::announce(
            &ctx,
            self.id.with("empty"),
            Live::Polite,
            if empty { self.empty_text } else { "" },
        );
        let outcome = list.end(&ctx, t, input_id, self.wrap, false);
        a11y::node(&field, |n| {
            n.set_role(Role::ComboBox);
            n.set_expanded(true);
            n.set_has_popup(egui::accesskit::HasPopup::Listbox);
            n.set_label(a11y::name(self.placeholder));
        });
        a11y::set_controls(&ctx, field.id, &[node]);
        if self.loading {
            ctx.accesskit_node_builder(node, |n| n.set_busy());
        }
        if let Some(row) = outcome.highlighted.and_then(|h| outcome.rows.get(h)) {
            a11y::set_selected(&ctx, row.id, true);
        }
        out.highlighted = outcome
            .highlighted
            .and_then(|h| flat.get(h))
            .map(|r| r.key.clone());
        out.selected = outcome
            .picked
            .and_then(|p| flat.get(p))
            .map(|r| r.key.clone());
        if out.selected.is_some() {
            ctx.memory_mut(|m| m.request_focus(input_id));
        }
        out
    }
}

/// One group of rows after filtering.
struct Segment {
    heading: Option<usize>,
    items: Vec<(usize, f32)>,
    separator: bool,
}

/// Filter and order the recorded entries for `query`.
fn visible(rec: &CommandUi, query: &str, filter: ComboFilter) -> Vec<Segment> {
    let narrowing = !query.trim().is_empty();
    let mut segments: Vec<Segment> = Vec::new();
    let mut last_group = None;
    for (i, entry) in rec.entries.iter().enumerate() {
        match entry {
            Entry::Separator => {
                if !narrowing {
                    segments.push(Segment {
                        heading: None,
                        items: Vec::new(),
                        separator: true,
                    });
                }
                last_group = None;
            }
            Entry::Item(r) => {
                let words: Vec<&str> = r.keywords.iter().map(String::as_str).collect();
                let Some(score) = match_score(filter, query, &r.label, &words) else {
                    continue;
                };
                let open_new = !matches!(segments.last(), Some(s) if !s.separator && last_group == Some(r.group));
                if open_new {
                    segments.push(Segment {
                        heading: r.group,
                        items: Vec::new(),
                        separator: false,
                    });
                }
                last_group = Some(r.group);
                segments
                    .last_mut()
                    .expect("just pushed")
                    .items
                    .push((i, score));
            }
        }
    }
    // A separator needs a group of commands on each side.
    let mut kept: Vec<Segment> = Vec::new();
    for s in segments {
        let useful = if s.separator {
            kept.last().is_some_and(|p| !p.separator)
        } else {
            true
        };
        if useful {
            kept.push(s);
        }
    }
    while kept.last().is_some_and(|s| s.separator) {
        kept.pop();
    }
    if narrowing && filter == ComboFilter::Fuzzy {
        for s in &mut kept {
            s.items.sort_by(|a, b| b.1.total_cmp(&a.1));
        }
        kept.sort_by(|a, b| {
            let best = |s: &Segment| s.items.first().map_or(0.0, |i| i.1);
            best(b).total_cmp(&best(a))
        });
    }
    kept
}

#[allow(clippy::too_many_arguments)]
fn draw_rows<'r>(
    ui: &mut Ui,
    t: &Tokens,
    list: listbox::List,
    list_id: Id,
    segments: &[Segment],
    rec: &'r CommandUi,
    flat: &mut Vec<&'r Rec>,
    narrowing: bool,
) {
    let _ = narrowing;
    for (n, seg) in segments.iter().enumerate() {
        if seg.separator {
            menu_separator(ui, t);
            continue;
        }
        let mut rows = |ui: &mut Ui| {
            for &(i, _) in &seg.items {
                let Entry::Item(r) = &rec.entries[i] else {
                    continue;
                };
                list.option(
                    ui,
                    t,
                    OptionSpec {
                        label: &r.label,
                        icon: r.icon.as_deref(),
                        description: None,
                        selected: false,
                        enabled: !r.disabled,
                        check: false,
                        hint: r.shortcut.as_deref(),
                    },
                );
                flat.push(r);
            }
        };
        match seg.heading {
            Some(h) => {
                let heading = rec.headings[h].as_str();
                a11y::group(ui, list_id.with(("group", n)), Role::Group, heading, |ui| {
                    menu_label(ui, t, heading);
                    rows(ui);
                });
            }
            None => rows(ui),
        }
    }
}

pub(super) fn empty_state(ui: &mut Ui, t: &Tokens, text: &str) {
    let (rect, _) = ui.allocate_exact_size(
        vec2(
            ui.available_width(),
            t.spacing.s5 * 2.0 + t.typography.label,
        ),
        Sense::hover(),
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(t.typography.label),
        t.colors.muted_foreground,
    );
}

/// The words a [`Command`], [`CommandDialog`] and [`Combobox`] announce and
/// show.
///
/// ```
/// use tokito_ui::components::overlays::PickerLabels;
/// let mut labels = PickerLabels::default();
/// labels.loading = "Chargement".to_owned();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PickerLabels {
    /// The name and the text of the loading row.
    pub loading: String,
    /// The accessible name of a combobox's chevron button.
    pub toggle_options: String,
}

impl Default for PickerLabels {
    fn default() -> Self {
        let s = |text: &str| text.to_owned();
        Self {
            loading: s("Loading"),
            toggle_options: s("Toggle options"),
        }
    }
}

pub(super) fn loading_row(ui: &mut Ui, t: &Tokens, label: &str) {
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), t.sizes.menu_row_height)),
        Sense::hover(),
    );
    a11y::progress(&response, label, None);
    let flow = Flow::new(rect, crate::theme::is_rtl(ui.ctx()));
    crate::components::actions::paint_spinner(
        ui,
        t,
        pos2(flow.at(t.spacing.s2 + t.spacing.s3 / 2.0), rect.center().y),
        t.spacing.s3,
        t.colors.primary,
    );
    let g = crate::theme::weighted_galley(
        ui,
        label,
        t.typography.label,
        t.typography.weight_regular,
        Color32::PLACEHOLDER,
    );
    let top = rect.center().y - g.size().y / 2.0;
    listbox::paint_galley(
        ui,
        &flow,
        t.spacing.s2 + t.spacing.s3 + t.spacing.s2,
        top,
        g,
        t.colors.muted_foreground,
    );
}

/// The search field: a magnifier, the text and a hairline below, which gives way to the focus ring.
pub(super) fn input_row(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    query: &mut String,
    hint: &str,
) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), t.sizes.control_md)),
        Sense::hover(),
    );
    let rtl = crate::theme::is_rtl(ui.ctx());
    let flow = Flow::new(rect, rtl);
    ui.painter().text(
        pos2(
            flow.at(t.spacing.s3 + t.sizes.icon_md / 2.0),
            rect.center().y,
        ),
        egui::Align2::CENTER_CENTER,
        icons::ph::MAGNIFYING_GLASS,
        icons::font(t.sizes.icon_md),
        t.colors.muted_foreground,
    );
    let start = t.spacing.s3 + t.sizes.icon_md + t.spacing.s2;
    let (left, right) = if flow.at(0.0) == rect.left() {
        (rect.left() + start, rect.right() - t.spacing.s3)
    } else {
        (rect.left() + t.spacing.s3, rect.right() - start)
    };
    let edit_rect = egui::Rect::from_min_max(
        pos2(left, rect.top()),
        pos2(right, rect.bottom() - t.sizes.stroke),
    );
    let mut edit_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(edit_rect)
            .layout(crate::theme::horizontal(ui.ctx(), Align::Center)),
    );
    // Keep the caret clear of the inset ring even when the font's line
    // height reaches its inner edge. Keep the full editor hit target.
    let ring = rect.shrink(t.sizes.stroke + t.spacing.s1);
    let ink = ring.shrink(t.sizes.ring_width + t.sizes.stroke);
    edit_ui.set_clip_rect(edit_rect.intersect(ink).intersect(ui.clip_rect()));
    let edit = crate::keyboard::guard_enter(ui.ctx(), egui::TextEdit::singleline(query))
        .id(id)
        .hint_text(egui::RichText::new(hint).color(t.colors.muted_foreground))
        .frame(egui::Frame::NONE)
        .align(if rtl {
            egui::Align2::RIGHT_CENTER
        } else {
            egui::Align2::LEFT_CENTER
        })
        .desired_width(edit_rect.width());
    let response = edit_ui.add(edit);
    if crate::focus::is_focus_visible(ui, &response) {
        // Inside the field, clear of the surface's border and the hairline.
        crate::focus::paint_ring_inset(ui, ring, t.radius.rounding_sm());
    } else {
        // The ring marks the edge itself, so a hairline under it would be a second line.
        ui.painter().hline(
            rect.x_range(),
            rect.bottom() - t.sizes.stroke / 2.0,
            egui::Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
        );
    }
    response
}

/// A command palette in a dialog.
///
/// Open it with [`command_shortcut_pressed`]. Escape clears the query, then
/// closes; choosing a command closes it too. The dialog's width is
/// `OverlayTokens::command_width` and its list `command_list_height` tall at most.
///
/// # Keyboard
///
/// Focus moves to the search field when it opens and returns to the widget
/// that had it when it closes. The background is inert and Tab stays inside.
/// The list keys are those of [`Command`]. A press on the backdrop closes it.
///
/// # Accessibility
///
/// The dialog has role `Dialog`, `modal`, named by [`CommandDialog::title`];
/// the field and list are those of [`Command`].
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// use tokito_ui::components::{command_shortcut_pressed, CommandDialog, CommandItem};
/// let t = tokito_ui::Tokens::dark();
/// let (mut open, mut query) = (false, String::new());
/// if command_shortcut_pressed(ctx) {
///     open = true;
/// }
/// let response = CommandDialog::new("palette", &mut open, &mut query)
///     .title("Command palette")
///     .show(ctx, &t, |c| c.item(CommandItem::new("new", "New file")));
/// assert!(response.selected.is_none());
/// # });
/// ```
#[must_use]
pub struct CommandDialog<'a> {
    id: Id,
    open: &'a mut bool,
    command: Command<'a>,
    title: &'a str,
}

impl<'a> CommandDialog<'a> {
    /// A palette dialog keyed by `id`, open while `open` is `true`, with the
    /// search text kept in `query`. The dialog sets `open` to `false` when it
    /// closes itself.
    pub fn new(id: impl Hash + std::fmt::Debug, open: &'a mut bool, query: &'a mut String) -> Self {
        let id = Id::unique(id);
        Self {
            id,
            open,
            command: Command::new(id.with("command"), query).framed(false),
            title: "Command palette",
        }
    }
    /// The dialog's accessible name.
    pub fn title(mut self, text: &'a str) -> Self {
        self.title = text;
        self
    }
    /// Set the text shown in the empty field. See [`Command::placeholder`].
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.command = self.command.placeholder(text);
        self
    }
    /// Set how the query narrows the commands. See [`Command::filter`].
    pub fn filter(mut self, filter: ComboFilter) -> Self {
        self.command = self.command.filter(filter);
        self
    }
    /// Wrap from the last command to the first and back. See
    /// [`Command::loop_navigation`].
    pub fn loop_navigation(mut self, yes: bool) -> Self {
        self.command = self.command.loop_navigation(yes);
        self
    }
    /// Set the text shown when no command matches. See
    /// [`Command::empty_text`].
    pub fn empty_text(mut self, text: &'a str) -> Self {
        self.command = self.command.empty_text(text);
        self
    }
    /// Show a spinner row and mark the list busy. See [`Command::loading`].
    pub fn loading(mut self, yes: bool) -> Self {
        self.command = self.command.loading(yes);
        self
    }
    /// The words the list shows and announces. Defaults to English.
    pub fn labels(mut self, labels: PickerLabels) -> Self {
        self.command = self.command.labels(labels);
        self
    }

    /// Draw the dialog while it is open or animating out. `add` adds the
    /// groups and commands, as for [`Command::show`].
    pub fn show(
        self,
        ctx: &Context,
        t: &Tokens,
        add: impl FnOnce(&mut CommandUi),
    ) -> CommandResponse {
        let Self {
            id,
            open,
            command,
            title,
        } = self;
        let mut out = CommandResponse::default();
        if !*open {
            // Keep the dialog's own state ticking so it can animate out.
            let _ = ModalSurface::new(
                id,
                title,
                egui::Frame::new(),
                palette_placement(ctx, t, 0.0),
            )
            .show(ctx, t, &mut Open::Controlled(open), |_| {});
            return out;
        }
        let input_id = command.input_id();
        // Escape clears a query before it closes the dialog.
        let owns = ctx.memory(|m| m.has_focus(input_id) || m.had_focus_last_frame(input_id));
        if owns
            && !command.query.is_empty()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            command.query.clear();
            out.query_changed = true;
            ctx.memory_mut(|m| m.request_focus(input_id));
        }
        let width = super::overlay_tokens(ctx).command_width;
        let frame = surface_frame(t, Surface::Dialog).inner_margin(Margin::ZERO);
        let placement = palette_placement(ctx, t, width);
        let shown = ModalSurface::new(id, title, frame, placement)
            .initial_focus(InitialFocus::Widget(input_id))
            .close_reason(DismissReason::ItemSelected)
            .show(ctx, t, &mut Open::Controlled(open), |ui| {
                let response = command.show(ui, t, add);
                if response.selected.is_some() {
                    ui.close();
                }
                response
            });
        if let Some(inner) = shown.inner {
            let changed = out.query_changed;
            out = inner;
            out.query_changed |= changed;
        }
        out
    }
}

/// The palette hangs from a line near the top of the screen, so its search
/// field stays where it is while the results come and go.
fn palette_placement(ctx: &Context, t: &Tokens, width: f32) -> ModalPlacement {
    let o = super::overlay_tokens(ctx);
    let field = crate::focus::target(t, vec2(0.0, t.sizes.control_md)).y;
    // The field, the list at its tallest with its padding, and the border.
    let tallest = field + o.command_list_height + t.spacing.s1 * 2.0 + t.sizes.stroke * 2.0;
    ModalPlacement::Top {
        width,
        top_fraction: o.command_top_fraction,
        tallest,
    }
}

/// Whether Cmd/Ctrl+K was pressed. The key is consumed, and nothing happens
/// while any modal is open, so the shortcut never fires under a dialog.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// let mut open = false;
/// if tokito_ui::components::command_shortcut_pressed(ctx) {
///     open = !open;
/// }
/// # let _ = open;
/// # });
/// ```
pub fn command_shortcut_pressed(ctx: &Context) -> bool {
    !any_modal_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::K))
}
