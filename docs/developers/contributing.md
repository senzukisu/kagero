# Contributing

Issues and pull requests are welcome at
[github.com/senzukisu/kagero](https://github.com/senzukisu/kagero).

## Build

Requires Rust stable (1.85+) with the MSVC toolchain on Windows.

```bash
git clone https://github.com/senzukisu/kagero
cd kagero
cargo run                # debug build
cargo build --release    # target\release\kagero.exe
```

Builds from source can check for updates but never install them.

## Checks

All three must pass before a change is merged:

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
```

The tests in the repository are the unit tests beside the code (`#[cfg(test)]` modules
in `src/`). They need no network, no Discord and no window: UI pieces such as the
shortcuts, the tool strip and the Export dialog run against a headless egui context.

| Area | Where | Covers |
|------|-------|--------|
| Pixel engine | `src/core/*` | color math, lines and fills, selections, tags, onion skin, playback timing |
| Export | `src/export/*` | scaling, GIF, WebP and sheet building blocks |
| UI | `src/ui/*`, `src/theme.rs` | pixel mapping, shortcuts vs text fields, dialog requests, icons, font coverage |
| Services | `src/services/*` | version choice, file handling, installer paths |

Kagi Studio also keeps a larger set of integration tests (long random editing sessions,
projects of every format version, damaged files, installer and updater) and its release
tools outside the repository, and runs them before every release. A pull request doesn't
need them: add unit tests next to the code you change.

Before a release, also try the build by hand: draw, undo, layers, frames and preview,
save and reopen, every Export tab, selection, palettes, the title bar (drag, double-click,
edge resize) and Settings.

## Benchmarks

```
cargo run --release --example bench
```

Times compositing, timeline thumbnails, onion skin, saving and opening projects,
exporting (PNG sheet, GIF, PNG files), filling and drawing, and shows the undo
history's memory. To compare two versions, build the same `bench.rs` for both and run
them alternately on an otherwise idle machine; report ranges, not single numbers.

## Rules

* Read the [architecture](architecture.md) first. The UI never edits pixels directly:
  every document change goes through the `Editor` and a `Change` in the history.
* Every visible button or menu item must work — no placeholders.
* No `unwrap()`/`expect()` in code a user can reach; return a typed error and show a
  clear message.
* Validate untrusted input (files, settings, network data) before allocating memory.
* Add tests for new behavior and keep these docs in sync.
* Only add dependencies with permissive licenses, and update `THIRD_PARTY_LICENSES.md`.
* Don't copy code, icons, logos or other assets from Aseprite or other editors.
* Using an AI assistant is fine ([how Kagero is made](../about/ai-assistance.md)) — you
  are responsible for every line you submit: understand it and test it.

**Commits:** a short imperative subject (`Add layer opacity`), a body explaining *why*
when it isn't obvious, and a `CHANGELOG.md` entry for user-visible changes. By
contributing you agree that your contribution is licensed under the MIT License.

## Releasing

Releases are signed with a [minisign](https://jedisct1.github.io/minisign/) key. The
public key is committed (`kagero.pub`) and compiled into Kagero (`UPDATE_PUBLIC_KEY`);
the secret key stays on the maintainer's machine.

<details>

<summary>One-time setup: create the signing key</summary>

```
cargo install rsign2
rsign generate -p kagero.pub -s %USERPROFILE%\.kagero-release\kagero.key
```

Protect the key with a password (or `-W` on a machine you trust) and back it up
offline. Copy the second line of `kagero.pub` into `UPDATE_PUBLIC_KEY`. If the key is
ever lost or leaked, generate a new pair and ship it in a release users install by hand
— installed copies only trust the key they were built with.

</details>

### 1. Version and changelog

Update `version` in `Cargo.toml` (always `X.Y.Z` — the updater compares semantic
versions), `APP_CHANNEL` in `src/lib.rs` if needed, and `CHANGELOG.md`. Run the checks.

### 2. Package and sign

Kagi Studio's packaging script is kept outside the repository. It builds with
`KAGERO_OFFICIAL_BUILD=1` and creates `dist\kagero-X.Y.Z-windows-x64.zip` (the two
executables and their `SHA256SUMS.txt`), then the installer `dist\kagero-X.Y.Z-setup.exe`
from that zip. It signs and verifies both and writes the release's own `SHA256SUMS.txt`
for the four files.

### 3. Tag and publish

```
git tag -a vX.Y.Z -m "Kagero X.Y.Z"
git push origin main --tags
```

Create the GitHub release `Kagero X.Y.Z <Channel>` with highlights, the changelog
section, known limitations and install steps, and attach the five files from `dist\`.
Mark it **pre-release** only for versions with a suffix such as `0.4.0-beta.1`.

### 4. Verify

Download the release, check `rsign verify -p kagero.pub -x <zip>.minisig <zip>`,
and update an older copy through Settings → Updates.

> [!CAUTION]
> Never put tokens, passwords or the secret key into the repository, scripts or release
> notes.
