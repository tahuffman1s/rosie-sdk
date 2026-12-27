# Third-party notices

The SDK is AGPL-3.0-or-later (see LICENSE). Everything it builds on keeps its own licence. This
file records what is vendored in the tree and what is compiled in from outside it. The complete, generated texts (every Rust crate's licence and NOTICE files, the C
libraries' licences, the font licences) ship in the eros system image in
`/usr/share/licenses/rosie/` and `/usr/share/licenses/<component>/`; the generator is
`tools/release/notices/gen.py` in the eros repository, which fails when a dependency has no
licence text.

## Rust crates

Every Cargo dependency of the `rosie` binary (normal and build dependencies for
armv7-unknown-linux-musleabihf; `cargo metadata` lists them) is under a permissive licence:
MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, 0BSD, Unlicense, CC0-1.0, MIT-0,
Unicode-3.0 or CDLA-Permissive-2.0 (or an OR of them). Where a crate offers a choice,
MIT is used, Apache-2.0 for `self_cell` (offered as Apache-2.0 OR GPL-2.0-only). The index of
packages, versions and the licence used for each is `rust-crates.txt`, the texts are in
`rust-crates-licenses.txt`, both in `/usr/share/licenses/rosie/`.

One is not: Tusche (https://github.com/tahuffman1s/tusche), the dot renderer that the SDK's
game screen takes its tiles from, is AGPL-3.0-or-later like Rosie, by the same author.

The Rust standard library, `core`, `alloc` and `compiler_builtins` (MIT OR Apache-2.0) are
linked statically into the binary.

## Heroicons v2.2.0

MIT License, Copyright (c) Tailwind Labs, Inc. https://github.com/tailwindlabs/heroicons

The unmodified 24 px outline and solid SVGs are in assets/icons/heroicons/ (the full licence
text is assets/icons/heroicons/LICENSE; tag and checksum in its README.md). They are
converted to Rust constants at build time and drawn as the interface icons.

## Fonts (SIL Open Font License 1.1)

Embedded in the binary; the licence file of each family is in assets/fonts/ (LICENSE-*.txt)
and in `/usr/share/licenses/rosie/fonts/`:

- Inter 4.1 (Copyright (c) 2016 The Inter Project Authors), LICENSE-Inter.txt
- Literata 3.103 (Copyright 2017 The Literata Project Authors), LICENSE-Literata.txt
- Bitter 2.x (Copyright (c) 2011 Sol Matas), LICENSE-Bitter.txt
- Noto Serif (Copyright 2018 The Noto Project Authors), LICENSE-NotoSerif.txt
- Atkinson Hyperlegible (Copyright Braille Institute of America, Inc., 2020), LICENSE-Atkinson.txt
- JetBrains Mono NL 2.304 (Copyright 2020 The JetBrains Mono Project Authors), LICENSE-JetBrainsMono.txt
