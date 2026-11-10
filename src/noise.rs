/// Generador de números pseudoaleatorios determinista xorshift32 ultrarrápido
pub struct FastRng {
    state: u32,
}

impl FastRng {
    pub fn new(seed: u32) -> Self {
        Self {
            state: if seed == 0 { 0x12345678 } else { seed },
        }
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        x
    }

    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u32() as f32) / (u32::MAX as f32)
    }

    /// Box-Muller transform para generar muestra Gaussiana de media 0 y varianza 1
    #[inline]
    pub fn next_gaussian(&mut self) -> f32 {
        let u1 = self.next_f32().max(1e-10);
        let u2 = self.next_f32();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos()
    }
}

pub fn generate_uniform_noise(
    duration_secs: f32,
    sample_rate: u32,
    amplitude: f32,
    seed: u32,
) -> Vec<f32> {
    let num_samples = (sample_rate as f32 * duration_secs).round() as usize;
    let mut rng = FastRng::new(seed);
    let mut samples = Vec::with_capacity(num_samples);

    for _ in 0..num_samples {
        // Uniforme en [-amplitude, amplitude]
        let val = (rng.next_f32() * 2.0 - 1.0) * amplitude;
        samples.push(val);
    }
    samples
}

pub fn generate_gaussian_noise(
    duration_secs: f32,
    sample_rate: u32,
    std_dev: f32,
    seed: u32,
) -> Vec<f32> {
    let num_samples = (sample_rate as f32 * duration_secs).round() as usize;
    let mut rng = FastRng::new(seed);
    let mut samples = Vec::with_capacity(num_samples);

    for _ in 0..num_samples {
        let val = rng.next_gaussian() * std_dev;
        samples.push(val);
    }
    samples
}
