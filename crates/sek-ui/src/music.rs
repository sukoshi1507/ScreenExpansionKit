// SPDX-License-Identifier: MIT
//! The help demo's music: an original chiptune in E minor at 140 BPM, 32 bars, written for this app with the
//! synth voices of zerostack-cardputer3d. Chords Em - C - G - D, one per bar. It builds up with the scenes:
//! arpeggio alone (bars 0-3), then kick, hats and bass (4-7), snare (8-11), then the melody on top (12-27), and a
//! thinner outro (28-31). Always the same, byte for byte.

use std::sync::OnceLock;
use zerostack_cardputer3d::synth::{
    add_with_echo, finish, freq, hit, kick, pulse, triangle_bass, RATE,
};

pub const BPM: f32 = 140.0;
pub const BARS: usize = 32;
pub const SAMPLE_RATE: u32 = RATE;

/// Em, C, G, D as MIDI notes (three chord tones each).
const CHORDS: [[i8; 3]; 4] = [[64, 67, 71], [60, 64, 67], [67, 71, 74], [62, 66, 69]];
const ROOTS: [i8; 4] = [40, 36, 43, 38];
/// The melody of each chord's bar: (16th step, MIDI note, length in 16ths).
const MELODY: [&[(usize, i8, usize)]; 4] = [
    &[
        (0, 76, 3),
        (3, 79, 1),
        (4, 83, 4),
        (8, 81, 2),
        (10, 79, 2),
        (12, 76, 4),
    ],
    &[
        (0, 76, 3),
        (3, 72, 1),
        (4, 79, 4),
        (8, 76, 2),
        (10, 72, 2),
        (12, 76, 4),
    ],
    &[
        (0, 79, 3),
        (3, 83, 1),
        (4, 86, 4),
        (8, 83, 2),
        (10, 79, 2),
        (12, 83, 4),
    ],
    &[
        (0, 78, 3),
        (3, 74, 1),
        (4, 81, 4),
        (8, 78, 2),
        (10, 74, 2),
        (12, 78, 4),
    ],
];

/// A 16th note, in samples.
fn sixteenth() -> usize {
    (RATE as f32 * 60.0 / BPM / 4.0) as usize
}

pub fn render() -> Vec<i16> {
    let step = sixteenth();
    let total = step * 16 * BARS;
    let mut drums = vec![0.0f32; total];
    let mut bass = vec![0.0f32; total];
    let mut arp = vec![0.0f32; total];
    let mut lead = vec![0.0f32; total];
    let mut seed = 0x5eed_u32;
    for bar in 0..BARS {
        let chord = bar % 4;
        let outro = bar >= 28;
        for s in 0..16 {
            let at = (bar * 16 + s) * step;
            // Arpeggio: the three chord tones, up an octave on the second half of the bar.
            let tone = CHORDS[chord][[0, 1, 2, 1][s % 4]] + if s >= 8 { 12 } else { 0 };
            pulse(&mut arp, at, step * 9 / 10, freq(tone), 0.25, 0.10, 0.0);
            // Drums.
            let kick_on = if bar < 4 { s % 8 == 0 } else { s % 4 == 0 } && !(outro && bar >= 30);
            if kick_on {
                kick(&mut drums, at);
            }
            if bar >= 4 && !outro && s % 4 == 2 {
                hit(&mut drums, at, 0.04, 0.10, true, 0.0, &mut seed);
            }
            if (12..28).contains(&bar) && s % 2 == 1 {
                hit(&mut drums, at, 0.025, 0.05, true, 0.0, &mut seed);
            }
            if bar >= 8 && !outro && (s == 4 || s == 12) {
                hit(&mut drums, at, 0.12, 0.30, false, 0.3, &mut seed);
            }
            // Bass, syncopated, with an octave jump.
            if bar >= 4 && !(outro && bar >= 30) && [0, 3, 6, 8, 11, 14].contains(&s) {
                let jump = if s == 11 { 12 } else { 0 };
                triangle_bass(&mut bass, at, step * 2, freq(ROOTS[chord] + jump), 0.34);
            }
        }
        if (12..28).contains(&bar) {
            for &(s, note, len) in MELODY[chord] {
                pulse(
                    &mut lead,
                    (bar * 16 + s) * step,
                    step * len,
                    freq(note),
                    0.5,
                    0.17,
                    0.012,
                );
            }
        }
    }
    let mut mix = vec![0.0f32; total];
    let eighth = step * 2;
    add_with_echo(&mut mix, &arp, &[(eighth * 3, 0.30), (eighth * 6, 0.12)]);
    add_with_echo(&mut mix, &lead, &[(eighth * 3, 0.28), (eighth * 6, 0.10)]);
    for (m, (d, b)) in mix.iter_mut().zip(drums.iter().zip(&bass)) {
        *m += d + b;
    }
    finish(&mix, 24_000.0)
}

/// The track, rendered once.
pub fn pcm() -> &'static [i16] {
    static PCM: OnceLock<Vec<i16>> = OnceLock::new();
    PCM.get_or_init(render)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_lasts_32_bars_and_is_loud_but_not_clipped() {
        let pcm = render();
        let secs = pcm.len() as f32 / RATE as f32;
        let want = BARS as f32 * 4.0 * 60.0 / BPM;
        assert!((secs - want).abs() < 0.1, "{secs} s, wanted {want} s");
        let peak = pcm.iter().map(|s| i32::from(*s).abs()).max().unwrap();
        assert!((20_000..=24_000).contains(&peak), "{peak}");
    }

    #[test]
    fn it_builds_up_and_thins_out() {
        let pcm = render();
        let bar = pcm.len() / BARS;
        let energy = |b: usize| {
            pcm[b * bar..(b + 1) * bar]
                .iter()
                .map(|s| f64::from(*s).powi(2))
                .sum::<f64>()
        };
        assert!(energy(2) < energy(6), "drums and bass come in at bar 4");
        assert!(energy(6) < energy(14), "snare and melody come in");
        assert!(energy(31) < energy(14), "the outro is thinner");
    }

    #[test]
    fn it_is_the_same_every_time() {
        assert_eq!(render(), render());
    }
}
