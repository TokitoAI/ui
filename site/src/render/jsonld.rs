//! The structured data: one `@graph` that search engines and answer engines read.
use crate::config::{BASE_URL, LIB_TAG, REPO};
use crate::content::{Content, OG_ALT, TITLE};
use serde_json::{json, Value};

/// The `@id` of the organisation. It matches the node on tokito.dev, so the two merge into one entity.
const ORGANISATION: &str = "https://tokito.dev/#organization";

/// The graph as a value.
pub fn graph(c: &Content) -> Value {
    let website = format!("{BASE_URL}/#website");
    let webpage = format!("{BASE_URL}/#webpage");
    let code = format!("{BASE_URL}/#code");
    let faq = format!("{BASE_URL}/#faq");
    json!({
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "Organization",
                "@id": ORGANISATION,
                "name": "Tokito",
                "url": "https://tokito.dev/",
                "logo": "https://tokito.dev/tokito-mark.svg",
                "sameAs": ["https://github.com/TokitoAI"],
            },
            {
                "@type": "WebSite",
                "@id": website,
                "url": format!("{BASE_URL}/"),
                "name": "TokitoUI",
                "inLanguage": "en-GB",
                "publisher": { "@id": ORGANISATION },
            },
            {
                "@type": "WebPage",
                "@id": webpage,
                "url": format!("{BASE_URL}/"),
                "name": TITLE,
                "description": c.description,
                "isPartOf": { "@id": website },
                "about": { "@id": code },
                "primaryImageOfPage": {
                    "@type": "ImageObject",
                    "url": format!("{BASE_URL}/og.png"),
                    "width": 1200,
                    "height": 630,
                    "caption": OG_ALT,
                },
                "inLanguage": "en-GB",
            },
            {
                "@type": "SoftwareSourceCode",
                "@id": code,
                "name": "TokitoUI",
                "alternateName": "tokito_ui",
                "description": c.description,
                "codeRepository": REPO,
                "programmingLanguage": { "@type": "ComputerLanguage", "name": "Rust" },
                "runtimePlatform": "egui 0.38",
                "version": LIB_TAG.trim_start_matches('v'),
                "license": "https://spdx.org/licenses/MIT.html",
                "isAccessibleForFree": true,
                "author": { "@id": ORGANISATION },
                "keywords": ["egui", "Rust", "GUI", "components", "accessibility", "design system"],
            },
            {
                "@type": "FAQPage",
                "@id": faq,
                "isPartOf": { "@id": webpage },
                "mainEntity": c.faq.iter().map(|item| json!({
                    "@type": "Question",
                    "name": item.question,
                    "acceptedAnswer": { "@type": "Answer", "text": item.answer.plain() },
                })).collect::<Vec<_>>(),
            },
        ],
    })
}

/// The graph as one line of JSON, safe to put in a script element.
pub fn script(c: &Content) -> String {
    serde_json::to_string(&graph(c))
        .expect("the graph serialises")
        .replace('<', "\\u003c")
}
