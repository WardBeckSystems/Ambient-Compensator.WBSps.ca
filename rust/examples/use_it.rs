// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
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
