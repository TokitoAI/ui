//! Facts the page and the generated files share. Edit them here only.

/// The site's own origin. Every canonical URL and sitemap entry starts with it.
pub const BASE_URL: &str = "https://ui.tokito.dev";

/// The repository.
pub const REPO: &str = "https://github.com/TokitoAI/ui";

/// The library tag that the install lines and source links name.
pub const LIB_TAG: &str = "v1.0.0";

/// The site's own version. A `site-vX.Y.Z` tag must match it.
pub const SITE_VERSION: &str = env!("CARGO_PKG_VERSION");
