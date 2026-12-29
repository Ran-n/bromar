# Design decisions

[README](../README.md) · [Development guide](development.md) · **Design decisions**

## The engine and the layout

Bromar is written in Rust with [Bevy](https://bevy.org) 0.20. The rules know nothing of the engine, so they can be
tested alone, and can later run on the computer of a player who hosts a game for friends.

The folders follow the layers `app`, `model`, `platform`, `ui` and `tools`, with one crate for each subject. Bevy
suggests a single crate with plugins; separate crates cost a little more setup and make the borders between the parts
something the compiler checks.

## All orders at once

`play_turn` takes the orders of every player and carries them out in fixed steps: betrayals, payment and recruits,
departures, armies that meet on the same border, fights, castles, income. Every step looks at the world as it was before
that step, so the order of the players never matters. A test shuffles the orders to prove it.

Cases that needed a decision:

- **Equal attackers** ruin each other, and whoever held the land keeps it with at least one soldier.
- **Land whose soldiers all marched away** stays its owner's until somebody walks in. Walls and mountains do not defend
  it by themselves.
- **Armies marching in a circle** pass each other, unless two of them use the same border in opposite directions.
- **Allies who take land together** share the losses. The largest army gets the land, and the others go home with what
  they have left.
- **Free land** belongs to no treaty: partners who want the same free region fight for it, unless they are allies.

## No luck

The forecast runs the very rules that decide the turn, on a world that holds only what the player sees. It is right
unless something hidden interferes: recruits, reinforcements or a third army.

## The dark

What is out of sight is not remembered: an old picture on the map is easily taken for the present, and having to
remember it oneself is part of the game. `Sight` is all that a player knows, and the rivals plan from their own `Sight`,
so they cannot cheat. How many regions each player holds is public, because treaties need to know who is winning.

## Rivals

A rival attacks where it gains most for the fewest soldiers, keeps guards against what it sees next door and brings idle
soldiers to the border. Four characters (bold, loyal, sly, careful) change how much it risks and how it deals. Only the
sly one breaks treaties. Rivals use no chance: the same game with the same orders always goes the same way.

## The map

The regions are not countries and take their names from geography. The map is a picture whose dots hold region numbers.
It answers what lies under the pointer and gives the neighbours.

The dots are not what is seen, because from near each would cover five dots of a screen, or ten of a fine one. The
graphics card (`map.wgsl`) looks at the nine dots around a place, lets each weigh in the more the nearer it is, and
gives the place to the region that weighs most. That turns the stairs between dots into smooth lines at any distance.
Borders come from a map with twice the dots each way (`few-fine.bin` and the others), which is only there to be looked
at; the shapes of the land have little more detail than that. When a region changes hands, only its colour is sent.

There are three maps, because the size of the world sets how long a game lasts. Joining the regions of the finest one
gives the middle one, so both agree on every coast. On the finer maps free land has larger garrisons: with the same ones,
everyone would grow faster than the borders could matter.

The map has a step of its own in every frame, `Drawing`, before Bevy's `PostUpdate`. There Bevy gives new sprites their
mesh, and it stops the program when a sprite is removed at the same time.

## Saving

There is no save button. The game is written down shortly after every change, together with the orders of the turn that
is not over, so closing the window or a crash loses nothing. A file is written beside the old one and then takes its
place, so a crash in the middle leaves the last good one. Writing happens on its own thread, and only closing waits for
it.

What the disk refuses is told once and tried again every few seconds and at the end. Only one copy of the game uses a
folder at a time, held by a lock on a file: two would write over each other's games. A second copy calls the first one
to the front and goes away, or waits a few seconds when the first one is closing to start an update.

What is read from a file is checked against the rules before it is used: a damaged game is told to the player and left
where it is.

## Sound

Music and effects are computed from notes when the game starts instead of being kept as recordings. That keeps the
program small, and nothing in it belongs to anybody else.

## Opening the window

The graphics card prepares each kind of drawing apart, and the panels are ready before the map. So the window stays
hidden until three pictures in a row had everything on them. It shows after five seconds in any case, because a hidden
window can't be closed.

The icon is set from the main thread: Bevy runs systems on any thread, and only the main one knows the open windows. On
Windows it comes from the program itself, which has a drawing for each size.

## Fighting without luck

When every soldier cancelled one soldier, the larger army always won, and playing well only meant having more. Now a
fight compares strength (`strength.rs`, in hundredths of a soldier), and the winner keeps the part of the army by which
it was stronger. Everybody who judges a fight uses the same function: the rules, the forecast, the rivals and the plan.

- **Tactics follow from what everybody can see.** A rival that chose at random would be luck under another name. Each
  one looks at how the others fought last (`Habit`): the gentle ones always do what they like best, the fair ones answer
  your last fight, and the fierce ones expect you to answer theirs. All of that can be learned and used against them.
- **The right tactic is worth a quarter**, so numbers and position still count.
- **Three kinds of soldiers, each beating one.** The advantage grows with how much of the other army is of the kind that
  is beaten, so what a rival raised is worth looking at. Riders cost more and lose their extra strength on rough land;
  engines take away defenders' places on the walls. The plan picks a kind by itself, because choosing one for every
  recruit would bring the clicking back.
- **Gentle rivals play worse on purpose** (`skill.rs`), but get nothing less than the others: they wait, doubt and leave
  gold unused. They make no treaties among themselves, because every treaty forbids attacks: the person would be left as
  the only one to attack. `cargo run --release -p bromar-rivals --example odds` tells how often a person who plays simply wins
  against each level.
- **A refusal names what is in the way** (`diplomacy.rs`), chosen so that changing it is enough where one thing is. Without
  that, alliances looked impossible. The easier rivals sign more gladly with the person (`ease`); the fierce ones weigh
  everybody alike.
- **Land is cut off** when it hangs together neither with the largest part of its owner's land nor with a castle. It
  follows from the map at the start of the turn, so nothing about it has to be saved.
- **The forecast shows the worst and the best end**, because the other side's defence is the one thing nobody can see.

## Winning

A game is a conquest of the whole world unless one chooses half of it. The program calls whoever holds half the master of
the world, because nobody can catch up from there.

- **The end must not drag.** A rival with a twentieth of the world or less surrenders to the master (`victory.rs`), and
  the master can order all sure attacks at once. Free land does not count: with no rival left there is nobody to fight.
- **Rivals finish what they start.** An attack that only beats the soldiers in sight fails for ever against a few fresh
  recruits. Against somebody much smaller, or in a long war, rivals reckon with those too (`plan.rs`). Always doing so
  would make them too hard.
- **Allies only win a conquest when the whole world is theirs.** If it were enough that everybody left is an ally, a
  treaty with the only rival would win on the first turn.
- **Somebody is always left to fight.** Once hardly any land is free, a rival signs nothing with its last foe. Before
  that rule, up to a third of the games among rivals ended in peace among all of them, and never.
- **Rivals judge danger by half of the world under both goals**, but in a conquest they sign treaties for longer.

## Running the realm

Food and gold were always one store for the whole realm, but recruits were raised region by region, so it did not feel
like one. The plan (`bromar-steward`) shares new gold between soldiers, castles, farms and mines, and savings. It counts
in tenths of a piece of gold: a tenth of a small income would never come to anything otherwise.

- **A plan only fills in orders.** Everything it does is an order that a person could give, seen before the turn ends and
  changed or taken back like any other. The rivals have the same orders, so it is no advantage.
- **It sees what the player sees.** Danger is what stands next to the border in sight.
- **Soldiers cross connected land in one turn, but arrive after the fights.** Moving them step by step was clicking
  without a decision. If they arrived before the fights, a reserve in the middle would defend every border at once.
- **Work changes the harvest instead of adding to it**, two pieces at most in each region. The land still matters.
- **The market gives one for two**, so it helps in need and never pays as a habit.

## The licence

Bromar needs a licence key from Clavren, Breren's licence server. Without one it can be tried for as long as the server
says, and then nothing can be played.

- **The lock is one page.** While the game is locked, only the pages for the licence, the settings and the game's own
  description open, and everything else already stands still when a page is open: the map, the keys and the clock of a
  turn. Beginning, opening and playing a game ask again by themselves.
- **Closing waits two seconds at most for a check under way.** Whatever it would have saved is asked again at the next
  start.
- **The time left of the trial is written over the old one**, without laying the panels out anew. That happens every
  minute, and a click in that moment would be lost.
- **The trial's end locks like the end of a licence:** the game stays on the table behind the page for the key, and is
  saved as after any change, so a key goes on where one was.
- **`--no-trial`** exists because a computer gets one trial, whatever folder the data is in: the checks before a release
  would use up the developer's.
- **The warning that the days without internet are ending** goes by the clock of the computer. The client decides by the
  server's clock when the licence stops, but does not say how far apart the two are.
- **Only Windows can keep a licence.** Nothing protects the file on other systems yet, and it must never lie there in
  the open, so a key cannot be activated on them. Bromar is released for Windows only.

## The language from the installer

The installer leaves `language.txt` beside the program, with the language picked in its first window and when it was
picked. The game takes each pick once, and remembers which one it took last.

- **Beside the program, not in the person's settings.** An installation for everybody runs as an administrator, who may
  be another person, and everybody who plays gets that language, also those who had chosen another: nobody can tell who sat there.
- **An update writes nothing**, because nobody is asked, so a language chosen in the game stays. Running the installer by
  hand asks again, and that answer counts.

## Updates

The updater offers a version only when a release key in the program signed the statement that names the file, its version
and its checksum, and checks the file again after the download. It asks GitHub and GitLab, so one of them can be down.
An installed copy updates through its installer, which renews the shortcuts too; a portable copy replaces itself. The
game is saved before it closes to start the new version. A copy built from source never asks and never changes itself.
