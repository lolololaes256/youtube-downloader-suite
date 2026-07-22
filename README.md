# 🚀 Self-Hosted YouTube Downloader (Rust + Chrome Extension)

A lightning-fast, self-hosted YouTube downloader suite. This project uses a custom Chrome/Chromium Extension to grab the URL of the video you are currently watching and sends it to a custom backend Rust server. The server processes the download using `yt-dlp` and `ffmpeg`, and streams the file directly back to your browser.

This repository is structured as a monorepo containing three main parts:
1. **The Rust Backend** (Handles the actual downloading and file conversion).
2. **Local Extension** (For running the whole system directly on your PC).
3. **Live/Remote Extension** (For running the server on a Raspberry Pi/VPS and accessing it remotely via Cloudflare Tunnels).

---

## ✨ Features

* **Background Processing:** Send the download command from the extension popup and close it immediately. The download triggers automatically when the backend finishes processing.
* **Auto-Cleanup:** To prevent your server's storage from filling up, the Rust backend automatically deletes session folders 10 minutes after processing.
* **Format Selection:** Choose between high-quality Audio (MP3, FLAC, WAV, OPUS, etc.) or Video (from 144p up to 4K).
* **Cross-Origin Streaming:** Built with Axum and fully configured CORS to stream files straight to your browser.

---

## 📂 Project Structure

```text
youtube-downloader-suite/
│
├── backend/                  # The Rust server (axum/tokio)
│   ├── src/main.rs           
│   └── Cargo.toml            
│
├── extension-local/          # Extension configured for localhost:3000
│   ├── background.js         
│   ├── manifest.json         
│   ├── popup.html
│   └── popup.js
│
└── extension-live/           # Extension configured for a remote/Cloudflare URL
    ├── background.js         
    ├── manifest.json         
    ├── popup.html
    └── popup.js
```

---

## 📦 Prerequisites

Before running the backend server, you **must** manually download `yt-dlp` and `ffmpeg`. These are not included in the repository due to file size and OS-specific binaries.

1. **[yt-dlp](https://github.com/yt-dlp/yt-dlp/releases):** Download the executable for your OS (`yt-dlp.exe` for Windows, or the `yt-dlp` binary for Linux/macOS).
2. **[ffmpeg](https://ffmpeg.org/download.html):** Extract the archive and locate the `ffmpeg` and `ffprobe` executables.

Place these executables directly inside the `backend/` folder alongside `Cargo.toml`.

---

## 🛠️ Setup Instructions

### 1. Start the Rust Backend
Open a terminal, navigate to the `backend/` directory, and run the following command:

```bash
cargo run --release
```
You should see the message: `Downloader Rust backend humming on port 3000`.

### 2. Install the Chrome Extension
1. Open your Chromium-based browser (Chrome, Brave, Edge) and navigate to `chrome://extensions/`.
2. Toggle **Developer mode** ON (usually in the top right corner).
3. Click the **Load unpacked** button.
4. Select *either* the `extension-local` folder OR the `extension-live` folder depending on your setup.

### 3. Configuring the Live Edition (Optional)
If you are running the backend on a remote server (like a Raspberry Pi) and using Cloudflare Quick Tunnels to expose it, you must update the extension to point to your public URL.

1. Start your Cloudflare tunnel on your server: `cloudflared --url http://localhost:3000`
2. Open `extension-live/background.js` and replace the fetch URL with your active `.trycloudflare.com` URL.
3. Open `extension-live/manifest.json` and update the `"host_permissions"` array with the exact same URL.
4. Reload the extension in `chrome://extensions/`.

*(Note: If using free Cloudflare Quick Tunnels, your URL will change every time the tunnel restarts, requiring you to update the extension files).*

---

## ⚠️ Disclaimer
This project is intended for educational purposes and personal use. Please respect YouTube's Terms of Service and the copyright of content creators. Do not use this tool to download copyrighted material without permission.