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
│   │   └── language/        every text, in Galician and English
│   ├── platform/storage/    what is remembered on this computer
│   ├── ui/
│   │   ├── shared/          the game on the table, colours, letters and buttons
│   │   ├── board/           the painted map, flags, arrows and marching armies
│   │   └── screen/          the start screen and the panels
│   └── tools/
│       ├── atlas/           makes the map of regions
│       └── look/            takes pictures of the game without a window
├── assets/
│   ├── fonts/
│   └── map/                 the land shapes and the map made from them
└── docs/
```

`model/` never depends on Bevy, so the rules and rivals can be tested in seconds.

## Commands

| Command | What it does |
| --- | --- |
| `cargo run --release -p bromar` | Plays the game |
| `cargo test --workspace` | Runs every test, without a window |
| `cargo clippy --workspace --all-targets -- -D warnings` | Checks the code |
| `cargo run --release -p bromar-look -- <folder>` | Writes pictures of every screen to a folder |

## Making the map

Regions are listed in `crates/model/world/src/regions.rs`, each with a few points of longitude and latitude. Every dot
of land belongs to the region with the nearest point. After changing a point or the order of the list, make the map
again:

```
cargo run --release -p bromar-atlas -- assets/map/land-50m.json assets/map/world.bin
```

It prints the neighbours of every region. `land-50m.json` is the land of Natural Earth at 1:50 million, as packed in
[`world-atlas`](https://www.npmjs.com/package/world-atlas) 2.0.2.

## Setting the pace

The numbers that set the pace (costs, upkeep, castle strength) are together in `pace`, in
`crates/model/rules/src/lib.rs`.

## Where things are kept

The language chosen is kept in the data folder of the person signed in: on Windows,
`%APPDATA%\Bromar\data\language.txt`.
