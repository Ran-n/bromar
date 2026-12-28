# Changelog

All notable changes to this project are written here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Added a licence key from Clavren, Breren's licence server: Bromar asks for one, keeps it encrypted for the Windows account, works 30 days without internet and confirms it once a day.
- Added a trial: without a key the whole game can be played for the time that Breren sets, counted only while the game is open. It starts by itself with internet and then works without it. The time left is on the first screen and in the settings, and the last five minutes are announced.
- Added a page for the licence key, with a link to how to get one, and a Licence part in the settings that shows until when it is valid and checks it at once.
- Added a plan for the realm, set once: it shares the gold between soldiers, castles, farms and mines, and savings, and fills in the orders of every turn, which can still be changed by hand.
- Added a flag where new soldiers gather. Without one they appear where the border is most in danger.
- Added soldiers that leave the inner land for the border by themselves, if the plan says so.
- Added control over food and gold: what people work at in the whole realm or in one region, farms and mines, and a market that gives one for two.
- Added a panel for the whole realm (key R) that says where food and gold come from, where they go and what will be left next turn.
- Added the food and gold of each region to the map, with its farms and mines. Key H or the settings hide them.
- Added tactics: an attack is a charge, a flank or a siege, and land is defended with a shield wall, an ambush or a sortie. Each beats one and loses to another, and the plan suggests one.
- Added what every rival did last in a fight, so that their habits can be learned.
- Added strength for attacks from several sides, and weakness for land without supplies and for landings from the sea.
- Added a forecast with the worst and the best end of an attack.

### Changed

- Everything but the settings, the about page and updates is locked without a licence, or once the trial is over. Games saved by 0.1.0 are kept and open again with a key.
- The settings scroll when they do not fit on the screen.
- The privacy part of the README lists everything that is sent for the trial, the licence and updates, and to whom.
- The build takes Clavren's client 0.9.0 from the commit that its tag names since 2026-12-29, so that it can be fetched on any computer.
- Soldiers now cross any distance within connected land of their own in one turn. Those that come from farther than next door arrive after the fights. Attacks still go next door.
- Every new game proposes another home, picked by chance; a button picks again, and a click on the map still chooses.
- The bar at the top shows food, gold and soldiers with pictures, and how much they change each turn.
- The stronger army wins and keeps the part by which it was stronger, instead of every soldier cancelling one.
- The rivals attack from several sides, and choose how to fight by their character and level.
- The rivals use farms, mines and the work of their people too.

### Fixed

- Fixed clicks that were lost in the moment after something changed on the screen, because the panels were laid out again several times.

## [0.1.0] - 2026-12-28

### Added

- Added the real world as a map divided into 41, 85 or 134 regions, each with its own food, gold and terrain, joined by land and sea lanes.
- Added secret orders that all happen at once: marches, recruits and castles.
- Added fights without luck, with a forecast from what the player can see.
- Added fog of war: only a player's own land, the land next to it and what allies see is visible.
- Added treaties of peace, alliance, trade, passage and tribute, public or secret, and a price for breaking them.
- Added 1 to 5 rivals with different characters and three levels of skill, who plan, sign, propose and betray under the same fog.
- Added the choice of a home on the map before each game.
- Added an optional time limit for each turn.
- Added three looks for the world (painted, old atlas and war room), each light and dark.
- Added saved games: every change is kept by itself, also when the program closes in the middle of a turn.
- Added music and sound effects made for the game, with a volume for each.
- Added undo for orders, and keys to go to the next region with soldiers, open the menu and end the turn.
- Added a list of saved games, a guide on how to play, settings and an about page.
- Added a chart of how much land each player held, at the end of a game.
- Added updates inside the game: it finds a new version, checks its signature, installs it and starts again.
- Added an installer and a portable program for Windows.
- Added a check that opens the real program before each release and looks at its launch, its icon, saving and closing.
- Added a trial run of the release build, which tests the installer on a clean machine and publishes nothing.
- Added an icon of its own for the program, its window and the task bar: an octopus that holds the world, seen closer in the small sizes.
- Added Galician and English.
