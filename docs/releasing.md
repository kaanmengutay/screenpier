# Releasing a version

Only the owner of the repository can do this: it needs the private update key.

## The update key

Installed copies accept an update only if it is signed with the private key that belongs to
`plugins.updater.pubkey` in `tauri.conf.json`. The key and its password are never stored in
the repository. **If either is lost, installed copies can no longer be updated**, and people
have to install the next version by hand. Keep a copy of both somewhere safe, apart from
this computer.

This key is not a Windows code-signing certificate. SmartScreen still warns about an
unknown publisher.

## Steps

1. Pick the number with [versioning.md](versioning.md) and run `npm run bump <version>`.
   Version 0.1.0 is already set.
2. Read through `docs/releases/<version>.md`. People see this text, as plain text, before
   they update. It must name changes to what the app stores or connects to.
3. Run the scenarios in [test-scenarios.md](test-scenarios.md), including J and K.
4. Set `TAURI_SIGNING_PRIVATE_KEY` (the path of the key file) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, then run
   `npm run release`. It fills the `release` folder.
5. Commit, and push the tag `v<version>`, so that everyone can see the code of that version.
6. Create a GitHub release for the tag and add the three files from `release`: the
   installer, `latest.json` and `SHA256SUMS.txt`.

After the very first release, remove "There is no installer to download yet" from both READMEs.

As soon as the release is public and marked as the latest one, installed copies find it.
A draft or pre-release is not found.
