//! Facts the page and the generated files share. Edit them here only.

/// The site's own origin. Every canonical URL and sitemap entry starts with it.
pub const BASE_URL: &str = "https://ui.tokito.dev";

/// The repository.
pub const REPO: &str = "https://github.com/TokitoAI/ui";

/// The library revision used for repository source links.
/// `master` until a library tag exists. A tag set here has to resolve in git, or the release
/// step (`.buildkite/steps/site-release.sh`) refuses to publish.
pub const LIB_REF: &str = "master";

/// The library's version, read from the root `Cargo.toml` when the site is built.
pub const LIB_VERSION: &str = env!("TOKITO_UI_VERSION");

/// The site's own version. A `site-vX.Y.Z` tag must match it.
pub const SITE_VERSION: &str = env!("CARGO_PKG_VERSION");
