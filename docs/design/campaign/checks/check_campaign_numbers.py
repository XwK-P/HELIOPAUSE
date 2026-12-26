#!/usr/bin/env python3
"""The campaign document's own arithmetic.

Evidence for the design, not game code. Standard library only, Python 3.9 or later.

    python3 docs/design/campaign/checks/check_campaign_numbers.py

Every figure the campaign document marks "ours" is printed here. Where the simulation documents publish a
value for the same thing, the script compares the two and fails if they differ by more than the stated
tolerance. Inputs are named with the document they come from: "SIM" is docs/simulation, "CAM" is this
campaign document, "GDD" the game design document.
"""

import math
import sys

# --- Inputs ------------------------------------------------------------------------------------------------

AU_KM = 149_597_870.7           # exact, by definition (IAU 2012)
G0 = 9.80665                    # m/s2, exact, by definition
YEAR_S = 365.25 * 86400.0
KMS_PER_AU_YEAR = AU_KM / YEAR_S

GM_EARTH = 398_600.435507       # km3/s2, SIM reference/constants.md
R_EARTH = 6_378.1366            # km, equatorial, SIM reference/constants.md
EARTH_DAY = 0.99726968 * 86400  # s, sidereal rotation, SIM reference/constants.md

# CAM appendix B.2: latitudes of the launch sites, degrees north
SITES = [
    ("Cape Canaveral", 28.46675),
    ("Kourou", 5.23739),
    ("Kodiak", 57.43533),
    ("Mahia Peninsula", -39.26044),
    ("Tyuratam", 46.0),
    ("Woomera", -30.95875),
    ("Alcantara", -2.3160),
    ("Andoya", 69.2943),
]

# SIM missions/escape-probe.md, section 6: speed to add above a 185 km orbit, km/s, by C3 in km2/s2
SIM_SPEED_TO_ADD = {90: 6.75, 93: 6.85, 95: 6.92, 100: 7.09, 105: 7.26, 120: 7.75, 150: 8.68}
PARKING_ALTITUDE = 185.0        # km, the same study
PROBE_KG = 260.0                # CAM 2.9: the reference escape probe, ours
LAUNCH_YEAR = 1964.5             # CAM 2.9: the reference window, July 1964
# SIM 14, "The edge of the heliosphere": the range that holds the truth 99 times in 100, in years after
# launch, and its width. Ends and widths are medians of 300 campaigns there, so a width is not always the
# difference of its ends.
BANDS = [("The solar wind near Earth, measured for one year", 20.0, 83.0, 63.0),
         ("The same, and this probe has crossed the termination shock", 26.0, 48.0, 22.0),
         ("A later probe, after an earlier one has crossed the heliopause", 29.0, 46.0, 16.0),
         ("One year before this probe crosses", 35.5, 41.6, 5.5)]
GENERATOR_NEW_W = 157.0          # SIM missions/escape-probe.md: one generator of the Voyagers' type
GENERATOR_42Y_W = 80.0           # the same, 42 years after launch
GENERATOR_KG = 37.7              # the same
TRANSMITTER_NEEDS_W = 60.0       # the same: the least power for a working transmitter

# SIM 12, ADV-M10: the Nominal and Optimistic fusion ships
JET_W_PER_KG = {"Nominal": 1777.0, "Optimistic": 8621.0}
PAYLOAD_SHARE = 0.25            # payload, tanks and structure as a share of the starting mass
SIM_STOP_DAYS = {4.8: 221, 9.4: 346, 19.0: 553, 30.0: 750}    # Nominal ship that stops at the target
SIM_STOP_550_YEARS = 14.0       # "To stop at 550 au instead of flying past takes 14 years"
WALL_LIFE_YEARS = 3.6           # first wall, Nominal, at full power
FAULTS_PER_RUNNING_YEAR = 1.0   # one random drive fault per year of running, labeled speculative there

# SIM 08: effective dose behind 20 g/cm2 of aluminum, mSv a year; SIM 07: the career limit (unconfirmed there)
DOSE_AT_EARTH = 229.0
DOSE_INTERSTELLAR = 833.0
CAREER_LIMIT = 600.0

# SIM missions/escape-probe.md: the reference window of CAM 2.9, and Pioneer 10's escape speed (ESC-V2a).
# The study gives the heliopause distance on the larger probe's path only: 124 au in July 1964. The smaller
# probe leaves in another direction, and its distance is not listed. 109 au, the least in the study's table,
# is used as the other end.
CROSSING_YEAR = 2006
CROSSING_AU = 124.0
CROSSING_AU_LEAST = 109.0
# The same study: direction of departure from Earth, degrees from the equator, for two windows
DEPARTURES = [("July 1964", 10.0), ("October 1966", 32.0)]
PIONEER_ESCAPE_KMS = 11.318
VOYAGER_CLASS_ESCAPE_KMS = (13.8, 15.7)

# SIM 07, CRW: the 900-day Mars example for a crew of four, tonnes; food as supplied, kg per person-day
EXAMPLE_DAYS, EXAMPLE_CREW, EXAMPLE_OPEN_T, EXAMPLE_CLOSED_T = 900, 4, 34.1, 12.6
FOOD_KG_PER_DAY = 2.39

MARS_SYNODIC_DAYS = 779.94      # CAM appendix B.4

failures = []


def check(label, ours, theirs, tolerance):
    ok = abs(ours - theirs) <= tolerance * abs(theirs)
    print(f"  {'PASS' if ok else 'FAIL'}  {label}: ours {ours:.4g}, published {theirs:.4g}")
    if not ok:
        failures.append(label)


# --- A. Launch sites ---------------------------------------------------------------------------------------

def sites():
    print("A. Launch sites: the eastward speed of the ground, and the lowest inclination reached directly.")
    equator = 2 * math.pi * R_EARTH / EARTH_DAY * 1000
    print(f"  At the equator the ground moves east at {equator:.0f} m/s.")
    for name, lat in SITES:
        speed = equator * math.cos(math.radians(lat))
        print(f"  {name:16s} latitude {lat:+7.2f} deg   {speed:4.0f} m/s   lowest inclination {abs(lat):4.1f} deg")
    print("  Help from rotation toward a departure direction: an orbit reaches a direction only if its inclination")
    print("  is at least that direction's angle from the equator, and at least the site's latitude. The ground")
    print("  speed along an orbit of inclination i is the equator's speed times cos i, from any site.")
    for window, declination in DEPARTURES:
        row = []
        for name, lat in SITES[:3]:
            inclination = max(abs(lat), declination)
            row.append(f"{name} {equator * math.cos(math.radians(inclination)):.0f} m/s")
        print(f"  {window}, {declination:+.0f} deg: " + ", ".join(row))
    print()


# --- B. The Long Shot's stack ------------------------------------------------------------------------------

def speed_to_add(c3):
    r = R_EARTH + PARKING_ALTITUDE
    return math.sqrt(2 * GM_EARTH / r + c3) - math.sqrt(GM_EARTH / r)


def stack_ratio(speed_kms, stages, isp_s, structure):
    """Mass in the parking orbit per kilogram of probe: equal stages, each with the same share of structure."""
    ratio = math.exp(speed_kms * 1000 / stages / (isp_s * G0))
    if ratio * structure >= 1:
        return float("inf")
    return (ratio * (1 - structure) / (1 - ratio * structure)) ** stages


def long_shot():
    print("B. The Long Shot's stack: speed to add above a 185 km orbit, and the mass that must reach that orbit.")
    for c3, published in SIM_SPEED_TO_ADD.items():
        check(f"speed to add at C3 {c3}", speed_to_add(c3), published, 0.002)
    print(f"  Mass in the parking orbit for a probe of {PROBE_KG:.0f} kg. No allowance for burn losses or an adapter.")
    print("  C3    km/s   two storable stages, 310 s, 10% structure   285 s, 12% structure   one hydrogen stage, 440 s, 12%")
    for c3 in (77, 82, 90, 93):
        dv = speed_to_add(c3)
        good = PROBE_KG * stack_ratio(dv, 2, 310, 0.10) / 1000
        poor = PROBE_KG * stack_ratio(dv, 2, 285, 0.12) / 1000
        hydrogen = PROBE_KG * stack_ratio(dv, 1, 440, 0.12) / 1000
        print(f"  {c3:3d}   {dv:4.2f}   {good:4.1f} t                                      {poor:4.1f} t"
              f"                  {hydrogen:4.1f} t")
    print("  The crossing band the planner draws, read on a launch in July 1964 (SIM 14, 'The edge of the")
    print("  heliosphere': the simulation team's larger probe on a good window, years after launch).")
    for what, early, late, width in BANDS:
        print(f"  {what:62s} {LAUNCH_YEAR + early:6.0f} to {LAUNCH_YEAR + late:4.0f}, {width:4.1f} years wide")
    rate = math.log(GENERATOR_NEW_W / GENERATOR_42Y_W) / 42.0
    print(f"  One generator: {GENERATOR_NEW_W:.0f} W new and {GENERATOR_42Y_W:.0f} W after 42 years is a loss of "
          f"{100 * rate:.2f}% a year, if it is")
    print("  taken as a steady rate. The simulation's own law decides; this is only our reading of its two points.")
    for units in (1, 2):
        years = math.log(units * GENERATOR_NEW_W / TRANSMITTER_NEEDS_W) / rate
        print(f"  {units} generator(s) fall to the {TRANSMITTER_NEEDS_W:.0f} W a working transmitter needs "
              f"{years:.0f} years after launch, in {LAUNCH_YEAR + years:.0f}.")
    print(f"  A second generator adds {GENERATOR_KG} kg to a probe of {PROBE_KG:.0f} kg: "
          f"{100 * GENERATOR_KG / PROBE_KG:.0f}% more mass to send.")
    print()


# --- C. The Mars window ------------------------------------------------------------------------------------

def mars():
    print("C. The Era IV capstone period.")
    print(f"  780 days against Mars's synodic period of {MARS_SYNODIC_DAYS} days: "
          f"{780 - MARS_SYNODIC_DAYS:+.2f} days.")
    print()


# --- D. The Era V expedition -------------------------------------------------------------------------------

def specific_power_budget(preset):
    """J of SIM 12, ADV-M10: the integral of acceleration squared a ship can afford, in W/kg."""
    return 2 * JET_W_PER_KG[preset] * (1 - math.sqrt(PAYLOAD_SHARE)) ** 2


def stop_years(au, preset="Nominal", share=1.0):
    """Years from rest to rest over a distance, spending a share of the budget on this leg (ideal law)."""
    d = au * AU_KM * 1000
    return (12 * d * d / (share * specific_power_budget(preset))) ** (1 / 3) / YEAR_S


def round_trip_years(au, preset="Nominal"):
    """Out to a stop and back to a stop on one load: two equal legs, each with half of the budget."""
    return 2 * stop_years(au, preset, share=0.5)


def probe_distance(year, kms=PIONEER_ESCAPE_KMS, crossing_au=CROSSING_AU):
    return crossing_au + (year - CROSSING_YEAR) * kms / KMS_PER_AU_YEAR


def catch(departure_year, preset, kms=PIONEER_ESCAPE_KMS, crossing_au=CROSSING_AU):
    """The probe keeps receding while the ship flies out, so solve for the distance at the catch."""
    au = probe_distance(departure_year, kms, crossing_au)
    for _ in range(60):
        leg = stop_years(au, preset, share=0.5)
        au = probe_distance(departure_year + leg, kms, crossing_au)
    return au, 2 * stop_years(au, preset, share=0.5)


def expedition():
    print("D. The Era V expedition, from the simulation team's ideal law for a ship of fixed power (SIM 12, ADV-M10).")
    for au, days in SIM_STOP_DAYS.items():
        check(f"Nominal ship that stops at {au} au, days", stop_years(au) * 365.25, days, 0.03)
    check("Nominal ship that stops at 550 au, years", stop_years(550), SIM_STOP_550_YEARS, 0.03)
    print(f"  One au a year is {KMS_PER_AU_YEAR:.3f} km/s. A probe of Pioneer's class recedes at "
          f"{PIONEER_ESCAPE_KMS / KMS_PER_AU_YEAR:.2f} au a year, one of Voyager's class at "
          f"{VOYAGER_CLASS_ESCAPE_KMS[0] / KMS_PER_AU_YEAR:.1f} to {VOYAGER_CLASS_ESCAPE_KMS[1] / KMS_PER_AU_YEAR:.1f}.")
    print("  Out to a stop just beyond the heliopause and home to a stop, on one load. Years.")
    print("  Heliopause, au   Nominal: out, round trip   Optimistic: out, round trip")
    for au in (110, 124, 134):
        row = []
        for preset in ("Nominal", "Optimistic"):
            row.append(f"{round_trip_years(au, preset) / 2:4.1f}, {round_trip_years(au, preset):4.1f}")
        print(f"  {au:5d}            {row[0]}                {row[1]}")
    print("  The same with the coda: out to the reference Long Shot, which crossed in 2006 at 124 au, and home.")
    print("  Leaving in   Nominal: distance at the catch, round trip   Optimistic: distance, round trip")
    for year in (2050, 2060, 2070, 2080):
        row = []
        for preset in ("Nominal", "Optimistic"):
            au, years = catch(year, preset)
            row.append(f"{au:3.0f} au, {years:4.1f} years")
        print(f"  {year}         {row[0]}                         {row[1]}")
    au_a, years_a = catch(2060, "Nominal")
    au_b, years_b = catch(2070, "Nominal")
    print(f"  Each decade of delay adds {years_b - years_a:.1f} years to the Nominal round trip with the coda.")
    au_c, years_c = catch(2060, "Nominal", crossing_au=CROSSING_AU_LEAST)
    print(f"  Had the Long Shot crossed at {CROSSING_AU_LEAST:.0f} au instead, leaving in 2060 catches it at "
          f"{au_c:.0f} au: {years_c:.1f} years.")
    crossing_leg = round_trip_years(124) / 2
    print(f"  On the outward leg to 124 au the Nominal drive runs for {crossing_leg:.1f} years: about "
          f"{crossing_leg * FAULTS_PER_RUNNING_YEAR:.0f} random faults and "
          f"{math.floor(crossing_leg / WALL_LIFE_YEARS)} wall change(s).")
    print(f"  Over the round trip with the coda from 2060 it runs for {years_a:.1f} years: about "
          f"{years_a * FAULTS_PER_RUNNING_YEAR:.0f} faults and {math.floor(years_a / WALL_LIFE_YEARS)} wall changes.")
    print("  Crew dose behind 20 g/cm2 of aluminum, between the rate at Earth's distance and the interstellar rate:")
    for label, years in (("crossing and home, 124 au, Nominal", round_trip_years(124)),
                         ("with the coda from 2060, Nominal", years_a),
                         ("crossing and home, 124 au, Optimistic", round_trip_years(124, "Optimistic"))):
        low, high = DOSE_AT_EARTH * years / 1000, DOSE_INTERSTELLAR * years / 1000
        print(f"    {label}: {years:4.1f} years, {low:.1f} to {high:.1f} Sv, "
              f"{low * 1000 / CAREER_LIMIT:.0f} to {high * 1000 / CAREER_LIMIT:.0f} times the career limit")
    print(f"  At the interstellar rate the career limit of {CAREER_LIMIT:.0f} mSv is reached in "
          f"{CAREER_LIMIT / DOSE_INTERSTELLAR * 12:.1f} months.")
    print()


# --- E. Supplies -------------------------------------------------------------------------------------------

def supplies():
    print("E. Supplies, from the simulation team's 900-day example for four (SIM 07).")
    person_years = EXAMPLE_DAYS * EXAMPLE_CREW / 365.25
    open_loop, closed_loop = EXAMPLE_OPEN_T / person_years, EXAMPLE_CLOSED_T / person_years
    print(f"  Per person and year: {open_loop:.2f} t with an open loop, {closed_loop:.2f} t with a closed one.")
    print(f"  A station of three for a year: {3 * open_loop:.1f} t open, {3 * closed_loop:.1f} t closed.")
    print(f"  Food as supplied for twelve people for 780 days: {12 * 780 * FOOD_KG_PER_DAY / 1000:.1f} t.")
    print()


# --- F. Light time -----------------------------------------------------------------------------------------

def light_time():
    print("F. One-way light time.")
    for au in (109, 110, 124, 134, 137, 260):
        print(f"  {au} au: {au * AU_KM / 299_792.458 / 3600:.1f} hours")
    print()


# --- G. The moons and small bodies of CAM 4 -----------------------------------------------------------------

# SIM reference/constants.md: GM in km3/s2 and mean radius in km
MOONS = [
    ("Moon", 4902.800118, 1737.4),
    ("Phobos", 0.0007087, 11.08),
    ("Deimos", 0.0000962, 6.2),
    ("Io", 5959.91547, 1821.49),
    ("Europa", 3202.71210, 1560.80),
    ("Ganymede", 9887.83275, 2631.20),
    ("Callisto", 7179.28340, 2410.30),
    ("Enceladus", 7.21037, 252.10),
    ("Titan", 8978.13710, 2574.76),
    ("Triton", 1428.49546, 1352.60),
]
# SIM 08, SWX-M10: dose rate in silicon behind 2.74 g/cm2 of aluminum at the magnetic equator, Gy a day,
# and the depth factor at 20 g/cm2 (marked unconfirmed there)
JUPITER_DOSE = [("Io", 720.0), ("Europa", 180.0), ("Ganymede", 2.7), ("Callisto", 0.0034)]
DEPTH_FACTOR_20 = 0.015
LIMIT_30_DAYS_GY = 0.250        # SIM 07: 250 mGy-Eq in 30 days (unconfirmed there)
# SIM 08, SWX-M10: Saturn's placeholder, a peak of 5 Gy a day at 3.5 radii that falls by e for each radius.
# The orbit radii of Enceladus and Titan in Saturn radii are ours and unconfirmed (238,000 and 1,222,000 km
# over SIM's 60,268 km).
SATURN_PEAK, SATURN_PEAK_RADII = 5.0, 3.5
SATURN_MOONS = [("Enceladus", 238_000 / 60_268), ("Titan", 1_222_000 / 60_268)]


def moons():
    print("G. Moons and small bodies: gravity at the surface, and dose at Jupiter's large moons.")
    for name, gm, radius in MOONS:
        print(f"  {name:10s} {gm / radius ** 2 * 1000:8.4f} m/s2")
    print("  Dose in silicon at each moon's distance from Jupiter. It is not the dose to a person, so the")
    print("  days below show orders of magnitude and nothing finer.")
    for name, rate in JUPITER_DOSE:
        deep = rate * DEPTH_FACTOR_20
        print(f"  {name:10s} {rate:9.4f} Gy a day behind 2.74 g/cm2, {deep:9.5f} behind 20 g/cm2: "
              f"the 30-day limit in {LIMIT_30_DAYS_GY / deep:10.2f} days")
    for name, radii in SATURN_MOONS:
        rate = SATURN_PEAK * math.exp(-abs(radii - SATURN_PEAK_RADII))
        deep = rate * DEPTH_FACTOR_20
        print(f"  {name:10s} {rate:9.4f} Gy a day behind 2.74 g/cm2 at {radii:.1f} Saturn radii (placeholder), "
              f"{deep:9.5f} behind 20 g/cm2")
    print()


def main():
    sites()
    long_shot()
    mars()
    expedition()
    supplies()
    light_time()
    moons()
    if failures:
        print(f"{len(failures)} comparison(s) failed: " + "; ".join(failures))
        return 1
    print("Every comparison with a published value passes.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
