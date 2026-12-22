//! Tzura project and support links (Help menu, About, start screen, CLI, MCP).

use serde_json::{Value, json};

/// Tzura's short product slug.
pub const APP: &str = "tzura";
/// Project entry point used by the legacy community button; now points to the Tzura repository.
pub const DISCORD: &str = "https://github.com/itzkovitzshlomo/CHOTAM-2.0";
/// Tzura project home until a dedicated website exists.
pub const WEBSITE: &str = "https://github.com/itzkovitzshlomo/CHOTAM-2.0";
/// Tzura project page.
pub const APP_PAGE: &str = "https://github.com/itzkovitzshlomo/CHOTAM-2.0";
/// Tzura source repository.
pub const GITHUB: &str = "https://github.com/itzkovitzshlomo/CHOTAM-2.0";
/// Where to report bugs and request features.
pub const ISSUES: &str = "https://github.com/itzkovitzshlomo/CHOTAM-2.0/issues";

/// All links as JSON (the `app.links` command).
pub fn all() -> Value {
    json!({
        "discord": DISCORD,
        "website": WEBSITE,
        "appPage": APP_PAGE,
        "github": GITHUB,
        "issues": ISSUES,
    })
}

/// A link by key (`discord`, `website`, `appPage`, `github`, `issues`).
pub fn get(key: &str) -> Option<&'static str> {
    Some(match key {
        "discord" => DISCORD,
        "website" => WEBSITE,
        "appPage" => APP_PAGE,
        "github" => GITHUB,
        "issues" => ISSUES,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_links_point_to_the_tzura_repository() {
        assert_eq!(APP, "tzura");
        assert_eq!(APP_PAGE, GITHUB);
        assert_eq!(WEBSITE, GITHUB);
        assert_eq!(DISCORD, GITHUB);
        assert_eq!(GITHUB, "https://github.com/itzkovitzshlomo/CHOTAM-2.0");
        assert!(ISSUES.starts_with(GITHUB));
        for k in ["discord", "website", "appPage", "github", "issues"] {
            assert!(get(k).is_some_and(|u| u.starts_with("https://")), "{k}");
            assert_eq!(all()[k], get(k).unwrap());
        }
    }
}}
