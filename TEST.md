# Test: M417 Ambient Compensator

## Automated

DSP: `cargo test` in [`rust/`](rust/) runs

- pink noise in the KEY raised 10 dB (−50 to −40 dBFS, REF −50, RESPONSE 5 s): within RESPONSE the programme is raised
  10 × RATIO dB ± 1, for RATIO 0.5, 1 and 1.5;
- GATED with a loud programme leaking into the sensing microphone and a constant crowd: the gain stays at unity
  (± 0.5 dB); CONT without LEAK chases it (the check that the test can fail); GATED with pauses follows a crowd 10 dB up;
- CONT with LEAK set takes the loudspeaker out of the crowd (the gain stays within 1 dB); SET makes the crowd now REF;
- no KEY: straight through.

In Ward-Beck-Plugin-Core (`cargo test -p wbs-inserts`): the insert's golden file `inserts/tests/golden/M417.json`
(keyed from its own input). In the Audio Tap (`cargo test -p wbs-venues`): a zone's AMB raises the zone to MAX GAIN with
a crowd 20 dB over REF.

From the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Ambient-Compensator.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the DSP tests, the M417 shown in LOUDSPEAKERS
(second page), and `/api/racks` when the Tap answers.

## By hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM, MONITORING → LOUDSPEAKERS, a place with zones.

1. On a zone's M495 click the name AMB: the red list. Pick a microphone in the zone as the SENSING MICROPHONE: AMB
   lights green.
2. Play the programme to the zone and raise the crowd (or play crowd noise into the microphone): after RESPONSE the
   zone's VU rises by RATIO dB a dB of crowd over REF, never more than MAX GAIN.
3. Pick GATED in the same list (the name reads AMB G): with the programme playing, the gain holds; in its pauses it
   follows the crowd.
4. AMB pressed again: out, the programme at its LEVEL. NO MICROPHONE in the list: out.
5. As an insert (LOUDSPEAKERS, second page, first on the left): RECEIVER the programme, KEY the microphone; the screen shows the crowd in dBFS,
   the GAIN lamps the gain; SET at sound check makes the crowd now REF.
