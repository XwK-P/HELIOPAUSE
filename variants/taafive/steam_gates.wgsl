// Which faces between cells are shut by solids. Made by src/passes/steam_solid.rs.
// The including shader declares `gates`: the open share of a cell's low faces, 8 bits per axis.

const SOLID: u32 = 1u << 24u;

// Every solid is inside this box, for cells up to `h` in size. Outside it all faces are open.
fn near_solids(p: vec3f, h: vec3f) -> bool {
    return p.y < steam.impact.y + 1.0 + h.y && p.x > steam.impact.x - 1.6 - 2.0 * h.x
        && p.x < steam.trench_x.y + 2.0 * h.x && abs(p.z) < steam.trench_half + 0.35 + 2.0 * h.z;
}

struct Faces { low: vec3f, high: vec3f, solid: bool }

// `i` is the cell's place in `gates`; the box around the solids never touches the grid's sides.
fn faces(i: u32, row: u32, slab: u32) -> Faces {
    let here = gates[i];
    let high = vec3u(gates[i + 1u], gates[i + row] >> 8u, gates[i + slab] >> 16u) & vec3u(255u);
    let low = vec3u(here, here >> 8u, here >> 16u) & vec3u(255u);
    return Faces(vec3f(low) / 255.0, vec3f(high) / 255.0, (here & SOLID) != 0u);
}
