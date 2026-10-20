## Why

fx prints a step line when a bot starts, but not where its transcript is written. To follow a bot, a person has to hunt for the file under `~/.factory`.

## What Changes

- When a bot starts, fx prints the path of its transcript, dimmed, on the line after the step line.
- The print lives in `bot::run`, so every bot (triage, shape, build, fix, verify, review, lead and the rest) gets it without each caller repeating it.

## Capabilities

### Modified Capabilities
- `bots`: a bot run announces its transcript path when it starts.

## Impact

- `src/bot.rs`: one `out::detail` call right after the transcript path is computed.
- No change to where transcripts are stored or named, to the step lines, or to the stuck message.
