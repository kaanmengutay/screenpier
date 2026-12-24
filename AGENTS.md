# Rules for working on ScreenPier

For people and AI coding agents. ScreenPier shows a monitor or window of a computer
in the browser of a tablet, phone or another computer: Rust and Tauri 2 on the computer, plain
TypeScript for the window, plain JavaScript for the phone page. It runs on Windows;
macOS and Linux are planned.

Read [docs/architecture.md](docs/architecture.md) before a change that touches more
than one file, and use [docs/test-scenarios.md](docs/test-scenarios.md) to check it.

## Commands

```sh
npm install
npm run tauri dev   # run the app; editing Rust restarts it and drops open shares
npm run check       # types, build, formatting, lints and tests: must pass
```

Three more tests need a real screen and a hardware encoder:

```sh
cargo test --manifest-path src-tauri/Cargo.toml -- --ignored
```

## Where things go

| To change | Look in |
|---|---|
| A page of the window | `src/pages/` |
| A piece used on several pages, or shown over them | `src/components/` |
| What a button does | `src/actions.ts` |
| What the window remembers | `src/state.ts` |
| Colours, spacing | `src/styles/`; colours only in `theme.css` |
| An icon | the `<symbol>` list in `index.html` |
| The phone page | `src-tauri/src/viewer/` |
| Capturing, encoding | `src-tauri/src/capture/`, `src-tauri/src/video/` |
| Sound, muting the speakers | `src-tauri/src/audio/` |
| Who may watch | `src-tauri/src/access.rs` |
| Installer and uninstaller | `src-tauri/installer/` |
| Commands the window can call | `src-tauri/src/sessions.rs`, listed in `lib.rs` |

## Rules

**Language**

- Code, comments, logs, commits and docs are in English. The README also exists in Turkish:
  change `README.md` and `README.tr.md` together, section by section.
- Text a user sees exists in Turkish and English, side by side: `t("Türkçe", "English")`
  in TypeScript and on the phone page, `tr("Türkçe", "English")` in Rust. Never add one
  without the other.
- The window is in English until another language is chosen in Settings. The phone page uses the phone's.

**Interface**

- No UI framework. A page is a function that returns HTML; change `state`, then call
  `render()`. Do not edit the drawn page by hand: the next `render()` replaces it.
- Text from outside (window titles, device names, addresses) goes into HTML through
  `esc()`. Leaving it out is a security bug.
- Buttons have no listeners of their own. Give them `data-act="name"` and add `name` to
  `actions.ts`.
- Use the colour variables, and check both themes. Look for an existing class before
  adding one: all stylesheets share one namespace.
- Animations respect `prefers-reduced-motion`.

**Security**

- No device gets a picture before it is approved on the computer. Do not add a way
  around `Access`.
- Secure mode never falls back to HTTP.
- The app has no telemetry. A new outside connection, or a new thing stored, needs a good reason
  and an entry under "Transparency" or "Uninstalling" in the README, in the same change.
- New links opened by the app also need an entry in
  `src-tauri/capabilities/default.json`. Keep that file as short as possible.

**Performance**

- Frames stay on the graphics card. Read pixels back only when the encoder or a preview
  needs them.
- Do nothing that nobody sees: encoding stops without viewers, and polling stops while
  the window is hidden.
- After a change to capture, video or polling, compare CPU and memory with the table in
  the README.

**Files on the computer**

- Store files only in the app data folders. The uninstaller deletes those. Anything stored
  elsewhere must be added to `installer/hooks.nsh` and to "Uninstalling" in the README.

**Code**

- Prefer clear names and small functions to comments. A comment says *why*, or something
  the code cannot show.
- Do not add a dependency for something a few lines can do.
- Platform code stays behind the interface in `capture/mod.rs`, `video/mod.rs` and
  `audio/mod.rs`; keep
  `unsupported.rs` in step so other systems still compile.
- Fields shared by both sides exist twice: the Rust struct and `src/types.ts`. Change
  both.

## Before you finish

1. `npm run check` passes.
2. You ran the matching scenarios in `docs/test-scenarios.md`, and say which ones you
   could not run. Do not report something as tested when it was not.
3. The README and `docs/` still describe what the app does.
4. If users can notice the change, it has a line in `docs/releases/next.md`. Do not raise the
   version, tag or publish unless the owner asks; [docs/versioning.md](docs/versioning.md)
   says which number goes up.
5. No personal data in the commit; see below.

## Before every commit

The repository is public, and what is pushed stays readable even if a later commit deletes
it. So check for personal data **before** each commit, and remove what you find:

1. Stage the files by name and read `git diff --cached`, new files and pictures included.
2. Search the added lines for:
   - names, e-mail addresses, phone numbers, and account names other than the repository owner's
   - names of computers, Wi-Fi networks, monitors and devices
   - real IP and MAC addresses, and addresses of sessions
   - user folders such as `C:\Users\<name>` or `/home/<name>`
   - passwords, tokens, keys, certificates, `.env` files and logs
   - screenshots that show a real desktop, open windows or notifications
3. Remove it, or put an example in its place: `192.0.2.10` for an IP address, `<name>` for a
   person, a drawn or empty desktop for a screenshot. Then stage and search again.
4. Check that `git config user.email` is a GitHub `noreply` address.
5. Say in your report what you searched for, what you found and what you removed. Do not
   repeat a secret there.

If you are not sure whether something is personal, ask before you commit. If something
personal or secret is already pushed, stop and tell the owner at once: a pushed key or
password has to be replaced, and only the owner decides about rewriting the history.
