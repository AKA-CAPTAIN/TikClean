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
  const removeAds = () => {
    document.querySelectorAll(
      '[data-e2e="ad-card"], [data-e2e="sponsored-label"], [data-e2e="toplive-ad"], .tiktok-ad, [class*="ad-container"], [data-testid*="ad"]'
    ).forEach(el => el.remove());
  };

  removeAds();
  if (document.documentElement) {
    new MutationObserver(removeAds).observe(document.documentElement, {
      childList: true,
      subtree: true
    });
  }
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
