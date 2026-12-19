use std::f32::consts::TAU;
use std::num::NonZero;

use rodio::buffer::SamplesBuffer;
use rodio::{DeviceSinkBuilder, MixerDeviceSink};

const SAMPLE_RATE: u32 = 44_100;

pub struct SoundEngine {
    sink: Option<MixerDeviceSink>,
    waka_a: SamplesBuffer,
    waka_b: SamplesBuffer,
    power_up: SamplesBuffer,
    eat_ghost: SamplesBuffer,
    death: SamplesBuffer,
    victory: SamplesBuffer,
    waka_toggle: bool,
}

impl SoundEngine {
    pub fn new() -> Self {
        let sink = DeviceSinkBuilder::open_default_sink().ok();

        let waka_a = make_buffer(synth_sweep(260.0, 520.0, 0.065, 0.14));
        let waka_b = make_buffer(synth_sweep(520.0, 260.0, 0.065, 0.14));

        let mut power_samples = Vec::new();
        for &(f0, f1) in &[
            (330.0, 440.0),
            (440.0, 554.0),
            (554.0, 659.0),
            (659.0, 880.0),
        ] {
            power_samples.extend(synth_sweep(f0, f1, 0.075, 0.18));
        }
        let power_up = make_buffer(power_samples);

        let eat_ghost = make_buffer(synth_sweep(240.0, 1250.0, 0.22, 0.22));

        let mut death_samples = Vec::new();
        for &(f0, f1) in &[
            (587.0, 523.0),
            (523.0, 466.0),
            (466.0, 392.0),
            (392.0, 311.0),
            (311.0, 220.0),
            (220.0, 130.0),
        ] {
            death_samples.extend(synth_sweep(f0, f1, 0.095, 0.20));
        }
        let death = make_buffer(death_samples);

        let mut victory_samples = Vec::new();
        for &freq in &[523.25, 659.25, 783.99, 1046.50] {
            victory_samples.extend(synth_sweep(freq, freq, 0.11, 0.18));
        }
        let victory = make_buffer(victory_samples);

        Self {
            sink,
            waka_a,
            waka_b,
            power_up,
            eat_ghost,
            death,
            victory,
            waka_toggle: false,
        }
    }

    fn play(&self, buffer: &SamplesBuffer) {
        if let Some(sink) = &self.sink {
            sink.mixer().add(buffer.clone());
        }
    }

    pub fn play_waka(&mut self) {
        if self.waka_toggle {
            self.play(&self.waka_b);
        } else {
            self.play(&self.waka_a);
        }
        self.waka_toggle = !self.waka_toggle;
    }

    pub fn play_power_up(&self) {
        self.play(&self.power_up);
    }

    pub fn play_eat_ghost(&self) {
        self.play(&self.eat_ghost);
    }

    pub fn play_death(&self) {
        self.play(&self.death);
    }

    pub fn play_victory(&self) {
        self.play(&self.victory);
    }
}

fn make_buffer(samples: Vec<f32>) -> SamplesBuffer {
    SamplesBuffer::new(
        NonZero::new(1).unwrap(),
        NonZero::new(SAMPLE_RATE).unwrap(),
        samples,
    )
}

/// Gera uma onda retrô (mistura suave de onda triangular e quadrada) com envelope para evitar cliques.
fn synth_sweep(start_hz: f32, end_hz: f32, duration_secs: f32, volume: f32) -> Vec<f32> {
    let total = (SAMPLE_RATE as f32 * duration_secs) as usize;
    let mut out = Vec::with_capacity(total);
    let mut phase = 0.0f32;

    for i in 0..total {
        let t = i as f32 / total.max(1) as f32;
        let freq = start_hz + (end_hz - start_hz) * t;
        phase += TAU * freq / SAMPLE_RATE as f32;

        // Envelope suave nas pontas (fade-in/fade-out)
        let env = (t / 0.08).min(1.0) * ((1.0 - t) / 0.15).min(1.0);
        let sine = phase.sin();
        let square = if sine >= 0.0 { 1.0 } else { -1.0 };
        let sample = (sine * 0.65 + square * 0.35) * volume * env;
        out.push(sample);
    }

    out
}
