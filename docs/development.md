# Development guide

[README](../README.md) · **Development guide** · [Design decisions](design-decisions.md)

## Parts

```
bromar/
├── crates/
│   ├── app/bromar/          puts the parts together and starts the game
│   ├── model/
│   │   ├── world/           regions, what they give and what lies next to them
│   │   ├── rules/           orders, fights, treaties, fog and winning
│   │   ├── rivals/          the players that the computer plays, and a game with them
│   │   ├── save/            a game written down, and read back
│   │   ├── sound/           every effect and tune, computed from notes
│   │   └── language/        every text, in Galician and English
│   ├── platform/
│   │   ├── storage/         saved games and choices on this computer
│   │   └── updater/         finds, checks and installs newer versions
│   ├── ui/
│   │   ├── shared/          the game on the table, colours, letters and buttons
│   │   ├── board/           the painted map, flags, arrows and marching armies
│   │   ├── screen/          the start screen, the panels and the pages
│   │   └── sound/           plays what happens
│   └── tools/
│       ├── atlas/           makes the maps of regions
│       ├── look/            takes pictures of the game without a window
│       └── sign/            signs releases
├── assets/
│   ├── brand/               the icon and the marks
│   ├── fonts/
│   └── map/                 the land shapes and the maps made from them
├── packaging/               the installer, the icon and the licences of others
├── scripts/                 the checks before every push
└── docs/
```

`model/` never depends on Bevy, so the rules and rivals can be tested in seconds.

## Commands

| Command | What it does |
| --- | --- |
| `cargo run --release -p bromar` | Plays the game |
| `cargo run --release -p bromar -- --data <folder> --silent` | Plays without touching your own games, and without sound |
| `cargo test --workspace` | Runs every test, without a window |
| `cargo clippy --workspace --all-targets -- -D warnings` | Checks the code |
| `cargo run --release -p bromar-look -- <folder> [word]` | Writes pictures of every screen to a folder, or of those with the word in their name |
| `cargo run --release -p bromar-rivals --example pace` | Measures how long games last and which characters win |
| `scripts/ci.sh` | Runs everything that a push must pass |

## Making the map

The world is divided in three ways. The 41 regions are in `crates/model/world/src/few.rs` and the 134 in `many.rs`, each
with a few points of longitude and latitude; the 85 in `more.rs` are made by joining some of the 134. Every dot of land
belongs to the region with the nearest point. After changing a point or the order of a list, make the maps again:

```
cargo run --release -p bromar-atlas -- assets/map/land-50m.json assets/map
```

It prints the neighbours of every region. `land-50m.json` is the land of Natural Earth at 1:50 million, as packed in
[`world-atlas`](https://www.npmjs.com/package/world-atlas) 2.0.2.

## Setting the pace

The numbers that set the pace (costs, upkeep, castle strength) are together in `pace`, in
`crates/model/rules/src/lib.rs`.

## Where things are kept

In the data folder of the person signed in; on Windows, `%APPDATA%\Bromar\data`:

| File | What it holds |
| --- | --- |
| `settings.json` | Every choice: language, look, volumes, the last setup, updates |
| `games/game-N.json` | A saved game, with the orders of the turn that is not over |

A saved game carries the number of its format. A game from a newer format is not opened, and the updater then looks for
a new version at once.

## Releases

1. Give the version its section in `CHANGELOG.md`, and set it in `Cargo.toml`.
2. Look at the release build with `python packaging/windows/first_look.py target/release/bromar.exe <folder>`, once with
   `light` and once with `dark` after it. It checks the launch, the icon, a second copy, saving and closing, and leaves
   pictures. After a change to the packaging or the workflow, run the `release` workflow by hand too: it builds and tests
   everything and publishes nothing.
3. Push the tag `vX.Y.Z`. The `release` workflow builds the installer and the portable program, tries the installer out
   on a clean machine, and leaves a draft with a BLAKE3 checksum (`.b3`) for each.
4. Download the draft, sign each file with `bromar-sign`, add the `.minisig` files and publish the draft.
5. Make the same release on GitLab with the same files.

The signing key never reaches a server. The game accepts a version only when one of the public keys in
`crates/platform/updater/src/signature/keys.rs` signed it.

How anybody can check a download is in the [README](../README.md#download).
