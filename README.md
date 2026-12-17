# Ambient-Compensator.WBSps.ca

**M417 Ambient Compensator** (2026|59), a module of the Ward-Beck XTM. The concourse and seating zones of an arena or
stadium, where the crowd rises and falls: a sensing microphone in the zone sets the zone's level. The louder the crowd
over REF, the louder the programme: RATIO dB of programme for each dB of crowd, up to MAX GAIN, never below unity.

## How to use

It works in two places:

- **In each venue PA zone** (MONITORING → LOUDSPEAKERS, the M495 of each zone): the **AMB** key under TALK. Its name opens
  one red list: CONT or GATED, then the sensing microphone (any flow). A microphone picked switches AMB in. It works on
  the zone's programme before LEVEL, so the talkback is not raised.
- **As a keyed insert** on any flow: the first module of the GEQ bucket (MONITORING → LOUDSPEAKERS, the second page),
  before the three M402G Graphic Equalizers. Its RECEIVER is the programme, its KEY the sensing microphone, its output
  `<source>.Compensated`, which an M402G can take. The Audio Tap runs it (`/api/racks`, id `M417`).

Hang the sensing microphone over the crowd, away from the loudspeakers. Pick GATED when it still hears them. Pick CONT when the
programme has no pauses, and set LEAK. Push SET when the house is as you want it at unity gain.

## Controls

| Control | What it does |
|---|---|
| screen (red dot matrix) | the crowd in the sensing microphone, dBFS |
| GAIN 1 3 6 10 15 | the programme raised that many dB or more |
| CONT | follows the crowd all the time; LEAK takes the loudspeaker heard in the microphone out of it |
| GATED | samples the crowd only while the programme pauses (under −50 dBFS for 0.25 s), so it never chases itself |
| SAMPLE | lit while the crowd is being measured |
| RATIO | 0 … 2 dB of programme per dB of crowd (0.5) |
| MAX GAIN | 0 … 20 dB (10) |
| RESPONSE | 1 … 60 s (10): a step of crowd is followed within it |
| REF | −80 … −20 dBFS (−50): the crowd at which the gain is unity |
| LEAK | −60 (none) … 0 dB: the programme's level in the microphone, against the programme leaving (CONT) |
| SET | the crowd now becomes REF (sound check, the house as it is) |
| IN | in or out (out: straight through) |

## How it works

The crowd's power is averaged over RESPONSE / 8; the gain it asks for moves at most 40 dB per RESPONSE, a
little each sample, as the POD16's fades do. The pause detector is the A566 DIALOG detector's timing (20 ms, held
0.25 s). Not late. Every programme channel gets the same gain; the KEY's channels are summed.

## Where the code is

This repo holds both halves: the DSP, Rust in [`rust/`](rust/) (crate `wbs-ambient-compensator`,
`cargo test` there), and the face, [`web/M417.ts`](web/M417.ts).
[Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) takes the crate by git URL and wraps it
as a keyed insert (`inserts/src/repo_modules.rs`, golden `inserts/tests/golden/M417.json`); the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) runs it as a bucket module (`apps/racks`,
`/api/racks`) and in each zone of the places (PLACE.STAGE.WBSps.ca `rust/venues`, `/api/<place>` `{zone, amb, amb_src,
amb_settings}`); this repo is a submodule of both. The M495's AMB key is drawn by PLACE.STAGE.WBSps.ca
`web/loudspeakers.ts`.

Test procedure and link check: [TEST.md](TEST.md).

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
