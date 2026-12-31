/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * M417, the ambient compensator (DSP (Digital Signal Processing) Modules Audit 2026-12-13, 2026|59, XTM (Ward-Beck XTM
 * console) issue 121; user, 2026-12-13: "use WBS catalogue model numbers", WBS (Ward-Beck Systems),
 * "each deserves its own repository"). The concourse and seating zones of an arena or stadium, where the crowd rises and falls: a sensing
 * microphone (the KEY receiver) sets the programme's level. Its DSP is this repository's rust/
 * (wbs-ambient-compensator), a keyed insert of Ward-Beck-Plugin-Core, run by the Audio Tap's racks and in each venue
 * PA (Public Address) zone (the M495's `AMB` key).
 *
 *   screen      red dot matrix: the crowd in the sensing microphone, dBFS
 *   GAIN        five lamps: the programme raised 1, 3, 6, 10, 15 decibels or more
 *   SAMPLE      amber: the crowd is being measured now (always in CONT; in GATED only in the programme's pauses)
 *   CONT        follows the crowd all the time (LEAK: the loudspeaker heard in the microphone taken out)
 *   GATED       samples the crowd only while the programme pauses, so it never chases itself
 *   RATIO       decibels of programme for each decibel of crowd over the reference, 0 … 2
 *   `MAX GAIN`  0 … 20 decibels
 *   RESPONSE    a change of crowd followed within it, 1 … 60 seconds
 *   `REF`       the reference: the crowd at unity, −80 … −20 dBFS
 *   LEAK        the programme's level in the microphone (CONT), −60 (none) … 0 decibels
 *   SET         the crowd now becomes the reference (at sound check, the house as it is)
 *   IN          the red key: in / out (out: straight through)
 */

import type { InsertFace, Panel } from '../../src/modules/insert-rack';
import { keyName } from '../../src/modules/insert-kit';
import { dotName } from '../../src/views/xtm/lib/dot-name';

const PANEL_WIDTH = 55.49, LEFT_COLUMN = 14, RIGHT_COLUMN = 41.5;
/** the GAIN lamps: [meter, legend, horizontal position] */
const GAIN: [string, string, number][] = [['g1', '1', 7.5], ['g3', '3', 17.6], ['g6', '6', 27.7], ['g10', '10', 37.9], ['g15', '15', 48]];

const PANEL: Panel = {
  width: PANEL_WIDTH, top: 196, bottom: 20,
  items: [
    { kind: 'html', key: 'noise', at: [PANEL_WIDTH / 2, 186], width: 50 },
    ...GAIN.flatMap(([meter, legend, horizontal]) => [
      { kind: 'led' as const, label: `the programme raised ${legend} dB or more`, at: [horizontal, 174] as [number, number], colour: 'green' as const, meter, size: 4 },
      { kind: 'text' as const, at: [horizontal, 168.6] as [number, number], text: legend, size: 2.0 },
    ]),
    { kind: 'text', at: [PANEL_WIDTH / 2, 163.6], text: 'GAIN dB', size: 2.0 },
    { kind: 'push', key: 'mode', label: 'CONT (follows the crowd all the time)', at: [LEFT_COLUMN, 151], diameter: 8.6, colour: 'white', value: 0 },
    { kind: 'text', at: [LEFT_COLUMN, 144], text: 'CONT', size: 2.1 },
    { kind: 'led', label: 'SAMPLE (the crowd measured now)', at: [PANEL_WIDTH / 2, 151], colour: 'amber', meter: 'sampling', size: 3.6 },
    { kind: 'text', at: [PANEL_WIDTH / 2, 144], text: 'SAMPLE', size: 1.9 },
    { kind: 'push', key: 'mode', label: 'GATED (the crowd sampled in the programme\'s pauses)', at: [RIGHT_COLUMN, 151], diameter: 8.6, colour: 'white', value: 1 },
    { kind: 'text', at: [RIGHT_COLUMN, 144], text: 'GATED', size: 2.1 },
    { kind: 'knob', flute: true, key: 'ratio', label: 'RATIO', at: [LEFT_COLUMN, 126], diameter: 11, minimum: 0, maximum: 2, step: 0.05, unit: 'dB/dB', scale: [[0, '0'], [1, '1'], [2, '2']] },
    { kind: 'text', at: [LEFT_COLUMN, 113], text: 'RATIO' },
    { kind: 'knob', flute: true, key: 'max_gain_db', label: 'MAX GAIN', at: [RIGHT_COLUMN, 126], diameter: 11, minimum: 0, maximum: 20, step: 0.5, unit: 'dB', scale: [[0, '0'], [10, '10'], [20, '20']] },
    { kind: 'text', at: [RIGHT_COLUMN, 113], text: 'MAX GAIN' },
    { kind: 'knob', flute: true, key: 'response_s', label: 'RESPONSE', at: [LEFT_COLUMN, 98], diameter: 11, minimum: 1, maximum: 60, step: 1, log: true, unit: 's', scale: [[1, '1'], [10, '10'], [60, '60']] },
    { kind: 'text', at: [LEFT_COLUMN, 85], text: 'RESPONSE s' },
    { kind: 'knob', flute: true, key: 'ref_db', label: 'REF', at: [RIGHT_COLUMN, 98], diameter: 11, minimum: -80, maximum: -20, step: 0.5, unit: 'dBFS', scale: [[-80, '-80'], [-50, '-50'], [-20, '-20']] },
    { kind: 'text', at: [RIGHT_COLUMN, 85], text: 'REF dBFS' },
    { kind: 'knob', flute: true, key: 'leak_db', label: 'LEAK', at: [LEFT_COLUMN, 70], diameter: 11, minimum: -60, maximum: 0, step: 0.5, unit: 'dB', fmt: (value) => (value <= -59.9 ? 'none' : `${value} dB`), scale: [[-60, 'off'], [-30, '-30'], [0, '0']] },
    { kind: 'text', at: [LEFT_COLUMN, 57], text: 'LEAK dB' },
    { kind: 'push', key: 'set', label: 'SET (the crowd now becomes REF)', at: [RIGHT_COLUMN, 70], diameter: 9.2, colour: 'black' },
    { kind: 'text', at: [RIGHT_COLUMN, 62.6], text: 'SET', size: 2.2 },
    { kind: 'led', label: 'IN', at: [PANEL_WIDTH / 2, 46], colour: 'red', meter: 'lamp' },
    { kind: 'wire', from: [PANEL_WIDTH / 2, 46], to: [PANEL_WIDTH / 2, 34] },
    { kind: 'push', key: 'insert', label: 'IN (lit: compensating)', at: [PANEL_WIDTH / 2, 34], diameter: 9, colour: 'red' },
    // its short name letter over letter beside the key (user, 2026-12-13: every on key named as the M466's `EQ` / `INS`)
    keyName('AMB', [PANEL_WIDTH / 2, 34]),
  ],
};

/** Gives the screen's text: the crowd in the sensing microphone, dBFS (dashes without a KEY). */
function noise(meters: Record<string, unknown> | null): string {
  const noiseDecibels = meters?.noise_db;
  if (!meters?.keyed || typeof noiseDecibels !== 'number') return '--- dBFS';
  return `${noiseDecibels <= -99.5 ? '-99' : noiseDecibels.toFixed(0)} dBFS`;
}

export const M417: InsertFace = {
  id: 'M417', label: 'Ambient Compensator', groups: [], panel: PANEL, keyed: true,
  html: () => ({ noise: dotName(noise(null), 8, 'amb-noise').replace('<span class="dm-name', '<span data-ir-screen="noise" data-ir-cols="8" class="dm-name') }),
  screens: (meters) => ({ noise: noise(meters) }),
};

/** The M417s of a rack (ids M417, M417.2 …). Why: the rack that holds them (MONITORING → LOUDSPEAKERS, before the M402Gs) takes them as a list. */
export const modelM417Faces = (count: number): InsertFace[] =>
  Array.from({ length: count }, (_, index) => ({ ...M417, id: index ? `M417.${index + 1}` : 'M417' }));
