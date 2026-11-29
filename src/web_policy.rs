//! Web navigation and immutable bundled resources; no disk or engine access.
pub const HELP_URL: &str = "http://drdjhelp.localhost/index.html";
pub const HOME_URL: &str = "https://www.beatport.com/";
pub const CSP:&str="default-src 'none'; style-src 'self'; img-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
pub fn allowed(value: &str) -> bool {
    if value.len() > 8192 || value.chars().any(char::is_control) {
        return false;
    }
    let Ok(url) = url::Url::parse(value) else {
        return false;
    };
    if !url.username().is_empty() || url.password().is_some() || url.port() == Some(0) {
        return false;
    }
    (url.scheme() == "https" && url.host_str().is_some())
        || (url.scheme() == "http"
            && url.host_str() == Some("drdjhelp.localhost")
            && url.port().is_none())
}
/// Runtime102+ includes the InPrivate controller options required by this host.
pub fn private_runtime(version: &str) -> bool {
    version
        .split('.')
        .next()
        .and_then(|n| n.parse::<u32>().ok())
        .is_some_and(|major| major >= 102)
}
/// OAuth query/fragment values never enter host status/history/logs.
pub fn display_url(value: &str) -> String {
    let Ok(mut url) = url::Url::parse(value) else {
        return "Invalid address".into();
    };
    url.set_query(None);
    url.set_fragment(None);
    let _ = url.set_username("");
    let _ = url.set_password(None);
    url.to_string()
}
pub fn resource(value: &str) -> (&'static str, &'static [u8], u16) {
    let Ok(url) = url::Url::parse(value) else {
        return ("text/plain", b"Not found", 404);
    };
    let local = (url.scheme() == "drdjhelp" && url.host_str() == Some("localhost"))
        || (url.scheme() == "http" && url.host_str() == Some("drdjhelp.localhost"));
    if !local || url.query().is_some() {
        return ("text/plain", b"Not found", 404);
    }
    match url.path() {
        "/" | "/index.html" | "/controls.html" => (
            "text/html; charset=utf-8",
            include_bytes!(concat!(env!("OUT_DIR"), "/handbook-de.html")),
            200,
        ),
        "/handbook-en.html" => (
            "text/html; charset=utf-8",
            include_bytes!(concat!(env!("OUT_DIR"), "/handbook-en.html")),
            200,
        ),
        "/handbook-es.html" => (
            "text/html; charset=utf-8",
            include_bytes!(concat!(env!("OUT_DIR"), "/handbook-es.html")),
            200,
        ),
        "/style.css" => (
            "text/css; charset=utf-8",
            include_bytes!("../res/help/style.css"),
            200,
        ),
        "/logo.svg" => ("image/svg+xml", include_bytes!("../res/help/logo.svg"), 200),
        _ => ("text/plain; charset=utf-8", b"Help topic not found", 404),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_https_and_our_help_origin_are_navigable() {
        for u in [
            HOME_URL,
            HELP_URL,
            "https://accounts.example.org/login?state=x",
        ] {
            assert!(allowed(u), "{u}");
        }
        for u in [
            "http://example.org",
            "file:///C:/secret",
            "javascript:alert(1)",
            "data:text/html,x",
            "https://user:pass@example.org",
            "https://x:0/",
            "http://drdjhelp.localhost.evil/",
            "https://x/\n",
            "drdjhelp://localhost/controls.html",
        ] {
            assert!(!allowed(u), "{u}");
        }
    }
    #[test]
    fn help_assets_are_explicit_offline_and_csp_is_restrictive() {
        for path in ["index.html", "controls.html", "style.css", "logo.svg"] {
            let (_, bytes, status) = resource(&format!("http://drdjhelp.localhost/{path}"));
            assert_eq!(status, 200);
            assert!(!bytes.is_empty());
        }
        for u in [
            "http://drdjhelp.localhost/../../Cargo.toml",
            "file:///C:/secret",
            "https://evil/index.html",
            "drdjhelp://localhost/index.html?x=1",
        ] {
            assert_eq!(resource(u).2, 404);
        }
        assert!(CSP.contains("default-src 'none'"));
        assert!(!CSP.contains("unsafe-inline"));
    }

    #[test]
    fn offline_handbook_has_links_and_sections_for_every_chapter() {
        let (mime, bytes, status) = resource(HELP_URL);
        assert_eq!((status, mime), (200, "text/html; charset=utf-8"));
        let html = std::str::from_utf8(bytes).unwrap();
        assert!(html.contains("lang=\"de\""));
        assert_eq!(resource("http://drdjhelp.localhost/controls.html").1, bytes);

        let chapters = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res/help/chapters");
        for entry in std::fs::read_dir(chapters).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "md") {
                continue;
            }
            let stem = path.file_stem().unwrap().to_str().unwrap();
            assert!(
                html.contains(&format!("href=\"#{stem}\"")),
                "missing contents link to {stem}"
            );
            let source = std::fs::read_to_string(path).unwrap();
            for heading in source
                .lines()
                .filter_map(|line| line.trim().strip_prefix("## "))
            {
                let heading = heading
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
                    .replace('"', "&quot;");
                assert!(
                    html.contains(&format!(">{heading}</h3>")),
                    "missing topic {heading}"
                );
            }
        }
        for link in html.split("href=\"#").skip(1) {
            let (fragment, _) = link.split_once('"').unwrap();
            assert!(
                html.contains(&format!("id=\"{fragment}\"")),
                "missing target for {fragment}"
            );
        }
    }
    #[test]
    fn every_language_serves_the_complete_handbook_offline() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("res/help");
        let chapters = |folder: &std::path::Path| -> std::collections::BTreeSet<String> {
            std::fs::read_dir(folder.join("chapters"))
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
                .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
                .collect()
        };
        let original = chapters(&root);
        for language in ["en", "es"] {
            assert_eq!(chapters(&root.join(language)), original);
            let (mime, bytes, status) = resource(&format!(
                "http://drdjhelp.localhost/handbook-{language}.html"
            ));
            assert_eq!((status, mime), (200, "text/html; charset=utf-8"));
            let html = std::str::from_utf8(bytes).unwrap();
            assert!(html.contains(&format!("lang=\"{language}\"")));
            for stem in &original {
                assert!(html.contains(&format!("href=\"#{stem}\"")));
                assert!(html.contains(&format!("id=\"{stem}\"")));
            }
        }
    }
    #[test]
    fn authentication_values_do_not_enter_host_display() {
        assert_eq!(
            display_url("https://x/callback?code=private&state=secret#token"),
            "https://x/callback"
        );
    }
    #[test]
    fn old_or_unrecognized_runtimes_cannot_silently_drop_private_mode() {
        for v in ["", "invalid", "100.0.1.2", "101.0.1210.39"] {
            assert!(!private_runtime(v));
        }
        assert!(private_runtime("102.0.1245.30"));
        assert!(private_runtime("140.0.1.2"));
    }
}
