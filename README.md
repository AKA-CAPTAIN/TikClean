# TikClean

A lightweight TikTok desktop application for Windows.

## Overview

TikClean provides a compact native window for watching TikTok without a full browser interface.

## Highlights

- Native Windows interface
- Uses Microsoft Edge WebView2
- Low application overhead
- Restricted HTTPS navigation
- DOM cleanup for supported ad containers

## Requirements

- Windows 10 or newer
- Microsoft Edge WebView2
- Rust
- Microsoft C++ Build Tools

## Build

```powershell
cargo build --release
```

The executable is generated at:

```text
target\release\tikclean.exe
```

## Privacy

TikClean does not operate a separate tracking service. It opens TikTok directly and applies local page cleanup.

TikTok and ByteDance may still collect data according to their own policies and account settings.

## License

Copyright (c) 2026 AKA-CAPTAIN

Licensed under the MIT License. See [LICENSE](LICENSE).
