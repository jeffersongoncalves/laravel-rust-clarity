//! Microsoft Clarity tracking script for Laravel for Rust, configured from the database.
//!
//! [`ClaritySettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `clarity` group as the PHP package. [`render`] returns the `<script>` for your layout.

use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// The `clarity` settings group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaritySettings {
    /// Microsoft Clarity project ID (Settings > Setup). Empty = no script.
    pub project_id: Option<String>,
}

impl Settings for ClaritySettings {
    const GROUP: &'static str = "clarity";
}

impl ClaritySettings {
    /// Letters and digits only.
    #[must_use]
    pub fn has_valid_project_id(&self) -> bool {
        self.project_id
            .as_deref()
            .is_some_and(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric()))
    }
}

/// HTML-escape text for content and quoted attributes.
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from`).
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The Clarity snippet, or `""` without a valid project ID.
#[must_use]
pub fn script(settings: &ClaritySettings, nonce: Option<&str>) -> String {
    if !settings.has_valid_project_id() {
        return String::new();
    }
    format!(
        r#"<script{}>
    (function(c,l,a,r,i,t,y){{
        c[a]=c[a]||function(){{(c[a].q=c[a].q||[]).push(arguments)}};
        t=l.createElement(r);t.async=1;t.src="https://www.clarity.ms/tag/"+i;
        y=l.getElementsByTagName(r)[0];y.parentNode.insertBefore(t,y);
    }})(window, document, "clarity", "script", {});
</script>"#,
        nonce_attribute(nonce),
        js(&settings.project_id)
    )
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<ClaritySettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
