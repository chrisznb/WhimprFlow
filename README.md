# WhimprFlow

A **local-first voice dictation app for macOS**. Tap a key, speak, and clean text lands wherever your cursor is. Speech is transcribed on-device with Whisper and cleaned up by a local LLM (filler removal, self-corrections, spoken punctuation, lists), with optional cloud cleanup. The app is free and opens with a [publik](https://publikhq.com) account.

This is a heavily extended fork of [Blueturboguy07/WhimprFlow](https://github.com/Blueturboguy07/WhimprFlow) (MIT). Not affiliated with, endorsed by, or connected to Wispr Flow or any other product.

<p align="center">
  <img src="docs/promo.gif" width="88%" alt="WhimprFlow in motion: dictate with filler words and corrections, get clean text" />
</p>

<p align="center">
  <img src="docs/home-en.png" width="49%" alt="WhimprFlow hub in English" />
  <img src="docs/home-de.png" width="49%" alt="WhimprFlow hub in German" />
</p>
<p align="center"><i>The whole app ships in English and German and follows your macOS language.</i></p>

## What it does

- **On-device ASR**: Whisper (whisper.cpp, Metal), multilingual with auto language detection. German and English work great, including mixed use.
- **Local LLM cleanup**: Qwen (llama.cpp) removes fillers ("um", "ähm"), resolves spoken self-corrections ("Dienstag, nee warte, Donnerstag"), converts spoken punctuation ("Punkt", "question mark"), formats lists. Persistent KV cache: the prompt prefix is prefilled once, so cleanup is fast.
- **Optional cloud cleanup**: OpenAI, Anthropic, or any OpenAI-compatible API (Mistral, OpenRouter, Groq) via a custom base URL. Keys live in the macOS keychain, never in files. Cleanup never sends audio. Audio leaves your Mac only if you switch speech recognition itself to a cloud API.
- **The pill**: a small floating bar above the Dock. Tap your dictation key (Fn) to toggle recording, hold it for push-to-talk, Esc cancels. Hover the pill for a mic button. Drag it anywhere; it snaps to screen edges and corners, and turns vertical on the side edges.
- **Context awareness**: reads the text around your cursor (Accessibility API) so cleanup understands names and what you are replying to. Follow-up dictations within 90 seconds carry the previous one as context. With local cleanup all of it stays on your Mac; toggle in Settings.
- **Snippets**: say a trigger phrase ("my email address"), get the stored replacement.
- **Style**: formal / casual / very casual output per app category (personal chat, work chat, email, other), detected from the app you dictate into.
- **Transforms**: select text anywhere, press Alt+1/2/3, and the selection is rewritten in place (polish, prompt-engineer, organize). Prompts and shortcuts are editable.
- **Scratchpad**: a quiet autosaving page in the hub for long-form dictation.
- **Quality-of-life**: personal dictionary with auto-learn, usage stats and streaks, silence-hallucination filter, smart spacing when dictating mid-text, pauses Spotify/Music while recording, menu-bar-only app with autostart.

## Install

### Option 1: Download

Grab the latest `.zip` from [Releases](../../releases), unzip, and drag `WhimprFlow.app` into `/Applications`.

The app is not notarized, so macOS will refuse to open the download and may even claim it is "damaged" (it is not). Clear the quarantine flag once in Terminal, then open normally:

```bash
xattr -cr /Applications/WhimprFlow.app
```

On first launch, sign in with publik: the app opens the sign-in in its own window, and nothing else starts before that. Then grant Accessibility and Microphone when asked. The app offers the speech-model download right in the Hub (547 MB, one click); the optional local cleanup model lives in Settings under Models. Updates install themselves from the tray menu ("Check for updates").

### Option 2: Build from source

Requires Rust (stable), Node + pnpm, cmake, and the Xcode command-line tools.

```bash
git clone https://github.com/chrisznb/WhimprFlow.git
cd WhimprFlow/ui && pnpm install && cd ..
ui/node_modules/.bin/tauri build --bundles app
cargo build --release -p whimpr-llm-worker
cp target/release/whimpr-llm-worker target/release/bundle/macos/WhimprFlow.app/Contents/MacOS/
cp -R target/release/bundle/macos/WhimprFlow.app /Applications/
```

If you have an Apple Development certificate, sign the app with it so macOS permissions survive rebuilds:

```bash
codesign --force --deep -s "Apple Development: Your Name (TEAMID)" /Applications/WhimprFlow.app
```

### Models (manual alternative)

The app downloads models for you on first launch. If you prefer curl, put them in `~/Library/Application Support/WhimprFlow/models/`:

```bash
mkdir -p ~/Library/Application\ Support/WhimprFlow/models
cd ~/Library/Application\ Support/WhimprFlow/models
# Whisper (multilingual, quantized, 547 MB)
curl -LO https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q5_0.bin
# Local cleanup LLM (2.4 GB) — optional if you use a cloud engine
curl -L -o qwen3-4b-instruct-2507-q4_k_m.gguf https://huggingface.co/unsloth/Qwen3-4B-Instruct-2507-GGUF/resolve/main/Qwen3-4B-Instruct-2507-Q4_K_M.gguf
```

No local LLM? Set the cleanup engine to OpenAI in Settings and point the base URL at any OpenAI-compatible API.

## Report a bug

The bug button sits at the top right of every screen, and "Report a Bug" is in the menu-bar menu. The report goes to publik, with your text, the screenshots you add, the lines under "Also sent" and your publik sign-in. The page shows all of that before you send it.

## Privacy

**Your voice and your text.** ASR and default cleanup run on-device. Cloud cleanup is opt-in. It sends the transcript to the provider you choose, together with matching dictionary words, the name of the app you dictate into and, while context awareness is on, the text around your cursor. Cloud speech recognition is opt-in too and sends the audio of a dictation. API keys are stored in the macOS keychain.

**The publik account.** WhimprFlow asks you to sign in with [publik](https://publikhq.com) and checks the sign-in every time it starts, so starting needs an internet connection. Dictation does not, once the app is running. publik receives a random install ID, the app version, your operating system and chip type, and the account you sign in with. The app does not send it recordings, transcripts, or the name of your Mac. A bug report contains what you put into it.

**Usage counting.** While you are signed in, the app tells publik that it was opened and, every 30 minutes, that it is still running. Turn this off with `DO_NOT_TRACK=1` or `PUBLIK_TELEMETRY=0` in the environment, or with `{"usage": false}` in `~/Library/Application Support/publik/consent.json`. The released app has no setting to turn off the sign-in itself.

publik processes this data in the USA, see its [privacy policy](https://publikhq.com/privacy).

## License

MIT, see [LICENSE](LICENSE). Based on [Blueturboguy07/WhimprFlow](https://github.com/Blueturboguy07/WhimprFlow).

The fonts EB Garamond and Figtree are under the SIL Open Font License, see [ui/public/fonts](ui/public/fonts).
