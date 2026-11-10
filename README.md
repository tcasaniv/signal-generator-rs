# signal-generator

[![Crates.io](https://img.shields.io/crates/v/signal-generator.svg)](https://crates.io/crates/signal-generator)
[![Documentation](https://docs.rs/signal-generator/badge.svg)](https://docs.rs/signal-generator)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

High-performance synthetic signal and waveform generator in Rust: sine, square, triangle, sawtooth, chirp, and noise for audio DSP and SDR.

[Leer en Español](README_es.md)

## Features
- **Waveforms:** Sine, Square (adjustable duty cycle 1-99%), Triangle, Sawtooth, Linear Chirp.
- **Noise:** Uniform and Gaussian (AWGN via Box-Muller).
- **Outputs:** Real samples (`f32`), analytic I/Q complex pairs (`(f32, f32)`), WAV, and raw binary formats.
- **CLI Tool:** `signal-gen-cli` for generation directly from terminal.
- **WebAssembly Support:** Compatible with `wasm32-unknown-unknown` via `wasm-bindgen`.

## Installation

```toml
[dependencies]
signal-generator = "0.1.0"
```

## CLI Usage

```bash
# Generate 1 kHz sine audio WAV
signal-gen-cli -t sine -f 1000 -d 2.0 -o tone.wav

# Generate I/Q chirp for SDR testing
signal-gen-cli -t chirp -f 1000 --f-end 20000 --iq -o chirp_iq.wav
```

## License
GPL-3.0-or-later. Part of the [Signals SDR](https://github.com/tcasaniv/signals-sdr) project suite.
