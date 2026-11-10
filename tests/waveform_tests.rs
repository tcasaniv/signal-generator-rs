use signal_generator::*;

#[test]
fn test_sine_length_and_range() {
    let cfg = WaveformConfig {
        frequency: 1000.0,
        sample_rate: 48000,
        duration_secs: 0.1,
        amplitude: 0.8,
        offset: 0.0,
        phase_rad: 0.0,
        duty_cycle: 0.5,
    };
    let samples = generate_sine(&cfg);
    assert_eq!(samples.len(), 4800);
    for s in &samples {
        assert!(s.abs() <= 0.8001);
    }
}

#[test]
fn test_square_duty_cycle() {
    let cfg = WaveformConfig {
        frequency: 100.0,
        sample_rate: 10000,
        duration_secs: 0.1,
        amplitude: 1.0,
        offset: 0.0,
        phase_rad: 0.0,
        duty_cycle: 0.25,
    };
    let samples = generate_square(&cfg);
    let positive_count = samples.iter().filter(|&&s| s > 0.0).count();
    let ratio = positive_count as f32 / samples.len() as f32;
    assert!((ratio - 0.25).abs() < 0.05);
}

#[test]
fn test_sine_iq_orthogonality() {
    let cfg = WaveformConfig {
        frequency: 1000.0,
        sample_rate: 48000,
        duration_secs: 0.01,
        amplitude: 1.0,
        offset: 0.0,
        phase_rad: 0.0,
        duty_cycle: 0.5,
    };
    let iq = generate_sine_iq(&cfg);
    for (i, q) in iq {
        let mag = (i * i + q * q).sqrt();
        assert!((mag - 1.0).abs() < 1e-4);
    }
}

#[test]
fn test_gaussian_noise() {
    let noise = generate_gaussian_noise(0.5, 48000, 1.0, 42);
    assert_eq!(noise.len(), 24000);
    let mean: f32 = noise.iter().sum::<f32>() / noise.len() as f32;
    assert!(mean.abs() < 0.05);
}
