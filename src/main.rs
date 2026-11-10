use clap::{Parser, ValueEnum};
use signal_generator::{
    generate_chirp, generate_chirp_iq, generate_gaussian_noise, generate_sawtooth,
    generate_sawtooth_iq, generate_sine, generate_sine_iq, generate_square, generate_square_iq,
    generate_triangle, generate_triangle_iq, generate_uniform_noise, write_audio_wav,
    write_iq_raw_f32, write_iq_wav, WaveformConfig,
};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliWaveform {
    Sine,
    Square,
    Triangle,
    Sawtooth,
    Chirp,
    NoiseUniform,
    NoiseGaussian,
}

#[derive(Parser, Debug)]
#[command(
    name = "signal-gen-cli",
    version = "0.1.0",
    about = "Synthetic waveform and signal generator for audio and SDR"
)]
struct Args {
    #[arg(short = 't', long = "type", value_enum, default_value = "sine")]
    waveform: CliWaveform,

    #[arg(short = 'f', long = "freq", default_value_t = 1000.0)]
    frequency: f32,

    #[arg(long = "f-end", default_value_t = 5000.0)]
    f_end: f32,

    #[arg(short = 'r', long = "rate", default_value_t = 48000)]
    sample_rate: u32,

    #[arg(short = 'd', long = "duration", default_value_t = 1.0)]
    duration: f32,

    #[arg(short = 'a', long = "amp", default_value_t = 1.0)]
    amplitude: f32,

    #[arg(long = "duty", default_value_t = 0.5)]
    duty_cycle: f32,

    #[arg(long = "iq")]
    iq_mode: bool,

    #[arg(short = 'o', long = "output")]
    output: PathBuf,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let config = WaveformConfig {
        frequency: args.frequency,
        sample_rate: args.sample_rate,
        duration_secs: args.duration,
        amplitude: args.amplitude,
        offset: 0.0,
        phase_rad: 0.0,
        duty_cycle: args.duty_cycle,
    };

    if args.iq_mode {
        let iq = match args.waveform {
            CliWaveform::Sine => generate_sine_iq(&config),
            CliWaveform::Square => generate_square_iq(&config),
            CliWaveform::Triangle => generate_triangle_iq(&config),
            CliWaveform::Sawtooth => generate_sawtooth_iq(&config),
            CliWaveform::Chirp => {
                generate_chirp_iq(args.frequency, args.f_end, args.duration, args.sample_rate, args.amplitude)
            }
            CliWaveform::NoiseUniform => {
                let n = generate_uniform_noise(args.duration, args.sample_rate, args.amplitude, 12345);
                n.into_iter().map(|s| (s, 0.0)).collect()
            }
            CliWaveform::NoiseGaussian => {
                let n = generate_gaussian_noise(args.duration, args.sample_rate, args.amplitude, 12345);
                n.into_iter().map(|s| (s, 0.0)).collect()
            }
        };

        if args.output.extension().map_or(false, |ext| ext == "wav") {
            write_iq_wav(&args.output, &iq, args.sample_rate)?;
        } else {
            write_iq_raw_f32(&args.output, &iq)?;
        }
        println!("IQ signal written to {:?}", args.output);
    } else {
        let real = match args.waveform {
            CliWaveform::Sine => generate_sine(&config),
            CliWaveform::Square => generate_square(&config),
            CliWaveform::Triangle => generate_triangle(&config),
            CliWaveform::Sawtooth => generate_sawtooth(&config),
            CliWaveform::Chirp => {
                generate_chirp(args.frequency, args.f_end, args.duration, args.sample_rate, args.amplitude)
            }
            CliWaveform::NoiseUniform => {
                generate_uniform_noise(args.duration, args.sample_rate, args.amplitude, 12345)
            }
            CliWaveform::NoiseGaussian => {
                generate_gaussian_noise(args.duration, args.sample_rate, args.amplitude, 12345)
            }
        };
        write_audio_wav(&args.output, &real, args.sample_rate)?;
        println!("Audio waveform written to {:?}", args.output);
    }

    Ok(())
}
