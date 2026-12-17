//! Breakpoints, gutters, measures and the grid. Widths are in points, measured on the page's content
//! rectangle. Every number here is built from the tokens except the breakpoints and the column
//! counts, which no token can express.
use tokito_ui::Tokens;

/// The page width where the tablet layout starts. A media query cannot read tokens, so the CSS
/// takes this value from here.
pub const TABLET_FROM: f32 = 640.0;

/// The page width where the desktop layout starts. Named for the same reason as [`TABLET_FROM`].
pub const DESKTOP_FROM: f32 = 1024.0;

/// The page width from which the header holds the section links. Narrower pages show the menu
/// button instead. The brand, five links, "Text version", the GitHub button and the whole theme
/// select fit from this width: a test measures the select at each width, because below it the
/// select shrinks until it shows one letter. No width may show neither the links nor the button.
pub const NAV_INLINE_FROM: f32 = 1080.0;

/// A width class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bp {
    /// Below [`TABLET_FROM`] points.
    Phone,
    /// [`TABLET_FROM`] to one point under [`DESKTOP_FROM`].
    Tablet,
    /// [`DESKTOP_FROM`] points and up.
    Desktop,
}

/// The measurements one width class uses.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    /// The width class.
    pub bp: Bp,
    /// The width of the whole page.
    pub page: f32,
    /// Space left and right of the container.
    pub gutter: f32,
    /// Space between columns and between stacked blocks.
    pub gap: f32,
    /// Space above and below a section.
    pub pad: f32,
    /// How many grid columns there are.
    pub cols: usize,
    /// The content width: the page less both gutters, at most the container.
    pub width: f32,
    /// The widest the content gets (35 steps of `spacing.s6`, 1120 points by default).
    pub container: f32,
    /// The header height (`s8` plus `s2` on a phone, `s8` plus `s4` elsewhere).
    pub header: f32,
}

impl Layout {
    /// The layout for a page `page` points wide.
    pub fn new(t: &Tokens, page: f32) -> Self {
        let s = &t.spacing;
        let (bp, gutter, gap, pad, cols, header) = if page < TABLET_FROM {
            (Bp::Phone, s.s4, s.s4, s.s8 + s.s2, 4, s.s8 + s.s2)
        } else if page < DESKTOP_FROM {
            (Bp::Tablet, s.s6, s.s4_5, s.s8 + s.s5, 8, s.s8 + s.s4)
        } else {
            (Bp::Desktop, s.s8, s.s5, s.s8 * 2.0, 12, s.s8 + s.s4)
        };
        let container = s.s6 * 35.0;
        Layout {
            bp,
            page,
            gutter,
            gap,
            pad,
            cols,
            width: (page - 2.0 * gutter).clamp(1.0, container),
            container,
            header,
        }
    }

    /// True on a phone.
    pub fn phone(&self) -> bool {
        self.bp == Bp::Phone
    }

    /// True on a desktop.
    pub fn desktop(&self) -> bool {
        self.bp == Bp::Desktop
    }

    /// True when the header holds the section links. When it does not, it holds the menu button.
    pub fn nav_inline(&self) -> bool {
        self.page >= NAV_INLINE_FROM
    }

    /// The width of `span` columns of the content, with the gaps between them.
    pub fn span(&self, span: usize) -> f32 {
        let cols = self.cols as f32;
        let column = (self.width - self.gap * (cols - 1.0)) / cols;
        column * span as f32 + self.gap * (span as f32 - 1.0)
    }

    /// The header height.
    pub fn header(&self) -> f32 {
        self.header
    }

    /// Chooses by width class.
    pub fn pick<T>(&self, phone: T, tablet: T, desktop: T) -> T {
        match self.bp {
            Bp::Phone => phone,
            Bp::Tablet => tablet,
            Bp::Desktop => desktop,
        }
    }
}

/// The column widths the sections cap their text and pictures at, each a count of `spacing.s6`
/// steps (32 points by default) so that they follow the tokens.
#[derive(Clone, Copy, Debug)]
pub struct Measures {
    /// Body copy that runs across the page: 24 steps, wide enough for a table caption and a card row.
    pub prose: f32,
    /// A lead paragraph and a call to action: 21 steps, about 70 characters at the lead size.
    pub lead: f32,
    /// A short paragraph under a card grid and the hero's second line: 20 steps.
    pub short: f32,
    /// A section heading with its lead: 22 steps, so the lead wraps before the heading does.
    pub heading: f32,
    /// A product picture: 30 steps, the widest an image gets before it loses detail.
    pub showcase: f32,
    /// The hero's code window: 24 steps, the width of its longest line.
    pub window: f32,
    /// A control row (the install chip, the preset picker): 18 steps, the width of its content.
    pub row: f32,
    /// The label column of a step in the install list: 3 steps.
    pub step_label: f32,
    /// The theme select in the header: 5 steps on a phone, 6 elsewhere.
    pub select: f32,
    /// The least height of the components tab area, so switching tabs does not move the page:
    /// 4 steps on a phone, 6 on a tablet, 11.5 on a desktop.
    pub tabs_min: f32,
    /// The tallest a code panel gets before it scrolls: 8 steps on a phone, 10.5 elsewhere.
    pub code_height: f32,
}

impl Measures {
    /// The measures for `t` at `layout`.
    pub fn new(t: &Tokens, layout: &Layout) -> Self {
        let step = t.spacing.s6;
        Measures {
            prose: step * 24.0,
            lead: step * 21.0,
            short: step * 20.0,
            heading: step * 22.0,
            showcase: step * 30.0,
            window: step * 24.0,
            row: step * 18.0,
            step_label: step * 3.0,
            select: layout.pick(step * 5.0, step * 6.0, step * 6.0),
            tabs_min: layout.pick(step * 4.0, step * 6.0, step * 11.5),
            code_height: layout.pick(step * 8.0, step * 10.5, step * 10.5),
        }
    }
}

/// The type sizes of the page, derived from the tokens.
#[derive(Clone, Copy, Debug)]
pub struct Type {
    /// The size of the main heading.
    pub h1: f32,
    /// The size of a section heading.
    pub h2: f32,
    /// The size of a card heading.
    pub h3: f32,
    /// The size of the lead paragraph.
    pub lead: f32,
    /// The size of body text.
    pub body: f32,
    /// The size of small text.
    pub small: f32,
    /// The size of an eyebrow.
    pub caption: f32,
    /// The size of code.
    pub mono: f32,
}

impl Type {
    /// The sizes for `layout`.
    pub fn new(t: &Tokens, layout: &Layout) -> Self {
        Type {
            h1: layout.pick(32.0, 40.0, t.typography.display * 2.0),
            h2: layout.pick(24.0, 28.0, 32.0),
            h3: t.typography.title,
            lead: 18.0,
            body: 16.0,
            small: t.typography.body,
            caption: t.typography.caption,
            mono: t.typography.mono,
        }
    }

    /// The line height as a multiple of the size.
    pub const LINE: f32 = 1.55;
}

/// What every section needs to draw: the tokens, the width class and the type scale.
#[derive(Clone, Copy)]
pub struct Cx<'a> {
    /// The theme.
    pub t: &'a Tokens,
    /// The measurements for the page width.
    pub l: Layout,
    /// The type sizes for the page width.
    pub ty: Type,
    /// The column widths for the page width.
    pub m: Measures,
}

impl<'a> Cx<'a> {
    /// The context for a page `page` points wide.
    pub fn new(t: &'a Tokens, page: f32) -> Self {
        let l = Layout::new(t, page);
        Cx {
            t,
            l,
            ty: Type::new(t, &l),
            m: Measures::new(t, &l),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_breakpoints_are_where_the_plan_puts_them() {
        assert_eq!(Layout::new(&Tokens::dark(), 639.0).bp, Bp::Phone);
        assert_eq!(Layout::new(&Tokens::dark(), 640.0).bp, Bp::Tablet);
        assert_eq!(Layout::new(&Tokens::dark(), 1023.0).bp, Bp::Tablet);
        assert_eq!(Layout::new(&Tokens::dark(), 1024.0).bp, Bp::Desktop);
    }

    #[test]
    fn the_container_is_capped_and_never_empty() {
        assert_eq!(Layout::new(&Tokens::dark(), 2000.0).width, 1120.0);
        assert_eq!(Layout::new(&Tokens::dark(), 320.0).width, 288.0);
        assert!(Layout::new(&Tokens::dark(), 1.0).width >= 1.0);
    }

    #[test]
    fn all_columns_fill_the_width() {
        for page in [390.0, 820.0, 1280.0] {
            let l = Layout::new(&Tokens::dark(), page);
            assert!((l.span(l.cols) - l.width).abs() < 0.01);
        }
    }
}
