# Do a Barrel Roll for Horizon

Fly the elytra like a plane: the mouse rolls and pitches, and the view tilts with you.

This is an unofficial port of the Fabric mod **[Do a Barrel Roll](https://modrinth.com/mod/do-a-barrel-roll)** by **enjarai** to [Horizon](https://playhorizon.dev), the Rust rewrite of Minecraft: Java Edition. The idea, the design and the original code are theirs. They don't make, endorse or support this port, so please report problems with it [here](https://github.com/ItsTheLemon/horizon-do-a-barrel-roll/issues) and not to them.

| The original mod | |
| --- | --- |
| Download (Fabric) | <https://modrinth.com/mod/do-a-barrel-roll> |
| Source code | <https://codeberg.org/enjarai/do-a-barrel-roll> |

![Leaning into a turn over a village](screenshots/roll1.jpg)

> **Multiplayer:** It changes how the elytra is steered. Some servers don't allow that. Check the rules first.

## What it does

- **Real rolls.** The whole view turns with you, so loops and rolls work.
- **Mouse for roll and pitch, A and D for yaw.** Every axis can also go on keys.
- **Banking** turns you in the direction you lean.
- **Settings for everything**: sensitivity, inverted pitch, smoothing, HUD widgets and more.
- **Follows server rules** sent by servers that run the original mod.

## How to use it

Put on an elytra and glide. Press **I** to turn it on or off. Open **Options > Mods > Do a Barrel Roll > Config**.

## Screenshots

All taken in game with this port.

| ![The settings screen](screenshots/config.jpg) |
| --- |
| The settings screen |

## Good to know

- Turning and banking with the keys was tested in game. Rolling with the mouse could not be tested automatically, so please report it if something feels off.

## Install

You need **Horizon Nightly 2026-12-24 (`ee172b7`) for Minecraft 26.4.1**. The mod hooks into the game's own code, so each release works on the exact Horizon build it names.

1. Download `do_a_barrel_roll-3.8.5-h1.hmod` from the [latest release](https://github.com/ItsTheLemon/horizon-do-a-barrel-roll/releases/latest).
2. Put it in the `horizon-native-mods` folder of your instance and turn it on in the Horizon launcher.
3. Start the game. The launcher builds the mod and asks you to allow native code. Native mods run with your user rights, so only allow ones you trust. All the source is here to read.

To build it from this folder: `horizon-launcher native-build path/to/horizon-do-a-barrel-roll`

## Credits and licence

- **Do a Barrel Roll** by enjarai, GPL-3.0-only. 
- **YetAnotherConfigLib** by isXander ([LGPL-3.0](https://github.com/isXander/YetAnotherConfigLib)), ported along with it.
- Horizon port by [ItsTheLemon](https://github.com/ItsTheLemon), written with the help of AI (Claude).

This port is released under **GPL-3.0-only**, the original's licence: [LICENSE](LICENSE). Bundled libraries keep their own: [LICENSE-yacl](LICENSE-yacl). The icon is cut from a screenshot of this port and isn't the original's logo.

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
