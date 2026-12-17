// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M417, an ambient compensator (this repo's DSP, wrapped as a keyed insert by Ward-Beck-Plugin-Core; DSP Modules Audit 2026-12-13, 2026|59, item 1.6, XTM.WBSps.ca#121; user,
//! 2026-12-13: "use WBS catalogue model numbers"). The concourse and seating zones of an arena or stadium, where the
//! crowd rises and falls: a sensing microphone in the zone (the KEY input) sets the zone's level. The louder the crowd
//! over REF, the louder the programme: RATIO dB of programme for each dB of noise, up to MAX GAIN, never below unity.
//!
//!   CONT      follows the noise all the time; the programme's own leak into the sensing microphone (LEAK, its level
//!             there against the programme leaving, −60 = none) is taken out of the noise by power
//!   GATED     samples the noise only in the programme's pauses (its input under −50 dBFS for 0.25 s, the hold of the
//!             A566's DIALOG detector, A566.WBSps.ca rust/src/automix.rs), so the programme never chases itself
//!   RATIO     0 … 2 dB per dB of noise (0.5)          MAX GAIN   0 … 20 dB (10)
//!   RESPONSE  1 … 60 s: a step of noise is followed within it (the noise power averaged over RESPONSE / 8, the gain
//!             moving 40 dB per RESPONSE at most, in steps of a sample as the POD16's fades, P160 rust/src/law.rs)
//!   REF       −80 … −20 dBFS, the noise at which the gain is unity (−50); SET takes the noise now as REF
//!
//! Every programme channel gets the same gain; the KEY's channels are summed. Without a KEY, or IN out: straight
//! through. Not late.

use serde_json::{json, Map, Value};

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(k: &str, v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| format!("{k} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn num(k: &str, v: &Value, lo: f32, hi: f32) -> Result<f32, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))? as f32;
    if !(lo..=hi).contains(&x) {
        return Err(format!("{k} {x} is outside {lo} … {hi}"));
    }
    Ok(x)
}

/// GATED: the programme is in a pause under this power (−50 dBFS), for PAUSE_HOLD_S
const PAUSE: f32 = 1e-5;
const PAUSE_HOLD_S: f32 = 0.25;
/// the programme's own detector (as the A566's DETECT_S)
const DETECT_S: f32 = 0.02;
const FLOOR: f32 = 1e-12;

/// The M417 Ambient Compensator: one instance for each programme flow, with its settings and what it hears of the crowd.
pub struct M417 {
    insert: bool,
    gated: bool,
    ratio: f32,
    max_db: f32,
    response_s: f32,
    ref_db: f32,
    leak_db: f32,
    rate: u32,
    /// the noise power (the KEY, averaged), and the programme's: its input (the pause detector) and what leaves (LEAK)
    noise: f32,
    prog_in: f32,
    prog_out: f32,
    /// samples left of the pause hold (GATED samples while it is 0 and the programme is quiet)
    pause_n: usize,
    gain_db: f32,
    keyed_now: bool,
    sampling: bool,
    set_ref: bool,
}

impl M417 {
    /// Makes a compensator, IN lit, in CONT, with the defaults: RATIO 0.5, MAX GAIN 10 dB, RESPONSE 10 s, REF −50 dBFS, no LEAK.
    pub fn new() -> M417 {
        M417 {
            insert: true, gated: false, ratio: 0.5, max_db: 10.0, response_s: 10.0, ref_db: -50.0, leak_db: -60.0, rate: 48000,
            noise: 1e-5, prog_in: 0.0, prog_out: 0.0, pause_n: 0, gain_db: 0.0, keyed_now: false, sampling: false, set_ref: false,
        }
    }

    fn noise_db(&self) -> f32 {
        10.0 * self.noise.max(FLOOR).log10()
    }

    /// Why: the gain the noise asks for: RATIO dB a dB over REF, 0 … MAX GAIN.
    fn target(&self) -> f32 {
        (self.ratio * (self.noise_db() - self.ref_db)).clamp(0.0, self.max_db)
    }

    fn run(&mut self, chans: &mut [&mut [f32]], key: &[&[f32]]) {
        let r = self.rate as f32;
        let a_noise = 1.0 - (-1.0 / (self.response_s / 8.0 * r)).exp();
        let a_det = 1.0 - (-1.0 / (DETECT_S * r)).exp();
        let step = 40.0 / (self.response_s * r);
        let hold = (PAUSE_HOLD_S * r) as usize;
        let leak = if self.leak_db <= -59.9 { 0.0 } else { 10f32.powf(self.leak_db / 10.0) };
        let (nc, nk) = (chans.len() as f32, key.len() as f32);
        let frames = chans[0].len();
        let mut g = 10f32.powf(self.gain_db / 20.0);
        for i in 0..frames {
            let kp = key.iter().map(|k| k.get(i).map_or(0.0, |v| v * v)).sum::<f32>() / nk;
            let pin = chans.iter().map(|c| c[i] * c[i]).sum::<f32>() / nc;
            self.prog_in += (pin - self.prog_in) * a_det;
            if self.prog_in < PAUSE {
                self.pause_n = self.pause_n.saturating_sub(1);
            } else {
                self.pause_n = hold;
            }
            self.sampling = !self.gated || self.pause_n == 0;
            if self.sampling {
                // CONT: the programme heard in the sensing microphone is not crowd (taken out of each sample's power,
                // not clipped there: the average is clipped, so it is not biased up)
                let crowd = if self.gated { kp } else { kp - leak * self.prog_out };
                self.noise = (self.noise + (crowd - self.noise) * a_noise).max(0.0);
            }
            if i % 32 == 0 {
                let t = self.target();
                let d = (t - self.gain_db).clamp(-32.0 * step, 32.0 * step);
                self.gain_db += d;
                g = 10f32.powf(self.gain_db / 20.0);
            }
            let mut pout = 0.0;
            for c in chans.iter_mut() {
                c[i] *= g;
                pout += c[i] * c[i];
            }
            self.prog_out += (pout / nc - self.prog_out) * a_det;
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
    pub fn process(&mut self, sample_rate: u32, _chans: &mut [&mut [f32]]) {
        // no KEY: nothing to follow, straight through
        if sample_rate > 0 {
            self.rate = sample_rate;
        }
        self.keyed_now = false;
    }
    /// Processes one block: the programme `chans` (planar, in place) follows the crowd in the sensing microphone `key`. Adds no delay.
    pub fn process_keyed(&mut self, sample_rate: u32, chans: &mut [&mut [f32]], key: &[&[f32]]) {
        if sample_rate == 0 || key.is_empty() || chans.is_empty() {
            return self.process(sample_rate, chans);
        }
        self.rate = sample_rate;
        self.keyed_now = true;
        if self.set_ref {
            self.set_ref = false;
            self.ref_db = self.noise_db().clamp(-80.0, -20.0);
        }
        if !self.insert {
            return;
        }
        self.run(chans, key);
    }
    /// Says that the module takes a KEY input (always true): a host then asks for the sensing microphone.
    pub fn keyed(&self) -> bool {
        true
    }
    /// Gives the settings to save, as JSON: `insert`, `mode` (0 CONT, 1 GATED), `ratio`, `max_gain_db`, `response_s`, `ref_db`, `leak_db`.
    pub fn settings(&self) -> Value {
        json!({"insert": self.insert, "mode": if self.gated { 1 } else { 0 }, "ratio": self.ratio, "max_gain_db": self.max_db,
               "response_s": self.response_s, "ref_db": (self.ref_db * 10.0).round() / 10.0, "leak_db": self.leak_db, "set": false})
    }
    /// Changes the settings that `c` names. `set` makes the crowd now REF. A wrong name or value changes nothing and is the error.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let mut s = (self.insert, self.gated, self.ratio, self.max_db, self.response_s, self.ref_db, self.leak_db);
        let mut set = false;
        for (k, v) in c {
            match k.as_str() {
                "insert" => s.0 = flag(k, v)?,
                "mode" => s.1 = num(k, v, 0.0, 1.0)? >= 0.5,
                "ratio" => s.2 = num(k, v, 0.0, 2.0)?,
                "max_gain_db" => s.3 = num(k, v, 0.0, 20.0)?,
                "response_s" => s.4 = num(k, v, 1.0, 60.0)?,
                "ref_db" => s.5 = num(k, v, -80.0, -20.0)?,
                "leak_db" => s.6 = num(k, v, -60.0, 0.0)?,
                "set" => set = flag(k, v)?,
                _ => return Err(format!("M417 has no control '{k}'")),
            }
        }
        (self.insert, self.gated, self.ratio, self.max_db, self.response_s, self.ref_db, self.leak_db) = s;
        if set {
            self.set_ref = true;
        }
        Ok(())
    }
    /// Gives the lamps and the screen, as JSON: `noise_db` (the crowd), `gain_db`, `sampling`, `keyed` and `g1` … `g15`.
    pub fn meters(&self) -> Value {
        let on = self.insert && self.keyed_now;
        let g = if on { self.gain_db } else { 0.0 };
        json!({"lamp": self.insert, "keyed": self.keyed_now, "gain_db": (g * 10.0).round() / 10.0,
               "noise_db": (self.noise_db() * 10.0).round() / 10.0, "sampling": on && self.sampling,
               "g1": g >= 1.0, "g3": g >= 3.0, "g6": g >= 6.0, "g10": g >= 10.0, "g15": g >= 15.0})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: u32 = 48000;

    /// Pink noise (Kellet's economy filter over xorshift white), about `db` dBFS RMS.
    struct Pink {
        s: u32,
        b: [f32; 3],
        a: f32,
    }
    impl Pink {
        fn new(seed: u32, db: f32) -> Pink {
            // scaled to its own RMS over 10 s, so `db` is exact
            let mut p = Pink { s: seed, b: [0.0; 3], a: 1.0 };
            let v: Vec<f32> = (0..480_000).map(|_| p.next()).collect();
            p.a = 10f32.powf((db - rms_db(&v)) / 20.0);
            p
        }
        fn next(&mut self) -> f32 {
            self.s ^= self.s << 13;
            self.s ^= self.s >> 17;
            self.s ^= self.s << 5;
            let w = (self.s as f32 / u32::MAX as f32) * 2.0 - 1.0;
            self.b[0] = 0.99765 * self.b[0] + w * 0.0990460;
            self.b[1] = 0.96300 * self.b[1] + w * 0.2965164;
            self.b[2] = 0.57000 * self.b[2] + w * 1.0526913;
            (self.b[0] + self.b[1] + self.b[2] + w * 0.1848) * self.a
        }
    }

    fn rms_db(v: &[f32]) -> f32 {
        10.0 * (v.iter().map(|s| s * s).sum::<f32>() / v.len() as f32).log10()
    }

    /// Runs `secs` of programme (a 440 Hz tone at `prog_db` peak, gaps where `gap(t)`) and KEY (pink noise whose level
    /// is `key_db(t)` plus what leaves the module leaking back at `leak` of its level, 10 ms later, as a loudspeaker
    /// heard by the sensing microphone). Gives the programme's gain, dB, each second.
    fn run(m: &mut M417, secs: usize, prog_db: f32, gap: impl Fn(f32) -> bool, key_db: impl Fn(f32) -> f32, leak: f32) -> Vec<f32> {
        let mut pink = Pink::new(77, 0.0);
        let a = 10f32.powf(prog_db / 20.0);
        let mut gains = Vec::new();
        let blk = 480;
        let mut prev = vec![0f32; blk];
        for b in 0..secs * FS as usize / blk {
            let t0 = b * blk;
            let x: Vec<f32> = (0..blk).map(|j| { let t = (t0 + j) as f32 / FS as f32; if gap(t) { 0.0 } else { a * (std::f32::consts::TAU * 440.0 * t).sin() } }).collect();
            let key: Vec<f32> = (0..blk).map(|j| { let t = (t0 + j) as f32 / FS as f32; pink.next() * 10f32.powf(key_db(t) / 20.0) + leak * prev[j] }).collect();
            let mut y = x.clone();
            m.process_keyed(FS, &mut [&mut y], &[&key]);
            prev.copy_from_slice(&y);
            if (t0 + blk) % FS as usize == 0 {
                let i = x.iter().zip(&y).position(|(a, _)| a.abs() > 1e-3);
                gains.push(i.map_or(f32::NAN, |i| 20.0 * (y[i] / x[i]).abs().log10()));
            }
        }
        gains
    }

    #[test]
    fn noise_up_10_db_raises_the_programme_10_x_ratio_within_response() {
        for ratio in [0.5f32, 1.0, 1.5] {
            let mut m = M417::new();
            m.set(json!({"ratio": ratio, "response_s": 5.0, "ref_db": -50.0, "max_gain_db": 20.0}).as_object().unwrap()).unwrap();
            // the noise at −50 dBFS for 20 s (unity), then −40 from t = 20 s: within 5 s the gain is 10 × RATIO ± 1
            let g = run(&mut m, 26, -20.0, |_| false, |t| if t < 20.0 { -50.0 } else { -40.0 }, 0.0);
            assert!(g[19].abs() < 1.0, "ratio {ratio}: before the step {:.2} dB", g[19]);
            assert!((g[24] - 10.0 * ratio).abs() <= 1.0, "ratio {ratio}: 5 s after the step {:.2} dB (gains {g:?})", g[24]);
        }
    }

    #[test]
    fn gated_does_not_chase_its_own_programme() {
        // a loud programme with constant noise, the programme leaking into the sensing microphone 6 dB down: GATED holds
        let mut m = M417::new();
        m.set(json!({"mode": 1, "ratio": 1.0, "response_s": 2.0, "ref_db": -50.0}).as_object().unwrap()).unwrap();
        let g = run(&mut m, 20, -6.0, |_| false, |_| -50.0, 0.5);
        assert!(g.iter().all(|g| g.abs() < 0.5), "{g:?}");
        // CONT without LEAK chases it (the leak is taken for crowd) …
        let mut m = M417::new();
        m.set(json!({"mode": 0, "ratio": 1.0, "response_s": 2.0, "ref_db": -50.0}).as_object().unwrap()).unwrap();
        let g = run(&mut m, 20, -6.0, |_| false, |_| -50.0, 0.5);
        assert!(g[19] > 5.0, "{g:?}");
        // … and GATED does follow the crowd in the programme's pauses (every other second silent)
        let mut m = M417::new();
        m.set(json!({"mode": 1, "ratio": 1.0, "response_s": 2.0, "ref_db": -50.0}).as_object().unwrap()).unwrap();
        let g = run(&mut m, 20, -6.0, |t| (t as usize) % 2 == 1, |_| -40.0, 0.5);
        assert!((g[18] - 10.0).abs() < 1.5, "{g:?}");
    }

    #[test]
    fn cont_takes_the_leak_out_and_set_takes_ref() {
        let mut m = M417::new();
        // the crowd at REF and the loudspeaker leaking in 1 dB over it: LEAK set, the gain stays at unity
        m.set(json!({"mode": 0, "ratio": 1.0, "response_s": 2.0, "ref_db": -40.0, "leak_db": -6.0}).as_object().unwrap()).unwrap();
        let g = run(&mut m, 20, -30.0, |_| false, |_| -40.0, 0.5);
        assert!(g[5..].iter().all(|g| g.abs() < 1.0), "{g:?}");
        // SET: the noise now becomes REF (−40 here)
        let mut m = M417::new();
        run(&mut m, 10, -20.0, |_| false, |_| -40.0, 0.0);
        m.set(json!({"set": true}).as_object().unwrap()).unwrap();
        run(&mut m, 1, -20.0, |_| false, |_| -40.0, 0.0);
        let r = m.settings()["ref_db"].as_f64().unwrap();
        assert!((r + 40.0).abs() < 1.0, "REF {r}");
    }

    #[test]
    fn no_key_is_straight_through() {
        let mut m = M417::new();
        let mut b = vec![0.25f32; 64];
        m.process(FS, &mut [&mut b]);
        assert!(b.iter().all(|&s| s == 0.25));
        assert!(m.set(json!({"ratio": 3.0}).as_object().unwrap()).is_err());
    }
}
