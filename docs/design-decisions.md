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
It answers what lies under the pointer, gives the neighbours, and is painted anew whenever a region changes hands.
