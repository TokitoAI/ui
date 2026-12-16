use super::DataDensity;
use crate::{
    a11y,
    components::{text_button, ButtonKind},
    theme, Tokens,
};
use egui::{text::LayoutJob, FontId, Id, Response, RichText, Role, Ui};
use std::{
    ops::{Range, RangeInclusive},
    sync::{Arc, LazyLock},
};
use syntect::{
    easy::ScopeRangeIterator,
    parsing::{ParseState, Scope, ScopeStack, SyntaxSet},
    util::LinesWithEndings,
};

// Cache semantic ranges only. Theme switches can recolor a cached block without
// reparsing the source, and the order of tokens never determines their ink.
#[derive(Clone, Copy)]
enum SyntaxRole {
    Plain,
    Keyword,
    String,
    Comment,
    Type,
    Function,
    Number,
    Punctuation,
}

impl SyntaxRole {
    fn color(self, t: &Tokens) -> egui::Color32 {
        let c = &t.colors;
        match self {
            Self::Plain => c.foreground,
            Self::Keyword => c.violet,
            Self::String => c.success,
            Self::Comment => c.muted_foreground,
            Self::Type => c.info,
            Self::Function => c.primary,
            Self::Number => c.warning,
            Self::Punctuation => c.subtle_foreground,
        }
    }

    fn from_scopes(stack: &ScopeStack) -> Self {
        use SyntaxRole::*;
        static RULES: LazyLock<Vec<(Scope, SyntaxRole)>> = LazyLock::new(|| {
            [
                ("comment", Comment),
                ("punctuation.definition.comment", Comment),
                ("string", String),
                ("punctuation.definition.string", String),
                ("constant.character.escape", String),
                ("constant.numeric", Number),
                ("constant.language", Keyword),
                ("keyword.operator", Punctuation),
                ("keyword", Keyword),
                ("storage.type.primitive", Type),
                ("storage", Keyword),
                ("entity.name.function", Function),
                ("support.function", Function),
                ("variable.function", Function),
                ("entity.name.type", Type),
                ("entity.name.class", Type),
                ("support.type", Type),
                ("support.class", Type),
                ("punctuation", Punctuation),
            ]
            .into_iter()
            .map(|(scope, role)| (Scope::new(scope).expect("static syntax scope"), role))
            .collect()
        });
        stack
            .as_slice()
            .iter()
            .rev()
            .find_map(|scope| {
                RULES
                    .iter()
                    .find(|(prefix, _)| prefix.is_prefix_of(*scope))
                    .map(|(_, role)| *role)
            })
            .unwrap_or(Plain)
    }
}

type Spans = Arc<[(Range<usize>, SyntaxRole)]>;
#[derive(Default)]
struct CodeParser;

impl CodeParser {
    fn parse(source: &str, language: &str) -> Option<Spans> {
        static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);
        let syntax = SYNTAXES
            .find_syntax_by_name(language)
            .or_else(|| SYNTAXES.find_syntax_by_token(language))?;
        let mut state = ParseState::new(syntax);
        let mut stack = ScopeStack::new();
        let mut spans = Vec::new();
        let mut offset = 0;
        for line in LinesWithEndings::from(source) {
            let operations = state.parse_line(line, &SYNTAXES).ok()?;
            for (range, op) in ScopeRangeIterator::new(&operations, line) {
                stack.apply(op).ok()?;
                if !range.is_empty() {
                    spans.push((
                        offset + range.start..offset + range.end,
                        SyntaxRole::from_scopes(&stack),
                    ));
                }
            }
            offset += line.len();
        }
        Some(spans.into())
    }
}

impl egui::cache::ComputerMut<(&str, &str), Spans> for CodeParser {
    fn compute(&mut self, (source, language): (&str, &str)) -> Spans {
        Self::parse(source, language).unwrap_or_default()
    }
}
type CodeCache = egui::cache::FrameCache<Spans, CodeParser>;

#[must_use]
#[non_exhaustive]
pub struct CodeBlock<'a> {
    name: &'a str,
    source: &'a str,
    language: &'a str,
    filename: &'a str,
    wrap: bool,
    line_numbers: bool,
    highlight_lines: &'a [RangeInclusive<usize>],
    copyable: bool,
    max_height: f32,
    density: DataDensity,
}
impl<'a> CodeBlock<'a> {
    pub fn new(name: &'a str, source: &'a str) -> Self {
        Self {
            name,
            source,
            language: "",
            filename: "",
            wrap: false,
            line_numbers: false,
            highlight_lines: &[],
            copyable: true,
            max_height: f32::INFINITY,
            density: DataDensity::Default,
        }
    }
    setters!(
        language: &'a str,
        filename: &'a str,
        wrap: bool,
        line_numbers: bool,
        highlight_lines: &'a [RangeInclusive<usize>],
        copyable: bool,
        max_height: f32,
        density: DataDensity,
    );
}
#[must_use]
pub struct CodeResponse {
    pub response: Response,
    pub copy_requested: bool,
}

/// Highlight the complete source first, so multiline comments and strings
/// retain their context. Marked lines are one-based, like the gutter.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::components::*;
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let _ = code_block(ui,&t,"sample",CodeBlock::new("Example","fn main() {}").language("rs"));
/// # });
/// ```
pub fn code_block(
    ui: &mut Ui,
    t: &Tokens,
    id: impl std::hash::Hash + std::fmt::Debug,
    opts: CodeBlock<'_>,
) -> CodeResponse {
    let id = ui.make_persistent_id(id);
    let mut copy_requested = false;
    let response = a11y::group(ui, id, Role::Code, opts.name, |ui| {
        a11y::node_by_id(ui.ctx(), ui.unique_id(), |n| {
            n.set_value(opts.source);
            n.set_description(format!("{} {}", opts.filename, opts.language));
        });
        egui::Frame::new()
            .fill(t.colors.card)
            .stroke((t.sizes.stroke, t.colors.border))
            .corner_radius(t.radius.rounding_md())
            .inner_margin(opts.density.pad(t))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if opts.copyable || !opts.filename.is_empty() || !opts.language.is_empty() {
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), t.sizes.control_sm),
                        theme::horizontal(ui.ctx(), egui::Align::Center),
                        |ui| {
                            if opts.copyable {
                                let copied = ui.data(|d| d.get_temp::<Id>(id.with("copy")))
                                    == Some(Id::unique(opts.source));
                                let r = ui
                                    .add_enabled_ui(!opts.source.is_empty(), |ui| {
                                        text_button(
                                            ui,
                                            t,
                                            ButtonKind::Secondary,
                                            if copied { "Copied" } else { "Copy" },
                                            t.sizes.control_sm,
                                        )
                                    })
                                    .inner;
                                a11y::button(&r, "Copy code");
                                if r.clicked() {
                                    ui.ctx().copy_text(opts.source.into());
                                    ui.data_mut(|d| {
                                        d.insert_temp(id.with("copy"), Id::unique(opts.source))
                                    });
                                    copy_requested = true;
                                }
                                a11y::announce(
                                    ui.ctx(),
                                    id.with("live"),
                                    egui::accesskit::Live::Polite,
                                    if copied || copy_requested {
                                        "Copy requested"
                                    } else {
                                        ""
                                    },
                                );
                            }
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!("{}  {}", opts.filename, opts.language))
                                        .color(t.colors.muted_foreground),
                                )
                                .truncate(),
                            );
                        },
                    );
                    ui.separator();
                }
                let font = FontId::monospace(t.typography.mono);
                let spans = ui.memory_mut(|m| {
                    m.caches
                        .cache::<CodeCache>()
                        .get((opts.source, opts.language))
                        .clone()
                });
                let mut section = 0;
                let mut offset = 0;
                let digits = opts.source.lines().count().to_string().len();
                let owner = id.with("viewport");
                let (previous, limit) = ui
                    .data(|d| d.get_temp::<(egui::Vec2, egui::Vec2)>(owner))
                    .unwrap_or_default();
                let focused = ui.memory(|m| m.has_focus(owner));
                let mut area = egui::ScrollArea::new([!opts.wrap, true]);
                if focused && !crate::keyboard::composing(ui.ctx()) {
                    let mut offset = previous;
                    let step = t.sizes.control_sm;
                    let page = opts.max_height.min(ui.available_height()).max(step);
                    let moved = ui.input_mut(|i| {
                        let mut take = |key| i.consume_key(egui::Modifiers::NONE, key);
                        use egui::Key;
                        if take(Key::ArrowUp) {
                            offset.y -= step
                        } else if take(Key::ArrowDown) {
                            offset.y += step
                        } else if take(Key::ArrowLeft) {
                            offset.x -= step
                        } else if take(Key::ArrowRight) {
                            offset.x += step
                        } else if take(Key::PageUp) {
                            offset.y -= page
                        } else if take(Key::PageDown) {
                            offset.y += page
                        } else if take(Key::Home) {
                            offset.y = 0.
                        } else if take(Key::End) {
                            offset.y = limit.y
                        } else {
                            return false;
                        }
                        true
                    });
                    if moved {
                        ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                        area = area.scroll_offset(offset.max(egui::Vec2::ZERO).min(limit));
                    }
                }
                let scrolled = area
                    .id_salt(id.with("code"))
                    .max_height(opts.max_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        // Source order and the line-number gutter stay LTR in both locales.
                        ui.spacing_mut().item_spacing.y = 0.;
                        for (i, line) in opts.source.split('\n').enumerate() {
                            let mut out = LayoutJob::default();
                            let end = offset + line.len();
                            while let Some((range, role)) = spans.get(section) {
                                let lo = range.start.max(offset);
                                let hi = range.end.min(end);
                                if hi > lo {
                                    let fmt = egui::TextFormat::simple(font.clone(), role.color(t));
                                    out.append(&opts.source[lo..hi], 0., fmt);
                                }
                                if range.end > end {
                                    break;
                                }
                                section += 1;
                            }
                            if out.text.is_empty() {
                                out = LayoutJob::simple_singleline(
                                    if line.is_empty() { " " } else { line }.into(),
                                    font.clone(),
                                    t.colors.foreground,
                                );
                            }
                            offset = end + 1;
                            let marked = opts.highlight_lines.iter().any(|r| r.contains(&(i + 1)));
                            egui::Frame::new()
                                .fill(if marked {
                                    t.colors.primary_soft
                                } else {
                                    t.colors.card
                                })
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.with_layout(
                                        egui::Layout::left_to_right(egui::Align::TOP),
                                        |ui| {
                                            if opts.line_numbers {
                                                let number = ui.add(
                                                    egui::Label::new(
                                                        RichText::new(format!(
                                                            "{:>digits$}",
                                                            i + 1
                                                        ))
                                                        .font(font.clone())
                                                        .color(t.colors.muted_foreground),
                                                    )
                                                    .selectable(false),
                                                );
                                                a11y::node(&number, |n| n.set_hidden());
                                            }
                                            ui.add(
                                                egui::Label::new(out).selectable(true).wrap_mode(
                                                    if opts.wrap {
                                                        egui::TextWrapMode::Wrap
                                                    } else {
                                                        egui::TextWrapMode::Extend
                                                    },
                                                ),
                                            );
                                        },
                                    );
                                });
                        }
                    });
                let limit =
                    (scrolled.content_size - scrolled.inner_rect.size()).max(egui::Vec2::ZERO);
                ui.data_mut(|d| d.insert_temp(owner, (scrolled.state.clamped_offset(), limit)));
                let viewport = ui.interact(
                    scrolled.inner_rect,
                    owner,
                    egui::Sense::focusable_noninteractive(),
                );
                a11y::describe(&viewport, Role::ScrollView, opts.name);
                crate::focus::ring(ui, &viewport);
            });
    })
    .response;
    CodeResponse {
        response,
        copy_requested,
    }
}
