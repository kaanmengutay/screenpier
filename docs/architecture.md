# Architecture

```mermaid
flowchart LR
  subgraph PC["Computer (Tauri app)"]
    UI["Window<br>src/"] -- "commands (invoke)" --> S["sessions.rs"]
    S --> C["capture/"] --> F["Frames<br>on the GPU"]
    F --> E["video/<br>H.264"]
    F --> P["preview.rs<br>JPEG"] --> UI
    E --> H["Hub"] --> R["peer.rs<br>WebRTC"]
    S --> O["audio/<br>Opus"] --> R
    W["server.rs + viewer/<br>HTTP(S), WebSocket"] <--> A["access.rs<br>approval"]
  end
  R -- "picture, sound" --> B["Phone browser<br>viewer.js"]
  B <-- "page, approval, setup" --> W
```

## From a click to a picture

1. The window calls `create_session` with a source id such as `monitor:1` or
   `window:<handle>`.
2. `sessions.rs` makes a random token, the address with that token and its QR code. It
   starts the capture and adds the session to the `Registry` (token → session) that the
   server reads.
3. The phone opens `/{token}`, gets one page with its style and script, and connects to
   `/{token}/ws`.
4. `access.rs` files the device as pending. The window shows its pairing code and asks.
5. After approval the phone sends a WebRTC offer; `peer.rs` answers and sends the video
   from the session's `Hub`. The WebSocket stays open for state changes.

## The computer side (`src-tauri/src`)

| File | Job |
|---|---|
| `lib.rs` | Starts everything; lists the commands |
| `sessions.rs` | Sessions and the commands the window calls |
| `access.rs` | Pending, approved and blocked devices; the rights to control, speak and hear; history |
| `server.rs` | HTTP and HTTPS servers, addresses, secure mode |
| `viewer/mod.rs` | One phone's connection: approval, then streaming |
| `viewer/index.html`, `.css`, `.js` | The phone page, joined into one file in `mod.rs` |
| `peer.rs` | WebRTC connection to one phone |
| `tls.rs` | Self-signed certificate for secure mode |
| `capture/` | Screen capture; `gpu.rs` keeps, scales and converts the latest frame |
| `video/` | Hardware H.264 encoding and the `Hub` that shares it between phones |
| `audio/` | Records sound, encodes it with Opus, mutes the speakers when only devices should play it, and plays a device's microphone into a virtual cable (`voice.rs`) |
| `input/` | Turns the messages of a device in control into mouse and keyboard input |
| `preview.rs` | JPEG for the window |
| `tray.rs` | System tray, hiding and showing the window |
| `update.rs` | Looks for a new version and installs it |
| `i18n.rs` | Language of the texts made in Rust |

`capture/`, `video/` and `audio/` have one file per operating system plus `unsupported.rs`,
which lets the rest compile elsewhere. A port to another system fills in those folders.

Things worth knowing:

- One session has one capture and one encoder, however many phones watch it.
- The encoder runs only while the `Hub` has a subscriber. It is rebuilt when the size of
  the source changes, and repeats the last frame when nothing moves.
- Sound is recorded only while the computer allows it and a device listens. It is taken from
  programs, not from the speakers, so muting them (`silence.rs`) does not stop it. Windows
  remembers a mute, so a file lists what to unmute after a crash.
- Approvals last as long as the session. The phone is recognised by a random key in its
  browser storage, so an approved device can reload without being asked about again.
- Ports are 8765 (HTTP) and 8766 (HTTPS), or any free port if they are taken.
- Hiding the window tells WebView2 that it is invisible and may use less memory
  (`rest` in `tray.rs`).

### Messages between phone and computer

JSON over the WebSocket; `viewer/mod.rs` on one side, `viewer.js` on the other.

| `type` | From | Content |
|---|---|---|
| `hello` | phone | `device`: the browser's key, 16–64 characters; `touch`: whether touch is its main input, to tell tablets from computers |
| `waiting` | computer | `code`: pairing code to show |
| `approved` | computer | – |
| `offer` | phone | `sdp` |
| `answer` | computer | `sdp` |
| `state` | computer | `live`: whether the source is still open |
| `control` | phone | `wanted`: ask for control, or give it back |
| `control` | computer | `state`: `off`, `asking` or `on`; `possible`: whether this source can be controlled |
| `input` | phone | `action`: `move`, `down`, `up` or `scroll`, with a place from 0 to 1; `text` with characters; or `key` with a name and `ctrl`, `alt`, `shift`, `win`. Ignored unless control is `on` |
| `sound` | computer | `state`: `off`, `asking`, or `ready`: this device may play it |
| `sound` | phone | `wanted`: turn the sound on or off here; when `off`, asks the computer |
| `microphone` | phone | `wanted`: ask to be the microphone, or stop |
| `microphone` | computer | `state`: `off`, `asking` or `on` |
| `bar` | computer | `style`: toolbar `a`, `b` or `c` |
| `rejected` | computer | Denied or too many requests; the connection closes |
| `disconnected` | computer | Disconnected there, not blocked; the connection closes |
| `ended` | computer | The session is over; the connection closes |

## The window (`src`)

No framework: `state.ts` holds everything, `render.ts` draws it, `actions.ts` changes it.

```
main.ts          starts everything
state.ts         what the window remembers
types.ts         data shared with Rust
render.ts        state -> HTML, only when something changed
actions.ts       data-act="name" -> function
sessions.ts      starting and ending shares, deciding about devices
sources.ts       list of screens and windows
settings.ts      changing the settings
updates.ts       new versions of the app
polling.ts       asks Rust for sessions and previews while visible
window.ts        window buttons, hiding, quitting
appearance.ts    theme and language
images.ts        thumbnails and previews
pages/           one file per page
components/      shared pieces and everything shown over a page
interactions/    dragging tabs, the tab menu, resizing the panel
styles/          one file per area; the order is in styles.css
```

Rust does not push state to the window. `polling.ts` asks once a second for sessions and
more often for the open preview. The only events are the window's own and
`quit-requested` from the tray menu.

`render()` compares a snapshot of the state and stops if nothing changed. The frame
count is written to the page directly, so it does not cause a redraw every second.

### Adding a setting

1. Add the field to `state` in `state.ts`, read from `localStorage`.
2. Add a row in `pages/settings.ts` with a `data-act`.
3. Add the action in `actions.ts` and the change in `settings.ts`.
4. If Rust needs it, add a command, list it in `lib.rs`, and send the saved value in
   `sendSavedChoices`.

## Known limits

- If a shared window changes size and then nothing in it moves, the phone can keep the
  old picture until something moves. The `windows-capture` library drops the frame in
  which the size changed and waits for the next one.
- The phone can control only a shared monitor: over a shared window, another one could lie
  on top and get the click. Text goes to the program in use, whatever monitor it is on.
- There is no sound.
- Windows ignores the phone's clicks and keys over programs that run as administrator and on the
  administrator permission screen.
- iPhone browsers cannot make a page full screen; the video's own player opens instead.
- The screen stays on only in secure mode, because browsers allow that only over HTTPS.
