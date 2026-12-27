# rosie-sdk

What apps for [Rosie](https://github.com/tahuffman1s/rosie), the e-reader interface of eros
(PocketBook InkPad Lite PB970), are made with, and Rosie itself.

| Crate | What it is |
|---|---|
| `rosie-app` | the app format (`app.toml`), the run loop, Rosie's settings and button map, and with the feature `store` the store's index and packages |
| `rosie-ui` | widgets and the parts pages are made of, text, icons, gestures, turning, and what goes to the e-ink panel when |
| `rosie-platform` | display, touch, keys, light, Wi-Fi, clock and storage: eros, and a simulator |
| `rosie-markdown` | Markdown rendered with `rosie-ui` |
| `rosie-dict` | reads the installed dictionaries |
| `rosie-update` | signed downloads: minisign, HTTPS, Rosie's own update |
| `tusche-rosie` | Rosie's display as a panel of [Tusche](https://github.com/tahuffman1s/tusche), the dot renderer, and Tusche's simulated panel for tests of what Rosie sends |

`assets/` has the fonts and icons that `rosie-ui` builds in. How to make an app is in
[docs/apps.md](docs/apps.md), the icons are in [docs/icons.md](docs/icons.md).

    cargo test
    cargo run -p rosie-app --example hello

An app names a commit:

```toml
rosie-app = { git = "https://github.com/tahuffman1s/rosie-sdk", rev = "<commit>" }
```

## How an update travels

Push to `main`. That is all.

1. `ci.yml` tests the SDK and builds it for the device.
2. Every hour each app looks (its `sdk.yml` calls [follow.yml](.github/workflows/follow.yml) here) for
   the newest commit that passed. It takes it only if a crate that the app uses, itself or through
   another crate, has changed: a change to `rosie-dict` moves Dictionaries and Hidden Word and nobody
   else. Changes to tests, examples and docs move nobody. [tools/follow.py](tools/follow.py) decides this.
3. The app's tests run with it. If they pass, the app's version goes up by one, and the app is
   built and released; within the hour the [store](https://github.com/tahuffman1s/rosie-apps) has it.
   If they fail, nothing is changed and the app's repository gets an issue.

Rosie itself is moved and tested in the same way, but not released: that still happens when its
version is raised. To move one repository at once, start its `sdk` workflow by hand.

A change that breaks apps on purpose: push it here, then mend each app that got an issue and name the
new commit in its `Cargo.toml`.

To try a change with an app before pushing it, on the computer, in the app's `Cargo.toml`:

```toml
[patch."https://github.com/tahuffman1s/rosie-sdk"]
rosie-app = { path = "../rosie-sdk/crates/rosie-app" }
rosie-ui = { path = "../rosie-sdk/crates/rosie-ui" }
rosie-platform = { path = "../rosie-sdk/crates/rosie-platform" }
```

Copyright (C) 2026 Travis Huffman and the Rosie contributors. Licensed under AGPL-3.0-or-later; see
[LICENSE](LICENSE). Fonts, icons and crates: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
