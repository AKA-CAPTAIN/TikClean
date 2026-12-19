# TikClean

<img src=".github/assets/tikclean-preview.png" alt="TikClean application preview" width="960">

TikTok in a compact native window, for Windows.

Tauri again: WebView2 loads tiktok.com, links are kept inside TikTok's own domains, and the injected cleanup removes supported ad containers. Low overhead is the entire reason this exists.

## What you need

Windows 10 or newer, the WebView2 runtime (already there on current Windows), Rust and the Microsoft C++ Build Tools.

## Build

```powershell
cargo build --release
```

Output: `target\release\tikclean.exe`.

## Privacy

TikClean does not run a separate tracking service. It opens TikTok directly and applies local page cleanup. TikTok and ByteDance may still collect data under their own policies and account settings.

TikTok is a trademark of its owner. This project is not affiliated with them.

## License

MIT, copyright (c) 2026 AKA-CAPTAIN.
