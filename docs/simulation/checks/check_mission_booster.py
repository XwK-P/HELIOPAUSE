"""Evidence for docs/simulation/missions/booster-recovery.md. This is not game code.

Flies three Falcon 9 launches with return to launch site (SAOCOM 1A, CRS-11, CRS-12) from liftoff
to touchdown as a point mass over a rotating, oblate Earth, and compares them with speed and altitude
read from the launch webcasts. For every case the script prints: identifier, outcome, computed value,
published value, error, tolerance. The outcome is PASS or MISS for a checked case. FIT marks a comparison
in which an input or a tolerance was chosen after seeing the answer. It is never counted as a pass.

What is an input and what is a result:
  published   thrust, specific impulse and masses (see the document for how reliable each one is)
  COMMAND     what the flight computer chose, read from the webcast: throttle steps, pitch-over angle,
              burn start times, apogee aimed for, entry-burn start altitude and end speed
  FIT         set on CRS-11 alone: drag scale, plume shielding, entry-burn throttle.
              Read from the first 46 s of each flight: the thrust of its booster
  result      everything else. The shape of the drag table averages six flights, SAOCOM 1A and CRS-12 among them,
              so each descent is flown again with drag above Mach 1 from CRS-11 alone (held out), and has to pass both times.
"Published" flight values are readings of the webcast.

Webcast data: github.com/shahar603/Telemetry-Data (30 readings a second), reduced here to one point
every 2 s by a quadratic fit over 1.6 s in speed and 3 s in altitude.

Python standard library, numpy and scipy only. Runs in about a minute.
"""
import math
import time

import numpy as np
from scipy.optimize import brentq, least_squares

START = time.time()
G0, GM, RE, J2, FL = 9.80665, 398600.435507e9, 6378136.6, 1082.63e-6, 1 / 298.257     # reference/constants.md
RJ = 6378136.3                                                                          # reference radius of J2
W = 2 * math.pi / (0.99726968 * 86400)
A1 = math.pi * 3.66 ** 2 / 4                                                            # booster cross-section, m2
R = []


def head(s):
    print(f"\n=== {s}  [{time.time() - START:.1f} s]")


def case(cid, what, got, ref, tol, unit="", rel=True, kind="checked", held=None):
    """held: the same quantity from the held-out run, which has to pass as well"""
    err = (got - ref) / abs(ref) if rel else got - ref
    ok = abs(err) <= tol and (held is None or abs(held / ref - 1) <= tol)
    R.append((cid, kind, ok))
    e, t = (f"{100 * err:+.2f}%", f"{100 * tol:g}%") if rel else (f"{err:+.4g} {unit}", f"{tol:g} {unit}")
    out = 'FIT ' if kind == 'fit' else ('PASS' if ok else 'MISS')
    print(f"{cid:8s}{out}  {what}: computed {got:.5g} {unit}, published {ref:.5g} {unit}, error {e}, tolerance {t}" + (' (outside)' if kind == 'fit' and not ok else '') + (f"; held out {held:.5g}, {100 * (held / ref - 1):+.2f}%" if held is not None else ''))


def info(s):
    print("        " + s)


# ------------------------------------------------------------------ webcast data: speed in 0.1 m/s, altitude in 10 m
TEL = {
    'CRS-11': '''
27,0 82,0 143,0 210,4 279,14 352,19 427,30 509,38 592,50 679,63 765,76 857,94 948,111 1043,131 1143,153 1245,177 1354,204 1462,231 1582,262 1693,294
1817,329 1942,365 2075,406 2209,447 2323,492 2411,538 2504,586 2602,637 2705,689 2811,742 2923,797 3038,856 3153,915 3277,976 3404,1040 3536,1106
3685,1174 3883,1243 4101,1318 4314,1394 4545,1476 4778,1562 5026,1650 5272,1741 5540,1839 5810,1939 6093,2043 6381,2151 6686,2265 6986,2379 7313,2502
7641,2625 7988,2756 8333,2888 8698,3025 9077,3174 9462,3320 9867,3473 10283,3630 10693,3789 11111,3951 11584,4128 12051,4305 12526,4486 13028,4674
13528,4863 14048,5058 14594,5261 15150,5469 15723,5682 16313,5903 16802,6123 16805,6348 16668,6567 16533,6792 16408,7005 16279,7217 16132,7427
15984,7629 15849,7832 15714,8020 15531,8222 15314,8413 14913,8591 14332,8778 13755,8955 13171,9130 12539,9297 11862,9461 11172,9615 10429,9771
9722,9924 8996,10052 8286,10188 7575,10329 6933,10441 6281,10571 5747,10682 5302,10788 5033,10895 4962,10997 5126,11093 5513,11178 5765,11236
5876,11296 5845,11408 5738,11461 5637,11492 5540,11602 5445,11607 5356,11706 5273,11700 5193,11808 5119,11800 5053,11859 4991,11900 4937,11900
4890,11899 4848,12008 4814,12000 4788,12000 4768,12000 4757,12000 4753,12000 4754,12000 4765,12000 4784,12000 4808,12000 4841,12000 4880,11915
4927,11900 4981,11900 5040,11893 5107,11795 5180,11800 5257,11728 5341,11700 5430,11636 5524,11604 5624,11508 5726,11491 5834,11395 5946,11325
6062,11272 6179,11202 6303,11099 6425,11003 6556,10917 6690,10831 6824,10737 6963,10637 7101,10537 7245,10427 7384,10320 7535,10204 7680,10084
7833,9975 7981,9837 8137,9705 8288,9574 8448,9436 8607,9292 8764,9150 8921,9002 9085,8848 9252,8688 9412,8530 9581,8363 9747,8195 9912,8025 10079,7850
10250,7667 10418,7486 10588,7298 10759,7107 10930,6912 11104,6713 11276,6511 11451,6303 11623,6096 11798,5878 11968,5663 12144,5439 12315,5214
12486,4986 12603,4747 12488,4519 12096,4297 11364,4079 10585,3869 9802,3679 9537,3503 9639,3324 9763,3139 9853,2957 9911,2768 9926,2585 9885,2398
9766,2213 9549,2030 9221,1853 8766,1684 8167,1522 7503,1377 6815,1244 6162,1125 5536,1017 4998,924 4543,840 4156,762 3847,690 3614,625 3412,562
3256,504 3146,445 2992,391 2743,337 2521,289 2287,243 2037,203 1795,166 1592,134 1393,104 1204,79 1006,57 808,38 609,25 436,15 267,0 135,0 44,0 5,0''',
    'CRS-12': '''
28,0 82,0 146,0 217,6 290,16 363,20 438,30 518,39 601,51 686,64 774,78 865,94 959,112 1058,132 1160,155 1264,179 1375,205 1488,234 1608,265 1728,298
1856,333 1988,372 2123,413 2262,456 2385,502 2472,549 2554,600 2636,650 2722,702 2811,756 2908,813 3008,870 3113,929 3222,989 3334,1052 3452,1117
3575,1183 3703,1252 3837,1322 3975,1393 4121,1468 4271,1543 4430,1622 4595,1703 4798,1784 5062,1871 5338,1960 5621,2052 5926,2151 6231,2252 6547,2357
6884,2470 7217,2582 7563,2700 7925,2824 8292,2951 8673,3085 9069,3223 9466,3366 9879,3515 10304,3669 10739,3828 11187,3993 11656,4166 12138,4345
12631,4528 13141,4718 13664,4914 14205,5115 14766,5321 15337,5533 15921,5750 16452,5976 16526,6202 16390,6424 16255,6644 16124,6866 15995,7075
15849,7286 15696,7491 15557,7692 15421,7892 15247,8087 15025,8275 14552,8466 14009,8648 13442,8826 12860,9001 12222,9170 11559,9335 10869,9490
10145,9645 9442,9791 8729,9952 8037,10068 7359,10194 6721,10326 6127,10432 5630,10566 5251,10667 5032,10771 5021,10865 5234,10937 5580,11019
5690,11092 5773,11204 5693,11255 5587,11292 5482,11405 5383,11414 5289,11500 5199,11526 5113,11600 5034,11594 4961,11705 4893,11700 4833,11692
4780,11805 4733,11800 4693,11800 4660,11800 4634,11800 4617,11800 4607,11800 4606,11800 4610,11800 4624,11800 4645,11800 4673,11800 4709,11800
4752,11800 4802,11756 4859,11700 4922,11700 4993,11653 5067,11600 5149,11602 5236,11491 5329,11497 5426,11392 5529,11358 5636,11307 5748,11202
5862,11190 5982,11099 6105,11001 6228,10901 6359,10820 6490,10737 6624,10651 6761,10554 6905,10449 7044,10346 7190,10232 7335,10126 7484,10009
7638,9887 7789,9765 7943,9638 8098,9507 8255,9371 8411,9235 8573,9089 8736,8943 8898,8793 9061,8640 9228,8479 9391,8320 9560,8154 9727,7984 9894,7812
10065,7634 10235,7454 10407,7269 10578,7079 10747,6890 10922,6690 11096,6491 11271,6287 11441,6082 11618,5867 11792,5654 11967,5433 12136,5211
12293,4984 12218,4757 11956,4531 11284,4314 10558,4112 9802,3921 9034,3748 8630,3587 8705,3424 8841,3261 8965,3094 9064,2921 9133,2752 9168,2578
9152,2405 9073,2233 8915,2063 8660,1895 8296,1732 7845,1582 7314,1441 6738,1311 6158,1192 5603,1084 5084,985 4644,899 4264,819 3960,746 3717,679
3513,614 3350,553 3227,495 3136,436 2980,380 2738,327 2504,278 2259,232 2001,191 1744,155 1529,123 1335,95 1137,69 931,49 734,34 536,21 360,8 214,0
100,0 22,0 1,0 0,0 0,0 0,0 0,0 0,0''',
    'SAOCOM 1A': '''
56,0 124,0 208,-1 294,10 385,20 474,29 569,38 669,51 775,65 882,82 991,100 1107,121 1223,145 1342,170 1467,198 1596,228 1721,260 1858,295 2004,334
2148,374 2299,417 2445,462 2606,513 2768,565 2916,619 3066,679 3205,741 3334,802 3478,870 3616,939 3756,1006 3919,1085 4075,1164 4239,1245 4409,1329
4584,1415 4770,1506 4958,1600 5151,1695 5361,1798 5578,1903 5802,2011 6031,2122 6268,2237 6518,2358 6770,2480 7043,2612 7319,2744 7601,2881 7897,3025
8193,3170 8515,3329 8838,3487 9166,3648 9517,3821 9866,3993 10231,4174 10607,4359 10996,4552 11400,4751 11822,4960 12230,5165 12663,5382 13108,5606
13570,5831 14056,6072 14538,6310 15050,6577 15583,6846 16111,7114 16373,7382 16244,7646 16055,7942 15894,8211 15735,8476 15584,8731 15436,8969
15290,9236 15132,9487 14880,9735 14585,9979 14046,10227 13475,10458 12903,10674 12329,10896 11687,11099 11002,11293 10264,11479 9560,11651 8825,11828
8072,11976 7386,12131 6688,12256 6031,12384 5457,12498 4929,12602 4564,12699 4393,12797 4331,12841 4250,12897 4120,12988 3994,12992 3870,13103
3754,13098 3647,13186 3545,13200 3449,13195 3363,13307 3285,13300 3212,13300 3151,13292 3103,13401 3063,13400 3034,13400 3017,13400 3011,13400
3019,13400 3036,13400 3065,13400 3105,13399 3157,13292 3217,13300 3287,13300 3366,13308 3452,13196 3548,13200 3649,13186 3759,13098 3878,13102
3997,12992 4121,12988 4254,12897 4387,12839 4524,12805 4670,12693 4818,12629 4961,12573 5113,12498 5262,12398 5418,12301 5583,12205 5736,12113
5895,12014 6060,11916 6222,11811 6389,11700 6555,11580 6729,11461 6892,11343 7064,11217 7231,11084 7407,10950 7573,10841 7756,10700 7928,10505
8107,10376 8281,10238 8469,10040 8631,9924 8808,9752 8992,9580 9164,9417 9349,9240 9526,9065 9707,8883 9889,8697 10073,8503 10255,8312 10435,8112
10617,7910 10808,7701 10984,7498 11170,7285 11351,7069 11534,6850 11716,6629 11906,6396 12092,6162 12278,5923 12459,5688 12540,5440 12461,5203
12028,4956 11476,4726 10907,4508 10309,4300 9733,4112 9092,3925 8439,3751 7777,3593 7079,3449 6374,3319 5874,3197 5922,3079 6073,2967 6223,2843
6363,2717 6478,2592 6580,2462 6657,2334 6705,2201 6715,2074 6680,1945 6596,1814 6452,1684 6254,1560 6002,1441 5696,1320 5361,1212 5004,1109 4684,1018
4375,930 4097,849 3848,772 3626,698 3449,632 3281,566 3137,503 2995,444 2785,389 2581,338 2374,290 2160,244 1952,203 1755,167 1567,134 1387,104
1204,78 1021,55 836,36 632,22 439,8 282,0''',
}

TEL = {k: np.array([[float(q) for q in p.split(',')] for p in s.split()]) * [0.1, 10.0] for k, s in TEL.items()}
TIM = {k: 2.0 * (1 + np.arange(len(a))) for k, a in TEL.items()}


def tv(m, t):
    return float(np.interp(t, TIM[m], TEL[m][:, 0]))


def th(m, t):
    return float(np.interp(t, TIM[m], TEL[m][:, 1]))


# Read from the 30 Hz data: MECO at half thrust, boostback end, apogee time and speed, entry burn on, off and speed at
# start, peak dynamic pressure and its time, peak drag deceleration, landing burn on with altitude and speed, touchdown.
# Dynamic pressure uses the US Standard Atmosphere 1976, so weather on the day is not in it.
OBS = {
    'SAOCOM 1A': dict(vmeco=1638., cut=199.3, tap=232.0, Vap=301.1, te0=360.7, Ve0=1252., te1=385.8, q=45.0, tq=420.2, a=27.4, tl=436.5, hl=4.88, Vl=310.6, td=470.0),
    'CRS-11': dict(vmeco=1684., cut=211.0, tap=248.4, Vap=475.3, te0=371.2, Ve0=1258., te1=383.1, q=67.8, tq=409.4, a=44.2, tl=429.6, hl=4.57, Vl=316.5, td=462.5),
    'CRS-12': dict(vmeco=1655.5, cut=212.5, tap=249.6, Vap=460.6, te0=369.6, Ve0=1227., te1=383.5, q=60.0, tq=413.8, a=38.6, tl=433.2, hl=4.59, Vl=316.9, td=465.8)}
# Drag deceleration over dynamic pressure, 1e-4 m2/kg, on six flights
MACH6 = (2.7, 2.5, 2.25, 2.0, 1.75, 1.5, 1.25, 1.1, 1.0)
DRAG6 = {'CRS-11': (6.49, 6.44, 6.34, 6.17, 6.06, 5.75, 5.16, 4.55, 4.09), 'CRS-12': (6.38, 6.47, 6.42, 6.20, 6.14, 5.81, 4.97, 4.39, 3.77),
         'NROL-76': (6.34, 6.56, 6.34, 6.20, 5.88, 5.79, 5.18, 4.46, 4.29), 'OTV-5': (6.21, 6.67, 6.73, 6.65, 6.23, 6.02, 5.14, 4.45, 3.92),
         'Zuma': (6.08, 6.28, 6.35, 6.40, 6.30, 6.13, 5.75, 5.00, 4.30), 'SAOCOM 1A': (None, None, 5.81, 6.21, 6.10, 5.64, 5.30, 4.78, 4.55)}
IGN6 = {'CRS-11': (4.57, 316.5), 'CRS-12': (4.59, 316.9), 'SAOCOM 1A': (4.88, 310.6), 'Zuma': (4.57, 301.8), 'NROL-76': (4.55, 316.9), 'OTV-5': (4.56, 314.2)}

# ------------------------------------------------------------------ published vehicle data
VEH = dict(Tv=914e3, Ae=(914e3 - 845e3) / 101325.0, Isp=311.0,      # per engine, vacuum; 845 kN at sea level
           mp1=410.9e3, md1=22.2e3, ms2=111.5e3)


def flow(p):
    """share of full propellant flow at which sea-level thrust is the share p of 845 kN; vacuum thrust follows the flow"""
    return (p * 845e3 + 101325.0 * VEH['Ae']) / VEH['Tv']


VEH['thr_min'] = flow(108.3 / 190.0)                                  # lowest throttle, 108,300 of 190,000 lbf at sea level
T2, I2, MD2, MP2, FAIR = 981e3, 348.0, 4000.0, 107.5e3, 1700.0


# ------------------------------------------------------------------ atmosphere: AER-M1 (US 1976) as a 50 m table
def us76(z):
    L = ((0, 288.15, -6.5e-3, 101325.0), (11000, 216.65, 0, 22632.06), (20000, 216.65, 1e-3, 5474.889), (32000, 228.65, 2.8e-3, 868.0187),
         (47000, 270.65, 0, 110.9063), (51000, 270.65, -2.8e-3, 66.93887), (71000, 214.65, -2e-3, 3.95642))
    H = min(6356766 * z / (6356766 + z), 84852.0)
    hb, Tb, a, pb = [q for q in L if H >= q[0]][-1]
    T = Tb + a * (H - hb)
    p = pb * math.exp(-0.0341632 * (H - hb) / Tb) if a == 0 else pb * (Tb / T) ** (0.0341632 / a)
    return p, p / (287.0529 * T), math.sqrt(1.4 * 287.0529 * T)


_T = [us76(50.0 * i) for i in range(1722)]
LP, LR, SA = [math.log(q[0]) for q in _T], [math.log(q[1]) for q in _T], [q[2] for q in _T]
HI = ((86e3, 6.958e-6, .37338), (90e3, 3.416e-6, .18359), (100e3, 5.604e-7, 3.2011e-2), (110e3, 9.708e-8, 7.1042e-3),
      (120e3, 2.222e-8, 2.5382e-3), (150e3, 2.076e-9, 4.5422e-4), (200e3, 2.541e-10, 8.4736e-5))


def atm(h):
    """pressure, density, sound speed"""
    if h < 86000.0:
        u = max(h, 0.0) / 50.0
        i = int(u)
        u -= i
        return math.exp(LP[i] + u * (LP[i + 1] - LP[i])), math.exp(LR[i] + u * (LR[i + 1] - LR[i])), SA[i]
    for a, b in zip(HI[:-1], HI[1:]):
        if h < b[0]:
            u = (h - a[0]) / (b[0] - a[0])
            return a[2] * (b[2] / a[2]) ** u, a[1] * (b[1] / a[1]) ** u, 274.0
    return 0.0, 0.0, 274.0


# ------------------------------------------------------------------ equations of motion, inertial frame
def alt(x, y, z):
    r = math.sqrt(x * x + y * y + z * z)
    s = z / r
    return r - RE * (1 - FL * s * s), r


def deriv(s, Fv, md, Ae, mode, d, cda):
    x, y, z, u, v, w, m = s
    h, r = alt(x, y, z)
    k = -GM / (r * r * r)
    zz = z * z / (r * r)
    j = 1.5 * J2 * (RJ / r) ** 2
    p, rho, c = atm(h)
    ru, rv = u + W * y, v - W * x
    V = math.sqrt(ru * ru + rv * rv + w * w) + 1e-9
    F = max(Fv - p * Ae, 0.0)
    q = 0.5 * rho * V * V
    g = -q * cda(V / c, F, q) / (m * V) if q > 0 else 0.0
    if mode == 1:
        d = (ru / V, rv / V, w / V)
    elif mode == -1:
        d = (-ru / V, -rv / V, -w / V)
    f = F / m
    return (u, v, w, k * x * (1 + j * (1 - 5 * zz)) + f * d[0] + g * ru, k * y * (1 + j * (1 - 5 * zz)) + f * d[1] + g * rv,
            k * z * (1 + j * (3 - 5 * zz)) + f * d[2] + g * w, -md)


def step(s, dt, *a):
    """classical fourth-order Runge-Kutta; a = vacuum thrust, mass flow, exit area, direction mode, direction, drag area"""
    h = 0.5 * dt
    k1 = deriv(s, *a)
    k2 = deriv(tuple([s[i] + h * k1[i] for i in range(7)]), *a)
    k3 = deriv(tuple([s[i] + h * k2[i] for i in range(7)]), *a)
    k4 = deriv(tuple([s[i] + dt * k3[i] for i in range(7)]), *a)
    c = dt / 6
    return tuple([s[i] + c * (k1[i] + 2 * (k2[i] + k3[i]) + k4[i]) for i in range(7)])


def rel(s):
    """altitude, speed relative to the ground, climb rate"""
    x, y, z, u, v, w, _ = s
    h, r = alt(x, y, z)
    ru, rv = u + W * y, v - W * x
    return h, math.sqrt(ru * ru + rv * rv + w * w), (ru * x + rv * y + w * z) / r


def site(lat, lon, t=0.0):
    la, lo = math.radians(lat), math.radians(lon) + W * t
    gc = math.atan((1 - FL) ** 2 * math.tan(la))
    r = RE * (1 - FL * math.sin(gc) ** 2)
    return r * math.cos(gc) * math.cos(lo), r * math.cos(gc) * math.sin(lo), r * math.sin(gc)


def enu(x, y, z):
    r, c = math.sqrt(x * x + y * y + z * z), math.hypot(x, y)
    up, e = (x / r, y / r, z / r), (-y / c, x / c, 0.0)
    return e, (up[1] * e[2] - up[2] * e[1], up[2] * e[0] - up[0] * e[2], up[0] * e[1] - up[1] * e[0]), up


def lin(X, Y, x):
    if x <= X[0]:
        return Y[0]
    for i in range(1, len(X)):
        if x < X[i]:
            return Y[i - 1] + (Y[i] - Y[i - 1]) * (x - X[i - 1]) / (X[i] - X[i - 1])
    return Y[-1]


def cd_asc(k):
    """nose first, drag coefficient on the booster cross-section; k = 1.5 with the wide fairing"""
    return lambda M, F, q: k * A1 * lin((0, .8, 1., 1.2, 1.5, 2., 3., 5.), (.28, .30, .45, .55, .48, .40, .30, .25), M)


MD = (0.0, 0.6, 0.95, 1.02, 1.15, 1.35, 1.65, 2.0, 2.3, 3.0, 4.0)
CDA = (8.0, 9.0, 12.8, 13.6, 16.2, 18.7, 20.5, 21.2, 21.7, 20.0, 19.5)      # shape in Mach number, m2, before the scale kd


def cd_desc(v):
    """engines first with fins out; the plume removes drag in proportion to thrust coefficient CT = F/(q A1)"""
    kd, ct0, (X, Y), full = v['kd'], v['ct0'], v.get('tab', (MD, CDA)), v.get('full')

    def f(M, F, q):
        a = kd * lin(X, Y, M)
        if F <= 0:
            return a
        c = F / (q * A1)
        k = max(0.0, 1 - c / ct0)
        if full and M > 1:                                              # AER-M11 in full: its table above Mach 1.5, blended from Mach 1
            lam = (0.48 - 0.3) / 0.5 if F > 1.2e6 else 0.0              # three engines or the center one
            hi = (1 - lam) * lin(CTX, KCEN, c) + lam * lin(CTX, KEDGE, c)
            u = min(1.0, (M - 1) / 0.5)
            k = (1 - u) * k + u * hi
        return a * k
    return f


CTX, KCEN, KEDGE = (0, .25, .5, 1, 1.5, 2, 3), (1, .5, .3, .15, .1, .1, .1), (1, 1, .9, .7, .35, .1, 0)


NODRAG = lambda M, F, q: 0.0


# ------------------------------------------------------------------ flight phases
def ascent(v, f, dt, log=None):
    r = site(*f['pad'])
    e, n, up = enu(*r)
    az, kick = math.radians(f['az']), math.radians(f['kick'])
    hz = [e[i] * math.sin(az) + n[i] * math.cos(az) for i in range(3)]
    kd = tuple(math.cos(kick) * up[i] + math.sin(kick) * hz[i] for i in range(3))
    s = (*r, -W * r[1], W * r[0], 0.0, v['mp1'] + v['md1'] + v['ms2'] + f['pay'])
    t, tk, cda = f['t0'], None, cd_asc(f['wide'])
    while t < f['meco'] - 1e-9:
        thr = [b for a, b in f['prog'] if t >= a - 1e-9][-1]
        h = min([dt, f['meco'] - t] + [a - t for a, b in f['prog'] if t + 1e-9 < a < t + dt])
        Fv = 9 * v['Tv'] * f['k'] * thr
        V = rel(s)
        if tk is None and V[1] >= 50.0:
            tk = t
        mode, d = (0, up) if tk is None else ((0, kd) if t < tk + 8.0 else (1, None))
        if log is not None:
            log.append((t, V[1], V[0], V[2], s[6], Fv))
        s = step(s, h, Fv, Fv / (v['Isp'] * G0), 9 * v['Ae'], mode, d, cda)
        t += h
    return t, s


def recover(v, f, t, s, dt, x, log=None, land=True, entry=True):
    """booster from separation to touchdown; x = boostback pitch, heading offset, cutoff time"""
    cda, T1, I, A, ev = cd_desc(v), v['Tv'] * f['k'], v['Isp'] * G0, v['Ae'], {}
    thb, daz, tc = x

    def L(F):
        if log is not None:
            h, V, hd = rel(s)
            log.append((t, V, h, hd, s[6], F, *s[:6]))
    while t < f['tb'] - 1e-9:
        h = min(dt, f['tb'] - t)
        L(0)
        s = step(s, h, 0, 0, 0, 0, (0, 0, 0), cda)
        t += h
    ev['m0'] = s[6]
    if tc is not None:                                                  # boostback: one engine, three, one
        e, n, up = enu(*s[:3])
        g = site(*f['lz'], t)
        dx = [g[i] - s[i] for i in range(3)]
        br = math.atan2(sum(dx[i] * e[i] for i in range(3)), sum(dx[i] * n[i] for i in range(3))) + daz
        hz = [e[i] * math.sin(br) + n[i] * math.cos(br) for i in range(3)]
        for k, ne in ((f['tb'] + f['one'][0], 1), (tc - f['one'][1], 3), (tc, 1)):
            while t < k - 1e-9:
                h = min(dt, k - t)
                L(ne * T1)
                a = 2 * thb * (t + .5 * h - f['tb']) / (tc - f['tb'])     # pitch grows linearly through the burn
                s = step(s, h, ne * T1, ne * T1 / I, ne * A, 0, tuple([math.cos(a) * hz[i] + math.sin(a) * up[i] for i in range(3)]), cda)
                t += h
    ev['m1'], ev['cut'] = s[6], t
    p = rel(s)
    while True:                                                         # coast, engines first
        L(0)
        s2 = step(s, dt, 0, 0, 0, -1, None, cda)
        c = rel(s2)
        if p[2] > 0 >= c[2]:
            ev['tap'], ev['hap'], ev['Vap'] = t + dt * p[2] / (p[2] - c[2]), p[0], p[1]
        if c[2] < 0 and c[0] <= f['he']:
            u = dt * (p[0] - f['he']) / (p[0] - c[0])
            s = step(s, u, 0, 0, 0, -1, None, cda)
            t += u
            break
        s, t, p = s2, t + dt, c
    ev['te0'], ev['Ve0'], ev['m2'] = t, rel(s)[1], s[6]
    if entry:                                                           # one engine, then three
        F = v['thr_e'] * T1
        t1, p = t + f['e1'], None
        while t < t1 - 1e-9:
            h = min(dt, t1 - t)
            L(F)
            s = step(s, h, F, F / I, A, -1, None, cda)
            t += h
        while True:
            L(3 * F)
            p, s2 = rel(s)[1], step(s, dt, 3 * F, 3 * F / I, 3 * A, -1, None, cda)
            c = rel(s2)[1]
            if c <= f['ve']:
                u = dt * (p - f['ve']) / (p - c)
                s = step(s, u, 3 * F, 3 * F / I, 3 * A, -1, None, cda)
                t += u
                break
            s, t = s2, t + dt
    ev['te1'], ev['m3'] = t, s[6]
    P = []                                                              # unpowered path to the ground
    while True:
        h, V, hd = rel(s)
        P.append((t, s, h, V, hd))
        if h <= 250:
            break
        s = step(s, dt, 0, 0, 0, -1, None, cda)
        t += dt
    hi = len(P) - 1
    if land:                                                            # ignition: the last moment at which the predicted burn still stops in time
        js = max(1, int(3.0 / dt))
        hf, vf = v['hf'], 0.0
        if hf:                                                          # gate speed from the planned landing mass, by two passes
            i0, m5 = hi, P[hi][1][6] - 6e3
            for _ in range(2):
                vf, i0 = gate(v, f, m5), hi - js
                while i0 > 0 and burn(v, f, P[i0][1], v['f_l'], vf=vf, hf=hf)[0] <= 0:
                    i0 -= js
                m5 = burn(v, f, P[max(i0, 0)][1], v['f_l'], vf=vf, hf=hf)[2] - 1.0e3      # about 1 t from the gate to the ground
        lo = hi - js
        stop = lambda i: burn(v, f, P[i][1], v['f_l'], vf=vf, hf=hf)[0]
        while lo > 0 and stop(lo) <= 0:
            hi, lo = lo, max(0, lo - js)
        while hi - lo > 1:
            mid = (lo + hi) // 2
            lo, hi = (mid, hi) if stop(mid) > 0 else (lo, mid)
        a, b = stop(lo), stop(hi)
        t, s = P[lo][:2]
        s = step(s, dt * a / (a - b), 0, 0, 0, -1, None, cda)
        t += dt * a / (a - b)
    qm = am = hm = 0.0
    for tt, ss, h, V, hd in P[:hi]:
        _, rho, c = atm(h)
        q = .5 * rho * V * V
        if q > qm:
            qm, ev['tq'], ev['Mq'], ev['hq'] = q, tt, V / c, h
        am = max(am, q * cda(V / c, 0, q) / ss[6])
        hm = max(hm, 1.7415e-4 * math.sqrt(rho / 0.5) * V ** 3)          # Sutton-Graves on a 0.5 m reference sphere
        if log is not None:
            log.append((tt, V, h, hd, ss[6], 0.0, *ss[:6]))
    ev['q'], ev['a'], ev['hot'] = qm / 1e3, am, hm / 1e4
    if not land:
        return ev, s
    h, V, hd = rel(s)
    ev['tl'], ev['hl'], ev['Vl'], ev['m4'], ev['ign'], ev['vf'] = t, h / 1e3, V, s[6], (t, s), vf
    t, s, ws = land_closed(v, f, t, s, dt, log, vf=vf)
    ev['td'], ev['Vtd'], ev['m5'], ev['w'] = t, rel(s)[1], s[6], (min(ws[len(ws) // 8:]), max(ws))
    g = site(*f['lz'], t)
    e, n, _ = enu(*g)
    ev['miss'] = [sum((s[i] - g[i]) * q[i] for i in range(3)) for q in (e, n)]
    return ev, s


RAMP = lambda tau: min(1.0, max(0.0, (tau - 0.3) / 0.9))                 # start transient, close to PRP-M7's gas generator


def gate(v, f, m):
    """GNC-M11: speed at the gate height hf, for a planned landing mass m"""
    a = max(1.0, 1.3 * ((v['thr_min'] * v['Tv'] * f['k'] - 101325.0 * v['Ae']) / m - 9.8))
    return math.sqrt(1 + 2 * v['hf'] * a)


def burn(v, f, s, w0, ne=1, dt=0.25, vf=0.0, hf=0.0):
    """fixed throttle against the velocity; returns height above hf where the speed has fallen to vf (0: where the fall stops), or the speed at the ground"""
    T1, A, cda, tau, old = v['Tv'] * f['k'] * ne, v['Ae'] * ne, cd_desc(v), 0.0, None
    while True:
        h, V, hd = rel(s)
        if vf and V <= vf:
            return (old[0] + (h - old[0]) * (old[1] - vf) / (old[1] - V) if old else h) - hf, 0.0, s[6]
        if hd > -1.0:
            return h - hf, 0.0, s[6]
        if h < 0 and dt < 0.05:
            return 0.0, V, s[6]
        if h < -3000:
            return h, V, s[6]
        old, w = (h, V), w0 * RAMP(tau)
        s = step(s, dt, w * T1, w * T1 / (v['Isp'] * G0), A, -1, None, cda)
        tau += dt


def land_closed(v, f, t, s, dt, log=None, vf=0.0):
    """GNC-M11's backup law: constant deceleration with drag subtracted, down to speed vf at the gate height, then its final phase to 1 m/s
    at the ground. With no gate (hf = 0) the constant deceleration goes on to the ground. The throttle stays within what the engine allows."""
    T1, A, cda, t0, ws, hf, last = v['Tv'] * f['k'], v['Ae'], cd_desc(v), t, [], v['hf'], False
    while True:
        h, V, hd = rel(s)
        if h <= 0.0 or hd > -0.3:
            return t, s, ws
        sg = max(-hd / V, .2)
        p, rho, c = atm(h)
        q = .5 * rho * V * V
        last = last or (hf > 0 and (h <= hf or V <= vf))
        if last:
            w = ((9.8 + (V * V - 1) / (2 * max(h, .3))) * s[6] + p * A) / T1
        elif t - t0 < 1.5:
            w = v['f_l']
        else:
            need = (V * V - vf * vf) * sg / (2 * (max(h - hf, 1.0) if hf else h)) + 9.8 * sg
            w = (need * s[6] + p * A - q * cda(V / c, max(v['f_l'] * T1 - p * A, 1.0), q)) / T1
        w = min(1.0, max(v['thr_min'], w)) * RAMP(t - t0)
        ws.append(w)
        if log is not None:
            log.append((t, V, h, hd, s[6], w * T1, *s[:6]))
        d = min(dt, max(0.5 * h / V, 0.0005))
        s = step(s, d, w * T1, w * T1 / (v['Isp'] * G0), A, -1, None, cda)
        t += d


def aim(v, f, t, s, dt=.25, x=None):
    """boostback pitch, heading and cutoff that reach the landing pad with the apogee that was flown"""
    x = np.array(x if x is not None else [0.0, 0.1, f['tb'] + 46.0])

    def F(x):
        ev, _ = recover(v, f, t, s, dt, x)
        return np.array([ev['miss'][0] / 1e3, ev['miss'][1] / 1e3, (ev['hap'] - f['hap']) / 1e3])
    for _ in range(8):
        y = F(x)
        if abs(y).max() < .02:
            break
        J = np.empty((3, 3))
        for i, h in enumerate((.01, .01, .2)):
            z = x.copy()
            z[i] += h
            J[:, i] = (F(z) - y) / h
        x = x - np.clip(np.linalg.solve(J, y), [-.3, -.3, -10], [.3, .3, 10])
    return x


# ------------------------------------------------------------------ the three flights. Times, altitudes and speeds here are COMMANDS.
FLT = {
    'SAOCOM 1A': dict(pad=(34.632, -120.611), lz=(34.633, -120.6155), az=192.4, pay=3050. + FAIR, wide=1.5, meco=141.2, edges=(50.5, 79., 110., 139.8),
                      tb=157.7, one=(4.5, 4.5), hap=134.1e3, he=56.0e3, ve=587., e1=3.6),
    'CRS-11': dict(pad=(28.6082, -80.6041), lz=(28.4857, -80.5449), az=43.0, pay=8.2e3, wide=1.0, meco=144.2, edges=(49.5, 73.5, 109., 142.5),
                   tb=162.0, one=(5.0, 5.0), hap=120.0e3, he=48.4e3, ve=953., e1=3.4),
    'CRS-12': dict(pad=(28.6082, -80.6041), lz=(28.4857, -80.5449), az=43.0, pay=8.4e3, wide=1.0, meco=146.5, edges=(49.2, 88.6, 144.5),
                   tb=164.5, one=(4.2, 4.0), hap=118.3e3, he=50.3e3, ve=863., e1=3.4)}
V0 = dict(VEH, kd=1.25, ct0=6.0, thr_e=0.75, f_l=0.85, hf=60.0)          # the first three are FIT on CRS-11; 0.85 and the 60 m gate are GNC-M11's


def fly_table(v, f, dt=.25):
    log = []
    ascent(v, f, dt, log)
    return np.array(log)


def read_thrust(m, f):
    """thrust scale and moment of release from the speed between T+5 and T+46 s"""
    ts = np.arange(6.0, 47.0, 2.0)

    def g(x):
        a = fly_table(V0, dict(f, k=x[0], t0=x[1], kick=1.7, meco=47.0, prog=[(0, 1.0)]))
        return np.interp(ts, a[:, 0], a[:, 1]) - [tv(m, t) for t in ts]
    r = least_squares(g, [.95, 1.0], diff_step=1e-3)
    return r.x


def read_kick(m, f):
    t = f['meco'] - 3.0
    return brentq(lambda k: rel(ascent(V0, dict(f, kick=k, meco=t), .25)[1])[0] - th(m, t), .05, 4., xtol=1e-3)


def read_levels(m, f, edges):
    prog = [(0, 1.0)]
    for a, b in zip(edges[:-1], edges[1:]):
        qa, qb = 2.0 * math.ceil(a / 2 + .5), 2.0 * math.floor(b / 2 - .5)          # whole samples clear of the steps

        def g(l):
            z = fly_table(V0, dict(f, prog=prog + [(a, l)], meco=b))
            return np.interp(qb, z[:, 0], z[:, 1]) - np.interp(qa, z[:, 0], z[:, 1]) - tv(m, qb) + tv(m, qa)
        prog = prog + [(a, round(brentq(g, .3, 1.3, xtol=1e-3), 3))]
    return prog


# ------------------------------------------------------------------ 1. ascent
head("1. Ascent: published masses, thrust read at liftoff")
for m, f in FLT.items():
    f['k'], f['t0'] = read_thrust(m, f)
    f['kick'] = 1.5
    for _ in range(4):                                                  # the two readings depend on each other, so repeat until they settle
        f['prog'] = read_levels(m, f, f['edges'][:2])
        f['kick'] = read_kick(m, dict(f, prog=f['prog'] + [(f['edges'][1], 1.0 if m != 'SAOCOM 1A' else .885)]))
    info(f"COMMAND {m}: release T+{f['t0']:.2f} s, pitch-over {f['kick']:.2f} deg, throttle {100 * f['prog'][1][1]:.0f}% from T+{f['edges'][0]:.0f} to {f['edges'][1]:.0f} s")
    info(f"{'result' if m == 'SAOCOM 1A' else 'FIT'}  {m}: liftoff thrust {f['k'] * 9 * .845:.3f} MN at sea level, {100 * (f['k'] - 1):+.1f}% against 7.605 MN")
case('MBR-V1', "SAOCOM 1A liftoff thrust, the maker's figure against webcast speed and published mass", 7.605, FLT['SAOCOM 1A']['k'] * 9 * .845, .05, 'MN')
for m in ('CRS-11', 'CRS-12'):
    f = FLT[m]
    g = dict(f, prog=f['prog'] + [(f['edges'][1], 1.0)])
    log = []
    t, s = ascent(V0, g, .05, log)
    a = np.array(log)
    case('MBR-V2', f'{m} speed at engine cutoff, full thrust after the throttle-down', rel(s)[1], OBS[m]['vmeco'], .01, 'm/s')
    case('MBR-V2', f'{m} altitude at T+100 s', np.interp(100, a[:, 0], a[:, 2]) / 1e3, th(m, 100) / 1e3, .02, 'km', kind='fit')
    q = [.5 * atm(h)[1] * V * V for V, h in a[:, 1:3]]
    qw = max(.5 * atm(th(m, t))[1] * tv(m, t) ** 2 for t in np.arange(44, 100, 2.0))
    case('MBR-V3', f'{m} maximum dynamic pressure in ascent', max(q) / 1e3, qw / 1e3, .10, 'kPa', kind='fit')
for m, f in FLT.items():
    for _ in range(4):
        f['prog'] = read_levels(m, f, f['edges'])
        f['kick'] = read_kick(m, f)
    info(f"COMMAND {m}: throttle after T+{f['edges'][1]:.0f} s read as " + ", ".join(f"{100 * b:.0f}% from T+{a:.0f}" for a, b in f['prog'][2:]) + "  (used below)")

# ------------------------------------------------------------------ 2. recovery
head("2. Recovery of the booster")
info("FIT on CRS-11: drag scale 1.25 (peak dynamic pressure), shielding limit CT 6 (landing-burn altitude), entry-burn throttle 75% (burn time)")
RES, HELD = {}, {}
for m in ('CRS-11', 'SAOCOM 1A', 'CRS-12'):
    f = FLT[m]
    t, s = ascent(V0, f, .05)
    b = (*s[:6], s[6] - V0['ms2'] - f['pay'])
    x = aim(V0, f, t, b)
    log = []
    ev, sf = recover(V0, f, t, b, .01, x, log)
    RES[m] = (t, b, x, ev, np.array(log))
    if m == 'CRS-11':                                                   # drag table above Mach 1 from CRS-11 alone: its measured area over mass times its mass
        own = ev['m3'] * 1e-4 / V0['kd']
        TAB = ((0.0, .6, .95) + MACH6[::-1] + (3.0, 4.0), CDA[:3] + tuple(own * q for q in DRAG6[m][::-1]) + CDA[-2:])
    HELD[m] = hv = recover(dict(V0, tab=TAB), f, t, b, .01, x)[0]
    o = OBS[m]
    c = 'MBR-V4' if m == 'SAOCOM 1A' else ('MBR-V5' if m == 'CRS-12' else None)
    info(f"cutoff speed with the throttle read all the way: computed {rel(b)[1]:.0f} m/s, webcast {o['vmeco']:.0f} m/s, {100 * (rel(b)[1] / o['vmeco'] - 1):+.1f}%; altitude {rel(b)[0] / 1e3:.1f} km, webcast {th(m, f['meco']) / 1e3:.1f} km (set 3 s earlier by the pitch-over angle)")
    info(f"--- {m}{'' if c else ' (calibration flight, not counted)'}: booster {b[6] / 1e3:.1f} t at cutoff, boostback pitch {math.degrees(x[0]):.0f} deg mean, throttle in landing {ev['w'][0]:.2f} to {ev['w'][1]:.2f}, touchdown {ev['Vtd']:.2f} m/s")
    info(f"    propellant: boostback {(ev['m0'] - ev['m1']) / 1e3:.1f} t, entry {(ev['m2'] - ev['m3']) / 1e3:.1f} t, landing {(ev['m4'] - ev['m5']) / 1e3:.1f} t; touchdown mass {ev['m5'] / 1e3:.1f} t; miss {math.hypot(*ev['miss']):.0f} m")
    rows = [('boostback end', ev['cut'], o['cut'], .02, 's'), ('time of apogee', ev['tap'], o['tap'], .02, 's'), ('speed at apogee', ev['Vap'], o['Vap'], .01, 'm/s'),
            ('entry burn start', ev['te0'], o['te0'], .02, 's'), ('speed at entry burn start', ev['Ve0'], o['Ve0'], .01, 'm/s'),
            ('entry burn duration', ev['te1'] - ev['te0'], o['te1'] - o['te0'], .10, 's'), ('peak dynamic pressure in descent', ev['q'], o['q'], .10, 'kPa'),
            ('peak drag deceleration', ev['a'], o['a'], .10, 'm/s2'), ('landing burn start', ev['tl'], o['tl'], .02, 's'),
            ('altitude at landing burn start', ev['hl'], o['hl'], .10, 'km'), ('speed at landing burn start', ev['Vl'], o['Vl'], .01, 'm/s'),
            ('landing burn duration', ev['td'] - ev['tl'], o['td'] - o['tl'], .10, 's'), ('touchdown', ev['td'], o['td'], .02, 's')]
    for w, got, ref, tol, un in rows:
        if c:                                                           # 10% on altitude is our own limit; the gate was chosen after the webcasts were read
            hold = {'peak dynamic pressure in descent': hv['q'], 'peak drag deceleration': hv['a'], 'landing burn start': hv['tl'], 'altitude at landing burn start': hv['hl'],
                    'speed at landing burn start': hv['Vl'], 'landing burn duration': hv['td'] - hv['tl'], 'touchdown': hv['td']}.get(w)
            case(c, f'{m} {w}', got, ref, tol, un, kind='fit' if w in ('altitude at landing burn start', 'landing burn duration') else 'checked', held=hold)
        else:
            info(f"    {w}: computed {got:.5g} {un}, webcast {ref:.5g} {un}, {100 * (got / ref - 1):+.1f}%")
    ts = np.arange(152, 418, 2.0)
    L = RES[m][4]
    dv = np.interp(ts, L[:, 0], L[:, 1]) - [tv(m, t) for t in ts]
    dh = np.interp(ts, L[:, 0], L[:, 2]) - [th(m, t) for t in ts]
    info(f"    T+152 to T+416 s: speed error {np.sqrt((dv ** 2).mean()):.0f} m/s rms, altitude error {np.sqrt((dh ** 2).mean()) / 1e3:.2f} km rms")

NOG = {}                                                                   # the same recoveries with no gate: constant deceleration to the ground
for m, f in FLT.items():
    NOG[m] = e = recover(dict(V0, hf=0.0), f, RES[m][0], RES[m][1], .01, RES[m][2], log := [])[0]
    e['log'], o = np.array(log), OBS[m]
    info(f"{m} with no gate: landing burn starts at {e['tl']:.1f} s ({100 * (e['tl'] / o['tl'] - 1):+.1f}%), {e['hl']:.2f} km ({100 * (e['hl'] / o['hl'] - 1):+.1f}%), {e['Vl']:.1f} m/s ({100 * (e['Vl'] / o['Vl'] - 1):+.1f}%), "
         f"lasts {e['td'] - e['tl']:.1f} s ({100 * ((e['td'] - e['tl']) / (o['td'] - o['tl']) - 1):+.1f}%), touchdown {e['td']:.1f} s ({100 * (e['td'] / o['td'] - 1):+.1f}%), uses {(e['m4'] - e['m5']) / 1e3:.2f} t against {(RES[m][3]['m4'] - RES[m][3]['m5']) / 1e3:.2f} t")
V50 = {'SAOCOM 1A': 463.4, 'CRS-11': 455.2, 'CRS-12': 458.4}                # webcast time at 50 m/s, from the 30 Hz data
for m in FLT:
    o = OBS[m]
    for w, L, e in (('60 m gate', RES[m][4], RES[m][3]), ('no gate', NOG[m]['log'], NOG[m])):
        z = L[L[:, 0] > e['tl'] + 2]
        t50 = float(np.interp(-50.0, -z[:, 1], z[:, 0]))
        info(f"{m}, {w}: from 50 m/s to touchdown computed {e['td'] - t50:.1f} s, webcast {o['td'] - V50[m]:.1f} s" + (f"; gate speed {e['vf']:.1f} m/s" if e['vf'] else ""))
PLAN = {'SAOCOM 1A': (140, 156, 357, 466), 'CRS-11': (142, 158, 370, 447)}   # press kits: engine cutoff, boostback, entry burn, landing
for m, p in PLAN.items():
    seen = (FLT[m]['meco'], FLT[m]['tb'], OBS[m]['te0'], OBS[m]['td'])
    info(f"{m} press-kit times against webcast readings: " + ", ".join(f"{a} / {b:.1f}" for a, b in zip(p, seen)) + " s")

# ------------------------------------------------------------------ 3. independence, mass, steps
head("3. Checks on the method")
ref = np.array(DRAG6['CRS-11'])
for m, a in DRAG6.items():                                                  # webcast against webcast: scatter of the input, not a case
    if m != 'CRS-11':
        r = np.array([q / p for q, p in zip(a, ref) if q])
        info(f"input scatter: {m} drag area over mass, mean ratio to CRS-11 from Mach 2.7 to 1: {r.mean():.3f}, worst point {100 * max(abs(r - 1)):.0f}%")
for name, dv in (('AER-M11 in full in place of the subsonic plume rule', dict(full=True)), ('no loss of drag behind the plume', dict(ct0=1e9))):
    for m in ('SAOCOM 1A', 'CRS-12'):
        e, e2 = RES[m][3], recover(dict(V0, **dv), FLT[m], RES[m][0], RES[m][1], .02, RES[m][2])[0]
        o = OBS[m]
        info(f"{name}, {m}: peak dynamic pressure {e2['q']:.1f} kPa ({100 * (e2['q'] / o['q'] - 1):+.1f}% against the webcast, {100 * (e2['q'] / e['q'] - 1):+.1f}% against the base run), drag deceleration {e2['a']:.1f} ({100 * (e2['a'] / o['a'] - 1):+.1f}%, {100 * (e2['a'] / e['a'] - 1):+.1f}%), "
             f"ignition {e2['hl']:.2f} km ({100 * (e2['hl'] / o['hl'] - 1):+.1f}%, {100 * (e2['hl'] / e['hl'] - 1):+.1f}%) at {e2['Vl']:.1f} m/s ({100 * (e2['Vl'] / o['Vl'] - 1):+.1f}%), burn {e2['td'] - e2['tl']:.1f} s, touchdown {e2['td']:.1f} s")
m = 'SAOCOM 1A'
f, (t, b, x, ev, L) = FLT[m], RES[m]


def energy(s):
    x, y, z, u, v, w, _ = s
    r = math.sqrt(x * x + y * y + z * z)
    return .5 * (u * u + v * v + w * w) - GM / r * (1 - J2 * (RJ / r) ** 2 * (1.5 * z * z / (r * r) - .5))


s = b
for _ in range(20000):
    s = step(s, .01, 0, 0, 0, 0, (0, 0, 0), NODRAG)
case('MBR-V6', 'orbital energy after 200 s without thrust or air, oblate Earth, relative to its start', energy(s) / energy(b), 1.0, 1e-6)
info(f"that is a relative change of {abs(energy(s) / energy(b) - 1):.0e}")
case('MBR-V7', 'SAOCOM 1A mass at touchdown against published empty mass, 2% of load allowed', ev['m5'] / 1e3, V0['md1'] / 1e3, .02 * V0['mp1'] / 1e3, 't', rel=False)
for name, dv in (('upper stage 4 t heavier', dict(ms2=115.5e3)), ('specific impulse 1% lower', dict(Isp=307.9)), ('specific impulse 1.9% lower, which gives the published 282 s at sea level', dict(Isp=282.0 * 914 / 845)), ('booster 1% more propellant', dict(mp1=415.0e3))):
    v2 = dict(V0, **dv)
    t2, s2 = ascent(v2, f, .1)
    b2 = (*s2[:6], s2[6] - v2['ms2'] - f['pay'])
    e2, _ = recover(v2, f, t2, b2, .1, aim(v2, f, t2, b2, x=x))
    info(f"sensitivity, {name}: touchdown mass changes by {(e2['m5'] - ev['m5']) / 1e3:+.1f} t")
info(f"specific impulse at sea level that follows from the published thrusts and 311 s in vacuum: {311 * 845 / 914:.1f} s")
b2 = (*b[:3], *[b[3 + i] + .01 * (b[3 + i] - q) for i, q in enumerate((-W * b[1], W * b[0], 0.0))], b[6])
e2, _ = recover(V0, f, t, b2, .1, aim(V0, f, t, b2, x=x))
info(f"sensitivity, cutoff speed 1% higher: speed at apogee {100 * (e2['Vap'] / ev['Vap'] - 1):+.1f}%, boostback propellant {(e2['m0'] - e2['m1'] - ev['m0'] + ev['m1']) / 1e3:+.1f} t")
g = dict(FLT['CRS-12'], pay=FLT['CRS-12']['pay'] + 1000.0)                    # the readings from the webcast are repeated with the heavier spacecraft
g['k'], g['t0'] = read_thrust('CRS-12', g)
for _ in range(2):
    g['prog'] = read_levels('CRS-12', g, g['edges'])
    g['kick'] = read_kick('CRS-12', g)
t2, s2 = ascent(V0, g, .1)
b2 = (*s2[:6], s2[6] - V0['ms2'] - g['pay'])
e2, e = recover(V0, g, t2, b2, .02, aim(V0, g, t2, b2, x=RES['CRS-12'][2]))[0], RES['CRS-12'][3]
info(f"sensitivity, CRS-12 with 1 t more spacecraft mass: speed at apogee {100 * (e2['Vap'] / e['Vap'] - 1):+.1f}%, speed at landing-burn start {100 * (e2['Vl'] / e['Vl'] - 1):+.1f}%, touchdown mass {(e2['m5'] - e['m5']) / 1e3:+.1f} t")
for dt in (.05, .005):
    e2, _ = recover(V0, f, t, b, dt, x)
    info(f"step {1e3 * dt:g} ms against 10 ms: touchdown time {e2['td'] - ev['td']:+.4f} s, peak dynamic pressure {100 * (e2['q'] / ev['q'] - 1):+.3f}%, ignition altitude {1e3 * (e2['hl'] - ev['hl']):+.2f} m")
e2, _ = recover(V0, f, t, b, .05, x, land=False, entry=False)
info(f"SAOCOM 1A without its entry burn: peak dynamic pressure {e2['q']:.0f} kPa against {ev['q']:.0f}, drag deceleration {e2['a'] / G0:.1f} g against {ev['a'] / G0:.1f} g, "
     f"Sutton-Graves heating on a 0.5 m sphere {e2['hot']:.1f} W/cm2 against {ev['hot']:.1f}")

# ------------------------------------------------------------------ 4. ignition timing
head("4. Ignition timing and touchdown speed (SAOCOM 1A landing burn)")
e0 = NOG[m]                                                               # fixed throttle: ignition where a burn at 85% just stops at the ground
tl, sl = e0['ign']
cda = cd_desc(V0)


def shift(d, s0=None, v=V0):
    """state d seconds after a planned ignition, still falling unpowered (d may be negative)"""
    s, n, c = s0 or sl, max(1, int(abs(d) / .1 + .999)), cd_desc(v)
    for _ in range(n):
        s = step(s, d / n, 0, 0, 0, -1, None, c)
    return s


w = brentq(lambda w: (lambda r: r[0] if r[1] == 0 else -r[1])(burn(V0, f, sl, w, dt=.005)), .7, 1.0, xtol=1e-9)
info(f"ignition at {rel(sl)[1]:.0f} m/s and {rel(sl)[0] / 1e3:.2f} km; fixed throttle that just stops: {100 * w:.1f}% of full flow")
T1 = V0['Tv'] * f['k']
g_net = (T1 * w - 101325 * V0['Ae']) / e0['m5'] - 9.8
wt = [(T1 * q - 101325 * V0['Ae']) / (e0['m5'] * 9.8) for q in (V0['thr_min'], 1.0)]
info(f"thrust over weight at touchdown mass: {wt[0]:.2f} at lowest throttle ({100 * V0['thr_min']:.0f}% of full flow), {wt[1]:.2f} at full")
print("        fixed throttle, ignition late by  touchdown speed  |  ignition early by  stops at, then falls  impact speed")
for d in (.01, .05, .1, .2, .5, 1.0):
    late, early = burn(V0, f, shift(d), w, dt=.005), burn(V0, f, shift(-d), w, dt=.005)
    print(f"        {d:6.2f} s                     {late[1]:7.1f} m/s     |  {d:6.2f} s            {early[0]:7.1f} m            {math.sqrt(2 * 9.8 * max(early[0], 0)):6.1f} m/s")
va, vb = burn(V0, f, shift(.1), w, dt=.005)[1], burn(V0, f, shift(.4), w, dt=.005)[1]
hs = burn(V0, f, shift(-.1), w, dt=.005)[0]
case('MBR-V8', 'speed for 0.4 s late over speed for 0.1 s late, square-root law', vb / va, 2.0, .10, kind='fit')
case('MBR-V8', 'touchdown speed 0.1 s late against sqrt(2 a h), h = stop height 0.1 s early', va, math.sqrt(2 * g_net * hs), .05, 'm/s', kind='fit')
info(f"ignition error that gives 6 m/s: {1e3 * brentq(lambda d: burn(V0, f, shift(d), w, dt=.005)[1] - 6.0, .002, .05, xtol=1e-4):.1f} ms")
for name, vv, dm in (('thrust 1% low', dict(V0, Tv=V0['Tv'] * .99), 0), ('booster 500 kg heavy', V0, 500.), ('drag 5% low', dict(V0, kd=V0['kd'] * .95), 0)):
    r = burn(vv, f, (*sl[:6], sl[6] + dm), w, dt=.005)
    eq = brentq(lambda d: burn(V0, f, shift(d), w, dt=.005)[1] - r[1], .001, 2.0, xtol=1e-3)
    info(f"{name}: touchdown {r[1]:.0f} m/s at fixed throttle, the same as igniting {eq:.2f} s late")
vv = dict(V0, Tv=V0['Tv'] * 3, Ae=V0['Ae'] * 3)
lo, hi = 0.0, 14.0
for _ in range(18):
    mid = .5 * (lo + hi)
    lo, hi = (mid, hi) if burn(vv, f, shift(mid), .85, dt=.05)[0] > 0 else (lo, mid)
s3 = shift(lo)
r3, a3 = burn(vv, f, s3, .85, dt=.01), burn(vv, f, step(s3, .1, 0, 0, 0, -1, None, cda), .85, dt=.002)[1]
r1 = burn(V0, f, sl, w, dt=.01)
info(f"three-engine landing burn at 85%: starts at {rel(s3)[0] / 1e3:.2f} km, uses {(s3[6] - r3[2]) / 1e3:.1f} t against {(sl[6] - r1[2]) / 1e3:.1f} t; 0.1 s late means {a3:.0f} m/s against {va:.0f} m/s")
naive = next(q for q in L if q[0] > ev['te1'] and q[1] ** 2 / (2 * q[2]) + 9.8 >= .85 * (T1 - atm(q[2])[0] * V0['Ae']) / q[4])
info(f"an ignition test without drag, V^2/2h against 85% of full thrust, fires at {naive[2] / 1e3:.1f} km and {naive[1]:.0f} m/s, {naive[0] - ev['te1']:.0f} s after the entry burn")

info("throttle guidance, GNC-M11's backup law with its 60 m gate: ignition window in which touchdown stays under 2 m/s")
GRID = np.round(np.concatenate([np.arange(-16, 0, .5), np.arange(0, 3.5, .1)]), 2)


def guided(v, e, d):
    """height and speed at the end, propellant used, for ignition d seconds from the plan in e"""
    a = shift(d, e['ign'][1], v)
    s = land_closed(v, f, e['ign'][0] + d, a, .02, vf=e['vf'])[1]
    return (*rel(s)[:2], a[6] - s[6])


def window(v, e):
    ok = [d for d in GRID if (lambda r: r[0] < .5 and r[1] < 2.0)(guided(v, e, d))]
    return f"from {-min(ok):.1f} s early to {max(ok):.1f} s late", max(ok)


txt, late = window(V0, ev)
info(f"lowest throttle 57% of sea-level thrust: {txt}; nominal touchdown {ev['Vtd']:.2f} m/s")
for d in (.1, .3, .6, 1.1):
    info(f"    {late + d:.1f} s late: touchdown at {guided(V0, ev, late + d)[1]:.0f} m/s")
info("    propellant: " + ", ".join(f"{-d:.0f} s early {guided(V0, ev, d)[2] / 1e3:.1f} t" for d in (0., -4., -8.)))
v2 = dict(V0, hf=0.0)
info(f"with no gate: {window(v2, e0)[0]}")
v2 = dict(V0, thr_min=flow(.70))
info(f"lowest throttle 70% of sea-level thrust: {window(v2, recover(v2, f, t, b, .02, x)[0])[0]}")
light = (V0['md1'] + 1500.) / ev['m5']                                      # the same flight with a booster near its published empty mass,
b2, v2 = (*b[:6], b[6] * light), dict(V0, kd=V0['kd'] * light)               # and drag area cut in the same ratio, because area over mass is what was measured
e2 = recover(v2, f, t, b2, .02, aim(v2, f, t, b2, x=[x[0], x[1], f['tb'] + (x[2] - f['tb']) * light]))[0]
info(f"same flight with {e2['m5'] / 1e3:.1f} t at touchdown: burn from {e2['hl']:.2f} km and {e2['Vl']:.0f} m/s, thrust over weight {(V0['thr_min'] * T1 - 101325 * V0['Ae']) / e2['m5'] / 9.8:.2f} at lowest throttle; window {window(v2, e2)[0]}")

# ------------------------------------------------------------------ 5. payload
head("5. Heating and the payload penalty of recovery")
# SES-10, a ship landing after a launch to transfer orbit. Webcast state at engine cutoff: T+161 s, 2287 m/s, 63.8 km, climbing at 924 m/s, 90 km downrange.
HOT = 20.0                                                               # W/cm2, peak on a 0.5 m radius for SES-10, reconstructed by DLR and used there as a limit
p0 = site(28.5, -79.68, 161.0)
k = 1 + 63.8e3 / math.sqrt(sum(q * q for q in p0))
p0 = tuple(q * k for q in p0)
e, n, up = enu(*p0)
vh = math.sqrt(2287. ** 2 - 924. ** 2)
s10 = (*p0, vh * e[0] + 924. * up[0] - W * p0[1], vh * e[1] + 924. * up[1] + W * p0[0], vh * e[2] + 924. * up[2])
f10 = dict(k=.94, tb=161., he=60e3, e1=3.4, lz=(28.4, -74.0))
go = lambda ve, m, thr=1.0: recover(dict(V0, thr_e=thr), dict(f10, ve=ve), 161., (*s10, m), .1, (0, 0, None), land=False)[0]
ve = brentq(lambda q: go(q, 60e3)['hot'] - HOT, 1200., 2000., xtol=1.0)
e10 = go(ve, 60e3)
info(f"SES-10: the entry burn starts at T+{e10['te0']:.0f} s and {e10['Ve0']:.0f} m/s. For {HOT:.0f} W/cm2 it has to end at {ve:.0f} m/s, after {e10['te1'] - e10['te0']:.0f} s on three engines; "
     f"peak dynamic pressure is then {e10['q']:.0f} kPa and drag deceleration {e10['a'] / G0:.1f} g")
for m0 in (55e3, 65e3):
    info(f"    with a booster of {m0 / 1e3:.0f} t instead of 60 t at cutoff: ends at {brentq(lambda q: go(q, m0)['hot'] - HOT, 1200., 2000., xtol=1.0):.0f} m/s")
info(f"return to launch site for comparison: peak heating {RES['CRS-11'][3]['hot']:.1f} W/cm2 on CRS-11, {RES['CRS-12'][3]['hot']:.1f} on CRS-12, {RES['SAOCOM 1A'][3]['hot']:.1f} on SAOCOM 1A")
info("payload to a 200 km circular orbit due east from the Cape:")


def upper(s, a, b, tb, dt=2.0):
    md, tau, fair = T2 / (I2 * G0), 0.0, True
    while tau < tb - 1e-9:
        h = min(dt, tb - tau)
        x, y, z, u, v, w, m = s
        r = math.sqrt(x * x + y * y + z * z)
        up = (x / r, y / r, z / r)
        vr = u * up[0] + v * up[1] + w * up[2]
        hz = (u - vr * up[0], v - vr * up[1], w - vr * up[2])
        n = math.sqrt(sum(q * q for q in hz))
        c, sn = (lambda q: (math.cos(q), math.sin(q)))(math.atan(a - b * (tau + .5 * h)))
        s = step(s, h, T2, md, 0.0, 0, tuple(c * hz[i] / n + sn * up[i] for i in range(3)), NODRAG)
        tau += h
        if fair and tau >= 60:
            s, fair = (*s[:6], s[6] - FAIR), False
    return s


def capacity(reserve, kick, x, p, rt=6578.1e3):
    """payload that empties the upper stage to 600 kg when the booster stops with `reserve` kg"""
    f = dict(pad=(28.6082, -80.6041), az=90.0, wide=1.5, k=1.0, t0=1.2, kick=kick, prog=[(0, 1.0), (49.5, .835), (73.5, 1.0)])
    f['meco'] = 1.2 + 24 * .165 + (VEH['mp1'] - reserve) * VEH['Isp'] * G0 / (9 * VEH['Tv'])
    Vt = math.sqrt(GM / rt)

    def left(p, x):
        t, s = ascent(VEH, dict(f, pay=p + FAIR), .5)
        st, s = s, (*s[:6], VEH['ms2'] + p + FAIR)
        for _ in range(11):
            s = step(s, 1.0, 0, 0, 0, 0, (0, 0, 0), NODRAG)

        def F(x):
            q = upper(s, x[0], 1e-3 * x[1], x[2])
            r = math.sqrt(q[0] ** 2 + q[1] ** 2 + q[2] ** 2)
            return np.array([(r - rt) / 1e4, sum(q[i] * q[i + 3] for i in range(3)) / r / 50, (math.sqrt(q[3] ** 2 + q[4] ** 2 + q[5] ** 2) - Vt) / 50])
        for _ in range(25):
            y = F(x)
            if abs(y).max() < 1e-3:
                return MP2 - x[2] * T2 / (I2 * G0) - 600., x, st, t
            J = np.empty((3, 3))
            for i, h in enumerate((.005, .01, .5)):
                z = x.copy()
                z[i] += h
                J[:, i] = (F(z) - y) / h
            x = x - np.clip(np.linalg.solve(J, y), [-.25, -1., -40], [.25, 1., 40])
        raise RuntimeError('no orbit')
    for _ in range(12):
        y, x, st, t = left(p, x)
        if abs(y) < 20:
            break
        p -= float(np.clip(200 * y / (left(p + 200, x)[0] - y), -3000, 3000))
    return p, x, st, t


def best(reserve, p):
    out, x = [], np.array([.35, .6, 372.])
    for kick in (2.1, 2.45, 2.8):
        p, x, st, t = capacity(reserve, kick, x, p)
        out.append((kick, p))
    c = np.polyfit(*zip(*out), 2)
    kick = -c[1] / (2 * c[0])
    return capacity(reserve, kick, x, p) + (kick,)


used = np.mean([RES[m][3]['m0'] - RES[m][3]['m5'] for m in RES])
carry = np.mean([RES[m][3]['m5'] for m in RES]) - VEH['md1']
rtls = used + carry
info(f"return to launch site: {used / 1e3:.1f} t burned after separation on average, plus the {carry / 1e3:.1f} t that the model leaves over")
pe, xe, ste, te, ke = best(2000., 22e3)
fd = dict(FLT['SAOCOM 1A'], tb=0.0, k=1.0, e1=3.4)
res = 38e3
for _ in range(3):                                                      # ship landing: entry burn sized to the SES-10 heat flux
    pa, xa, sta, ta, ka = best(res, 17e3)
    b = (*sta[:6], res + VEH['md1'])

    def qpk(ve, he=60e3):
        return recover(dict(V0, thr_e=1.0), dict(fd, tb=ta, he=he, ve=ve), ta, b, .1, (0, 0, None), land=False)[0]
    ve = brentq(lambda q: qpk(q)['hot'] - HOT, 1000., 1950., xtol=2.0)
    e = recover(dict(V0, thr_e=1.0), dict(fd, tb=ta, he=60e3, ve=ve, lz=(28.4, -74.0)), ta, b, .1, (0, 0, None))[0]
    res = (e['m0'] - e['m5']) + carry
info(f"ship landing: cutoff at {rel(sta)[1]:.0f} m/s, entry burn from {e['Ve0']:.0f} to {ve:.0f} m/s takes {e['te1'] - e['te0']:.0f} s and {(e['m2'] - e['m3']) / 1e3:.1f} t, landing {(e['m4'] - e['m5']) / 1e3:.1f} t, reserve {res / 1e3:.1f} t")
pr, xr, stR, tr, kr = best(rtls, 14.5e3)
for n, p, st, t in (('expendable', pe, ste, te), ('ship', pa, sta, ta), ('launch site', pr, stR, tr)):
    h, V, hd = rel(st)
    info(f"{n}: payload {p / 1e3:.1f} t, cutoff T+{t:.0f} s at {V:.0f} m/s and {h / 1e3:.0f} km, penalty {100 * (1 - p / pe):.0f}%")
pb = best(res - carry, pa)[0]
info(f"sensitivity, ship landing without the {carry / 1e3:.1f} t left over: payload {pb / 1e3:.1f} t, penalty {100 * (1 - pb / pe):.0f}%")
case('MBR-V9', 'expendable payload to low orbit', pe / 1e3, 22.8, .05, 't')
case('MBR-V9', 'payload with the booster landed on a ship', pa / 1e3, 18.5, .05, 't', kind='fit')
case('MBR-V9', 'share of payload lost to ship landing', 100 * (1 - pa / pe), 100 * (1 - 18.5 / 22.8), 5.0, 'points', rel=False, kind='fit')

# ------------------------------------------------------------------ 6. live vehicles and cost
head("6. Vehicles under power together, and the cost of a delegated flight")
SES, SECO = 11.0, 611.0                                                  # upper stage lights 11 s after cutoff (press kit); its cutoff from the webcast (607 s planned)
o, f, e = OBS[m], FLT[m], RES[m][3]
on = [(f['tb'], e['cut']), (e['te0'], e['te1']), (e['tl'], e['td'])]
both = sum(min(b, SECO) - max(a, f['meco'] + SES) for a, b in on)
info(f"{m}: upper stage burns T+{f['meco'] + SES:.0f} to {SECO:.0f} s; booster burns " + ", ".join(f"{a:.0f}-{b:.0f}" for a, b in on) + f" s; both under power for {both:.0f} s, both in flight for {e['td'] - f['meco']:.0f} s")
quiet = [q[0] for q in RES[m][4] if e['cut'] < q[0] < e['te0'] and .5 * atm(q[2])[1] * q[1] ** 2 < .01]
info(f"booster dynamic pressure is below 0.01 Pa, the Coast limit, from T+{min(quiet):.0f} to {max(quiet):.0f} s")
Tb, Tu, burn_s = e['td'], SECO - f['meco'], e['td'] - e['tl']
info(f"steps at 10 ms: booster with the whole stack before separation {Tb / .01:,.0f}, upper stage after it {Tu / .01:,.0f}, plus {5 / .001:,.0f} at 1 ms for 5 s of leg contact")
eng = {'booster': 9 * f['meco'] + 3 * (e['cut'] - f['tb'] + e['te1'] - e['te0']) + burn_s, 'upper': Tu - SES}
per = dict(translation=.5e6, rotation_control=.15e6, navigation=.03e6, tanks=2 * 200 * 50, heat_and_power=.125e6, aerodynamics=.34e6, structure=5300 * 100)
rate = sum(per.values())
leg = 5 * 10 * (per['translation'] + per['rotation_control'] + per['structure'])
W1 = rate * Tb + 40000 * eng['booster'] + 2 * 4e6 * burn_s + 50e6 + leg      # convex guidance: two solves a second, 50 million at ignition
W2 = rate * Tu + 40000 * eng['upper']
info("operations a second per vehicle, from documents 01 to 06: " + ", ".join(f"{k} {v / 1e6:.2f}M" for k, v in per.items()) + f"; total {rate / 1e6:.2f}M, plus 40,000 per running engine")
info(f"booster {W1 / 1e9:.2f} billion, upper stage {W2 / 1e9:.2f} billion, whole flight {(W1 + W2) / 1e9:.2f} billion operations")
info(f"at 1 billion useful operations a second on one core: {(W1 + W2) / 1e9:.1f} s per flight job; 300 jobs for a certified table {300 * (W1 + W2) / 1e9 / 60:.0f} core-minutes")
info(f"at document 15's allowance of 10 million a second per vehicle: {1e7 * (Tb + Tu) / 1e9:.1f} billion, {1e7 * (Tb + Tu) / 1e9:.1f} s per job, {300 * 1e7 * (Tb + Tu) / 1e9 / 60:.0f} core-minutes for 300")

good, bad = (sum(k == 'checked' and ok == q for _, k, ok in R) for q in (True, False))
print(f"\n{good} of {good + bad} checked cases pass, {bad} miss. {len(R) - good - bad} further comparisons are fits and are not counted. Run time {time.time() - START:.0f} s.")
