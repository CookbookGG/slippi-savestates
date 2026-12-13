# slippi-savestates

Turns moments from Slippi replays into UnclePunch Training Mode (TM-CE) savestate `.gci` files. A savestate holds both fighters at the start frame, with the real inputs of both players in slot 1 (HMN and CPU playback on).

Outputs are untested in TM-CE. The tool parses every file back and checks it against the replay, but nobody has loaded them in the game yet.

## Install

    cargo install --git https://github.com/CookbookGG/slippi-savestates --locked

From source:

    git clone https://github.com/CookbookGG/slippi-savestates
    cd slippi-savestates
    cargo build --release

Use `--locked` so the pinned `slp_parser` revision in `Cargo.lock` is used.

## Generate from a spec

    slippi-savestates generate examples/example.json out --replays ~/Slippi

Every file is parsed back and checked against the replay. A failed check stops the run. Existing files in the output folder are never overwritten unless you pass `--force`, and two situations that would write the same file name are an error.

    {
      "matchup": { "player": "fox", "opponent": "marth", "player_code": "ABC#123" },
      "tags": ["marth", "edge-guard"],
      "replay_dir": "path/to/replays",
      "situations": [
        {
          "slug": "ledge-drop-bair",
          "replay": "game.slp",
          "preferred_start_frame": 7676,
          "interaction_frame": 7815,
          "end_frame": 8025,
          "player_port": 4,
          "save_id": "c171d683"
        }
      ]
    }

- `player` is the human fighter, `opponent` the CPU. Names are lowercase and hyphenated (`captain-falcon`).
- `player_code`, `player_port`, `replay_dir`, `preferred_start_frame` and `save_id` are optional. Dittos need `player_code` or `player_port`.
- `replay` is a path (relative to the spec file's folder, or absolute) or a bare file name. A bare name is looked up case-insensitively in the replay folders.
- Frames are replay frames. The start is the earlier of `preferred_start_frame` and `interaction_frame - 120`.
- `save_id` pins the 8 hex digits of the memory card file name. By default they derive from replay, slug and start frame.
- Output name: `<player>-<tags>-<slug>.gci`.
- Title: matchup initials, tags except the opponent (hyphenated ones as initials), slug words. Over 31 characters is an error.

## Replay folders

`--replays <folder>...`, the `SLSS_REPLAYS` environment variable (a path list, `:` on Linux and macOS, `;` on Windows) and the spec's `replay_dir` name the folders searched recursively for bare file names. `--replays` wins over the environment variable. All missing names are reported in one error.

## Generate from a clip list

    slippi-savestates generate out --from-clips clips.json \
      --player fox --opponent marth --tags marth,edge-guard \
      --replays ~/Slippi

`clips.json` is the version 2 clip list from `slpq clips`: `{ "version": 2, "truncated": false, "clips": [{ "file", "startFrame", "endFrame", "label", "interactionFrame"? }] }`.

- Optional: `--player-code <code>` and `--lead-frames <n>` (default 90).
- A clip without `interactionFrame` uses `startFrame + lead-frames`, and one warning says how many clips did.
- The slug is the label in kebab-case, or `clip-<n>` without a label. Duplicates get `-2`, `-3`, and slugs are shortened to fit the 31 character title.

## Doctor

    slippi-savestates doctor [--replays <folder>...] [--spec spec.json] [--out out] [--json]

Checks the replay folders, that the output folder is writable, that the spec parses with all its replays present, and prints the version. Each problem comes with a fix line. The exit code is 1 when any check fails.

## Desync warnings

After each file, generate prints warnings for things the savestate cannot restore:

- the player or opponent is in hitstun, knockback, a grab or being grabbed at the start frame;
- Fountain of Dreams (platform heights), Pokemon Stadium (transformations) and the other stages with moving platforms or hazards. Yoshi's Story, Battlefield, Final Destination and Dream Land are not flagged, so Yoshi's Story shy guys and clouds are ignored;
- items or projectiles (lasers included) on screen between the start and end frame.

## Inspect

    slippi-savestates inspect out/*.gci

## Load into TM-CE

Close Dolphin, copy the `.gci` files into `User/GC/USA/Card A/`, start TM-CE and import them from slot A in the Training Lab.

## Known limits

- Hidden state is not stored: RNG, shield health, stock counts, some per-move variables, intangibility other than after a ledge grab.
- Playback is open loop, so a small difference at the start can grow.
- Only 1v1. Zelda cannot be the CPU. Ice Climbers, Zelda/Sheik and dittos are untested.
- Connect code selection is untested with real codes.

## License

MIT. Depends on [tm_replay](https://github.com/AlexanderHarrison/tm_replay) (MIT) and [slp_parser](https://github.com/AlexanderHarrison/slp_parser) (Apache-2.0).
