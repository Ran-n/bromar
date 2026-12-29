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
│   │   ├── steward/         the plan of a realm: fills in the orders of each turn
│   │   └── language/        every text, in Galician and English
│   ├── platform/
│   │   ├── licence/         which licence server and keys count, and what its answers mean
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
| `cargo run --release -p bromar -- --data <folder> --silent --no-trial` | Runs without touching your own games, licence or trial, and without sound |
| `cargo test --workspace` | Runs every test, without a window |
| `cargo clippy --workspace --all-targets -- -D warnings` | Checks the code |
| `cargo run --release -p bromar-look -- <folder> [word] [fine\|small]` | Writes pictures of every screen to a folder, or of those with the word in their name; `fine` for a screen with twice the dots, `small` for the smallest that everything must fit on |
| `cargo run --release -p bromar-rivals --example pace` | Measures how long games last and which characters win |
| `cargo run --release -p bromar-rivals --example odds` | Measures how often a person who plays simply wins at each level |
| `scripts/ci.sh` | Runs everything that a push must pass |

## Making the map

The world is divided in three ways. The 41 regions are in `crates/model/world/src/few.rs` and the 134 in `many.rs`, each
with a few points of longitude and latitude; the 85 in `more.rs` are made by joining some of the 134. Every dot of land
belongs to the region with the nearest point. After changing a point or the order of a list, make the maps again:

```
cargo run --release -p bromar-atlas -- assets/map/land-50m.json assets/map
```

It prints the neighbours of every region. The `-fine` maps show the same with twice the dots, for the eye only. `land-50m.json` is the land of Natural Earth at 1:50 million, as packed in
[`world-atlas`](https://www.npmjs.com/package/world-atlas) 2.0.2.

## Setting the pace

The numbers that set the pace (costs, upkeep, castle strength) are together in `pace`, in
`crates/model/rules/src/lib.rs`.

## Where things are kept

In the data folder of the person signed in; on Windows, `%APPDATA%\Bromar\data`:

| File | What it holds |
| --- | --- |
| `settings.json` | Every choice: language, look, volumes, the last setup and plan, updates |
| `games/game-N.json` | A saved game, with the orders of the turn that is not over |

A saved game carries the number of its format. A game from a newer format is not opened, and the updater then looks for
a new version at once.

The licence is apart, in `%APPDATA%\Breren\bromar\licence.dat`, or in the folder of `--data`. Windows encrypts it for the
account.

## The licence

The game uses the client of [Clavren](https://github.com/Ran-n/clavren), pinned to a release in `Cargo.toml`. Its
[integration guide](https://github.com/Ran-n/clavren/blob/main/docs/client-integration.md) says what the client does.

- **Tests** talk to a server in memory (`test_support` in `crates/platform/licence`) and run with a licence, except those
  in `licence.rs` and `trial.rs` of `crates/app/bromar/tests/it/`.
- **The trial** is one per computer, also with another `--data`. Start the program with `--no-trial` unless you want to
  use yours.
- **The real server** is tried only on request, with the test key of the product Bromar from Clavren's dashboard:
  `BROMAR_LICENCE_TEST_KEY=<key> cargo test -p bromar-licence -- --ignored`. Never write a key in the repository.

## Releases

1. Give the version its section in `CHANGELOG.md`, and set it in `Cargo.toml`.
2. Look at the release build with `python packaging/windows/first_look.py target/release/bromar.exe <folder>`, once with
   `light` and once with `dark` after it. It checks the launch, the icon, a second copy, the lock without a licence and
   closing, and leaves pictures. After a change to the packaging or the workflow, run the `release` workflow by hand too:
   it builds and tests everything and publishes nothing. It can run on a temporary branch, so `main` gets only what
   works. Two tests run only by hand: the real licence server ([above](#the-licence)) and, on a computer that is doing
   nothing else, the time that the music takes: `cargo test --release -p bromar-sound -- --ignored`.
3. Push the tag `vX.Y.Z`. The `release` workflow builds the installer and the portable program, tries the installer out
   on a clean machine, and leaves a draft with a BLAKE3 checksum (`.b3`) for each.
4. Download the draft. Check each program with `b3sum --check` and that the workflow built it from this tag, with
   `gh attestation verify <file> --repo Ran-n/bromar --source-ref refs/tags/vX.Y.Z`. That command may print nothing when
   its output is redirected, so go by its exit code.
5. Sign each program from Git Bash, `gpg --batch -q -d <key>.gpg | target/release/bromar-sign sign - <file>…`, and check
   it with `bromar-sign verify <file>…`. Add the `.minisig` files.
6. Make the release on GitLab with the same files, then publish the draft on GitHub.
7. Open the published program: Settings › Updates must say that it is up to date.

The signing key never reaches a server. The game accepts a version only when one of the public keys in
`crates/platform/updater/src/signature/keys.rs` signed it.

How anybody can check a download is in the [README](../README.md#download).

### Trying the installer on your computer

```
cargo build --release --locked -p bromar
powershell -File packaging\windows\build-installer.ps1 -OutputDir target\try
powershell -File packaging\windows\test-installer.ps1 -Installer target\try\bromar-<version>-windows-x86_64-setup.exe
```

It needs Inno Setup 6 and `cargo install cargo-about --features cli`; without that feature cargo-about installs no
program. Without administrator rights the installation for all users is left out, and only the workflow tries it.

### Known and harmless

- The first start of a fresh build can take several seconds, and far longer on a busy computer, while Windows reads and
  scans the file. Measure the second one.
- `cargo audit` warns that `ttf-parser` is unmaintained. It comes with winit's window frames for Linux and is not in the
  Windows program.
- The checks before a push can take so long that GitHub closes the connection. The push then ends with code 141 and sends
  nothing, although the checks passed. Push again: a commit that passed isn't tested twice.
