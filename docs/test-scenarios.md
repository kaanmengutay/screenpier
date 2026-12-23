# Test scenarios

`npm run check` covers types, lints and the unit tests (approval rules, certificate,
frame sizes). The steps below need the running app. Do the ones that match your change.

| Changed | Run |
|---|---|
| Capture, video, WebRTC | A, B, F, G, and the `--ignored` tests |
| Approval, server, phone page | B, C, D, E |
| Window, styles | A, H, I |
| Tray, window buttons | F, I |
| Installer, files the app stores | J |
| Updates | K |

You can use a second browser window on the computer as the phone. Before a release, test
with a real iPhone and a real Android device: full screen and rotating differ.

## A. Sharing

1. Start a new session. **Screens** and **Apps** list what is open, with thumbnails;
   ScreenPier itself is not listed.
2. Pick a window. A QR code and an address appear, and the preview shows the window.
3. Share a second source in another tab. Both keep working.
4. Close the shared window. The tab says it closed, and the phone says so too.
5. Pick a new source in that tab. A new QR code appears.
6. Close the tab, then choose **Start with a new code** in the message at the bottom.

## B. Watching

1. Open the address on the phone. It shows a 4-digit code and no picture.
2. The computer shows the same code. Choose **Allow**: the picture appears within a
   second or two, even if nothing on the screen moves.
3. Reload the phone page. The picture returns without a new question.
4. Connect a second device. Both watch.
5. Move a window or play a video: the picture is smooth, close to the chosen frame rate.
6. Turn off the phone's Wi-Fi. Within about 30 seconds the device disappears from the
   list. Turn it on again: it reconnects by itself.

## C. Approval

1. Choose **Deny**. The phone says it was not allowed and offers **Try again**. Trying
   again does not ask the computer.
2. The device is under **Blocked**. Choose **Unblock** and try again on the phone: the
   computer asks again.
3. Disconnect a watching device. Its picture disappears, the phone leaves full screen and says
   so. It is not under **Blocked**; **Try again** on the phone asks the computer again.
4. **History** lists connected, left, disconnected and blocked, newest first.
5. Let a request arrive while another tab is open: a bar at the bottom leads to it.
6. Let three devices wait at once. A fourth is turned away.
7. Press Enter right after the question appears. It must not allow.

## D. Secure mode

1. With a session open, the switch is disabled and says why.
2. Turn it on without sessions. New addresses start with `https://`, and Settings shows
   a certificate fingerprint.
3. The phone warns once, then works. The fingerprint matches the one in the browser.
4. An address with `http://` is refused.
5. Restart the app. Secure mode is still on and the fingerprint is the same.

## E. Phone toolbar

Repeat for all three styles (Settings → Phone toolbar); a connected phone changes at
once.

1. Tap: the toolbar appears, and hides after 5 seconds or with another tap.
2. **Full screen**, **Rotate** and **Fill** work, in portrait and landscape.
3. **Lock**: taps no longer open the toolbar. Unlock by holding (pill), swiping up
   (edge) or tapping (top strip).
4. End the share in full screen. The phone leaves full screen and shows a message.

## F. Background

1. With **Run in the background** on, minimize and close hide the window. The phone keeps
   its picture.
2. A new request brings the window back. After a denial it only flashes for a minute.
3. Start the app a second time: the existing window opens.
4. Quit from the tray menu while a device watches: the app asks first.
5. Turn the setting off. Closing the window now quits, and asks first if a device
   watches.

## G. Picture

1. Share a window with known colours. They look the same on the phone.
2. Resize the window. The picture follows once something in it moves (see "Known limits"
   in [architecture.md](architecture.md)).
3. Share a monitor wider than 1920 pixels. The picture is scaled down, not cut off.
4. Compare 30 and 60 fps. The choice applies to shares started afterwards.
5. Compare CPU and memory with the table in the README: idle, sharing, streaming, hidden.
   Connect and disconnect about 20 times: memory does not keep growing.

## H. Look

Check each changed page in Turkish and English, in dark and light, and at about 1000, 760
and 600 pixels wide.

1. No text is cut off or overlaps, in either language.
2. A window title such as `<b>test</b>` is shown as text.
3. With "reduce motion" on in the system, nothing slides or pulses.

## I. Window

1. Tabs: open, close with the middle button, drag to reorder, pin with a right click.
   Pinned tabs stay at the start.
2. Drag the edge of the device panel; double-click resets it. The width is kept after a
   restart.
3. Minimize, maximize and close work, also while a tip or question is open.
4. Settings → **Show tips again**: the tips appear on the home page, when picking a
   source and at the QR code.

## J. Installing and uninstalling

Use a build with its own name and folders, so that your settings stay. Save this as
`test.json` outside the repository and run `npm run tauri build -- --config test.json`:

```json
{ "productName": "ScreenPier Test", "identifier": "io.github.kaanmengutay.screenpier.test" }
```

1. Install, start, allow it in the firewall, then uninstall while it runs. The uninstaller
   asks to close it, the box for settings is ticked, and it offers to remove the
   firewall rule.
2. Afterwards nothing in the README's "Uninstalling" table is left.
3. Uninstall with the box cleared: the settings are still there after installing again.
4. Install over an older version and choose to uninstall first: the box is not ticked.

## K. Updates

Build two versions of the test app from J with a throwaway key (`npx tauri signer generate`),
its `pubkey`, `createUpdaterArtifacts`, an `endpoints` address on `127.0.0.1` and
`dangerousInsecureTransportProtocol` in the test configuration. Never put that last option
in `tauri.conf.json`. Install the older version and serve `latest.json` for the newer one.

1. **New version** appears at the top, and Settings shows the notes. Nothing is downloaded
   yet.
2. **Update** shows the progress, the app restarts as the new version and says so. The
   settings are kept.
3. With a device connected, **Update** asks first.
4. Change one byte of the installer on the server: the app refuses it and keeps running.
5. Without a connection, **Check now** says that it could not check. At the start, nothing
   is said.
6. With automatic checks off, the server gets no request at the start.
