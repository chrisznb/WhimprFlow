# WhimprFlow, notes for coding agents

## publik
- The app opens with Sign in with publik. The module's gate runs at start-up, before the login item, the pill, the hotkeys and any user data (`start` in `src-tauri/src/lib.rs`); it also sends usage telemetry. The sign-in runs inside the app (`embed_url`), never in a browser
- Files: `src-tauri/src/publik.rs` (publik's reference module, changes are listed at its top), `publik_gate.rs` (windows and state), `publik_report.rs` (sends bug reports), `ui/src/hub/SignIn.tsx`, `ui/src/hub/publik-report.js` and `bugButton.ts`
- Listing slug: `wimprflow` (without the first h). It is part of the scan, do not "fix" it
- `USES_AI = false`: the app calls no model through publik. Cloud engines use the person's own key
- App version: `version` in `src-tauri/tauri.conf.json`; `build.rs` hands it to the module
- Key: per-install `pk_` from `POST /installs`, stored at the publik credential path. It stays in Rust, never in the webview
- App token: `src-tauri/publik-app-token.txt` (public by design, committed) or `PUBLIK_APP_TOKEN`
- The sign-in is skipped in debug builds and in builds with another bundle identifier, never in the released app
- Check a built app: `PUBLIK_SELF_TEST=1 target/release/bundle/macos/WhimprFlow.app/Contents/MacOS/whimpr-tauri` prints `publik self-test: ok wimprflow <version>` and exits
- Never print or log a key. Tests never send a bug report to the real server
- Docs: https://publikhq.com/llms.txt, https://publikhq.com/developers, https://publikhq.com/skills/api.md
