#[path = "../tests/support/mod.rs"]
mod support;
use std::io::Write;
use helio_render::passes::steam::SteamQuality;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (time, fps, out): (f32, f32, &str) = (a[1].parse().unwrap(), a[2].parse().unwrap(), &a[3]);
    let gpu = support::gpu().unwrap();
    let mut s = support::steam(&gpu, if a.get(4).is_some() { SteamQuality::MINIMUM } else { SteamQuality::CHECK });
    let n = (time * fps) as usize;
    for i in 0..n {
        s.advance(&gpu, &support::seen(1.0, 0.05, [1.6, -0.7]), 1.0 / fps);
        if (i + 1) % (n / 4).max(1) == 0 {
            let g = support::read_grid(&gpu, &s.fields.flow);
            let top = g.iter().map(|v| (v[0].powi(2) + v[1].powi(2) + v[2].powi(2)).sqrt()).fold(0.0, f32::max);
            println!("t {:.2} top speed {top:.1} max w {:.3} min w {:.3} sum {:.1}", (i + 1) as f32 / fps, g.iter().map(|v| v[3]).fold(0.0, f32::max), g.iter().map(|v| v[3]).fold(0.0, f32::min), g.iter().map(|v| v[3]).sum::<f32>());
            let grid = helio_render::passes::steam_grid::SteamGrid::new(s.quality.cells, &helio_shape::StandLayout::default());
            let axes = grid.axes();
            let (nx, ny) = (grid.cells[0] as usize, grid.cells[1] as usize);
            let (mut volume, mut up, mut along, mut far, mut high, mut behind) = (0.0, 0.0, 0.0, 0.0f32, 0.0f32, 0.0f32);
            for (i, v) in g.iter().enumerate() {
                let (x, y, z) = (axes[i % nx], axes[nx + i / nx % ny], axes[nx + ny + i / nx / ny]);
                if v[3] > 0.003 {
                    let dv = x[1] * y[1] * z[1];
                    volume += dv; up += dv * y[0]; along += dv * x[0];
                    far = far.max(x[0]); high = high.max(y[0]); behind = behind.min(x[0]);
                }
            }
            println!("    volume {volume:.0} m3, middle at x {:.0} y {:.0}, reaches x {behind:.0}..{far:.0}, up to {high:.0}", along / volume, up / volume);
            let mut f = std::fs::File::create(format!("{out}-{}.f32", (i + 1) / (n / 4).max(1))).unwrap();
            for v in &g { for c in v { f.write_all(&c.to_le_bytes()).unwrap(); } }
        }
    }
}
