# tikclean

a small tiktok window for windows. no browser around it.

## run (this)

```powershell
cargo build --release
```

this builds the app. the file appears at `target\release\tikclean.exe`. double-click it to start.
you need rust and the microsoft c++ build tools first. webview2 is already installed on windows 10 and 11.
if you only want to check the code, `cargo check` is faster and creates no exe.

## what it does

- opens tiktok.com in a native window
- keeps links inside tiktok's own pages
- hides some ad containers with a small local script

## privacy

it runs no tracking of its own. tiktok still collects data like it always does.
this is an unofficial app, not connected to tiktok.

## license

mit, copyright (c) 2026 aka-captain
