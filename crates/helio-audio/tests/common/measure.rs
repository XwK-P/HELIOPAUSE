//! Level, spectrum and skewness of a sound.
#![allow(dead_code)]

pub const RATE: u32 = 48_000;

pub fn rms(x: &[f64]) -> f64 {
    (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt()
}

pub fn decibels(pascals: f64) -> f64 {
    20.0 * (pascals / 2.0e-5).max(1.0e-9).log10()
}

pub fn skewness(x: &[f64]) -> f64 {
    let mean = x.iter().sum::<f64>() / x.len() as f64;
    let moment = |n: i32| x.iter().map(|v| (v - mean).powi(n)).sum::<f64>() / x.len() as f64;
    moment(3) / moment(2).powf(1.5)
}

pub fn slope(x: &[f64]) -> Vec<f64> {
    x.windows(2).map(|w| w[1] - w[0]).collect()
}

const SPAN: usize = 16_384;

/// Power in each bin, averaged over the signal.
pub fn spectrum(x: &[f64]) -> Vec<f64> {
    let mut power = vec![0.0; SPAN / 2];
    let blocks = x.len() / SPAN;
    for block in x.as_chunks::<SPAN>().0 {
        let window = |i: usize| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / SPAN as f64).cos();
        let mut re: Vec<f64> = block.iter().enumerate().map(|(i, v)| v * window(i)).collect();
        let mut im = vec![0.0; SPAN];
        fourier(&mut re, &mut im);
        for (i, p) in power.iter_mut().enumerate() {
            // The window keeps 3/8 of the power, and half of it is at negative frequencies.
            *p += 2.0 * (re[i] * re[i] + im[i] * im[i]) / (0.375 * (SPAN * SPAN) as f64) / blocks as f64;
        }
    }
    power
}

pub fn bin_hz(bin: usize) -> f64 {
    bin as f64 * f64::from(RATE) / SPAN as f64
}

/// Level of the third octave around `middle`, dB. A bin that the band's edge cuts counts in part.
pub fn third_octave(power: &[f64], middle: f64) -> f64 {
    let bin = bin_hz(1);
    let (low, high) = (middle * 10f64.powf(-0.05) / bin, middle * 10f64.powf(0.05) / bin);
    let inside = |i: usize| ((i as f64 + 0.5).min(high) - (i as f64 - 0.5).max(low)).max(0.0);
    let sum: f64 = (low as usize..=(high as usize + 1).min(power.len() - 1)).map(|i| power[i] * inside(i)).sum();
    10.0 * (sum / 4.0e-10).max(1.0e-9).log10()
}

/// Middle frequencies and levels in dB of the third octaves from 31.5 Hz to 8 kHz.
pub fn third_octaves(x: &[f64]) -> Vec<(f64, f64)> {
    let power = spectrum(x);
    (-15..=9)
        .map(|n| {
            let middle = 1_000.0 * 10f64.powf(f64::from(n) / 10.0);
            (middle, third_octave(&power, middle))
        })
        .collect()
}

pub fn strongest(bands: &[(f64, f64)]) -> f64 {
    bands.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0
}

fn fourier(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut half = 1;
    while half < n {
        let angle = -std::f64::consts::PI / half as f64;
        for start in (0..n).step_by(2 * half) {
            for k in 0..half {
                let (sin, cos) = (angle * k as f64).sin_cos();
                let (a, b) = (start + k, start + k + half);
                let (x, y) = (re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                (re[a], im[a]) = (re[a] + x, im[a] + y);
            }
        }
        half *= 2;
    }
}
