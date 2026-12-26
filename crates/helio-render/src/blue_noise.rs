//! A small tile of noise whose errors are all fine-grained, so that averaging a few pixels
//! or frames hides them. Made at load from a fixed seed.

pub const SIZE: usize = 128;

/// Four independent channels, 8 bits each.
pub fn rgba8() -> Vec<u8> {
    let channels: Vec<Vec<f32>> = (0..4).map(channel).collect();
    (0..SIZE * SIZE).flat_map(|i| channels.iter().map(move |c| (c[i] * 256.0) as u8).collect::<Vec<_>>()).collect()
}

/// Repeatedly removes what neighbors share, then spreads the values evenly again.
fn channel(seed: u32) -> Vec<f32> {
    let mut state = seed.wrapping_mul(747_796_405).wrapping_add(12_345);
    let mut values: Vec<f32> = (0..SIZE * SIZE)
        .map(|_| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (state >> 8) as f32 / (1 << 24) as f32
        })
        .collect();
    for _ in 0..12 {
        let low = blur(&blur(&values, 1), SIZE);
        for (v, l) in values.iter_mut().zip(&low) {
            *v -= l;
        }
        equalize(&mut values);
    }
    values
}

/// A Gaussian of 1.5 pixels along one direction, wrapping at the edges. `stride` is 1 or `SIZE`.
fn blur(v: &[f32], stride: usize) -> Vec<f32> {
    const WEIGHTS: [f32; 5] = [0.2660, 0.2130, 0.1094, 0.0360, 0.0076];
    let at = |i: usize, offset: isize| {
        let (x, y) = ((i % SIZE) as isize, (i / SIZE) as isize);
        let wrap = |a: isize| a.rem_euclid(SIZE as isize) as usize;
        if stride == 1 { v[y as usize * SIZE + wrap(x + offset)] } else { v[wrap(y + offset) * SIZE + x as usize] }
    };
    (0..v.len())
        .map(|i| (-4isize..=4).map(|o| WEIGHTS[o.unsigned_abs()] * at(i, o)).sum())
        .collect()
}

fn equalize(v: &mut [f32]) {
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|&a, &b| v[a].total_cmp(&v[b]).then(a.cmp(&b)));
    let n = v.len() as f32;
    for (rank, i) in order.into_iter().enumerate() {
        v[i] = rank as f32 / n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages_of_neighbors_are_nearly_even() {
        let v = channel(1);
        let b = blur(&blur(&v, 1), SIZE);
        let spread = (b.iter().map(|x| (x - 0.5) * (x - 0.5)).sum::<f32>() / b.len() as f32).sqrt();
        assert!(spread < 0.012, "white noise gives 0.054, this gives {spread}");
    }
}
