// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M417, an ambient compensator (this repository's DSP (Digital Signal Processing), wrapped as a keyed insert by
//! Ward-Beck-Plugin-Core; DSP Modules Audit 2026-12-13, 2026|59, item 1.6, XTM.WBSps.ca#121; user, 2026-12-13: "use
//! WBS catalogue model numbers", WBS (Ward-Beck Systems)). The concourse and seating zones of an arena or stadium, where the crowd rises and
//! falls: a sensing microphone in the zone (the KEY input) sets the zone's level. The louder the crowd over the
//! reference (`REF`), the louder the programme: `RATIO` decibels of programme for each decibel of noise, up to the
//! maximum gain (`MAX GAIN`), never below unity.
//!
//!   CONT      follows the noise all the time; the programme's own leak into the sensing microphone (LEAK, its level
//!             there against the programme leaving, −60 = none) is taken out of the noise by power
//!   GATED     samples the noise only in the programme's pauses (its input under −50 dBFS for 0.25 seconds, the hold of
//!             the A566's DIALOG detector, A566.WBSps.ca rust/src/automix.rs), so the programme never chases itself
//!   RATIO     0 … 2 decibels per decibel of noise (0.5)          `MAX GAIN`   0 … 20 decibels (10)
//!   RESPONSE  1 … 60 seconds: a step of noise is followed within it (the noise power averaged over RESPONSE / 8, the
//!             gain moving 40 decibels per RESPONSE at most, in steps of a sample as the POD16's fades, P160
//!             rust/src/law.rs)
//!   `REF`     −80 … −20 dBFS, the noise at which the gain is unity (−50); SET takes the noise now as the reference
//!
//! Every programme channel gets the same gain; the KEY's channels are summed. Without a KEY, or IN out: straight
//! through. Not late.

use serde_json::{json, Map, Value};

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(name: &str, value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| format!("{name} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn number(name: &str, value: &Value, lowest: f32, highest: f32) -> Result<f32, String> {
    let number = value.as_f64().ok_or_else(|| format!("{name} must be a number"))? as f32;
    if !(lowest..=highest).contains(&number) {
        return Err(format!("{name} {number} is outside {lowest} … {highest}"));
    }
    Ok(number)
}

/// GATED: the programme is in a pause under this power (−50 dBFS), for PAUSE_HOLD_SECONDS
const PAUSE: f32 = 1e-5;
const PAUSE_HOLD_SECONDS: f32 = 0.25;
/// the programme's own detector (as the A566's detector time)
const DETECT_SECONDS: f32 = 0.02;
const FLOOR: f32 = 1e-12;

/// The M417 Ambient Compensator: one instance for each programme flow, with its settings and what it hears of the crowd.
pub struct M417 {
    insert: bool,
    gated: bool,
    ratio: f32,
    maximum_decibels: f32,
    response_seconds: f32,
    reference_decibels: f32,
    leak_decibels: f32,
    rate: u32,
    /// the noise power (the KEY, averaged), and the programme's: its input (the pause detector) and what leaves (LEAK)
    noise: f32,
    programme_in: f32,
    programme_out: f32,
    /// samples left of the pause hold (GATED samples while it is 0 and the programme is quiet)
    pause_samples_left: usize,
    gain_decibels: f32,
    keyed_now: bool,
    sampling: bool,
    set_reference: bool,
}

impl M417 {
    /// Makes a compensator, IN lit, in CONT, with the defaults: `RATIO` 0.5, `MAX GAIN` 10 decibels, `RESPONSE` 10
    /// seconds, `REF` −50 dBFS, no LEAK.
    pub fn new() -> M417 {
        M417 {
            insert: true, gated: false, ratio: 0.5, maximum_decibels: 10.0, response_seconds: 10.0, reference_decibels: -50.0,
            leak_decibels: -60.0, rate: 48000, noise: 1e-5, programme_in: 0.0, programme_out: 0.0, pause_samples_left: 0,
            gain_decibels: 0.0, keyed_now: false, sampling: false, set_reference: false,
        }
    }

    fn noise_decibels(&self) -> f32 {
        10.0 * self.noise.max(FLOOR).log10()
    }

    /// Why: the gain the noise asks for: `RATIO` decibels for each decibel over the reference, 0 … the maximum gain.
    fn target(&self) -> f32 {
        (self.ratio * (self.noise_decibels() - self.reference_decibels)).clamp(0.0, self.maximum_decibels)
    }

    fn run(&mut self, channels: &mut [&mut [f32]], key: &[&[f32]]) {
        let rate = self.rate as f32;
        let noise_coefficient = 1.0 - (-1.0 / (self.response_seconds / 8.0 * rate)).exp();
        let detector_coefficient = 1.0 - (-1.0 / (DETECT_SECONDS * rate)).exp();
        let step = 40.0 / (self.response_seconds * rate);
        let hold = (PAUSE_HOLD_SECONDS * rate) as usize;
        let leak = if self.leak_decibels <= -59.9 { 0.0 } else { 10f32.powf(self.leak_decibels / 10.0) };
        let (channel_count, key_channel_count) = (channels.len() as f32, key.len() as f32);
        let frames = channels[0].len();
        let mut gain = 10f32.powf(self.gain_decibels / 20.0);
        for frame in 0..frames {
            let key_power = key.iter().map(|key_channel| key_channel.get(frame).map_or(0.0, |sample| sample * sample)).sum::<f32>() / key_channel_count;
            let programme_power = channels.iter().map(|channel| channel[frame] * channel[frame]).sum::<f32>() / channel_count;
            self.programme_in += (programme_power - self.programme_in) * detector_coefficient;
            if self.programme_in < PAUSE {
                self.pause_samples_left = self.pause_samples_left.saturating_sub(1);
            } else {
                self.pause_samples_left = hold;
            }
            self.sampling = !self.gated || self.pause_samples_left == 0;
            if self.sampling {
                // CONT: the programme heard in the sensing microphone is not crowd (taken out of each sample's power,
                // not clipped there: the average is clipped, so it is not biased up)
                let crowd = if self.gated { key_power } else { key_power - leak * self.programme_out };
                self.noise = (self.noise + (crowd - self.noise) * noise_coefficient).max(0.0);
            }
            if frame % 32 == 0 {
                let target = self.target();
                let change = (target - self.gain_decibels).clamp(-32.0 * step, 32.0 * step);
                self.gain_decibels += change;
                gain = 10f32.powf(self.gain_decibels / 20.0);
            }
            let mut power_out = 0.0;
            for channel in channels.iter_mut() {
                channel[frame] *= gain;
                power_out += channel[frame] * channel[frame];
            }
            self.programme_out += (power_out / channel_count - self.programme_out) * detector_coefficient;
        }
    }
}

impl Default for M417 {
    fn default() -> Self {
        M417::new()
    }
}

/// The insert's face (the shape of Ward-Beck-Plugin-Core's `Dsp` trait, which wraps it: inserts/src/repo_modules.rs).
impl M417 {
    /// Processes one block without a KEY: there is no crowd to follow, so the audio goes straight through.
    pub fn process(&mut self, sample_rate: u32, _channels: &mut [&mut [f32]]) {
        // no KEY: nothing to follow, straight through
        if sample_rate > 0 {
            self.rate = sample_rate;
        }
        self.keyed_now = false;
    }
    /// Processes one block: the programme `channels` (planar, in place) follows the crowd in the sensing microphone
    /// `key`. Adds no delay.
    pub fn process_keyed(&mut self, sample_rate: u32, channels: &mut [&mut [f32]], key: &[&[f32]]) {
        if sample_rate == 0 || key.is_empty() || channels.is_empty() {
            return self.process(sample_rate, channels);
        }
        self.rate = sample_rate;
        self.keyed_now = true;
        if self.set_reference {
            self.set_reference = false;
            self.reference_decibels = self.noise_decibels().clamp(-80.0, -20.0);
        }
        if !self.insert {
            return;
        }
        self.run(channels, key);
    }
    /// Says that the module takes a KEY input (always true): a host then asks for the sensing microphone.
    pub fn keyed(&self) -> bool {
        true
    }
    /// Gives the settings to save, as JSON (JavaScript Object Notation): `insert`, `mode` (0 CONT, 1 GATED), `ratio`,
    /// `max_gain_db`, `response_s`, `ref_db`, `leak_db`.
    pub fn settings(&self) -> Value {
        json!({"insert": self.insert, "mode": if self.gated { 1 } else { 0 }, "ratio": self.ratio, "max_gain_db": self.maximum_decibels,
               "response_s": self.response_seconds, "ref_db": (self.reference_decibels * 10.0).round() / 10.0, "leak_db": self.leak_decibels, "set": false})
    }
    /// Changes the settings that `changes` names. `set` makes the crowd now the reference. A wrong name or value changes
    /// nothing and is the error.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let mut settings = (self.insert, self.gated, self.ratio, self.maximum_decibels, self.response_seconds, self.reference_decibels, self.leak_decibels);
        let mut set = false;
        for (name, value) in changes {
            match name.as_str() {
                "insert" => settings.0 = flag(name, value)?,
                "mode" => settings.1 = number(name, value, 0.0, 1.0)? >= 0.5,
                "ratio" => settings.2 = number(name, value, 0.0, 2.0)?,
                "max_gain_db" => settings.3 = number(name, value, 0.0, 20.0)?,
                "response_s" => settings.4 = number(name, value, 1.0, 60.0)?,
                "ref_db" => settings.5 = number(name, value, -80.0, -20.0)?,
                "leak_db" => settings.6 = number(name, value, -60.0, 0.0)?,
                "set" => set = flag(name, value)?,
                _ => return Err(format!("M417 has no control '{name}'")),
            }
        }
        (self.insert, self.gated, self.ratio, self.maximum_decibels, self.response_seconds, self.reference_decibels, self.leak_decibels) = settings;
        if set {
            self.set_reference = true;
        }
        Ok(())
    }
    /// Gives the lamps and the screen, as JSON: `noise_db` (the crowd), `gain_db`, `sampling`, `keyed` and `g1` … `g15`.
    pub fn meters(&self) -> Value {
        let on = self.insert && self.keyed_now;
        let gain = if on { self.gain_decibels } else { 0.0 };
        json!({"lamp": self.insert, "keyed": self.keyed_now, "gain_db": (gain * 10.0).round() / 10.0,
               "noise_db": (self.noise_decibels() * 10.0).round() / 10.0, "sampling": on && self.sampling,
               "g1": gain >= 1.0, "g3": gain >= 3.0, "g6": gain >= 6.0, "g10": gain >= 10.0, "g15": gain >= 15.0})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_RATE: u32 = 48000;

    /// Pink noise (Kellet's economy filter over xorshift white), about `decibels` dBFS RMS (Root Mean Square).
    struct Pink {
        state: u32,
        filters: [f32; 3],
        scale: f32,
    }
    impl Pink {
        fn new(seed: u32, decibels: f32) -> Pink {
            // scaled to its own RMS over 10 seconds, so `decibels` is exact
            let mut pink = Pink { state: seed, filters: [0.0; 3], scale: 1.0 };
            let samples: Vec<f32> = (0..480_000).map(|_| pink.next()).collect();
            pink.scale = 10f32.powf((decibels - root_mean_square_decibels(&samples)) / 20.0);
            pink
        }
        fn next(&mut self) -> f32 {
            self.state ^= self.state << 13;
            self.state ^= self.state >> 17;
            self.state ^= self.state << 5;
            let white = (self.state as f32 / u32::MAX as f32) * 2.0 - 1.0;
            self.filters[0] = 0.99765 * self.filters[0] + white * 0.0990460;
            self.filters[1] = 0.96300 * self.filters[1] + white * 0.2965164;
            self.filters[2] = 0.57000 * self.filters[2] + white * 1.0526913;
            (self.filters[0] + self.filters[1] + self.filters[2] + white * 0.1848) * self.scale
        }
    }

    fn root_mean_square_decibels(samples: &[f32]) -> f32 {
        10.0 * (samples.iter().map(|sample| sample * sample).sum::<f32>() / samples.len() as f32).log10()
    }

    /// Runs `seconds` of programme (a 440 hertz tone at `programme_decibels` peak, gaps where `gap(time)`) and KEY (pink
    /// noise whose level is `key_decibels(time)` plus what leaves the module leaking back at `leak` of its level, 10
    /// milliseconds later, as a loudspeaker heard by the sensing microphone). Gives the programme's gain, decibels,
    /// each second.
    fn run(module: &mut M417, seconds: usize, programme_decibels: f32, gap: impl Fn(f32) -> bool, key_decibels: impl Fn(f32) -> f32, leak: f32) -> Vec<f32> {
        let mut pink = Pink::new(77, 0.0);
        let amplitude = 10f32.powf(programme_decibels / 20.0);
        let mut gains = Vec::new();
        let block = 480;
        let mut previous = vec![0f32; block];
        for block_index in 0..seconds * SAMPLE_RATE as usize / block {
            let first_sample = block_index * block;
            let input: Vec<f32> = (0..block).map(|offset| { let time = (first_sample + offset) as f32 / SAMPLE_RATE as f32; if gap(time) { 0.0 } else { amplitude * (std::f32::consts::TAU * 440.0 * time).sin() } }).collect();
            let key: Vec<f32> = (0..block).map(|offset| { let time = (first_sample + offset) as f32 / SAMPLE_RATE as f32; pink.next() * 10f32.powf(key_decibels(time) / 20.0) + leak * previous[offset] }).collect();
            let mut output = input.clone();
            module.process_keyed(SAMPLE_RATE, &mut [&mut output], &[&key]);
            previous.copy_from_slice(&output);
            if (first_sample + block) % SAMPLE_RATE as usize == 0 {
                let loud_sample = input.iter().zip(&output).position(|(sample, _)| sample.abs() > 1e-3);
                gains.push(loud_sample.map_or(f32::NAN, |index| 20.0 * (output[index] / input[index]).abs().log10()));
            }
        }
        gains
    }

    #[test]
    fn noise_up_10_decibels_raises_the_programme_10_times_ratio_within_response() {
        for ratio in [0.5f32, 1.0, 1.5] {
            let mut module = M417::new();
            module.set(json!({"ratio": ratio, "response_s": 5.0, "ref_db": -50.0, "max_gain_db": 20.0}).as_object().unwrap()).unwrap();
            // the noise at −50 dBFS for 20 seconds (unity), then −40 from 20 seconds on: within 5 seconds the gain is
            // 10 × RATIO ± 1
            let gains = run(&mut module, 26, -20.0, |_| false, |time| if time < 20.0 { -50.0 } else { -40.0 }, 0.0);
            assert!(gains[19].abs() < 1.0, "ratio {ratio}: before the step {:.2} dB", gains[19]);
            assert!((gains[24] - 10.0 * ratio).abs() <= 1.0, "ratio {ratio}: 5 s after the step {:.2} dB (gains {gains:?})", gains[24]);
        }
    }

    #[test]
    fn gated_does_not_chase_its_own_programme() {
        // a loud programme with constant noise, the programme leaking into the sensing microphone 6 decibels down:
        // GATED holds
        let mut module = M417::new();
        module.set(json!({"mode": 1, "ratio": 1.0, "response_s": 2.0, "ref_db": -50.0}).as_object().unwrap()).unwrap();
        let gains = run(&mut module, 20, -6.0, |_| false, |_| -50.0, 0.5);
        assert!(gains.iter().all(|gain| gain.abs() < 0.5), "{gains:?}");
        // CONT without LEAK chases it (the leak is taken for crowd) …
        let mut module = M417::new();
        module.set(json!({"mode": 0, "ratio": 1.0, "response_s": 2.0, "ref_db": -50.0}).as_object().unwrap()).unwrap();
        let gains = run(&mut module, 20, -6.0, |_| false, |_| -50.0, 0.5);
        assert!(gains[19] > 5.0, "{gains:?}");
        // … and GATED does follow the crowd in the programme's pauses (every other second silent)
        let mut module = M417::new();
        module.set(json!({"mode": 1, "ratio": 1.0, "response_s": 2.0, "ref_db": -50.0}).as_object().unwrap()).unwrap();
        let gains = run(&mut module, 20, -6.0, |time| (time as usize) % 2 == 1, |_| -40.0, 0.5);
        assert!((gains[18] - 10.0).abs() < 1.5, "{gains:?}");
    }

    #[test]
    fn cont_takes_the_leak_out_and_set_takes_the_reference() {
        let mut module = M417::new();
        // the crowd at the reference and the loudspeaker leaking in 1 decibel over it: LEAK set, the gain stays at unity
        module.set(json!({"mode": 0, "ratio": 1.0, "response_s": 2.0, "ref_db": -40.0, "leak_db": -6.0}).as_object().unwrap()).unwrap();
        let gains = run(&mut module, 20, -30.0, |_| false, |_| -40.0, 0.5);
        assert!(gains[5..].iter().all(|gain| gain.abs() < 1.0), "{gains:?}");
        // SET: the noise now becomes the reference (−40 here)
        let mut module = M417::new();
        run(&mut module, 10, -20.0, |_| false, |_| -40.0, 0.0);
        module.set(json!({"set": true}).as_object().unwrap()).unwrap();
        run(&mut module, 1, -20.0, |_| false, |_| -40.0, 0.0);
        let reference = module.settings()["ref_db"].as_f64().unwrap();
        assert!((reference + 40.0).abs() < 1.0, "REF {reference}");
    }

    #[test]
    fn no_key_is_straight_through() {
        let mut module = M417::new();
        let mut block = vec![0.25f32; 64];
        module.process(SAMPLE_RATE, &mut [&mut block]);
        assert!(block.iter().all(|&sample| sample == 0.25));
        assert!(module.set(json!({"ratio": 3.0}).as_object().unwrap()).is_err());
    }
}
