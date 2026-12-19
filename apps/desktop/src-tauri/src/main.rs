#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    WebviewUrl, WebviewWindowBuilder,
    webview::{NewWindowResponse, Url},
};

#[cfg(debug_assertions)]
const PORTAL: &str = match option_env!("SLATEPENCIL_DESKTOP_URL") {
    Some(url) => url,
    None => "http://localhost:3000",
};
#[cfg(not(debug_assertions))]
const PORTAL: &str = env!(
    "SLATEPENCIL_DESKTOP_URL",
    "Set SLATEPENCIL_DESKTOP_URL to the HTTPS origin of the Slatepencil portal before bundling."
);

fn portal_origin(value: &str, allow_loopback_http: bool) -> Result<Url, &'static str> {
    const ERROR: &str = "SLATEPENCIL_DESKTOP_URL must be the HTTPS origin of the portal.";
    let url = Url::parse(value).map_err(|_| ERROR)?;
    let uses_loopback = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    let allowed_scheme =
        url.scheme() == "https" || (allow_loopback_http && url.scheme() == "http" && uses_loopback);
    if allowed_scheme
        && url.has_host()
        && url.username().is_empty()
        && url.password().is_none()
        && url.path() == "/"
        && url.query().is_none()
        && url.fragment().is_none()
    {
        Ok(url)
    } else {
        Err(ERROR)
    }
}

fn open_external(url: &Url) {
    if matches!(url.scheme(), "https" | "mailto")
        && url.username().is_empty()
        && url.password().is_none()
        && open::that_detached(url.as_str()).is_err()
    {
        eprintln!("Slatepencil could not open the link in the default application.");
    }
}

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            let portal = portal_origin(PORTAL, cfg!(debug_assertions))?;
            let origin = portal.origin();
            let page_origin = origin.clone();
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(portal))
                .title("Slatepencil")
                .inner_size(1280.0, 820.0)
                .min_inner_size(960.0, 600.0)
                .center()
                .on_navigation(move |url| {
                    if url.origin() == page_origin {
                        true
                    } else {
                        open_external(url);
                        false
                    }
                })
                .on_new_window(move |url, _features| {
                    if url.origin() == origin {
                        NewWindowResponse::Allow
                    } else {
                        open_external(&url);
                        NewWindowResponse::Deny
                    }
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
}

#[cfg(test)]
mod tests {
    use super::portal_origin;

    #[test]
    fn accepts_a_portal_origin_and_http_loopback_only_in_development() {
        assert!(portal_origin("https://portal.example.test", false).is_ok());
        assert!(portal_origin("http://localhost:3000", true).is_ok());
        assert!(portal_origin("http://localhost:3000", false).is_err());
        for url in [
            "http://portal.example.test",
            "https://name:secret@portal.example.test",
            "https://portal.example.test/login",
            "https://portal.example.test/#login",
            "https://portal.example.test/?next=login",
            "file:///etc/passwd",
        ] {
            assert!(portal_origin(url, true).is_err(), "accepted {url}");
        }
    }
}
