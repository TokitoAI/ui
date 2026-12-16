//! Where a floating surface goes: side and alignment, flip and shift inside
//! padded bounds, an arrow and the room left on the chosen side.
//!
//! [`place`] is pure, so every collision case is testable without a frame.
use crate::theme::Direction;
use crate::Tokens;
use egui::{pos2, vec2, Pos2, Rect, Vec2};

/// The side of the anchor a surface opens on. `Start` and `End` are logical
/// and follow the text direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Side {
    Top,
    Right,
    Bottom,
    Left,
    Start,
    End,
}

impl Side {
    /// The physical side under `dir`.
    #[must_use]
    pub fn resolve(self, dir: Direction) -> Self {
        let rtl = dir == Direction::Rtl;
        match self {
            Self::Start if rtl => Self::Right,
            Self::Start => Self::Left,
            Self::End if rtl => Self::Left,
            Self::End => Self::Right,
            side => side,
        }
    }

    #[must_use]
    pub fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Start => Self::End,
            Self::End => Self::Start,
        }
    }

    pub(crate) fn vertical(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }
}

/// Alignment along the anchor edge. On a top or bottom side `Start` is the
/// leading edge in the text direction; on a left or right side it is the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Align {
    Start,
    Center,
    End,
}

/// How far a surface may shift to stay on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Sticky {
    /// Shift only while the surface still overlaps its anchor's edge.
    Partial,
    /// Shift as far as the bounds require.
    Always,
}

/// Width of a surface relative to its anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MatchWidth {
    No,
    AtLeast,
    Exactly,
}

/// The tallest (or, on a left or right side, widest) a surface may grow.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum MaxHeight {
    /// The room left on the chosen side.
    Available,
    /// A fixed cap, never more than the room left.
    Px(f32),
}

/// A triangular pointer from the surface to its anchor.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Arrow {
    pub width: f32,
    pub height: f32,
    /// Kept clear between the arrow and a corner of the surface.
    pub padding: f32,
}

impl Arrow {
    #[must_use]
    pub fn new(t: &Tokens, o: &super::super::OverlayTokens) -> Self {
        Self {
            width: o.arrow_width,
            height: o.arrow_height,
            padding: t.radius.md,
        }
    }
}

/// Where and how a surface is placed relative to its anchor.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct Placement {
    pub side: Side,
    pub align: Align,
    /// Gap between the anchor and the surface (the arrow adds its height).
    pub side_offset: f32,
    /// Moves the surface along the anchor edge, away from the aligned edge.
    pub align_offset: f32,
    /// Flip and shift to stay inside the bounds.
    pub avoid_collisions: bool,
    /// Kept clear between the surface and the bounds.
    pub collision_padding: f32,
    pub sticky: Sticky,
    /// Hide the surface while the anchor is scrolled out of its clip rect.
    pub hide_when_detached: bool,
    pub arrow: Option<Arrow>,
    pub match_anchor_width: MatchWidth,
    pub max_height: MaxHeight,
}

impl Placement {
    /// A surface on `side`, centred, with the theme's gap and padding.
    pub fn new(t: &Tokens, side: Side) -> Self {
        Self {
            side,
            align: Align::Center,
            side_offset: t.spacing.s1,
            align_offset: 0.0,
            avoid_collisions: true,
            collision_padding: t.spacing.s2,
            sticky: Sticky::Partial,
            hide_when_detached: false,
            arrow: None,
            match_anchor_width: MatchWidth::No,
            max_height: MaxHeight::Available,
        }
    }
    pub fn below(t: &Tokens) -> Self {
        Self::new(t, Side::Bottom)
    }
    pub fn above(t: &Tokens) -> Self {
        Self::new(t, Side::Top)
    }
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }
    pub fn side_offset(mut self, offset: f32) -> Self {
        self.side_offset = offset;
        self
    }
    pub fn align_offset(mut self, offset: f32) -> Self {
        self.align_offset = offset;
        self
    }
    pub fn avoid_collisions(mut self, avoid: bool) -> Self {
        self.avoid_collisions = avoid;
        self
    }
    pub fn collision_padding(mut self, padding: f32) -> Self {
        self.collision_padding = padding;
        self
    }
    pub fn sticky(mut self, sticky: Sticky) -> Self {
        self.sticky = sticky;
        self
    }
    pub fn hide_when_detached(mut self, hide: bool) -> Self {
        self.hide_when_detached = hide;
        self
    }
    pub fn arrow(mut self, arrow: Option<Arrow>) -> Self {
        self.arrow = arrow;
        self
    }
    pub fn match_anchor_width(mut self, w: MatchWidth) -> Self {
        self.match_anchor_width = w;
        self
    }
    pub fn max_height(mut self, h: MaxHeight) -> Self {
        self.max_height = h;
        self
    }
}

/// What [`place`] needs to know.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlaceInput {
    /// The anchor rect (a zero-size rect for a point, as for a context menu).
    pub anchor: Rect,
    /// The anchor's visible region, for `hide_when_detached`.
    pub clip: Rect,
    /// The surface's natural size.
    pub size: Vec2,
    /// The region the surface must stay inside (usually the screen).
    pub bounds: Rect,
    pub direction: Direction,
}

impl PlaceInput {
    #[must_use]
    pub fn new(anchor: Rect, size: Vec2, bounds: Rect, direction: Direction) -> Self {
        Self {
            anchor,
            clip: bounds,
            size,
            bounds,
            direction,
        }
    }
    #[must_use]
    pub fn clip(mut self, clip: Rect) -> Self {
        self.clip = clip;
        self
    }
}

/// The result of [`place`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Placed {
    /// The surface rect, sized to fit `max_height`.
    pub rect: Rect,
    /// The physical side used after flipping.
    pub side: Side,
    pub align: Align,
    /// The arrow tip's coordinate along the anchor edge (x on a top or
    /// bottom side, y on a left or right side).
    pub arrow_at: Option<f32>,
    /// Room on the chosen side: the main-axis cap and the cross-axis room.
    pub available: Vec2,
    /// The anchor is outside its clip rect.
    pub detached: bool,
}

/// Place a surface of `input.size` beside `input.anchor`.
///
/// Logical sides resolve against the direction. With `avoid_collisions`, a
/// surface that overflows the padded bounds on its side moves to the
/// opposite side when that side overflows less, then shifts along the edge
/// to stay inside (`Sticky::Partial` stops while it still meets the anchor).
#[must_use]
pub fn place(input: PlaceInput, p: &Placement) -> Placed {
    let PlaceInput {
        anchor,
        clip,
        mut size,
        bounds,
        direction,
    } = input;
    let gap = p.side_offset + p.arrow.map_or(0.0, |a| a.height);
    let padded = bounds.shrink(p.collision_padding);
    let preferred = p.side.resolve(direction);
    match p.match_anchor_width {
        MatchWidth::No => {}
        MatchWidth::AtLeast => size.x = size.x.max(anchor.width()),
        MatchWidth::Exactly => size.x = anchor.width(),
    }
    let room = |side: Side| match side {
        Side::Bottom => padded.bottom() - anchor.bottom() - gap,
        Side::Top => anchor.top() - gap - padded.top(),
        Side::Right => padded.right() - anchor.right() - gap,
        _ => anchor.left() - gap - padded.left(),
    };
    let extent = |side: Side| if side.vertical() { size.y } else { size.x };
    let overflow = |side: Side| (extent(side) - room(side)).max(0.0);
    let side = if p.avoid_collisions
        && overflow(preferred) > 0.0
        && overflow(preferred.opposite()) < overflow(preferred)
    {
        preferred.opposite()
    } else {
        preferred
    };
    let cap = match p.max_height {
        MaxHeight::Available => room(side),
        MaxHeight::Px(px) => px.min(room(side)),
    }
    .max(0.0);
    if side.vertical() {
        size.y = size.y.min(cap);
    } else {
        size.x = size.x.min(cap);
    }

    let main = match side {
        Side::Bottom => anchor.bottom() + gap,
        Side::Top => anchor.top() - gap - size.y,
        Side::Right => anchor.right() + gap,
        _ => anchor.left() - gap - size.x,
    };
    let rtl = direction == Direction::Rtl;
    let (lo, hi, len) = if side.vertical() {
        (anchor.left(), anchor.right(), size.x)
    } else {
        (anchor.top(), anchor.bottom(), size.y)
    };
    // On a top or bottom side the logical start is the right edge under RTL.
    let leading_is_high = side.vertical() && rtl;
    let mut cross = match (p.align, leading_is_high) {
        (Align::Center, _) => (lo + hi - len) / 2.0 + p.align_offset,
        (Align::Start, false) | (Align::End, true) => lo + p.align_offset,
        (Align::End, false) | (Align::Start, true) => hi - len - p.align_offset,
    };
    if p.avoid_collisions {
        let (min, max) = if side.vertical() {
            (padded.left(), padded.right() - len)
        } else {
            (padded.top(), padded.bottom() - len)
        };
        cross = if max < min {
            min
        } else {
            cross.clamp(min, max)
        };
        if p.sticky == Sticky::Partial {
            let keep = p.arrow.map_or(0.0, |a| a.padding + a.width / 2.0);
            cross = cross.clamp(lo - len + keep, (hi - keep).max(lo - len + keep));
        }
    }
    let min = if side.vertical() {
        pos2(cross, main)
    } else {
        pos2(main, cross)
    };
    let rect = Rect::from_min_size(min, size);
    let arrow_at = p.arrow.map(|a| {
        let centre = (lo + hi) / 2.0;
        let (start, end) = if side.vertical() {
            (rect.left(), rect.right())
        } else {
            (rect.top(), rect.bottom())
        };
        let inset = a.padding + a.width / 2.0;
        if end - start < inset * 2.0 {
            (start + end) / 2.0
        } else {
            centre.clamp(start + inset, end - inset)
        }
    });
    let available = if side.vertical() {
        vec2(padded.width(), cap)
    } else {
        vec2(cap, padded.height())
    };
    Placed {
        rect,
        side,
        align: p.align,
        arrow_at,
        available,
        detached: !clip.intersects(anchor) && clip.area() > 0.0,
    }
}

/// The arrow's three points: base corners on the surface edge, then the tip.
#[must_use]
pub fn arrow_points(placed: &Placed, arrow: &Arrow) -> Option<[Pos2; 3]> {
    let at = placed.arrow_at?;
    let r = placed.rect;
    let half = arrow.width / 2.0;
    let h = arrow.height;
    Some(match placed.side {
        Side::Bottom => [
            pos2(at - half, r.top()),
            pos2(at + half, r.top()),
            pos2(at, r.top() - h),
        ],
        Side::Top => [
            pos2(at + half, r.bottom()),
            pos2(at - half, r.bottom()),
            pos2(at, r.bottom() + h),
        ],
        Side::Right => [
            pos2(r.left(), at + half),
            pos2(r.left(), at - half),
            pos2(r.left() - h, at),
        ],
        _ => [
            pos2(r.right(), at - half),
            pos2(r.right(), at + half),
            pos2(r.right() + h, at),
        ],
    })
}
