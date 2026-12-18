//! The egui app: the page's state and the frame loop.
use egui::{Context, Frame, Ui};
use tokito_ui::components::ScrollAreaExt as _;
use tokito_ui::components::{self as c, CivilDate};
use tokito_ui::{theme, Tokens};

use crate::catalog::{BlockId, States};
use crate::content::Content;
use crate::demos::Demos;
use crate::host;
use crate::layout::Cx;
use crate::sections::{self, scroll_target_id};
use crate::widgets::focus_exit::end_stop;
use crate::widgets::{nav_sheet, take_go};

/// What the page is started with.
pub struct Options {
    /// The section to open at, or empty for the top.
    pub section: String,
    /// The saved theme choice, an index into `content::THEME_CHOICES`.
    pub theme: usize,
    /// The reader prefers reduced motion.
    pub reduced_motion: bool,
    /// The reader prefers more contrast.
    pub high_contrast: bool,
    /// The date the date pickers open on.
    pub today: CivilDate,
}

/// The theme the page is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeState {
    /// An index into `content::THEME_CHOICES`: System, Dark, Light, High-contrast dark, High-contrast light.
    pub choice: usize,
    /// The corner radius the reader chose, in points, over the preset's.
    pub radius: Option<f32>,
    /// When the choice is System, use the high-contrast pair.
    pub high_contrast: bool,
    /// Transitions jump to their end.
    pub reduced_motion: bool,
}

impl ThemeState {
    /// `base` with this state's radius and motion.
    fn build(&self, base: Tokens) -> Tokens {
        let mut tokens = base;
        if let Some(radius) = self.radius {
            tokens.radius.md = radius;
        }
        tokens.motion.reduced = self.reduced_motion;
        tokens
    }

    /// Installs this theme on `ctx`.
    pub fn install(&self, ctx: &Context) {
        match self.choice {
            1 => theme::apply(ctx, &self.build(Tokens::dark())),
            2 => theme::apply(ctx, &self.build(Tokens::light())),
            3 => theme::apply(ctx, &self.build(Tokens::high_contrast_dark())),
            4 => theme::apply(ctx, &self.build(Tokens::high_contrast_light())),
            _ if self.high_contrast => theme::follow_system(
                ctx,
                &self.build(Tokens::high_contrast_dark()),
                &self.build(Tokens::high_contrast_light()),
            ),
            _ => theme::follow_system(
                ctx,
                &self.build(Tokens::dark()),
                &self.build(Tokens::light()),
            ),
        }
        if self.reduced_motion {
            ctx.all_styles_mut(|style| {
                style.animation_time = 0.0;
                style.scroll_animation = egui::style::ScrollAnimation::none();
            });
        }
    }
}

/// Everything the sections show and change.
pub struct Page {
    /// The words.
    pub content: Content,
    /// The family demos.
    pub demos: Demos,
    /// The Dashboard block in the hero.
    pub hero_block: States,
    /// The blocks section's states.
    pub blocks: States,
    /// The block the viewer shows.
    pub block: BlockId,
    /// The family tab that is open, an index into `FAMILIES`.
    pub family: usize,
    /// The FAQ's open items.
    pub faq: c::AccordionState,
    /// The page's toasts.
    pub toasts: c::ToastStack,
    /// The theme.
    pub theme: ThemeState,
    /// Whether the hero's quick start code is open.
    pub quick_start_code: bool,
}

impl Page {
    fn new(options: &Options) -> Self {
        Page {
            content: Content::build(),
            demos: Demos::new(options.today),
            hero_block: States::default(),
            blocks: States::default(),
            block: BlockId::ALL[0],
            family: 0,
            faq: c::AccordionState::single(Some("faq-0".into())),
            toasts: c::ToastStack::default(),
            theme: ThemeState {
                choice: options.theme,
                radius: None,
                high_contrast: options.high_contrast,
                reduced_motion: options.reduced_motion,
            },
            quick_start_code: false,
        }
    }
}

/// Frames a scroll to a section is repeated for, while the layout above it settles.
const SETTLE_FRAMES: u8 = 3;

/// The landing page.
pub struct SiteApp {
    /// What the sections show.
    pub page: Page,
    applied: Option<ThemeState>,
    nav_open: bool,
    go: Option<String>,
    /// The section the page is settling on and how many more frames to keep it in view. The fonts
    /// arrive a frame after the first, so the text above a section changes height and a single
    /// scroll would land short.
    settling: Option<(String, u8)>,
    frames: u32,
}

impl SiteApp {
    /// Sets up fonts and the theme on `ctx` and returns the page.
    pub fn new(ctx: &Context, options: Options) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "Inter".into(),
            egui::FontData::from_static(include_bytes!("../../src/assets/InterVar.ttf")).into(),
        );
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "Inter".into());
        theme::add_phosphor(&mut fonts);
        ctx.set_fonts(fonts);
        let go = (!options.section.is_empty()).then(|| options.section.clone());
        let page = Page::new(&options);
        SiteApp {
            page,
            applied: None,
            nav_open: false,
            go,
            settling: None,
            frames: 0,
        }
    }

    /// Scrolls to `section` in the next frame.
    pub fn go_to(&mut self, section: &str) {
        self.go = Some(section.to_owned());
    }

    /// How many frames have run.
    pub fn frames(&self) -> u32 {
        self.frames
    }

    fn sync_theme(&mut self, ctx: &Context) {
        if self.applied != Some(self.page.theme) {
            if self
                .applied
                .is_some_and(|a| a.choice != self.page.theme.choice)
            {
                host::save_theme(self.page.theme.choice);
            }
            self.page.theme.install(ctx);
            self.applied = Some(self.page.theme);
        }
    }
}

impl SiteApp {
    /// Draws one frame into `ui`, which covers the whole window.
    pub fn show(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if let Some(go) = take_go(&ctx) {
            self.go = Some(go);
        }
        self.sync_theme(&ctx);
        let t = theme::tokens(&ctx);
        let cx = Cx::new(&t, ctx.content_rect().width());
        self.page.toasts.set_durations(&t);

        let header = sections::header::show(ui, &cx, self.page.theme.choice);
        if let Some(choice) = header.theme {
            self.page.theme.choice = choice;
        }
        self.nav_open |= header.menu;

        if let Some(go) = self.go.take() {
            host::set_hash(&go);
            self.settling = Some((go, SETTLE_FRAMES));
        }
        if let Some((go, left)) = self.settling.take() {
            ctx.data_mut(|d| d.insert_temp(scroll_target_id(), go.clone()));
            ctx.request_repaint();
            self.settling = left.checked_sub(1).map(|left| (go, left));
        }
        egui::CentralPanel::default()
            .frame(Frame::new().fill(t.colors.background))
            .show(ui, |ui| {
                // The scroll area keeps this much clear above a section it scrolls to, so the page has none.
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show_themed(ui, &t, |ui| {
                        sections::hero::show(ui, &cx, &mut self.page);
                        sections::stats::show(ui, &cx, &self.page);
                        sections::why::show(ui, &cx, &self.page);
                        sections::components::show(ui, &cx, &mut self.page);
                        sections::blocks::show(ui, &cx, &mut self.page);
                        sections::theming::show(ui, &cx, &mut self.page);
                        sections::accessibility::show(ui, &cx, &self.page);
                        sections::compare::show(ui, &cx, &self.page);
                        sections::install::show(ui, &cx, &self.page);
                        sections::testing::show(ui, &cx, &self.page);
                        sections::faq::show(ui, &cx, &mut self.page);
                        sections::cta::show(ui, &cx, &self.page);
                        sections::footer::show(ui, &cx, &self.page);
                    });
            });
        ctx.data_mut(|d| d.remove_temp::<String>(scroll_target_id()));

        nav_sheet(&ctx, &cx, &mut self.nav_open);
        let _ = c::toaster(
            &ctx,
            &t,
            "site-toaster",
            &mut self.page.toasts,
            c::Toaster::new("Notifications"),
        );
        // The end stop comes after the sheet and the toasts, so Tab reaches them before it leaves
        // the page.
        end_stop(&ctx, self.nav_open);

        self.frames += 1;
        if self.frames == 2 {
            host::ready();
        }
    }
}
