# M417-Ambient-Compensator.WBSps.ca

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M417 Ambient Compensator** | THE PROGRAMME FOLLOWS THE CROWD | [#loudspeakers-2](https://xtm.wbsps.ca/#loudspeakers-2) | new module | [wbs-ambient-compensator](https://github.com/WardBeckSystems/M417-Ambient-Compensator.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

**M417 Ambient Compensator** (2026|59), a module of the Ward-Beck XTM. The concourse and seating zones of an arena or
stadium, where the crowd rises and falls: a sensing microphone in the zone sets the zone's level. The louder the crowd
over REF, the louder the programme: RATIO dB of programme for each dB of crowd, up to MAX GAIN, never below unity.

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M417 Ambient Compensator" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: LOUDSPEAKERS in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M417 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#loudspeakers-2](https://xtm.wbsps.ca/#loudspeakers-2). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the programme at RECEIVER.
3. PICK the crowd microphone at KEY, below it.
4. PUSH the screw again to close it.
5. PUSH SET with the crowd at its normal.
6. TURN MAX GAIN to set the limit.
7. WATCH GAIN dB light as the crowd grows.
<!-- /made:use -->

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

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M417 | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M417 | key | any MXL flow (KEY); none: its own input | 1 … 64 | the rate of the flow |
| M417 | out | `wbs-rack-m417`, named `<source>.Compensated` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m417/mode` is `GetRacksM417Mode` and `SetRacksM417Mode`; by OSC, the address `/racks/m417/mode`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M417.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M417",
  "module": "M417",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": true,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "mode": 0,
    "ratio": 0.5,
    "max_gain_db": 10,
    "response_s": 10,
    "ref_db": -50,
    "leak_db": -60,
    "set": false,
    "…": "4 more keys"
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M417","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M417","settings":{"mode":0}}'
curl -s localhost:8467/api/racks -d '{"id":"M417","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m417/on` | M417 · IN | bool | true, false | – | – | get, set |
| `racks/m417/insert` | M417 · INSERT | bool | true, false | – | – | get, set |
| `racks/m417/mode` | M417 · CONT / GATED | number | 0 … 1 | – | 1 | get, set |
| `racks/m417/ratio` | M417 · RATIO | number | 0 … 2 | dB/dB | 0.05 | get, set |
| `racks/m417/max_gain_db` | M417 · MAX GAIN | number | 0 … 20 | dB | 0.5 | get, set |
| `racks/m417/response_s` | M417 · RESPONSE | number | 1 … 60 | s | 1 | get, set |
| `racks/m417/ref_db` | M417 · REF | number | −80 … −20 | dBFS | 0.5 | get, set |
| `racks/m417/leak_db` | M417 · LEAK | number | −60 … 0 | dB | 0.5 | get, set |
| `racks/m417/set` | M417 · SET | action | – | – | – | fire |
| `racks/m417/pre_gain_db` | M417 · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m417/pre_drive` | M417 · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m417/out_drive` | M417 · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m417/out_db` | M417 · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-ambient-compensator`](https://github.com/WardBeckSystems/M417-Ambient-Compensator.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `struct M417` | The M417 Ambient Compensator: one instance for each programme flow, with its settings and what it hears of the crowd. |
| `fn new() -> M417` (`M417`) | Makes a compensator, IN lit, in CONT, with the defaults: RATIO 0.5, MAX GAIN 10 dB, RESPONSE 10 s, REF −50 dBFS, no LEAK. |
| `fn process(&mut self, sample_rate: u32, _chans: &mut [&mut [f32]])` (`M417`) | Processes one block without a KEY: there is no crowd to follow, so the audio goes straight through. |
| `fn process_keyed(&mut self, sample_rate: u32, chans: &mut [&mut [f32]], key: &[&[f32]])` (`M417`) | Processes one block: the programme `chans` (planar, in place) follows the crowd in the sensing microphone `key`. |
| `fn keyed(&self) -> bool` (`M417`) | Says that the module takes a KEY input (always true): a host then asks for the sensing microphone. |
| `fn settings(&self) -> Value` (`M417`) | Gives the settings to save, as JSON: `insert`, `mode` (0 CONT, 1 GATED), `ratio`, `max_gain_db`, `response_s`, `ref_db`, `leak_db`. |
| `fn set(&mut self, c: &Map<String, Value>) -> Result<(), String>` (`M417`) | Changes the settings that `c` names. |
| `fn meters(&self) -> Value` (`M417`) | Gives the lamps and the screen, as JSON: `noise_db` (the crowd), `gain_db`, `sampling`, `keyed` and `g1` … `g15`. |

Insert id: `M417`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `lamp`, `keyed`, `gain_db`, `noise_db`, `sampling`, `g1`, `g3`, `g6`, `g10`, `g15`.

### Face

| Export | File | What it is |
|---|---|---|
| `const M417` | [web/M417.ts](web/M417.ts) | – |
| `const m417Faces` | [web/M417.ts](web/M417.ts) | The M417s of a bucket (ids M417, M417.2 …). |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `mode`, `ratio`, `max_gain_db`, `response_s`, `ref_db`, `leak_db`, `set`, `insert`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-cols`, `data-ir-screen`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-ambient-compensator = { git = "https://github.com/WardBeckSystems/M417-Ambient-Compensator.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! A crowd 10 dB over REF: with RATIO 1 the M417 raises the programme 10 dB.
use serde_json::json;
use wbs_ambient_compensator::M417;

fn main() {
    let mut amb = M417::new();
    amb.set(json!({"ratio": 1.0, "ref_db": -50.0, "response_s": 1.0, "max_gain_db": 20.0}).as_object().unwrap()).unwrap();
    let crowd = [0.01f32; 480]; // the sensing microphone, −40 dBFS
    let mut last = 0.0;
    for _ in 0..500 {
        let mut programme = [0.1f32; 480]; // 10 ms at 48 kHz, one slice for each channel
        amb.process_keyed(48000, &mut [&mut programme], &[&crowd]);
        last = programme[479];
    }
    println!("the programme is {:.1} dB up: {}", 20.0 * (last / 0.1).log10(), amb.meters());
    assert!((20.0 * (last / 0.1).log10() - 10.0).abs() < 0.5);
}
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-ambient-compensator` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M417` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a face**: the XTM mounts this repo as `Ambient-Compensator.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder.
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Ambient-Compensator.WBSps.ca
```
<!-- /made:test -->

## How it works

The crowd's power is averaged over RESPONSE / 8; the gain it asks for moves at most 40 dB per RESPONSE, a
little each sample, as the POD16's fades do. The pause detector is the A566 DIALOG detector's timing (20 ms, held
0.25 s). Not late. Every programme channel gets the same gain; the KEY's channels are summed.

## Where the code is

This repo holds both halves: the DSP, Rust in [`rust/`](rust/Cargo.toml) (crate `wbs-ambient-compensator`,
`cargo test` there), and the face, [`web/M417.ts`](web/M417.ts).
[Ward-Beck-Plugin-Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core) takes the crate by git URL and wraps it
as a keyed insert (`inserts/src/repo_modules.rs`, golden `inserts/tests/golden/M417.json`); the
[Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) runs it as a bucket module (`apps/racks`,
`/api/racks`) and in each zone of the places (PLACE.STAGE.WBSps.ca `rust/venues`, `/api/<place>` `{zone, amb, amb_src,
amb_settings}`); this repo is a submodule of both. The M495's AMB key is drawn by PLACE.STAGE.WBSps.ca
`web/loudspeakers.ts`.

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
