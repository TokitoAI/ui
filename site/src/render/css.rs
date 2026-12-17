//! The stylesheet, written from the theme tokens so that the HTML and the canvas match.
use tokito_ui::Tokens;

/// `#rrggbb`, or `rgba()` when the colour is not opaque.
fn hex(c: egui::Color32) -> String {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("rgba({r},{g},{b},{:.3})", f32::from(a) / 255.0)
    }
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

/// The whole stylesheet.
pub fn stylesheet() -> String {
    let light = variables(&Tokens::light());
    let dark = variables(&Tokens::dark());
    let hc_light = variables(&Tokens::high_contrast_light());
    let hc_dark = variables(&Tokens::high_contrast_dark());
    let mut css = format!(
        ":root{{{light}}}\n\
@media (prefers-color-scheme:dark){{:root:not([data-theme]){{{dark}}}}}\n\
@media (prefers-contrast:more){{:root:not([data-theme]){{{hc_light}}}}}\n\
@media (prefers-contrast:more) and (prefers-color-scheme:dark){{:root:not([data-theme]){{{hc_dark}}}}}\n\
[data-theme=\"dark\"]{{{dark}}}\n\
[data-theme=\"light\"]{{{light}}}\n\
[data-theme=\"high-contrast-dark\"]{{{hc_dark}}}\n\
[data-theme=\"high-contrast-light\"]{{{hc_light}}}\n"
    );
    css.push_str(RULES);
    css
}

const RULES: &str = r#"
*,*::before,*::after{box-sizing:border-box}
html{-webkit-text-size-adjust:100%;text-size-adjust:100%}
@media (prefers-reduced-motion:no-preference){html{scroll-behavior:smooth}}
body{margin:0;background:var(--bg);color:var(--fg);font:400 1rem/1.6 Inter,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;-webkit-font-smoothing:antialiased}
img,picture{display:block;max-width:100%}
a{color:var(--primary);text-decoration:underline;text-underline-offset:.2em;text-decoration-thickness:1px}
a:hover{text-decoration-thickness:2px}
:focus-visible{outline:max(2px,var(--ring-width)) solid var(--ring);outline-offset:2px}
main:focus{outline:none}
.wrap{width:100%;max-width:1120px;margin-inline:auto;padding-inline:clamp(16px,4vw,48px)}
.visually-hidden{position:absolute;width:1px;height:1px;margin:-1px;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap;border:0;padding:0}
.skip{position:absolute;inset-inline-start:8px;top:-200px;z-index:100;padding:10px 14px;background:var(--bg);color:var(--fg);border:2px solid var(--ring);border-radius:var(--radius-md);font-weight:500}
.skip:focus{top:8px}
[hidden]{display:none!important}

.site-header{border-bottom:1px solid var(--border);background:var(--bg)}
.bar{display:flex;align-items:center;flex-wrap:wrap;gap:8px 28px;min-height:64px;padding-block:8px}
.brand{display:inline-flex;align-items:center;gap:10px;min-height:32px;color:var(--fg);font-weight:600;font-size:1.0625rem;text-decoration:none}
.brand:hover{text-decoration:none}
.site-header nav ul{display:flex;flex-wrap:wrap;gap:4px;margin:0;padding:0;list-style:none}
.site-header nav a{display:inline-flex;align-items:center;min-height:32px;padding:0 10px;border-radius:var(--radius-sm);color:var(--muted-fg);font-size:.9375rem;text-decoration:none}
.site-header nav a:hover{color:var(--fg);background:var(--card-hover)}
.tools{display:flex;align-items:center;gap:8px;margin-inline-start:auto}
.theme{display:inline-flex;align-items:center;gap:8px;color:var(--muted-fg);font-size:.875rem}
select{min-height:32px;padding:0 10px;color:var(--fg);background:var(--card);border:1px solid var(--border-strong);border-radius:var(--radius-md);font:inherit;font-size:.875rem}

.btn{display:inline-flex;align-items:center;justify-content:center;gap:8px;min-height:40px;padding:0 18px;border:1px solid transparent;border-radius:var(--radius-md);font:inherit;font-size:.9375rem;font-weight:500;text-decoration:none;cursor:pointer;transition:background-color .15s,border-color .15s}
.btn:hover{text-decoration:none}
.btn.primary{background:var(--primary);color:var(--primary-fg)}
.btn.primary:hover{filter:brightness(1.08)}
.btn.outline{background:transparent;color:var(--fg);border-color:var(--border-strong)}
.btn.outline:hover{background:var(--card-hover)}
.btn.ghost{min-height:32px;padding:0 12px;background:transparent;color:var(--fg)}
.btn.ghost:hover{background:var(--card-hover)}
.buttons{display:flex;flex-wrap:wrap;gap:12px;margin:28px 0 0}

section{position:relative;padding:clamp(56px,8vw,96px) 0;border-top:1px solid var(--border)}
section.hero{border-top:0;padding-bottom:clamp(40px,6vw,72px);text-align:center;overflow:hidden}
.hero::before{content:"";position:absolute;inset:0;background-image:radial-gradient(color-mix(in srgb,var(--bg),var(--border) 35%) 1px,transparent 1.5px);background-size:24px 24px;-webkit-mask-image:radial-gradient(ellipse 70% 80% at 50% 25%,#000 10%,transparent 75%);mask-image:radial-gradient(ellipse 70% 80% at 50% 25%,#000 10%,transparent 75%);pointer-events:none}
.hero::after{content:"";position:absolute;left:50%;top:-30%;width:min(1100px,140%);aspect-ratio:2/1;transform:translateX(-50%);background:radial-gradient(closest-side,var(--primary-soft),transparent);opacity:.7;pointer-events:none}
.hero>.wrap{position:relative;z-index:1}
h1{margin:18px auto 0;max-width:20ch;font-size:clamp(2rem,5vw,3.375rem);line-height:1.08;letter-spacing:-.025em;font-weight:600;text-wrap:balance}
h2{margin:0 0 14px;font-size:clamp(1.5rem,3vw,2rem);line-height:1.2;letter-spacing:-.015em;font-weight:600;text-wrap:balance}
h3{margin:28px 0 8px;font-size:1.25rem;line-height:1.3;font-weight:600}
p{margin:0 0 16px;max-width:68ch}
.lead{font-size:1.125rem;line-height:1.55;color:var(--muted-fg)}
.muted{color:var(--muted-fg);font-size:.9375rem}
.hero .lead,.hero p{margin-inline:auto}
.hero .lead{margin-top:20px;max-width:62ch}
.hero .buttons{justify-content:center}
.eyebrow{margin:0 0 10px;color:var(--primary);font-size:.8125rem;font-weight:500;letter-spacing:.08em;text-transform:uppercase}
.badges{display:flex;flex-wrap:wrap;justify-content:center;gap:8px;margin:0;padding:0;list-style:none}
.badges li{padding:2px 12px;border:1px solid var(--border);border-radius:999px;background:var(--card);color:var(--muted-fg);font-size:.8125rem;font-weight:500}
code{padding:.12em .38em;border-radius:var(--radius-xs);background:var(--code-bg);font:.875em ui-monospace,SFMono-Regular,Menlo,Consolas,"Liberation Mono",monospace}
pre{margin:16px 0;padding:16px 20px;overflow:auto;border:1px solid var(--border);border-radius:var(--radius-md);background:var(--code-bg);text-align:left;font-size:.875rem;line-height:1.6;max-height:420px}
pre code{padding:0;background:none;border-radius:0;font-size:inherit}
.hero pre{max-width:680px;margin:32px auto 0}
.shot{width:100%;height:auto;border:1px solid var(--border);border-radius:var(--radius-lg);box-shadow:0 24px 64px -24px rgb(0 0 0/.45)}
picture.shot{border:0;box-shadow:none}
picture.shot img{width:100%;height:auto;border:1px solid var(--border);border-radius:var(--radius-lg);box-shadow:0 24px 64px -24px rgb(0 0 0/.45)}
.hero picture{max-width:960px;margin:48px auto 24px}

.stats{display:grid;grid-template-columns:repeat(4,1fr);gap:16px;margin:0}
.stats div{display:flex;flex-direction:column-reverse;gap:2px;padding:20px 22px;border:1px solid var(--border);border-radius:var(--radius-lg);background:var(--card)}
.stats dt{color:var(--muted-fg);font-size:.9375rem}
.stats dd{margin:0;font-size:2rem;line-height:1.2;font-weight:600;letter-spacing:-.02em}
section.stats{padding:0 0 clamp(48px,6vw,72px);border-top:0}

.why .wrap,.theming .wrap,.install .wrap,.testing .wrap,.compare .wrap{display:block}
.components .wrap,.blocks .wrap,.faq .wrap,.cta .wrap{text-align:center}
.components .wrap>*,.blocks .wrap>*,.faq .wrap>*{text-align:left}
.components .eyebrow,.components h2,.components .lead,.blocks .eyebrow,.blocks h2,.blocks .lead,.faq .eyebrow,.faq h2{text-align:center;margin-inline:auto}
.components .lead,.blocks .lead{max-width:62ch}
.components .shot{margin:40px 0 8px}
.names{color:var(--muted-fg);font-size:.9375rem}
.names code{display:inline-block;margin:2px 1px}
.blocks .wrap{display:block}
.blocks h3{margin-top:48px}
.blocks picture{margin:12px 0 16px}
.faq .wrap{max-width:820px}
.faq h3{margin:32px 0 6px;font-size:1.0625rem}
.faq h3+p{color:var(--muted-fg)}

.cards{display:grid;grid-template-columns:repeat(3,1fr);gap:16px;margin:32px 0 24px}
.cards article{padding:24px;border:1px solid var(--border);border-radius:var(--radius-lg);background:var(--card)}
.cards h3{margin:0 0 8px;font-size:1.0625rem}
.cards p{margin:0;color:var(--muted-fg);font-size:.9375rem}
.notice{padding:16px 20px;border:1px solid var(--border);border-inline-start:3px solid var(--primary);border-radius:var(--radius-md);background:var(--card);max-width:none!important}
.steps{margin:24px 0;padding-inline-start:0;list-style:none;counter-reset:step}
.steps>li{position:relative;margin:0 0 24px;padding-inline-start:44px;counter-increment:step}
.steps>li::before{content:counter(step);position:absolute;inset-inline-start:0;top:0;display:grid;place-items:center;width:28px;height:28px;border:1px solid var(--border-strong);border-radius:999px;background:var(--card);font-size:.875rem;font-weight:600}
.steps p{margin-bottom:8px}
.steps pre{margin:8px 0 0}
.theming ul,.compare ul{padding-inline-start:1.25em;max-width:68ch}
.theming li,.compare li{margin-bottom:6px}

.scroll{overflow-x:auto;margin:24px 0;border:1px solid var(--border);border-radius:var(--radius-lg)}
table{width:100%;min-width:640px;border-collapse:collapse;font-size:.9375rem}
caption{padding:14px 18px;color:var(--muted-fg);text-align:left;font-size:.875rem}
th,td{padding:12px 18px;border-top:1px solid var(--border);text-align:left;vertical-align:top}
thead th{background:var(--card);color:var(--muted-fg);font-size:.8125rem;font-weight:500;letter-spacing:.04em;text-transform:uppercase}
tbody th{font-weight:600}

section.cta{background:linear-gradient(var(--primary-soft),transparent 80%),var(--bg);text-align:center}
.cta h2{max-width:22ch;margin-inline:auto}
.cta p{margin-inline:auto}
.cta .buttons{justify-content:center}

.site-footer{border-top:1px solid var(--border);padding:56px 0 40px;background:var(--bg)}
.cols{display:grid;grid-template-columns:1.4fr 1fr 1fr 1fr;gap:32px}
.site-footer h2{margin:0 0 12px;font-size:.875rem;font-weight:600;letter-spacing:.02em}
.site-footer p{margin:0;color:var(--muted-fg);font-size:.9375rem}
.site-footer ul{margin:0;padding:0;list-style:none}
.site-footer li a{display:inline-block;min-height:28px;padding:2px 0;color:var(--muted-fg);font-size:.9375rem;text-decoration:none}
.site-footer li a:hover{color:var(--fg);text-decoration:underline}
.site-footer .legal{margin:40px 0 0;padding-top:24px;border-top:1px solid var(--border);color:var(--subtle-fg);font-size:.875rem;max-width:none}

#app-root{position:fixed;inset:0;padding:0;border:0;background:var(--bg)}
#app-root[data-state="loading"]{visibility:hidden}
#app{display:block;width:100%;height:100%}
html[data-view="live"],html[data-view="live"] body{height:100%;overflow:hidden}
html[data-view="live"] #text{display:none}
.loader{position:fixed;inset-inline:0;bottom:16px;z-index:50;display:flex;justify-content:center;pointer-events:none}
.loader:empty{display:none}
.loader>*{pointer-events:auto;max-width:min(92vw,560px);margin:0;padding:10px 16px;border:1px solid var(--border-strong);border-radius:var(--radius-md);background:var(--card);color:var(--fg);font:inherit;font-size:.9375rem;box-shadow:0 8px 32px rgb(0 0 0/.25)}
.loader button{cursor:pointer;min-height:36px}
html[data-view=live] .loader{position:absolute;inset:auto;width:1px;height:1px;margin:-1px;overflow:hidden;clip:rect(0 0 0 0);white-space:nowrap}
.note{margin:0;padding:12px 16px;background:var(--card);border-bottom:1px solid var(--border);max-width:none}

@media (max-width:1023px){
  section.hero{text-align:left}
  .hero .lead,.hero p,.badges,.hero .buttons,.hero pre,.hero picture{margin-inline:0;justify-content:flex-start}
  h1{margin-inline:0}
  .cards{grid-template-columns:repeat(2,1fr)}
  .cols{grid-template-columns:1fr 1fr}
}
@media (max-width:639px){
  .stats{grid-template-columns:repeat(2,1fr)}
  .stats dd{font-size:1.625rem}
  .cards{grid-template-columns:1fr}
  .cols{grid-template-columns:1fr}
  .hero .buttons .btn{width:100%}
  .bar{gap:4px 12px}
  .tools{margin-inline-start:0;width:100%;flex-wrap:wrap}
}
"#;
