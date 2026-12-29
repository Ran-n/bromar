<div align="center">

# Bromar

### Conquer the world with plans, treaties and betrayal

A strategy game on the map of the real world. Everyone gives orders in secret, and then all of them happen at once.

[Download](#download) · [Why Bromar?](#why-bromar) · [How to play](#how-to-play) · [Licence key](#licence-key) · [Privacy](#privacy-and-your-data) · [Questions](#questions) · [Run from source](#run-from-source)

</div>

> [!NOTE]
> You play alone against the computer; playing with friends is planned, not built.

---

## Download

For Windows 10 and 11. Take one of the two from the latest release on
[GitHub](https://github.com/Ran-n/bromar/releases/latest) or [GitLab](https://gitlab.com/Ran-n/bromar/-/releases):

| File | What it is |
| --- | --- |
| `…-setup.exe` | Installs Bromar, with a shortcut in the Start menu |
| `….exe` without `setup` | Runs without installing anything |

Windows may warn that it does not know the program, because it carries no paid certificate: choose **More info**, then
**Run anyway**. To check a download, see below.

<details><summary><b>Check a download</b></summary>

Every file comes with its checksum (`.b3`) and its signature (`.minisig`). With
[`b3sum`](https://github.com/BLAKE3-team/BLAKE3) and [`minisign`](https://jedisct1.github.io/minisign/), in the folder
with the three files:

```
b3sum --check <file>.b3
minisign -Vm <file> -P RWRe2c1mK3CKuQmOHRuoJXchA5hakI90pTATINUMeldPT/U7O+hP9U75
```

The first key signs the releases. The backup key only signs if the first one is ever lost:

| Key | Public key |
| --- | --- |
| Releases | `RWRe2c1mK3CKuQmOHRuoJXchA5hakI90pTATINUMeldPT/U7O+hP9U75` |
| Backup | `RWSdrnIE7vSAJYL+GJjGW6kz65qyADC7AuFwSDlOUfMfxmYL/sSW+V37` |
</details>

---

## Why Bromar?

- **No luck, but skill.** Attack from several sides, cut land off from its supplies, and guess how the other side will
  fight: a charge, a flank or a siege against a shield wall, an ambush or a sortie. The game tells you beforehand the
  worst and the best end, from what you can see.
- **Three kinds of soldiers.** Foot soldiers stop riders, riders ride down siege engines, and engines break foot soldiers
  and walls.
- **Rivals with habits.** You see how each of them fought last. Learn what they do next.
- **No waiting.** Everyone plans at the same time.
- **Fog of war.** You see your own land and what lies next to it. The rest is dark.
- **Treaties that matter.** Peace, alliance, trade, free passage and tribute, in public or in secret. Any of them can be
  broken, at a price.
- **Land is more than troops.** Food feeds your army, and gold pays for soldiers, castles, farms and mines. People work
  at what you say, and a market changes one good for the other.
- **Little clicking.** Say once where new gold goes, and the orders of every turn are filled in for you to change.
- **A game as long as you like.** Divide the world into 41, 85 or 134 regions, against one to five rivals.
- **Your own look.** A painted world, an old atlas or a war room, light or dark.

---

## How to play

1. Pick your home on the map, how finely the world is divided, and the rivals.
2. Click one of your regions, then a region next to it, to send soldiers there. Choose how they attack, or leave it to
   the plan.
3. Open **The realm** in the bar at the top and choose where new gold goes. Food and gold are one store for all your
   land; new soldiers go where the danger is, or where you plant your flag.
4. Change any region by hand in its own panel, when you want to: recruits, castles, a farm or a mine, what people work at.
5. Click a rival to propose a treaty.
6. End the turn and watch the armies march.

Conquer the whole world to win, alone or together with your allies. For a shorter game, choose half of the world as the
goal. The game is saved by itself after every
change.

| Input | What it does |
| --- | --- |
| Left click | Choose a region, or attack from the chosen one |
| Right click | Send soldiers there, also across your own land |
| Drag, W A S D or arrows | Move the map |
| Mouse wheel | Come closer |
| Enter | End the turn |
| R | Open or close the realm |
| H | Show or hide food and gold on the map |
| Tab | Go to the next region with soldiers |
| Ctrl + Z | Take back the last order |
| Esc | Choose nothing, or open the menu |
| F11 | Change between the whole screen and a window |

---

## Licence key

You can try the whole game first, without a key. The trial counts only the time the game is open, and starts by itself the first
time you open it with internet; after that it works without. The first screen and the settings show the time left, and
a game you are playing is saved when it ends. There is one trial per computer, and none in a virtual machine.

Then Bromar asks for a licence key. **How to get a key**, on that same screen, opens the [page that tells you how](https://clavren.breren.com/apply?product=bromar).

- **One key, one computer.** To move it to another one, write to ran.hash@proton.me and ask for it to be freed.
- **It works for 30 days without internet.** The licence renews itself once a day whenever you are online.
- **Your saved games wait for you.** Entering a key opens them again where you left them.

Settings › Licence shows until when it is valid, and has a **Check now** button.

---

## Privacy and your data

- **No account, no ads and no analytics.** Everything that is sent, and to whom, is listed here.
- **Your games and choices stay on your computer**, in `%APPDATA%\Bromar\data`.
- **It goes online for the trial.** Without a key, the game sends Breren's licence server, clavren.breren.com, the
  time you have played, a random code for this installation and a code for the computer. That code is made from
  Windows' own ID and can't be turned back into it. No name or email is sent. It happens when the trial starts, every
  15 minutes of play, and once a day after it ends.
- **It goes online for the licence.** When you enter a key, the game sends it to the same server, with the name of your
  computer, its kind (such as `windows-x86_64`), the version of the game and a public key that is made for this
  installation. After that it sends a signed check once a day, with the version. The saved licence, in
  `%APPDATA%\Breren\bromar`, is encrypted for your Windows account and useless if copied elsewhere.
- **It goes online for updates.** It asks GitHub and GitLab for the latest version when it starts and every hour
  after that. They see your IP address, as with any page you open there; nothing about you or your games is sent. You
  can turn this off in the settings.

---

## Questions

<details><summary><b>Is it free?</b></summary>

You can try it for free; after the trial, playing needs a [licence key](#licence-key). The source code can be read and changed under
its [license](LICENSE); commercial use of it shares its revenue.
</details>

<details><summary><b>What does the name mean?</b></summary>

It is an invented word from two old Celtic ones, for "land" and "great": the land that grows. It may still change.
</details>

<details><summary><b>Do the rivals cheat?</b></summary>

No. They see only what lies next to their own land and their allies', like you, and there is no luck for anyone.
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
which is in the public domain. The letters are Fira Sans and Fira Mono, under its [own license](assets/fonts/FiraSans-LICENSE.txt).
