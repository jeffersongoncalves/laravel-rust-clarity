use laravel_rust_clarity::{ClaritySettings, script};

fn settings(id: &str) -> ClaritySettings {
    ClaritySettings {
        project_id: Some(id.into()),
    }
}

#[test]
fn renders_the_snippet_for_a_valid_project_id() {
    let html = script(&settings("abc123"), Some("n0nce"));
    assert!(html.starts_with(r#"<script nonce="n0nce">"#));
    assert!(html.contains(r#""clarity", "script", "abc123");"#));
    assert!(html.contains("https://www.clarity.ms/tag/"));
    assert!(!script(&settings("abc123"), None).contains("nonce"));
}

#[test]
fn renders_nothing_without_a_valid_project_id() {
    assert_eq!(script(&ClaritySettings::default(), None), "");
    assert_eq!(script(&settings(""), None), "");
    assert_eq!(script(&settings("abc\"</script>"), None), "");
}
