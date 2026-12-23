# Version numbers

For people and AI coding agents. A version is `MAJOR.MINOR.PATCH`, for example `0.2.1`.
The number tells users what to expect, so it follows from **what changed for them**, not
from how much code was written.

## Which number goes up

Take the first row that fits any change since the last release:

| What changed for users | Goes up | Example |
|---|---|---|
| Something they rely on stops working or must be done again: settings or approvals are lost, a feature is removed, an older Windows is no longer supported | before 1.0 `MINOR`, later `MAJOR` | `0.1.4` → `0.2.0`, `1.3.2` → `2.0.0` |
| They can do something new: a feature, a setting, a language, support for another system | `MINOR` | `0.1.4` → `0.2.0` |
| The app connects to something new, or stores something new | at least `MINOR` | `0.1.4` → `0.2.0` |
| The same things work better: a bug fix, a security fix, speed, wording, looks | `PATCH` | `0.1.4` → `0.1.5` |
| Nothing they can notice: docs, tests, comments, refactoring | nothing; no release needed | |

- The numbers to the right of the one that goes up become 0.
- A number is not a decimal digit: after `0.1.9` comes `0.1.10`, not `0.2.0`.
- Several changes in one release raise the number once, by the highest row.
- Updated dependencies count by what users notice; if they fix a security hole, `PATCH`.
- `1.0.0` is the owner's decision. It means that the app was tested on real iPhones and
  Android devices and is considered stable.
- Never reuse or lower a number. If a release is broken, publish a higher one: installed
  copies ignore a version that is not newer than their own.

## With every change

Add one line to [releases/next.md](releases/next.md) if users can notice the change. Do not
touch the version. Write in English what it means for the user, not what the code does:

- Good: `- The phone no longer shows an old picture after a window is resized`
- Bad: `- Refactor capture/windows.rs`

Say it plainly if the app connects to something new, stores something new, or if a security
problem was fixed.

## When a release is made

Only when the owner asks for one. An agent may propose the number and name the row it
follows from, but does not raise it, tag or publish on its own.

```sh
npm run bump 0.1.1
```

This changes all five files that hold the version and turns `next.md` into
`releases/0.1.1.md`. Do not edit the versions by hand. The rest is in
[releasing.md](releasing.md).
