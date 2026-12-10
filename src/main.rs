#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::WebviewUrl;

fn is_allowed_host(host: &str) -> bool {
    host == "tiktok.com"
        || host.ends_with(".tiktok.com")
        || host == "tiktokcdn.com"
        || host.ends_with(".tiktokcdn.com")
        || host == "ttcdn.com"
        || host.ends_with(".ttcdn.com")
        || host == "byteoversea.com"
        || host.ends_with(".byteoversea.com")
        || host == "ibytedtos.com"
        || host.ends_with(".ibytedtos.com")
        || host == "musical.ly"
        || host.ends_with(".musical.ly")
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let url = "https://www.tiktok.com/"
                .parse::<tauri::Url>()
                .expect("invalid TikTok URL");

            let privacy_script = r#"
(() => {
  const style = document.createElement('style');
  style.textContent = '[data-e2e="ad-card"],[data-e2e="sponsored-label"],[data-e2e="toplive-ad"],.tiktok-ad,[class*="ad-container"],[data-testid*="ad"]{display:none!important}';
  (document.head || document.documentElement).appendChild(style);
})();
"#;

            let _window = tauri::WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::External(url),
            )
            .title("TikClean")
            .inner_size(1280.0, 800.0)
            .min_inner_size(800.0, 500.0)
            .resizable(true)
            .decorations(true)
            .visible(true)
            .additional_browser_args("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,OptimizationHints,MediaRouter,Translate --autoplay-policy=no-user-gesture-required --disable-background-networking --disable-component-update --disable-domain-reliability --disk-cache-size=33554432 --media-cache-size=16777216 --js-flags=--max-old-space-size=256")
            .initialization_script(privacy_script)
            .on_navigation(|url| {
                url.scheme() == "https"
                    && url
                        .host_str()
                        .map(is_allowed_host)
                        .unwrap_or(false)
            })
            .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running TikClean");
}
