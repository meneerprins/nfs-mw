# Launcher

`nfsmw-launcher` is a window that gets a new player from a fresh download to playing, and looks after the mods. It is
optional: `nfsmw` starts without it and reads the same files.

Source: `crates/nfsmw-launcher`. What it shares with the game (mod switches, priorities, mod settings, other games, the
choices of the Settings page) is in `crates/nfsmw-config`. Disc images are read by `libs/disc-image`.

## Pages

- **Play**: what the game will start with, and the start button. When the game stops with an error, this page shows the
  end of its log, with buttons to copy it or open the folder.
- **Game files**: the copies of Most Wanted found on this PC and what each one lacks, a folder picker, and a copy from
  the player's own PC disc images. Below it the other games, which are optional; Carbon adds its city.
- **Settings**: window, resolution, graphics preset, frame rate limit, vsync and where the game starts. The rest stays
  in the game. A value set in the game that is not one of the choices is shown and kept.
- **Mods**: see [mod-manager.md](specs/mod-manager.md).
- **Updates**: see below.

The first start goes through three steps: the game, the screen, the extras. Each can be skipped.

Everything works with the mouse, the keyboard (arrows, Tab, Enter, Escape; Page Up and Page Down change page) and a
controller (d-pad or stick, A, B, shoulder buttons).

## Files

| What | Where |
|---|---|
| The game's settings, mod switches and priorities | the game's `config.toml` ([setup.md](setup.md)) |
| The launcher's own choices: mods folder, ray tracing, update source | `launcher.toml` beside it |
| Mods | `mods` beside the config file, or the folder chosen under Settings |

Every save changes only its own keys and leaves the rest of the file as it was. A config file that does not read as TOML
is never written.

`BLACKBOX_PROFILE_DIR` moves the profile for the launcher and the game alike.

## Disc images

The launcher reads ISO 9660 images (with Joliet names) and copies the game's files to a new folder. It takes the images
of all discs at once. It reads only files a player can see on the disc, opens no copy protection, and changes nothing in
the registry. It is tested with images made by the tests, not yet with one of a real PC disc. An image of a console version is
recognised and refused.

## Updates

Nothing is asked until the player presses the button, or switches on the check at each start. The launcher asks the public GitHub API which commits
come after the revision this build was made from, and shows their titles. The request holds the repository, the branch
and that revision, and a fixed client name. It installs nothing.

The revision comes from `BUILD.json` beside the launcher. That file can also set where a build looks:

```json
{
  "revision": "0123abcd...",
  "update": { "repository": "owner/name", "follow": "main" },
  "launcher": { "mods_dir": "mods", "ray_tracing": true }
}
```

`launcher` is optional too: a mods folder that comes with the build, and whether ray tracing starts out allowed. The player's own choices
win, and are the only ones saved.

`follow` is a branch, or `releases` for the newest published release. The player can change both.

## Pictures for checking the look

```sh
nfsmw-launcher --shot out.png --page mods --size 1920x1080
```

draws one page, saves it and exits. `--click 520,430` presses a place in the window first, and can be repeated. The window stays off the
screen; a game started this way does too, and makes no sound.
