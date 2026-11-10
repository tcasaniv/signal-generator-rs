use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveformType {
    Sine,
    Square,
    Triangle,
    Sawtooth,
}

#[derive(Debug, Clone)]
pub struct WaveformConfig {
    pub frequency: f32,
    pub sample_rate: u32,
    pub duration_secs: f32,
    pub amplitude: f32,
    pub offset: f32,
    pub phase_rad: f32,
    pub duty_cycle: f32, // Entre 0.01 y 0.99 para Onda Cuadrada (default 0.5)
}

impl Default for WaveformConfig {
    fn default() -> Self {
        Self {
            frequency: 1000.0,
            sample_rate: 48000,
            duration_secs: 1.0,
            amplitude: 1.0,
            offset: 0.0,
            phase_rad: 0.0,
            duty_cycle: 0.5,
        }
    }
}

pub fn generate_waveform(wf_type: WaveformType, config: &WaveformConfig) -> Vec<f32> {
    match wf_type {
        WaveformType::Sine => generate_sine(config),
        WaveformType::Square => generate_square(config),
        WaveformType::Triangle => generate_triangle(config),
        WaveformType::Sawtooth => generate_sawtooth(config),
    }
}

pub fn generate_sine(config: &WaveformConfig) -> Vec<f32> {
    let num_samples = (config.sample_rate as f32 * config.duration_secs).round() as usize;
    let mut samples = Vec::with_capacity(num_samples);
    let phase_inc = 2.0 * PI * config.frequency / (config.sample_rate as f32);

    for n in 0..num_samples {
        let phase = config.phase_rad + (n as f32) * phase_inc;
        let val = config.amplitude * phase.sin() + config.offset;
        samples.push(val);
    }
    samples
}

pub fn generate_sine_iq(config: &WaveformConfig) -> Vec<(f32, f32)> {
    let num_samples = (config.sample_rate as f32 * config.duration_secs).round() as usize;
    let mut samples = Vec::with_capacity(num_samples);
    let phase_inc = 2.0 * PI * config.frequency / (config.sample_rate as f32);

    for n in 0..num_samples {
        let phase = config.phase_rad + (n as f32) * phase_inc;
        let i = config.amplitude * phase.cos();
        let q = config.amplitude * phase.sin();
        samples.push((i, q));
    }
    samples
}

pub fn generate_square(config: &WaveformConfig) -> Vec<f32> {
    let num_samples = (config.sample_rate as f32 * config.duration_secs).round() as usize;
    let mut samples = Vec::with_capacity(num_samples);
    let duty = config.duty_cycle.clamp(0.001, 0.999);
    let phase_offset = config.phase_rad / (2.0 * PI);

    for n in 0..num_samples {
        let t = (n as f32) / (config.sample_rate as f32);
        let phase = ((t * config.frequency + phase_offset) % 1.0 + 1.0) % 1.0;
        let base_val = if phase < duty { 1.0 } else { -1.0 };
        samples.push(config.amplitude * base_val + config.offset);
    }
    samples
}

pub fn generate_square_iq(config: &WaveformConfig) -> Vec<(f32, f32)> {
    let real = generate_square(config);
    // Para señal analítica I/Q centrada en banda base
    real.into_iter().map(|s| (s, 0.0)).collect()
}

pub fn generate_triangle(config: &WaveformConfig) -> Vec<f32> {
    let num_samples = (config.sample_rate as f32 * config.duration_secs).round() as usize;
    let mut samples = Vec::with_capacity(num_samples);
    let phase_offset = config.phase_rad / (2.0 * PI);

    for n in 0..num_samples {
        let t = (n as f32) / (config.sample_rate as f32);
        let phase = ((t * config.frequency + phase_offset) % 1.0 + 1.0) % 1.0;
        // Triángulo de -1.0 a 1.0
        let base_val = 2.0 * (2.0 * (phase - (phase + 0.5).floor()).abs()) - 1.0;
        samples.push(config.amplitude * base_val + config.offset);
    }
    samples
}

pub fn generate_triangle_iq(config: &WaveformConfig) -> Vec<(f32, f32)> {
    let real = generate_triangle(config);
    real.into_iter().map(|s| (s, 0.0)).collect()
}

pub fn generate_sawtooth(config: &WaveformConfig) -> Vec<f32> {
    let num_samples = (config.sample_rate as f32 * config.duration_secs).round() as usize;
    let mut samples = Vec::with_capacity(num_samples);
    let phase_offset = config.phase_rad / (2.0 * PI);

    for n in 0..num_samples {
        let t = (n as f32) / (config.sample_rate as f32);
        let phase = ((t * config.frequency + phase_offset) % 1.0 + 1.0) % 1.0;
        let base_val = 2.0 * phase - 1.0;
        samples.push(config.amplitude * base_val + config.offset);
    }
    samples
}

pub fn generate_sawtooth_iq(config: &WaveformConfig) -> Vec<(f32, f32)> {
    let real = generate_sawtooth(config);
    real.into_iter().map(|s| (s, 0.0)).collect()
}

pub fn generate_chirp(
    f_start: f32,
    f_end: f32,
    duration_secs: f32,
    sample_rate: u32,
    amplitude: f32,
) -> Vec<f32> {
    let num_samples = (sample_rate as f32 * duration_secs).round() as usize;
    let mut samples = Vec::with_capacity(num_samples);
    let k = (f_end - f_start) / duration_secs;

    for n in 0..num_samples {
        let t = (n as f32) / (sample_rate as f32);
        let phase = 2.0 * PI * (f_start * t + 0.5 * k * t * t);
        samples.push(amplitude * phase.sin());
    }
    samples
}

pub fn generate_chirp_iq(
    f_start: f32,
    f_end: f32,
    duration_secs: f32,
    sample_rate: u32,
    amplitude: f32,
) -> Vec<(f32, f32)> {
    let num_samples = (sample_rate as f32 * duration_secs).round() as usize;
    let mut samples = Vec::with_capacity(num_samples);
    let k = (f_end - f_start) / duration_secs;

    for n in 0..num_samples {
        let t = (n as f32) / (sample_rate as f32);
        let phase = 2.0 * PI * (f_start * t + 0.5 * k * t * t);
        samples.push((amplitude * phase.cos(), amplitude * phase.sin()));
    }
    samples
}

pub fn generate_pulse_train(
    pulse_width_secs: f32,
    period_secs: f32,
    duration_secs: f32,
    sample_rate: u32,
    amplitude: f32,
) -> Vec<f32> {
    let num_samples = (sample_rate as f32 * duration_secs).round() as usize;
    let mut samples = Vec::with_capacity(num_samples);

    for n in 0..num_samples {
        let t = (n as f32) / (sample_rate as f32);
        let phase = (t % period_secs + period_secs) % period_secs;
        let val = if phase < pulse_width_secs { amplitude } else { 0.0 };
        samples.push(val);
    }
    samples
}

pub fn generate_pulse_train_iq(
    pulse_width_secs: f32,
    period_secs: f32,
    duration_secs: f32,
    sample_rate: u32,
    amplitude: f32,
) -> Vec<(f32, f32)> {
    let real = generate_pulse_train(pulse_width_secs, period_secs, duration_secs, sample_rate, amplitude);
    real.into_iter().map(|s| (s, 0.0)).collect()
}
