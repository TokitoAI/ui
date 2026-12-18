//! `sitemap.xml` and `robots.txt`.
use crate::config::BASE_URL;

/// A sitemap with the home page.
pub fn sitemap(lastmod: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"><url><loc>{BASE_URL}/</loc><lastmod>{lastmod}</lastmod></url></urlset>\n"
    )
}

/// `robots.txt`: everything is allowed and the sitemap is named.
pub fn robots() -> String {
    format!("User-agent: *\nAllow: /\n\nSitemap: {BASE_URL}/sitemap.xml\n")
}
