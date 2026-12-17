/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * M417, the ambient compensator (DSP Modules Audit 2026-12-13, 2026|59, XTM#121; user, 2026-12-13: "use WBS catalogue
 * model numbers", "each deserves its own repo"). The concourse and seating zones of an arena or stadium, where the crowd
 * rises and falls: a sensing microphone (the KEY receiver) sets the programme's level. Its DSP is this repo's rust/
 * (wbs-ambient-compensator), a keyed insert of Ward-Beck-Plugin-Core, run by the Audio Tap's racks and in each venue PA
 * zone (the M495's AMB key).
 *
 *   screen    red dot matrix: the crowd in the sensing microphone, dBFS
 *   GAIN      five lamps: the programme raised 1, 3, 6, 10, 15 dB or more
 *   SAMPLE    amber: the crowd is being measured now (always in CONT; in GATED only in the programme's pauses)
 *   CONT      follows the crowd all the time (LEAK: the loudspeaker heard in the microphone taken out)
 *   GATED     samples the crowd only while the programme pauses, so it never chases itself
 *   RATIO     dB of programme for each dB of crowd over REF, 0 … 2      MAX GAIN  0 … 20 dB
 *   RESPONSE  a change of crowd followed within it, 1 … 60 s            REF       the crowd at unity, −80 … −20 dBFS
 *   LEAK      the programme's level in the microphone (CONT), −60 (none) … 0 dB
 *   SET       the crowd now becomes REF (at sound check, the house as it is)
 *   IN        the red key: in / out (out: straight through)
 */

import type { InsertFace, Panel } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';

const W = 55.49, L = 14, R = 41.5;
/** the GAIN lamps: [meter, legend, x] */
const GAIN: [string, string, number][] = [['g1', '1', 7.5], ['g3', '3', 17.6], ['g6', '6', 27.7], ['g10', '10', 37.9], ['g15', '15', 48]];

const PANEL: Panel = {
  w: W, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'noise', at: [W / 2, 186], w: 50 },
    ...GAIN.flatMap(([m, s, x]) => [
      { kind: 'led' as const, label: `the programme raised ${s} dB or more`, at: [x, 174] as [number, number], colour: 'green' as const, meter: m, size: 4 },
      { kind: 'text' as const, at: [x, 168.6] as [number, number], s, size: 2.0 },
    ]),
    { kind: 'text', at: [W / 2, 163.6], s: 'GAIN dB', size: 2.0 },
    { kind: 'push', key: 'mode', label: 'CONT (follows the crowd all the time)', at: [L, 151], d: 8.6, colour: 'white', value: 0 },
    { kind: 'text', at: [L, 144], s: 'CONT', size: 2.1 },
    { kind: 'led', label: 'SAMPLE (the crowd measured now)', at: [W / 2, 151], colour: 'amber', meter: 'sampling', size: 3.6 },
    { kind: 'text', at: [W / 2, 144], s: 'SAMPLE', size: 1.9 },
    { kind: 'push', key: 'mode', label: 'GATED (the crowd sampled in the programme\'s pauses)', at: [R, 151], d: 8.6, colour: 'white', value: 1 },
    { kind: 'text', at: [R, 144], s: 'GATED', size: 2.1 },
    { kind: 'knob', flute: true, key: 'ratio', label: 'RATIO', at: [L, 126], d: 11, min: 0, max: 2, step: 0.05, unit: 'dB/dB', scale: [[0, '0'], [1, '1'], [2, '2']] },
    { kind: 'text', at: [L, 113], s: 'RATIO' },
    { kind: 'knob', flute: true, key: 'max_gain_db', label: 'MAX GAIN', at: [R, 126], d: 11, min: 0, max: 20, step: 0.5, unit: 'dB', scale: [[0, '0'], [10, '10'], [20, '20']] },
    { kind: 'text', at: [R, 113], s: 'MAX GAIN' },
    { kind: 'knob', flute: true, key: 'response_s', label: 'RESPONSE', at: [L, 98], d: 11, min: 1, max: 60, step: 1, log: true, unit: 's', scale: [[1, '1'], [10, '10'], [60, '60']] },
    { kind: 'text', at: [L, 85], s: 'RESPONSE s' },
    { kind: 'knob', flute: true, key: 'ref_db', label: 'REF', at: [R, 98], d: 11, min: -80, max: -20, step: 0.5, unit: 'dBFS', scale: [[-80, '-80'], [-50, '-50'], [-20, '-20']] },
    { kind: 'text', at: [R, 85], s: 'REF dBFS' },
    { kind: 'knob', flute: true, key: 'leak_db', label: 'LEAK', at: [L, 70], d: 11, min: -60, max: 0, step: 0.5, unit: 'dB', fmt: (v) => (v <= -59.9 ? 'none' : `${v} dB`), scale: [[-60, 'off'], [-30, '-30'], [0, '0']] },
    { kind: 'text', at: [L, 57], s: 'LEAK dB' },
    { kind: 'push', key: 'set', label: 'SET (the crowd now becomes REF)', at: [R, 70], d: 9.2, colour: 'black' },
    { kind: 'text', at: [R, 62.6], s: 'SET', size: 2.2 },
    { kind: 'led', label: 'IN', at: [W / 2, 46], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [W / 2, 46], to: [W / 2, 34] },
    { kind: 'push', key: 'insert', label: 'IN (lit: compensating)', at: [W / 2, 34], d: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's EQ / INS)
    keyName('AMB', [W / 2, 34]),
  ],
};

/** Gives the screen's text: the crowd in the sensing microphone, dBFS (dashes without a KEY). */
function noise(m: Record<string, unknown> | null): string {
  const n = m?.noise_db;
  if (!m?.keyed || typeof n !== 'number') return '--- dBFS';
  return `${n <= -99.5 ? '-99' : n.toFixed(0)} dBFS`;
}

export const M417: InsertFace = {
  id: 'M417', label: 'Ambient Compensator', groups: [], panel: PANEL, keyed: true,
  html: () => ({ noise: dotName(noise(null), 8, 'amb-noise').replace('<span class="dm-name', '<span data-ir-screen="noise" data-ir-cols="8" class="dm-name') }),
  screens: (m) => ({ noise: noise(m) }),
};

/** The M417s of a rack (ids M417, M417.2 …). Why: the rack that holds them (MONITORING → LOUDSPEAKERS, before the M402Gs) takes them as a list. */
export const m417Faces = (count: number): InsertFace[] =>
  Array.from({ length: count }, (_, i) => ({ ...M417, id: i ? `M417.${i + 1}` : 'M417' }));
