//! The stylesheet, written from the theme tokens so that the HTML and the canvas match. Colours,
//! spacing, type, radii, shadows, control sizes and layout measures are custom properties computed
//! from `Tokens` and the layout module. The rules use only those, apart from the values no token can
//! express: the hairline and the media-query breakpoints, each a named constant below.
use crate::layout::{Cx, DESKTOP_FROM, TABLET_FROM};
use tokito_ui::Tokens;

/// The width of a visually hidden element and of the offset that hides it: the one pixel that
/// keeps it in the accessibility tree.
const HAIRLINE: &str = "1px";

/// `#rrggbb`, or `rgba()` when the colour is not opaque.
fn hex(c: egui::Color32) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("rgba({r},{g},{b},{:.3})", f32::from(a) / 255.0)
    }
}

/// A length in CSS pixels, which are the page's points.
fn px(points: f32) -> String {
    format!("{points}px")
}

/// A shadow token as a `box-shadow` value.
fn shadow(s: egui::Shadow) -> String {
    format!(
        "{}px {}px {}px {}px {}",
        s.offset[0],
        s.offset[1],
        s.blur,
        s.spread,
        hex(s.color)
    )
}

/// The page colour of a theme, for the browser's `theme-color`.
pub fn theme_color(dark: bool) -> String {
    let t = if dark {
        Tokens::dark()
    } else {
        Tokens::light()
    };
    hex(t.colors.background)
}

/// The custom properties that do not change with the theme: spacing, type, controls, radii and
/// shadows from the tokens, and the layout measures for one width class.
fn scale(t: &Tokens, page: f32) -> String {
    let cx = Cx::new(t, page);
    let s = &t.spacing;
    let ty = &t.typography;
    let m = &cx.m;
    let pairs = [
        ("--space-half", px(s.half)),
        ("--space-1", px(s.s1)),
        ("--space-1-5", px(s.s1_5)),
        ("--space-2", px(s.s2)),
        ("--space-2-5", px(s.s2_5)),
        ("--space-3", px(s.s3)),
        ("--space-3-5", px(s.s3_5)),
        ("--space-4", px(s.s4)),
        ("--space-4-5", px(s.s4_5)),
        ("--space-5", px(s.s5)),
        ("--space-6", px(s.s6)),
        ("--space-7", px(s.s7)),
        ("--space-8", px(s.s8)),
        ("--text-h1", px(cx.ty.h1)),
        ("--text-h2", px(cx.ty.h2)),
        ("--text-h3", px(cx.ty.h3)),
        ("--text-lead", px(cx.ty.lead)),
        ("--text-body", px(cx.ty.body)),
        ("--text-small", px(cx.ty.small)),
        ("--text-caption", px(cx.ty.caption)),
        ("--text-label", px(ty.label)),
        ("--text-subtitle", px(ty.subtitle)),
        ("--weight-regular", format!("{}", ty.weight_regular)),
        ("--weight-medium", format!("{}", ty.weight_medium)),
        ("--weight-semibold", format!("{}", ty.weight_semibold)),
        ("--control-xs", px(t.sizes.control_xs)),
        ("--control-md", px(t.sizes.control_md)),
        ("--control-lg", px(t.sizes.control_lg)),
        ("--stroke", px(t.sizes.stroke)),
        ("--radius-full", px(t.radius.full)),
        ("--shadow-md", shadow(t.elevation.md)),
        ("--shadow-lg", shadow(t.elevation.lg)),
        ("--container", px(cx.l.container)),
        ("--gutter", px(cx.l.gutter)),
        ("--gap", px(cx.l.gap)),
        ("--pad", px(cx.l.pad)),
        ("--header", px(cx.l.header)),
        ("--measure-prose", px(m.prose)),
        ("--measure-lead", px(m.lead)),
        ("--measure-short", px(m.short)),
        ("--measure-heading", px(m.heading)),
        ("--measure-showcase", px(m.showcase)),
        ("--measure-row", px(m.row)),
        ("--code-max", px(s.s6 * 13.0)),
    ];
    pairs
        .iter()
        .map(|(name, value)| format!("{name}:{value};"))
        .collect()
}

/// The custom properties of one preset.
fn variables(t: &Tokens) -> String {
    let c = &t.colors;
    let pairs = [
        ("--bg", hex(c.background)),
        ("--card", hex(c.card)),
        ("--card-hover", hex(c.card_hover)),
        ("--fg", hex(c.foreground)),
        ("--muted-fg", hex(c.muted_foreground)),
        ("--subtle-fg", hex(c.subtle_foreground)),
        ("--border", hex(c.border)),
        ("--border-strong", hex(c.border_strong)),
        ("--primary", hex(c.primary)),
        ("--primary-fg", hex(c.primary_foreground)),
        ("--primary-soft", hex(c.primary_soft)),
        ("--ring", hex(c.ring)),
        ("--ring-width", format!("{}px", t.sizes.ring_width)),
        ("--radius-xs", format!("{}px", t.radius.xs)),
        ("--radius-sm", format!("{}px", t.radius.sm)),
        ("--radius-md", format!("{}px", t.radius.md)),
        ("--radius-lg", format!("{}px", t.radius.lg)),
        ("--code-bg", hex(c.muted)),
    ];
    let scheme = if c.dark { "dark" } else { "light" };
    let mut out = format!("color-scheme:{scheme};");
    for (name, value) in pairs {
        out.push_str(&format!("{name}:{value};"));
    }
    out
}

/// The whole stylesheet. `font` is the name of the hashed Inter file in `assets/`.
pub fn stylesheet(font: &str) -> String {
    let t = Tokens::light();
    let light = variables(&Tokens::light());
    let dark = variables(&Tokens::dark());
    let hc_light = variables(&Tokens::high_contrast_light());
    let hc_dark = variables(&Tokens::high_contrast_dark());
    let desktop = scale(&t, DESKTOP_FROM);
    let tablet = scale(&t, TABLET_FROM);
    let phone = scale(&t, TABLET_FROM - 1.0);
    let mut css = format!(
        "@font-face{{font-family:Inter;src:url(/assets/{font}) format(\"truetype\");font-weight:100 900;font-style:normal;font-display:swap}}\n\
:root{{{light}{desktop}}}\n\
@media (max-width:{tablet_max}px){{:root{{{tablet}}}}}\n\
@media (max-width:{phone_max}px){{:root{{{phone}}}}}\n\
@media (prefers-color-scheme:dark){{:root:not([data-theme]){{{dark}}}}}\n\
@media (prefers-contrast:more){{:root:not([data-theme]){{{hc_light}}}}}\n\
@media (prefers-contrast:more) and (prefers-color-scheme:dark){{:root:not([data-theme]){{{hc_dark}}}}}\n\
[data-theme=\"dark\"]{{{dark}}}\n\
[data-theme=\"light\"]{{{light}}}\n\
[data-theme=\"high-contrast-dark\"]{{{hc_dark}}}\n\
[data-theme=\"high-contrast-light\"]{{{hc_light}}}\n",
        tablet_max = DESKTOP_FROM - 1.0,
        phone_max = TABLET_FROM - 1.0,
    );
    let rules = RULES
        .replace("%hairline%", HAIRLINE)
        .replace("%tablet-max%", &format!("{}px", DESKTOP_FROM - 1.0))
        .replace("%phone-max%", &format!("{}px", TABLET_FROM - 1.0));
    css.push_str(&rules);
    css
}

const RULES: &str = r#"
*,*::before,*::after{box-sizing:border-box}
html{-webkit-text-size-adjust:100%;text-size-adjust:100%}
@media (forced-colors:none){html,pre,.scroll{scrollbar-color:var(--border-strong) var(--card)}}
@media (prefers-reduced-motion:no-preference){html{scroll-behavior:smooth}}
body{margin:0;background:var(--bg);color:var(--fg);font:var(--weight-regular) var(--text-body)/1.6 Inter,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;-webkit-font-smoothing:antialiased}
img,picture{display:block;max-width:100%}
a{color:var(--primary);text-decoration:underline;text-underline-offset:.2em;text-decoration-thickness:var(--stroke)}
a:hover{text-decoration-thickness:calc(var(--stroke) * 2)}
:focus-visible{outline:var(--ring-width) solid var(--ring);outline-offset:var(--space-half)}
main:focus{outline:none}
.wrap{width:100%;max-width:var(--container);margin-inline:auto;padding-inline:var(--gutter)}
.visually-hidden{position:absolute;width:%hairline%;height:%hairline%;margin:-%hairline%;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap;border:0;padding:0}
.skip{position:absolute;inset-inline-start:var(--space-2);top:-100vh;z-index:100;padding:var(--space-2-5) var(--space-3-5);background:var(--bg);color:var(--fg);border:var(--ring-width) solid var(--ring);border-radius:var(--radius-sm);font-weight:var(--weight-medium)}
.skip:focus{top:var(--space-2)}
[hidden]{display:none!important}

.site-header{border-bottom:var(--stroke) solid var(--border);background:var(--bg)}
.bar{display:flex;align-items:center;flex-wrap:wrap;gap:var(--space-2) var(--space-5);min-height:var(--header);padding-block:var(--space-2)}
.brand{display:inline-flex;align-items:center;gap:var(--space-2-5);min-height:var(--control-md);color:var(--fg);font-weight:var(--weight-semibold);font-size:var(--text-subtitle);text-decoration:none}
.brand:hover{text-decoration:none}
.site-header nav ul{display:flex;flex-wrap:wrap;gap:var(--space-1);margin:0;padding:0;list-style:none}
.site-header nav a{display:inline-flex;align-items:center;min-height:var(--control-md);padding:0 var(--space-2-5);border-radius:var(--radius-sm);color:var(--muted-fg);font-size:var(--text-small);text-decoration:none}
.site-header nav a:hover{color:var(--fg);background:var(--card-hover)}
.tools{display:flex;align-items:center;gap:var(--space-2);margin-inline-start:auto}
.theme{display:inline-flex;align-items:center;gap:var(--space-2);color:var(--muted-fg);font-size:var(--text-small)}
select{min-height:var(--control-md);padding:0 var(--space-2-5);color:var(--fg);background:var(--card);border:var(--stroke) solid var(--border-strong);border-radius:var(--radius-sm);font:inherit;font-size:var(--text-small)}

.btn{display:inline-flex;align-items:center;justify-content:center;gap:var(--space-2);min-height:var(--control-lg);padding:0 var(--space-4-5);border:var(--stroke) solid transparent;border-radius:var(--radius-sm);font:inherit;font-size:var(--text-small);font-weight:var(--weight-medium);text-decoration:none;cursor:pointer;transition:background-color .15s,filter .15s}
.btn:hover{text-decoration:none}
.btn.primary{background:var(--primary);color:var(--primary-fg)}
.btn.primary:hover{filter:brightness(1.08)}
.btn.outline{background:transparent;color:var(--fg);border-color:var(--border-strong)}
.btn.outline:hover{background:var(--card-hover)}
.btn.ghost{min-height:var(--control-md);padding:0 var(--space-3);background:transparent;color:var(--fg)}
.btn.ghost:hover{background:var(--card-hover)}
.buttons{display:flex;flex-wrap:wrap;gap:var(--space-3);margin:var(--space-5) 0 0}

section{position:relative;padding:var(--pad) 0;border-top:var(--stroke) solid var(--border)}
section.hero{border-top:0;padding-bottom:calc(var(--pad) * .75);text-align:center;overflow:hidden}
.hero::before{content:"";position:absolute;inset:0;background-image:radial-gradient(color-mix(in srgb,var(--bg),var(--border) 35%) var(--stroke),transparent calc(var(--stroke) * 1.5));background-size:var(--space-5) var(--space-5);-webkit-mask-image:radial-gradient(ellipse 70% 80% at 50% 25%,#000 10%,transparent 75%);mask-image:radial-gradient(ellipse 70% 80% at 50% 25%,#000 10%,transparent 75%);pointer-events:none}
.hero::after{content:"";position:absolute;left:50%;top:-30%;width:min(var(--container),140%);aspect-ratio:2/1;transform:translateX(-50%);background:radial-gradient(closest-side,var(--primary-soft),transparent);opacity:.7;pointer-events:none}
.hero>.wrap{position:relative;z-index:1}
h1{margin:var(--space-4-5) auto 0;max-width:20ch;font-size:var(--text-h1);line-height:1.08;letter-spacing:-.025em;font-weight:var(--weight-semibold);text-wrap:balance}
h2{margin:0 0 var(--space-3-5);font-size:var(--text-h2);line-height:1.2;letter-spacing:-.015em;font-weight:var(--weight-semibold);text-wrap:balance}
h3{margin:var(--space-5) 0 var(--space-2);font-size:var(--text-h3);line-height:1.3;font-weight:var(--weight-semibold)}
p{margin:0 0 var(--space-4);max-width:68ch}
.lead{font-size:var(--text-lead);line-height:1.55;color:var(--muted-fg)}
.muted{color:var(--muted-fg);font-size:var(--text-small)}
.hero .lead,.hero p{margin-inline:auto}
.hero .lead{margin-top:var(--space-4-5);max-width:62ch}
.hero .buttons{justify-content:center}
.eyebrow{margin:0 0 var(--space-2-5);color:var(--primary);font-size:var(--text-label);font-weight:var(--weight-medium);letter-spacing:.08em;text-transform:uppercase}
.badges{display:flex;flex-wrap:wrap;justify-content:center;gap:var(--space-2);margin:0;padding:0;list-style:none}
.badges li{padding:var(--space-half) var(--space-3);border:var(--stroke) solid var(--border);border-radius:var(--radius-full);background:var(--card);color:var(--muted-fg);font-size:var(--text-label);font-weight:var(--weight-medium)}
code{padding:.12em .38em;border-radius:var(--radius-xs);background:var(--code-bg);font:.875em ui-monospace,SFMono-Regular,Menlo,Consolas,"Liberation Mono",monospace}
pre{margin:var(--space-4) 0;padding:var(--space-4) var(--space-4-5);overflow:auto;border:var(--stroke) solid var(--border);border-radius:var(--radius-sm);background:var(--code-bg);text-align:left;font-size:var(--text-small);line-height:1.6;max-height:var(--code-max)}
pre code{padding:0;background:none;border-radius:0;font-size:inherit}
.hero pre{max-width:var(--measure-lead);margin:var(--space-6) auto 0}
.shot{width:100%;height:auto;border:var(--stroke) solid var(--border);border-radius:var(--radius-lg);box-shadow:var(--shadow-lg)}
picture.shot{border:0;box-shadow:none}
picture.shot img{width:100%;height:auto;border:var(--stroke) solid var(--border);border-radius:var(--radius-lg);box-shadow:var(--shadow-lg)}
.hero picture{max-width:var(--measure-showcase);margin:calc(var(--space-8)) auto var(--space-5)}

section.stats-band{padding:0 0 calc(var(--pad) * .75);border-top:0}
.stats{display:grid;grid-template-columns:repeat(4,1fr);gap:var(--space-4);margin:0}
.stats div{display:flex;flex-direction:column-reverse;gap:var(--space-half);padding:var(--space-4-5) var(--space-4-5);border:var(--stroke) solid var(--border);border-radius:var(--radius-lg);background:var(--card)}
.stats dt{color:var(--muted-fg);font-size:var(--text-small)}
.stats dd{margin:0;font-size:var(--text-h2);line-height:1.2;font-weight:var(--weight-semibold);letter-spacing:-.02em}

.why .wrap,.theming .wrap,.install .wrap,.testing .wrap,.compare .wrap{display:block}
.components .wrap,.blocks .wrap,.faq .wrap,.cta .wrap{text-align:center}
.components .wrap>*,.blocks .wrap>*,.faq .wrap>*{text-align:left}
.components .wrap>.eyebrow,.components .wrap>h2,.components .wrap>.lead,.blocks .wrap>.eyebrow,.blocks .wrap>h2,.blocks .wrap>.lead,.faq .wrap>.eyebrow,.faq .wrap>h2{text-align:center;margin-inline:auto}
.components .wrap>.lead,.blocks .wrap>.lead{max-width:62ch}
.components .shot{margin:var(--space-7) 0 var(--space-2)}
.names{color:var(--muted-fg);font-size:var(--text-small)}
.names code{display:inline-block;margin:var(--space-half) var(--stroke)}
.blocks .wrap{display:block}
.blocks h3{margin-top:var(--space-8)}
.blocks picture{margin:var(--space-3) 0 var(--space-4)}
.faq .wrap{max-width:var(--measure-prose)}
.faq h3{margin:var(--space-6) 0 var(--space-1-5);font-size:var(--text-subtitle)}
.faq h3+p{color:var(--muted-fg)}

.cards{display:grid;grid-template-columns:repeat(3,1fr);gap:var(--space-4);margin:var(--space-6) 0 var(--space-5)}
.cards article{padding:var(--space-5);border:var(--stroke) solid var(--border);border-radius:var(--radius-lg);background:var(--card)}
.cards h3{margin:0 0 var(--space-2);font-size:var(--text-subtitle)}
.cards p{margin:0;color:var(--muted-fg);font-size:var(--text-small)}
.notice{padding:var(--space-4) var(--space-4-5);border:var(--stroke) solid var(--border);border-inline-start:var(--space-half) solid var(--primary);border-radius:var(--radius-sm);background:var(--card);max-width:none!important}
.steps{margin:var(--space-5) 0;padding-inline-start:0;list-style:none;counter-reset:step}
.steps>li{position:relative;margin:0 0 var(--space-5);padding-inline-start:calc(var(--space-6) + var(--space-3));counter-increment:step}
.steps>li::before{content:counter(step);position:absolute;inset-inline-start:0;top:0;display:grid;place-items:center;width:calc(var(--space-5) + var(--space-1));height:calc(var(--space-5) + var(--space-1));border:var(--stroke) solid var(--border-strong);border-radius:var(--radius-full);background:var(--card);font-size:var(--text-small);font-weight:var(--weight-semibold)}
.steps p{margin-bottom:var(--space-2)}
.steps pre{margin:var(--space-2) 0 0}
.theming ul,.compare ul{padding-inline-start:1.25em;max-width:68ch}
.theming li,.compare li{margin-bottom:var(--space-1-5)}

.scroll{overflow-x:auto;margin:var(--space-5) 0;border:var(--stroke) solid var(--border);border-radius:var(--radius-lg)}
table{width:100%;min-width:var(--measure-short);border-collapse:collapse;font-size:var(--text-small)}
caption{padding:var(--space-3-5) var(--space-4-5);color:var(--muted-fg);text-align:left;font-size:var(--text-small)}
th,td{padding:var(--space-3) var(--space-4-5);border-top:var(--stroke) solid var(--border);text-align:left;vertical-align:top}
thead th{background:var(--card);color:var(--muted-fg);font-size:var(--text-label);font-weight:var(--weight-medium);letter-spacing:.04em;text-transform:uppercase}
tbody th{font-weight:var(--weight-semibold)}

section.cta{background:linear-gradient(var(--primary-soft),transparent 80%),var(--bg);text-align:center}
.cta h2{max-width:22ch;margin-inline:auto}
.cta p{margin-inline:auto}
.cta .buttons{justify-content:center}

.site-footer{border-top:var(--stroke) solid var(--border);padding:var(--space-8) 0 var(--space-7);background:var(--bg)}
.cols{display:grid;grid-template-columns:1.4fr 1fr 1fr 1fr;gap:var(--space-6)}
.site-footer h2{margin:0 0 var(--space-3);font-size:var(--text-small);font-weight:var(--weight-semibold);letter-spacing:.02em}
.site-footer p{margin:0;color:var(--muted-fg);font-size:var(--text-small)}
.site-footer ul{margin:0;padding:0;list-style:none}
.site-footer li a{display:inline-block;min-height:calc(var(--space-5) + var(--space-1));padding:var(--space-half) 0;color:var(--muted-fg);font-size:var(--text-small);text-decoration:none}
.site-footer li a:hover{color:var(--fg);text-decoration:underline}
.site-footer .legal{margin:var(--space-7) 0 0;padding-top:var(--space-5);border-top:var(--stroke) solid var(--border);color:var(--subtle-fg);font-size:var(--text-small);max-width:none}

#app-root{position:fixed;inset:0;padding:0;border:0;background:var(--bg)}
#app-root[data-state="loading"]{visibility:hidden}
#app{display:block;width:100%;height:100%}
html[data-view="live"],html[data-view="live"] body{height:100%;overflow:hidden}
html[data-view="live"] #text{display:none}
.loader{position:fixed;inset-inline:0;bottom:var(--space-4);z-index:50;display:flex;justify-content:center;pointer-events:none}
.loader:empty{display:none}
.loader>*{pointer-events:auto;max-width:min(92vw,var(--measure-row));margin:0;padding:var(--space-2-5) var(--space-4);border:var(--stroke) solid var(--border-strong);border-radius:var(--radius-sm);background:var(--card);color:var(--fg);font:inherit;font-size:var(--text-small);box-shadow:var(--shadow-md)}
.loader button{cursor:pointer;min-height:var(--control-md)}
html[data-view=live] .loader{position:absolute;inset:auto;width:%hairline%;height:%hairline%;margin:-%hairline%;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap}
.note{margin:0;padding:var(--space-3) var(--space-4);background:var(--card);border-bottom:var(--stroke) solid var(--border);max-width:none}

@media (max-width:%tablet-max%){
  section.hero{text-align:left}
  .hero .lead,.hero p,.badges,.hero .buttons,.hero pre,.hero picture{margin-inline:0;justify-content:flex-start}
  h1{margin-inline:0}
  .cards{grid-template-columns:repeat(2,1fr)}
  .cols{grid-template-columns:1fr 1fr}
}
@media (max-width:%phone-max%){
  .stats{grid-template-columns:repeat(2,1fr)}
  .cards{grid-template-columns:1fr}
  .cols{grid-template-columns:1fr}
  .hero .buttons .btn{width:100%}
  .bar{gap:var(--space-1) var(--space-3)}
  .tools{margin-inline-start:0;width:100%;flex-wrap:wrap}
}
"#;
