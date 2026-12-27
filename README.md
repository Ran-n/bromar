<div align="center">

# Bromar

### Conquer the world with plans, treaties and betrayal

A strategy game on the map of the real world. Everyone gives orders in secret, and then all of them happen at once.

[Why Bromar?](#why-bromar) · [How to play](#how-to-play) · [Privacy](#privacy-and-your-data) · [Questions](#questions) · [Run from source](#run-from-source)

</div>

> [!NOTE]
> This is a rough first version to find out whether the game is fun, and its name is provisional. There is no download
> yet, games are not saved, and there is no sound. Playing with friends, larger maps and other looks are planned, not
> built.

---

## Why Bromar?

- **No luck.** One soldier cancels one soldier. The game tells you beforehand how an attack ends, from what you can see.
- **No waiting.** Everyone plans at the same time.
- **Fog of war.** You see your own land and what lies next to it. The rest is dark.
- **Treaties that matter.** Peace, alliance, trade, free passage and tribute, in public or in secret. Any of them can be
  broken, at a price.
- **Land is more than troops.** Food feeds your army, and gold pays for soldiers and castles.

---

## How to play

1. Pick your home on the map and the number of rivals.
2. Click one of your regions, then a region next to it, to send soldiers there.
3. Recruit soldiers and build castles in the panel of a region.
4. Click a rival to propose a treaty.
5. End the turn and watch the armies march.

Hold half of the regions to win, or two thirds together with your allies.

| Input | What it does |
| --- | --- |
| Left click | Choose a region, or attack from the chosen one |
| Right click | Send soldiers there, also to your own land |
| Drag, W A S D or arrows | Move the map |
| Mouse wheel | Come closer |
| Enter | End the turn |
| Esc | Choose nothing |

---

## Privacy and your data

- **No account, no telemetry, no network.** The game never goes online.
- The only thing kept on your computer is the language you chose.

---

## Questions

<details><summary><b>Is it free?</b></summary>

Yes, for personal and other non-commercial use. Commercial use shares its revenue under the license.
</details>

<details><summary><b>What does the name mean?</b></summary>

It is an invented word from two old Celtic ones, for "land" and "great": the land that grows. It may still change.
</details>

---

## Run from source

You need [Rust](https://rustup.rs). Then:

```
cargo run --release -p bromar
```

The [development guide](docs/development.md) explains the parts of the project, its tests and how the map is made.

---

## Contributing

Contributions are welcome; [CONTRIBUTING.md](CONTRIBUTING.md) explains how. Contributors are recorded in
[CONTRIBUTORS](CONTRIBUTORS), which is also the license's record of revenue shares.

---

## License

[PayBack License 2.1](LICENSE). The shapes of the land come from [Natural Earth](https://www.naturalearthdata.com),
which is in the public domain. The letters are Fira Sans, under its [own license](assets/fonts/FiraSans-LICENSE.txt).
