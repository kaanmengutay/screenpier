# ScreenPier

<img src="docs/images/flag-gb.svg" alt="" height="14"> **English** | <img src="docs/images/flag-tr.svg" alt="" height="14"> [Türkçe](README.tr.md)

Turn a tablet, a phone or a spare computer into a second screen. ScreenPier shows a monitor or an application window from your computer on any device on the same network that has a modern web browser; nothing has to be installed there.

![A computer sharing its screen, and the same picture on a tablet, a laptop and a phone](docs/images/hero.png)

> **Early development.** Screen sharing currently works on Windows only.

**[Download ScreenPier for Windows](https://github.com/kaanmengutay/screenpier/releases/latest)**: get the file that ends in `setup.exe`. You can also [build it from source](#building-from-source).

The first time it runs, Windows Firewall asks whether to allow ScreenPier; allow it on private networks, or other devices cannot connect. Installers are not code-signed yet, so Windows SmartScreen may warn about an unknown publisher; [Windows warns about the installer](#windows-warns-about-the-installer) explains why and how to check the file.

### Hearing the computer on the other device

*Comes with version 0.2.0.*

At first, no sound is sent. Press the sound button below the picture on the computer and choose where the sound should come out:

| Choice | What happens |
|---|---|
| **Only the computer** | No sound goes to the devices |
| **The computer and the devices** | You hear it on both; the other device is a moment behind |
| **Only the devices** | The computer's speakers are muted while at least one device has its sound on |

Each device then asks before it plays anything, and turns its own sound on and off with **Sound** in its toolbar.

**For one device only:** press the speaker next to it in the device list. Blue means it plays the sound, grey that it may, and red with a line that it gets none. A device can also ask: it presses **Sound**, and the computer shows the question.

When you share a window, only the sound of that program is sent. When you share a monitor, everything the computer plays is sent, **including notifications and calls**, to every approved device that turns its sound on.

The computer's sound comes back when the last device turns its own off or leaves, when you stop sharing, and when you quit ScreenPier. If the app or the computer stops unexpectedly, it comes back the next time ScreenPier starts.

### Using the other device as a microphone

*Comes with version 0.2.0.*

Programs such as Discord or Zoom can use the microphone of your phone or tablet. This needs two things:

- **Secure mode**, in Settings. Browsers do not open the microphone without it.
- **[VB-CABLE](https://vb-audio.com/Cable/)**, a virtual sound driver from VB-Audio. Discord and Zoom only see the microphones in the list of Windows, and only a driver can add one to it. Everything else in ScreenPier works without it.

**Good to know:** VB-CABLE is not part of ScreenPier and **not open source**. VB-Audio offers it as donationware: you can use it for free yourself, and pay if you like. ScreenPier does not download or install it.

**Install the driver once:**

1. Download the Windows version from the [VB-CABLE page](https://vb-audio.com/Cable/) and extract the ZIP to a folder.
2. Right-click `VBCABLE_Setup_x64.exe`, choose **Run as administrator**, then **Install Driver**.
3. Restart the computer.
4. If the computer has gone silent, choose your own speakers as the sound output in Windows again.

**Use the microphone:**

1. Press **Mic** in the other device's toolbar, or the microphone next to the device on the computer.
2. Allow it in the browser and on the computer.
3. In Discord, Zoom or another program, choose **CABLE Output** as the microphone.

One device at a time can be the microphone. While it is, the device shows **Microphone on** the whole time, and you can turn it off on either side. The permission ends with the connection. If the people you talk to hear themselves, use headphones.

## Features

- Share a whole monitor or a single window
- Several sharing sessions at once, one tab per session
- Works on tablets, phones, laptops and desktop computers, several at once
- Join by scanning a QR code, or by opening the address in a browser
- Toolbar on the watching device for full screen, rotate, fill and touch lock, in three styles
- Zoom up to 400% with two fingers, with a small map that shows where you are
- Control a shared monitor by touch, if you allow it: tap, right-click, drag, scroll and type
- Hear the computer on the other device, there only or on both, chosen per device
- Use the other device as a microphone, with a separate driver
- Every new device must be approved on the computer before it can watch
- Connection history, and blocking or unblocking devices per session
- Low-latency video over WebRTC, encoded with hardware H.264 at 30 or 60 fps
- Optional HTTPS, and dark or light theme
- English and Turkish interface
- Keeps sharing from the system tray when minimized or closed
- Tells you about new versions, and installs them only when you say so

## How it works

| 1. Pick a screen or an app | 2. Scan the code |
|---|---|
| ![List of windows that can be shared](docs/images/pick.png) | ![QR code of a session](docs/images/scan.png) |
| **3. Approve the device** | **Make it yours** |
| ![Question with the pairing code](docs/images/approve.png) | ![Settings page](docs/images/settings.png) |

The screenshots use sample content.

### Step by step

1. Connect both devices to the **same network**, for example the same Wi-Fi. The computer may also use a cable to the same router. An internet connection is not needed.
2. Start a new session in ScreenPier and pick a monitor or a window.
3. On the other device, scan the QR code or open the address in a browser.
4. Compare the code on both screens and press **Allow** on the computer.
5. Tap the picture to show the toolbar: full screen, rotate, fill and touch lock. It hides again after 5 seconds.
6. Spread two fingers to zoom in, up to 400%, and drag to move around. On a computer, use the mouse wheel. The small map goes away after 5 seconds; the zoom stays.

   *Zoom comes with version 0.2.0.*

   ![Two fingers zooming in on a phone, with the small map in the corner](docs/images/zoom.png)

### Controlling the computer by touch

*Comes with version 0.2.0.*

This is off until you allow it, for one device at a time. It works when you share a whole monitor, not a single window.

1. Press **Control** in the toolbar of the other device, or the hand next to the device on the computer.
2. Press **Allow control** on the computer.

![The phone asks for control, and the computer shows the question](docs/images/allow.png)

![A tap on the phone clicks the same spot on the computer, with the four touch gestures below](docs/images/touch.png)

| On the other device | On the computer |
|---|---|
| Tap | Click |
| Hold | Right-click |
| Drag with one finger | Drag |
| Move two fingers the same way | Scroll |
| Spread or pinch two fingers | Nothing; it only zooms the picture |

**Typing:** tap where the text should go, then press **Keyboard** in the toolbar. The device's own keyboard opens, and the picture zooms in on the place you tapped. The row above it has the keys a phone lacks. Tap **Ctrl**, **Alt** or the Windows key and then another key to press both; common shortcuts such as Copy and Paste appear by name. **Paste** uses what was copied on the computer. The text goes to the program in use on the computer, even if its window is on another monitor.

On a computer, the mouse and keyboard work right away. Some shortcuts, such as Alt+Tab or Ctrl+W, stay with that computer or its browser.

**Do not type passwords while secure mode is off:** the text is not encrypted then, and someone on the same network could read it. The device shows this warning too.

While control is on, a small handle at the edge opens the toolbar; hold it to move it to a corner or the middle of a side.

ScreenPier shows who is in control, with a button to stop it. Control also ends when the connection does, and then has to be allowed again. Programs that run as administrator, and the Windows permission screen, do not react to the other device.

To stop sharing, press **Disconnect** next to a device, or **Stop sharing** for everyone. A disconnected device has to be allowed again before it sees anything.

**It does not connect?** Check these first:

- Both devices are on the same network, and neither uses mobile data or a VPN.
- It is not a guest Wi-Fi. Guest networks often keep devices apart.
- Windows Firewall allows ScreenPier on the type of network you use. Windows treats many home networks as public.

**Videos freeze when both screens play one?** This can come from the browser, even with nothing shared. We saw it in Brave: with a live stream on the second screen, videos on the main screen froze. Open one of the two in another browser.

## Settings

| Setting | What it does | At first |
|---|---|---|
| Language | English or Turkish. The page on the other device follows that device's language | English |
| Appearance | Dark, light, or the same as Windows | Dark |
| Frame rate | 30 or 60 fps. 60 is smoother and uses more power and network. Applies to new shares | 30 fps |
| Phone toolbar | Where the buttons appear on the watching device: pill, edge or top strip | Pill |
| Secure mode | Encrypts the page with HTTPS; meant for shared networks. It also lets the watching device keep its screen on. See [Security](#security) | Off |
| Run in the background | Minimizing or closing hides the window next to the clock and sharing continues. To quit, right-click the icon there | On |
| Updates | Shows your version and looks for a new one with **Check now** | |
| Look for new versions automatically | Asks GitHub at the start and once a day. See [Updates](#updates) | On |
| Tips | Shows the first-use bubbles again | |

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

Frames are scaled, converted and encoded on the graphics card, and only while a device is watching. Each state was measured for 10 seconds. In an 18-minute stream at 60 fps to one phone, the processor stayed at about 2% and memory use did not keep growing.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/data-use-dark.png">
  <img src="docs/images/data-use-light.png" width="760" alt="Data sent to one device while the screen is still, during typing, scrolling and video">
</picture>

The stream aims for at most 12 Mbit/s per device at 60 fps and 8 Mbit/s at 30 fps, with short peaks above that. Simple pictures need less, and a still one almost nothing. The chart is one recording on the PC above. This data stays on your local network and does not use your internet connection.

## Which devices can be the second screen

| Device | How to connect |
|---|---|
| Tablet or phone | Scan the QR code with the camera |
| Spare laptop or desktop computer | Press **Copy address** in ScreenPier, send the address to that computer and open it in a browser |

The watching device can run any system, such as Android, iOS, Windows, macOS or Linux. Only the computer that shares its screen needs Windows. Full screen and rotating depend on the browser; iPhones open the picture in their own video player.

## Using another device as an extra monitor

ScreenPier shares monitors that Windows already has. To get an extra one, use **either** of these:

- **Virtual display driver:** install [Virtual Display Driver](https://github.com/VirtualDrivers/Virtual-Display-Driver), a separate open-source project (MIT). Installing it needs administrator permission.
- **Dummy plug:** a small HDMI or DisplayPort adapter that makes Windows think a monitor is connected. No software needed.

Then press **Win + P** and choose **Extend**. In the Windows display settings, set the new monitor to **1920×1080** and **60 Hz**; ScreenPier sends at most 1080p at 60 fps, so higher values only give your computer more work. Share the new monitor in ScreenPier and drag windows onto it. To use the new monitor by touch, see [Controlling the computer by touch](#controlling-the-computer-by-touch).

## Security

The video is always encrypted by WebRTC. How the connection is set up depends on **secure mode** (in Settings, off by default):

- **Off:** the page and the connection setup use plain HTTP. Someone on the same network could read or tamper with them, and by copying what an approved device sends, connect as that device **without being approved**. Use this only on networks you trust, such as your home Wi-Fi.
- **On:** only HTTPS is accepted. ScreenPier creates its own certificate, so the other device shows a warning the first time you connect. This protects against eavesdropping. It protects against an active attacker only if you compare the certificate fingerprint shown in Settings before accepting the warning.

Either way, the computer asks you before a new device can watch. With secure mode off, that check does not stop someone who can sniff your network.

A device needs a second permission to control the computer. It belongs to that one connection, so copying what the device sends is not enough to get it. But with secure mode off, someone on the same network can read what you type, and someone who can change the traffic could send clicks and keys through a connection that is in control. **Turn on secure mode before you allow control on a network you share with others.** Whoever is in control can do almost anything you can do with the mouse and keyboard.

## Transparency

ScreenPier has no account, no ads, no analytics and no server of its own. Your picture goes straight from the computer to the devices you approve, over your local network.

**What it connects to**

| Connection | When | What the other side learns |
|---|---|---|
| Devices on your network that open the address | While the app runs, it listens on ports 8765 and 8766 (or other free ports if they are taken) | Before approval: only a page that shows the pairing code. After approval: the picture of what you shared, and its sound if you turn that on |
| GitHub, to look for a new version | At the start and once a day. Can be turned off in Settings; then only when you press **Check now** | Your IP address and that the updater asked. No ID, settings or usage data are sent |
| GitHub, to download a new version | Only after you press **Update** | The same |
| Your web browser | Only when you click a link in the app | Whatever the page you open sees |

The window is drawn by Microsoft Edge WebView2, a Windows component. If it is missing, the installer downloads it from Microsoft. WebView2 follows Microsoft's own privacy terms, and ScreenPier does not control what it sends.

**What it can and cannot do**

- It captures only the monitor or window you pick, and encodes video only while an approved device is watching. The window also shows you small previews of what can be shared; they stay on the computer.
- It does not record, and does not save pictures or sound to disk.
- It captures sound only after you choose a setting that sends it, and only while an approved device listens.
- It never records from the computer's own microphone. It receives sound from another device's microphone only while you allow it, and plays it only into the virtual cable. It does not leave your network through ScreenPier; the program you choose it in decides what happens to it.
- With **Only the devices**, it mutes the speakers in Windows and unmutes them afterwards. Speakers you had muted yourself stay muted.
- Another device can use the mouse and keyboard only after you allow it, one device at a time, and only while it stays connected. ScreenPier shows this the whole time, and you can stop it with one click.
- It runs without administrator rights. Only removing its firewall rule asks for them.
- It does not start with Windows.
- Connection history is kept in memory and is gone when the session ends.

What it stores on your computer, and how to remove it, is listed under [Uninstalling](#uninstalling). Known weaknesses are under [Security](#security) and [Known limits](docs/architecture.md#known-limits).

## Updates

When there is a new version, a **New version** button appears at the top of the window. It shows what changed. Nothing is downloaded or installed until you press **Update**; the app then restarts, sharing stops and your settings stay.

Each update is signed with a key that only the maintainer has. The app refuses a file whose signature does not match, or that was signed for a different version.

### Checking a download

Download ScreenPier only from this repository's [Releases](https://github.com/kaanmengutay/screenpier/releases) page. Each release has a `SHA256SUMS.txt`. In PowerShell, this must print the same value:

```powershell
Get-FileHash .\ScreenPier_0.1.0_x64-setup.exe
```

This shows that the file is the one on the release page. If you would rather not trust a ready-made file, [build it from source](#building-from-source).

### Windows warns about the installer

The installer has no Windows code-signing certificate, because these cost money every year. Windows therefore does not know the publisher, and you may see one of these:

- **The browser** says that the file is not commonly downloaded. You can choose to keep it.
- **"Windows protected your PC"** (SmartScreen): check the file as described above, then choose **More info → Run anyway**.
- **Smart App Control** in Windows 11 may block the installer completely, without a way to continue. Please do not turn this protection off just for ScreenPier.

The update signature described above is something else: the app uses it to check updates, and Windows does not look at it.

## Uninstalling

Open Windows **Settings → Apps → Installed apps**, find ScreenPier and choose **Uninstall**. If ScreenPier is running, the uninstaller asks to close it, and it lists every file it deletes. This is all that ScreenPier puts on a computer:

| What | Where | Removed |
|---|---|---|
| The program | `%LOCALAPPDATA%\ScreenPier` | always |
| Shortcuts | desktop, Start menu | always |
| Secure mode setting, its certificate with private key and, while the speakers are muted, a note of which ones | `%APPDATA%\io.github.kaanmengutay.screenpier` | if **Also delete my settings…** is ticked, as it is at first |
| Language, theme and other choices, browser cache | `%LOCALAPPDATA%\io.github.kaanmengutay.screenpier` | same |
| Registry entries | `HKCU\Software\kaanmengutay\ScreenPier` | same |
| Entry in the list of installed apps | registry | always |
| Downloaded updates | `%TEMP%\ScreenPier-…-updater-…` | always |
| Firewall rule, if you allowed one | Windows Firewall | if you answer **Yes**; needs administrator permission |

These stay, because they are not part of ScreenPier:

- WebView2, a Windows component that other apps use too.
- A virtual display driver or VB-CABLE, if you installed one. Uninstall them separately.
- Traces that Windows itself keeps about programs you ran.
- On the watching device: the toolbar choices and a random device key, in the browser's data for the computer's address. The place of the toolbar handle is kept only for the session, in that browser tab: it is deleted when the session ends or the tab is closed, and a new session does not use an old one. The zoom level is not stored. If you accepted the certificate or added the page to the home screen, remove those there.

To uninstall without a window, run `"%LOCALAPPDATA%\ScreenPier\uninstall.exe" /S /DELETEAPPDATA`. Nobody can answer questions then, so a firewall rule stays.

## Building from source

You need [Node.js](https://nodejs.org), [Rust](https://rustup.rs) and, on Windows, the Visual Studio C++ Build Tools with the Windows SDK.

```sh
npm install
npm run tauri dev    # run in development
npm run tauri build  # build the installer (without update signature)
npm run check        # types, formatting, lints and tests
```

## Contributing

Found a bug or have an idea? Open an [issue](https://github.com/kaanmengutay/screenpier/issues/new/choose), in English or Turkish. Report security problems privately, see [SECURITY.md](SECURITY.md). To change the code, start with [CONTRIBUTING.md](CONTRIBUTING.md). [docs/architecture.md](docs/architecture.md) explains how the parts fit together, [docs/test-scenarios.md](docs/test-scenarios.md) lists what to test, and [AGENTS.md](AGENTS.md) holds the rules for people and AI coding agents.

## Roadmap

- macOS and Linux support

## License

[MIT](LICENSE)

The bundled [Geist](https://github.com/vercel/geist-font) fonts are licensed under the [SIL Open Font License](src/fonts/OFL.txt).

ScreenPier is inspired by the idea behind [Deskreen](https://github.com/pavlobu/deskreen) and is written from scratch; it shares no code with it.
