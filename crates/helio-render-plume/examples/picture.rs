//! Prints emission along the jet for one level: rows of radius, columns of distance, for a quick look.
use helio_packets::Plume;
use helio_render_plume::table::{ACROSS, ALONG, JetTable};

fn main() {
    let level: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(14);
    let ratio: f64 = std::env::args().nth(2).and_then(|a| a.parse().ok()).unwrap_or(0.8);
    let jet = Plume {
        exit_radius: 0.205, separation_radius: 0.205, exit_pressure: ratio * 101_325.0, exit_temperature: 1800.0, exit_angle: 0.19,
        exit_mach: 2.5, gamma: 1.2, gas_constant: 360.0, ambient_pressure: 101_325.0, ..Default::default()
    };
    let started = std::time::Instant::now();
    let t = JetTable::new(&jet, 4.6);
    let sum = t.pieces[level].iter().fold([0.0; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]);
    eprintln!("{:.2} s, candela {:.0?}", started.elapsed().as_secs_f64(), sum);
    for texel in &t.texels[level * ALONG * ACROSS..(level + 1) * ALONG * ACROSS] {
        println!("{},{},{}", texel[0], texel[1], texel[2]);
    }
}
