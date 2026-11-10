pub mod noise;
pub mod output;
pub mod waveforms;

pub use noise::{generate_gaussian_noise, generate_uniform_noise};
pub use output::{write_audio_wav, write_iq_raw_f32, write_iq_wav};
pub use waveforms::{
    generate_chirp, generate_chirp_iq, generate_pulse_train, generate_pulse_train_iq,
    generate_sawtooth, generate_sawtooth_iq, generate_sine, generate_sine_iq, generate_square,
    generate_square_iq, generate_triangle, generate_triangle_iq, WaveformConfig, WaveformType,
};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub fn generate_waveform_wasm(
    waveform_type: u8,
    frequency: f32,
    sample_rate: u32,
    duration_secs: f32,
    amplitude: f32,
    offset: f32,
    phase_rad: f32,
    duty_cycle: f32,
) -> Vec<f32> {
    let wf_type = match waveform_type {
        0 => WaveformType::Sine,
        1 => WaveformType::Square,
        2 => WaveformType::Triangle,
        3 => WaveformType::Sawtooth,
        _ => WaveformType::Sine,
    };
    let config = WaveformConfig {
        frequency,
        sample_rate,
        duration_secs,
        amplitude,
        offset,
        phase_rad,
        duty_cycle,
    };
    waveforms::generate_waveform(wf_type, &config)
}
