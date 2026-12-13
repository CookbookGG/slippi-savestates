# slippi-savestates

Turns moments from Slippi replays into UnclePunch Training Mode (TM-CE) savestate `.gci` files. The savestate holds both fighters at the start frame, with the real inputs of both players in slot 1 (HMN and CPU playback on).

## Build

    cargo build --release

## Generate

    ./target/release/slippi-savestates generate specs/fox-marth-edge-guard.json out

Every file is parsed back and checked against the replay. A failed check stops the run.

## Inspect

    ./target/release/slippi-savestates inspect out/*.gci

## Spec format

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
- Relative paths start from the spec file's folder. `replay` may be absolute.
- Frames are replay frames. The start is the earlier of `preferred_start_frame` and `interaction_frame - 120`. If the preferred frame cannot be exported, an earlier one is used.
- `save_id` pins the 8 hex digits of the memory card file name. By default they derive from replay, slug and start frame.
- Output name: `<player>-<tags>-<slug>.gci`.
- Title: matchup initials, tags except the opponent (hyphenated ones as initials), slug words. Over 31 characters is an error.

## Load into TM-CE

Close Dolphin, copy the `.gci` files into `User/GC/USA/Card A/`, start TM-CE and import them from slot A in the Training Lab.

## Known limits

- Fountain of Dreams platform heights and Pokemon Stadium transformations are not stored.
- Hidden state is not stored: RNG, shield health, stock counts, some per-move variables, intangibility other than after a ledge grab.
- Items on screen, including lasers, are lost.
- Playback is open loop, so a small difference at the start can grow.
- Only 1v1. Zelda cannot be the CPU. Ice Climbers, Zelda/Sheik and dittos are untested.
- Connect code selection is untested with real codes.
- In-game behaviour is untested by this tool: loading, playback accuracy and taking over from playback.
