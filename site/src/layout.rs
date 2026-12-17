//! Breakpoints, gutters and the grid. Widths are in points, measured on the page's content rectangle.
use tokito_ui::Tokens;

/// The widest the content gets.
pub const CONTAINER: f32 = 1120.0;

/// A width class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bp {
    /// Below 640 points.
    Phone,
    /// 640 to 1023 points.
    Tablet,
    /// 1024 points and up.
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
    /// The content width: the page less both gutters, at most [`CONTAINER`].
    pub width: f32,
}

impl Layout {
    /// The layout for a page `page` points wide.
    pub fn new(page: f32) -> Self {
        let (bp, gutter, gap, pad, cols) = if page < 640.0 {
            (Bp::Phone, 16.0, 16.0, 56.0, 4)
        } else if page < 1024.0 {
            (Bp::Tablet, 32.0, 20.0, 72.0, 8)
        } else {
            (Bp::Desktop, 48.0, 24.0, 96.0, 12)
        };
        Layout {
            bp,
            page,
            gutter,
            gap,
            pad,
            cols,
            width: (page - 2.0 * gutter).clamp(1.0, CONTAINER),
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

    /// The width of `span` columns of the content, with the gaps between them.
    pub fn span(&self, span: usize) -> f32 {
        let cols = self.cols as f32;
        let column = (self.width - self.gap * (cols - 1.0)) / cols;
        column * span as f32 + self.gap * (span as f32 - 1.0)
    }

    /// The header height.
    pub fn header(&self) -> f32 {
        if self.phone() {
            56.0
        } else {
            64.0
        }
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
}

impl<'a> Cx<'a> {
    /// The context for a page `page` points wide.
    pub fn new(t: &'a Tokens, page: f32) -> Self {
        let l = Layout::new(page);
        Cx {
            t,
            l,
            ty: Type::new(t, &l),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_breakpoints_are_where_the_plan_puts_them() {
        assert_eq!(Layout::new(639.0).bp, Bp::Phone);
        assert_eq!(Layout::new(640.0).bp, Bp::Tablet);
        assert_eq!(Layout::new(1023.0).bp, Bp::Tablet);
        assert_eq!(Layout::new(1024.0).bp, Bp::Desktop);
    }

    #[test]
    fn the_container_is_capped_and_never_empty() {
        assert_eq!(Layout::new(2000.0).width, CONTAINER);
        assert_eq!(Layout::new(320.0).width, 288.0);
        assert!(Layout::new(1.0).width >= 1.0);
    }

    #[test]
    fn all_columns_fill_the_width() {
        for page in [390.0, 820.0, 1280.0] {
            let l = Layout::new(page);
            assert!((l.span(l.cols) - l.width).abs() < 0.01);
        }
    }
}
