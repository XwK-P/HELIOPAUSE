"""Makes station_height.csv, the slow fall of the International Space Station. Run: python -I make_station.py <folder>

<folder> holds NASA's files as README.md says. Each is NASA's own forecast from the day it was made, so the table uses
only its first twelve orbits. The rest shows whether an engine fired that wasn't planned: then the next file starts
higher than this one said. Burns that were planned stand in the list at the head of a file, and the forecast has them."""
import datetime as dt
import pathlib
import re
import sys

import numpy as np

GM, J2, RE = 398600.4418, 1.08262668e-3, 6378.137                       # km³/s², 1, km
ORBITS = 18.55                                                          # hours, twelve orbits
SPANS = [("quiet sun", "2021-04-19T12:00", "2021-05-19T12:00"),         # no engine fires between these times
         ("active sun, storm", "2024-03-18T12:00", "2024-04-17T12:00"),
         ("active sun", "2024-11-25T12:00", "2024-12-20T12:00")]        # an engine fired on the morning of 25 November


def height(r, v):
    """Half the long axis of the ellipse with this energy, less the Earth's radius at the equator. The Earth's flattening is counted."""
    n = np.linalg.norm(r)
    return -GM/2/(v@v/2-GM/n+GM*J2*RE**2/(2*n**3)*(3*(r[2]/n)**2-1))-RE


def read(path):
    text = path.read_text(errors="replace")
    rows = [w for w in map(str.split, text.splitlines()) if len(w) == 7 and re.match(r"20\d\d-\d\d-\d\dT", w[0])]
    if not rows or not any(a <= rows[0][0][:16] <= b for _, a, b in SPANS): return None
    start = dt.datetime.fromisoformat(rows[0][0])
    hours = np.array([(dt.datetime.fromisoformat(w[0])-start).total_seconds()/3600 for w in rows])
    every = np.array([height(x[:3], x[3:]) for x in (np.array(w[1:], float) for w in rows)])
    if hours[-1] < 7*24: raise SystemExit(f"{path.name} isn't a whole file")

    def later(time):                                                    # mean height over eight orbits from this time. A burn planned for 21 December 2024 comes after them
        after = hours-(time-start).total_seconds()/3600
        return np.mean(every[(after > -0.01) & (after <= ORBITS*8/12)])
    h = every[hours <= ORBITS]
    number = lambda key: float(re.search(key+r"\s*=\s*([\d.]+)", text)[1])
    return start, np.mean(h), np.std(h), number("MASS"), number("DRAG_AREA"), number("DRAG_COEFF"), rows[0][1:], later


def main():
    files = {}
    for path in sorted(pathlib.Path(sys.argv[1]).glob("oem-*.txt")):
        got = read(path)
        if got: files[got[0]] = got                                     # a later file for the same time replaces the earlier
    out = ["# Height of the International Space Station while no engine raised it, from NASA's files of its path [7].",
           "# height: half the long axis of the orbit less 6,378.137 km, from the energy of position and speed with the Earth's flattening, mean of twelve orbits.",
           "# spread: one standard deviation of the single values in those orbits. The mean is better, see README.md.",
           "# drag_coefficient is NASA's own for the days ahead, with its own forecast of the air. It isn't a property of the Station.",
           "# x to vz: where the Station is at that time, in the frame of the Earth's equator of the year 2000 (EME2000).",
           "span,time_utc,height_km,spread_km,mass_kg,drag_area_m2,drag_coefficient,x_km,y_km,z_km,vx_km_s,vy_km_s,vz_km_s"]
    for name, a, b in SPANS:
        rows = [f for t, f in sorted(files.items(), key=lambda i: i[0]) if a <= t.isoformat()[:16] <= b]
        for t, h, s, mass, area, cd, state, _ in rows:
            out.append(",".join([name.replace(",", " with"), t.isoformat(timespec="minutes"), f"{h:.3f}", f"{s:.3f}", f"{mass:.0f}", f"{area:.0f}", f"{cd:.2f}",
                                 *(f"{float(x):.6f}" for x in state[:3]), *(f"{float(x):.9f}" for x in state[3:])]))
        days = (rows[-1][0]-rows[0][0]).total_seconds()/86400; fall = (rows[0][1]-rows[-1][1])*1000
        print(f"{name}: {len(rows)} files, {days:.1f} days, {fall:.0f} m, {fall/days:.1f} m a day; mass {min(r[3] for r in rows):.0f} to {max(r[3] for r in rows):.0f} kg, "
              f"area {min(r[4] for r in rows):.0f} to {max(r[4] for r in rows):.0f} m², "
              f"at most {max(b[7](b[0])-a[7](b[0]) for a, b in zip(rows, rows[1:]))*1000:.0f} m above the file before")
    pathlib.Path(__file__).with_name("station_height.csv").write_text("\n".join(out)+"\n", encoding="utf-8")


main()
