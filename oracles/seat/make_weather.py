"""Make the weather tables of the Seat from public measurements: winds, monthly temperatures and clear days on the ground.

    pip install numpy
    python -I make_weather.py DOWNLOADS

DOWNLOADS is a folder with the files that README.md lists. The script reads them there and writes winds/<site>.csv,
winds/memory.csv, climate.csv and clear_days.csv beside itself. README.md says how to read the files and where every number came from.
"""
import datetime
import glob
import io
import math
import os
import re
import sys
import zipfile

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
YEARS = (1991, 2020)
HEIGHTS = (0.0, 0.5, 1, 1.5, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20, 22, 24, 26, 28, 30)   # km
WINDS = {   # site: station of the soundings, its name, distance to the launch site
    "canaveral": ("USM00074794", "Cape Kennedy, 28.47 N 80.55 W", 3),
    "kourou": ("FGM00081405", "Cayenne Rochambeau, 4.82 N 52.36 W", 65),
    "kodiak": ("USM00070350", "Kodiak, 57.75 N 152.49 W", 35)}
CLIMATE = (   # site: stations of the monthly means, weight
    ("canaveral", "Cape Canaveral, Florida", (("USC00088942", 1.0),)),
    ("kourou", "Kourou, French Guiana", (("FG000081405", 1.0),)),
    ("kodiak", "Kodiak Island, Alaska", (("USW00025501", 1.0),)),
    ("mahia", "Mahia, New Zealand", (("NZ000093292", 1.0),)),
    ("tyuratam", "Tyuratam, Kazakhstan", (("KZ000035849", 0.5), ("KZ000035953", 0.5))),
    ("woomera", "Woomera, Australia", (("ASN00016001", 1.0),)),
    ("andoya", "Andoya, Norway", (("NOE00112080", 1.0),)),
    ("alcantara", "Alcantara, Brazil", (("BR027510430", 1.0),)))
FLIGHTS = (("1961-05-05", "USM00074794", 12, "Cape Canaveral, the morning of Mercury-Redstone 3"),)   # day, station, hour UTC, what


def soundings(path, years=YEARS):
    """Every sounding of IGRA 2 in years: (year, month, day, hour), then lists of pressure Pa, height m, wind from deg, speed 0.1 m/s."""
    archive = zipfile.ZipFile(path)
    head, levels = None, []
    for line in io.TextIOWrapper(archive.open(archive.namelist()[0]), "ascii", errors="replace"):
        if line[0] == "#":
            if head:
                yield head, levels
            head = (int(line[13:17]), int(line[18:20]), int(line[21:23]), int(line[24:26]))
            levels = []
            if not years[0] <= head[0] <= years[1]:
                head = None
        elif head:
            levels.append((int(line[9:15]), int(line[16:21]), int(line[40:45]), int(line[46:51])))
    if head:
        yield head, levels


def profile(levels):
    """Eastward and northward wind at HEIGHTS. A height more than 1.5 km from any measured wind stays empty."""
    fixed = sorted((-p, g) for p, g, _, _ in levels if p > 0 and g > -500)
    rows = []
    for p, g, way, speed in levels:
        if way < 0 or speed < 0:
            continue
        if g <= -500:   # a wind given at a pressure only: take the height from the levels around it
            if len(fixed) < 2 or p <= 0 or not fixed[0][0] <= -p <= fixed[-1][0]:
                continue
            g = np.interp(-math.log(p), [-math.log(-q) for q, _ in fixed], [h for _, h in fixed])
        rows.append((g / 1000, -speed / 10 * math.sin(math.radians(way)), -speed / 10 * math.cos(math.radians(way))))
    if len(rows) < 5:
        return None
    z, u, v = np.array(sorted(rows)).T
    h = np.array(HEIGHTS, float)
    h[0] = 0.02
    out = np.array([np.interp(h, z, q, left=np.nan, right=np.nan) for q in (u, v)])
    k = np.searchsorted(z, h)
    for i, j in enumerate(k):
        if 0 < j < len(z) and z[j] - z[j - 1] > 3:
            out[:, i] = np.nan
    return out


def winds(folder):
    os.makedirs(os.path.join(HERE, "winds"), exist_ok=True)
    alike = []
    for site, (station, name, away) in WINDS.items():
        when, uv = [], []
        for head, levels in soundings(os.path.join(folder, station + ".zip")):
            p = profile(levels)
            if p is not None:
                when.append(head)
                uv.append(p)
        month, uv = np.array(when)[:, 1], np.array(uv)
        with open(os.path.join(HERE, "winds", site + ".csv"), "w", newline="\n") as f:
            f.write(f"# Winds over {name}, about {away} km from the launch site, from {len(month):,} balloon soundings of {YEARS[0]} to {YEARS[1]} [1].\n"
                    "# Heights are above sea level. east and north are means, the two spreads are 1-sigma, all in m/s.\n"
                    "# median and most_95 are the speeds that half and 95% of the soundings stay below. The game doesn't read them: they are for checks.\n"
                    "month,height_km,east,north,east_spread,north_spread,median,most_95\n")
            for m in range(1, 13):
                q = uv[month == m]
                speed = np.hypot(q[:, 0], q[:, 1])
                for i, h in enumerate(HEIGHTS):
                    n = np.isfinite(speed[:, i]).sum()
                    if n < 200:
                        raise SystemExit(f"{site}, month {m}, {h} km: only {n} winds")
                    a = [np.nanmean(q[:, 0, i]), np.nanmean(q[:, 1, i]), np.nanstd(q[:, 0, i]), np.nanstd(q[:, 1, i])]
                    a += list(np.nanpercentile(speed[:, i], (50, 95)))
                    f.write(f"{m},{h:g}," + ",".join(f"{x + 0.0:.1f}" for x in a) + "\n")
        alike += memory(site, when, month, uv)
        print(site, len(month), "soundings")
    with open(os.path.join(HERE, "winds", "memory.csv"), "w", newline="\n") as f:
        f.write("# How long and how far a wind lasts: correlations of the departures from the month's mean, each over the month's spread [1].\n"
                "# hours: with the wind at the same height that many hours later. km_up: with the wind that much higher at the same time.\n"
                "site,height_km,hours,km_up,east,north\n" + "".join(alike))


def memory(site, when, month, uv):
    """Rows of memory.csv for one site."""
    d = np.empty_like(uv)
    for m in range(1, 13):
        d[month == m] = (uv[month == m] - np.nanmean(uv[month == m], 0)) / np.nanstd(uv[month == m], 0)
    hour = {}
    for i, (y, m, day, h) in enumerate(when):
        hour[datetime.date(y, m, day).toordinal() * 24 + h % 24] = i
    rows = []
    for h in (5, 10, 12):
        k = HEIGHTS.index(h)
        for later in (12, 24, 48):
            a, b = np.array([(i, hour[t + later]) for t, i in hour.items() if t + later in hour]).T
            rows.append(f"{site},{h},{later},0," + ",".join(f"{np.nanmean(d[a, c, k] * d[b, c, k]):.2f}" for c in (0, 1)) + "\n")
    for low, high in ((5, 10), (10, 15)):
        j, k = HEIGHTS.index(low), HEIGHTS.index(high)
        rows.append(f"{site},{low},0,{high - low}," + ",".join(f"{np.nanmean(d[:, c, j] * d[:, c, k]):.2f}" for c in (0, 1)) + "\n")
    return rows


def flights(folder):
    for day, station, hour, what in FLIGHTS:
        date = tuple(int(x) for x in day.split("-"))
        found = [lv for head, lv in soundings(os.path.join(folder, station + ".zip"), (date[0], date[0])) if head == date + (hour,)]
        with open(os.path.join(HERE, "winds", day + ".csv"), "w", newline="\n") as f:
            f.write(f"# One balloon sounding: {what}, {hour:02d}:00 UTC, station {station} [1].\n"
                    "height_m,from_deg,speed_mps\n")
            for p, g, way, speed in sorted(found[0], key=lambda q: q[1]):
                if g > -500 and way >= 0 and speed >= 0:
                    f.write(f"{g},{way},{speed / 10:.1f}\n")


def climate(folder):
    want = {k for _, _, s in CLIMATE for k, _ in s}
    data = {k: {} for k in want}
    path = glob.glob(os.path.join(folder, "ghcnm*", "*.dat"))[0]
    for line in open(path, encoding="ascii"):
        if line[:11] in want and line[15:19] == "TAVG" and YEARS[0] <= int(line[11:15]) <= YEARS[1]:
            data[line[:11]][int(line[11:15])] = [int(line[19 + 8 * i:24 + 8 * i]) for i in range(12)]
    with open(os.path.join(HERE, "climate.csv"), "w", newline="\n") as f:
        f.write(f"# Mean air temperature of each month at launch sites, K, {YEARS[0]} to {YEARS[1]} [2].\n"
                "site," + ",".join("jan feb mar apr may jun jul aug sep oct nov dec".split()) + ",fewest_years,station\n")
        for site, _, stations in CLIMATE:
            mean, least = np.zeros(12), 99
            for key, weight in stations:
                for m in range(12):
                    v = [y[m] / 100 for y in data[key].values() if y[m] != -9999]
                    mean[m] += weight * (sum(v) / len(v) + 273.15)
                    least = min(least, len(v))
            f.write(site + "," + ",".join(f"{x:.1f}" for x in mean) + f",{least}," + " and ".join(k for k, _ in stations) + "\n")


def clear_sun(lat, day):
    """Sunlight on level ground over one clear day, MJ/m2, by THP-M8."""
    dec = -math.radians(23.44) * math.cos(2 * math.pi * (day + 10) / 365.25)
    total = 0.0
    for i in range(96):
        up = (math.sin(math.radians(lat)) * math.sin(dec)
              + math.cos(math.radians(lat)) * math.cos(dec) * math.cos(math.radians(15 * (i / 4 - 12))))
        if up > 0:
            total += 0.807 * 1361 * up * math.exp(-0.057 / up) * 900 / 1e6
    return total


def clear_days(folder):
    names = sorted({re.sub(r"-\d+\.txt$", "", os.path.basename(p)) for p in glob.glob(os.path.join(folder, "*_*-*.txt"))})
    with open(os.path.join(HERE, "clear_days.csv"), "w", newline="\n") as f:
        f.write("# Clear days at stations of the U.S. Climate Reference Network [3], averaged. Temperatures in K.\n"
                "# A day counts if its sunlight reached 93% (January) or 85% (July) of a clear day's by THP-M8.\n"
                "# ground_low and ground_high: means of each day's lowest and highest hourly mean of the ground's infrared temperature.\n"
                "# humidity: the day's mean density of water vapor, g/m3; empty where the station gave none. air_00 to air_23: mean of the\n"
                "# hour that ends then, local standard time.\n"
                "station,latitude,longitude,month,days,ground_low,ground_high,humidity," + ",".join(f"air_{h:02d}" for h in range(24)) + "\n")
        for name in names:
            days = {}
            for path in sorted(glob.glob(os.path.join(folder, name + "-*.txt"))):
                for line in open(path, encoding="ascii"):
                    c = line.split()
                    lon, lat = float(c[6]), float(c[7])
                    days.setdefault(c[3], {})[int(c[4]) // 100] = [float(c[i]) for i in (9, 13, 20, 26)]   # air, sun, ground, humidity
            for month, share in ((1, 0.93), (7, 0.85)):
                rows = []
                for key, hours in days.items():
                    day = datetime.datetime.strptime(key, "%Y%m%d")
                    if day.month != month or len(hours) < 24 or min(min(h[:3]) for h in hours.values()) < -90:
                        continue
                    if sum(h[1] for h in hours.values()) * 3600 / 1e6 >= share * clear_sun(lat, day.timetuple().tm_yday):
                        rows.append([hours[h] for h in range(24)])
                if len(rows) < 5:
                    continue
                q = np.array(rows)
                air = q[:, :, 0].mean(0)
                damp = np.where(q[:, :, 3] > 0, q[:, :, 3], np.nan)
                t = q[:, :, 0]
                vapor = damp / 100 * 611.2 * np.exp(17.62 * t / (243.12 + t)) / (461.5 * (t + 273.15)) * 1000
                wet = "" if np.isfinite(vapor).mean() < 0.5 else f"{np.nanmean(vapor):.2f}"
                f.write(f"{name},{lat:.2f},{lon:.2f},{month},{len(rows)},{q[:, :, 2].min(1).mean() + 273.15:.1f},"
                        f"{q[:, :, 2].max(1).mean() + 273.15:.1f},{wet}," + ",".join(f"{x + 273.15:.1f}" for x in air) + "\n")


if __name__ == "__main__":
    winds(sys.argv[1])
    flights(sys.argv[1])
    climate(sys.argv[1])
    clear_days(sys.argv[1])
