# ScreenPier

Show a monitor or an application window from your computer on a phone or tablet. The other device only needs a web browser.

![A computer sharing its screen, and the same picture on a phone](docs/images/hero.png)

> **Early development.** Screen sharing currently works on Windows only.

The first time it runs, Windows Firewall asks whether to allow ScreenPier; allow it on private networks, or phones cannot connect. Installers are not code-signed yet, so Windows SmartScreen may warn about an unknown publisher.

## Features

- Share a whole monitor or a single window
- Several sharing sessions at once, one tab per session
- Join by scanning a QR code
- Phone toolbar for full screen, rotate, fill and touch lock, in three styles
- Every new device must be approved on the computer before it can watch
- Connection history, and blocking or unblocking devices per session
- Low-latency video over WebRTC, encoded with hardware H.264 at 30 or 60 fps
- Optional HTTPS, and dark or light theme
- English and Turkish interface
- Keeps sharing from the system tray when minimized or closed

## How it works

| 1. Pick a screen or an app | 2. Scan the code |
|---|---|
| ![List of windows that can be shared](docs/images/pick.png) | ![QR code of a session](docs/images/scan.png) |
| **3. Approve the device** | **Make it yours** |
| ![Question with the pairing code](docs/images/approve.png) | ![Settings page](docs/images/settings.png) |

The screenshots use sample content.

## Resource use

Measured on one Windows 11 PC with a development build. RAM is the private memory of all ScreenPier processes, including the WebView2 interface; CPU is a share of the whole processor.

| State | RAM | CPU |
|---|---|---|
| Nothing shared, home page open | about 115 MB | about 0.3% |
| Sharing, no device connected | about 140 MB | under 1% |
| The same, hidden in the tray | about 105 MB | about 0.1% |
| Streaming one window at 1080p, 30 fps, to one device | about 165 MB | about 1.5% |
| The same at 60 fps | about 170 MB | about 2.5% |
| Streaming at 30 fps, hidden in the tray | about 140 MB | about 0.8% |

Frames are scaled, converted and encoded on the graphics card, and only while a device is watching. Each state was measured for 10 seconds; long sessions have not been measured yet.

## Using a phone as a second monitor

ScreenPier shares monitors that Windows already has. To get an extra one, use **either** of these:

- **Virtual display driver:** install [Virtual Display Driver](https://github.com/VirtualDrivers/Virtual-Display-Driver), a separate open-source project (MIT). Installing it needs administrator permission.
- **Dummy plug:** a small HDMI or DisplayPort adapter that makes Windows think a monitor is connected. No software needed.

Then press **Win + P**, choose **Extend**, share the new monitor in ScreenPier and drag windows onto it. The phone only shows the picture; touch control is not supported.

## Security

The video is always encrypted by WebRTC. How the connection is set up depends on **secure mode** (in Settings, off by default):

- **Off:** the page and the connection setup use plain HTTP. Someone on the same network could read or tamper with them, and by copying what an approved device sends, connect as that device **without being approved**. Use this only on networks you trust, such as your home Wi-Fi.
- **On:** only HTTPS is accepted. ScreenPier creates its own certificate, so the phone shows a warning the first time you connect. This protects against eavesdropping. It protects against an active attacker only if you compare the certificate fingerprint shown in Settings before accepting the warning.

Either way, the computer asks you before a new device can watch. With secure mode off, that check does not stop someone who can sniff your network.

## Uninstalling

Open Windows **Settings → Apps → Installed apps**, find ScreenPier and choose **Uninstall**. If ScreenPier is running, the uninstaller asks to close it, and it lists every file it deletes. This is all that ScreenPier puts on a computer:

| What | Where | Removed |
|---|---|---|
| The program | `%LOCALAPPDATA%\ScreenPier` | always |
| Shortcuts | desktop, Start menu | always |
| Secure mode setting and its certificate with private key | `%APPDATA%\io.github.kaanmengutay.screenpier` | if **Also delete my settings…** is ticked, as it is at first |
| Language, theme and other choices, browser cache | `%LOCALAPPDATA%\io.github.kaanmengutay.screenpier` | same |
| Registry entries | `HKCU\Software\kaanmengutay\ScreenPier` | same |
| Entry in the list of installed apps | registry | always |
| Firewall rule, if you allowed one | Windows Firewall | if you answer **Yes**; needs administrator permission |

These stay, because they are not part of ScreenPier:

- WebView2, a Windows component that other apps use too.
- A virtual display driver, if you installed one. Uninstall it separately.
- Traces that Windows itself keeps about programs you ran.
- On the phone: the toolbar choices and a random device key, in the browser's data for the computer's address. If you accepted the certificate or added the page to the home screen, remove those there.

To uninstall without a window, run `"%LOCALAPPDATA%\ScreenPier\uninstall.exe" /S /DELETEAPPDATA`. Nobody can answer questions then, so a firewall rule stays.

## Building from source

You need [Node.js](https://nodejs.org), [Rust](https://rustup.rs) and, on Windows, the Visual Studio C++ Build Tools with the Windows SDK.

```sh
npm install
npm run tauri dev    # run in development
npm run tauri build  # build the installer
npm run check        # types, formatting, lints and tests
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). [docs/architecture.md](docs/architecture.md) explains how the parts fit together, [docs/test-scenarios.md](docs/test-scenarios.md) lists what to test, and [AGENTS.md](AGENTS.md) holds the rules for people and AI coding agents.

## Roadmap

- macOS and Linux support

## License

[MIT](LICENSE)

The bundled [Geist](https://github.com/vercel/geist-font) fonts are licensed under the [SIL Open Font License](src/fonts/OFL.txt).

ScreenPier is inspired by the idea behind [Deskreen](https://github.com/pavlobu/deskreen) and is written from scratch; it shares no code with it.
