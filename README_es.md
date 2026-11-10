# signal-generator (Español)

[![Crates.io](https://img.shields.io/crates/v/signal-generator.svg)](https://crates.io/crates/signal-generator)
[![Documentation](https://docs.rs/signal-generator/badge.svg)](https://docs.rs/signal-generator)
[![Licencia: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

Generador sintético de formas de onda y señales analógicas / RF de alto rendimiento en Rust para DSP de audio y radio definida por software (SDR).

## Características
- **Formas de Onda:** Senoidal, Cuadrada (ciclo de trabajo / duty cycle configurable 1-99%), Triangular, Diente de sierra, Barrido lineal Chirp.
- **Ruido:** Uniforme y Gaussiano (AWGN mediante transformada Box-Muller).
- **Salidas:** Muestras reales en audio (`f32`), pares complejos I/Q en cuadratura (`(f32, f32)`), WAV y archivos binarios crudos.
- **CLI:** Herramienta de línea de comandos `signal-gen-cli`.
- **WebAssembly:** Soporte nativo para `wasm32-unknown-unknown` mediante `wasm-bindgen`.

## Uso en CLI

```bash
# Generar tono de audio senoidal de 1 kHz
signal-gen-cli -t sine -f 1000 -d 2.0 -o tono.wav

# Generar barrido Chirp en formato I/Q para SDR
signal-gen-cli -t chirp -f 1000 --f-end 20000 --iq -o chirp_iq.wav
```

## Licencia
GPL-3.0-or-later. Desarrollado como parte de la suite [Signals SDR](https://github.com/tcasaniv/signals-sdr).
