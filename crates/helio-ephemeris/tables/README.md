# planets.bin

Where the Sun, the planets and the Moon are from 1 January 1951 to 1 January 2150, and how they turn. The model is [ORB-M1](../../../docs/simulation/01-orbital-mechanics.md#orb-m1-ephemeris-and-body-rotation). `make_planets.py` makes it from NASA's ephemeris DE440 and its constants file pck00011. The HELIOPAUSE project fitted these segments to DE440. They are not NASA's file, and NASA and JPL have not checked them.

## How to make it again

```
cargo xtask fetch oracles/ground       # NASA's files, 120 MB, checked against their fingerprints
python make_planets.py ../../../oracles/ground/data new.bin planets.bin
```

It needs `numpy` 2.5.5 and `spiceypy` 8.4.0, and takes ten seconds. It downloads nothing. Two machines may fit a coefficient to a last digit that differs. The file is the same if **every coefficient is within one step of 2⁻¹³ m** and everything before the coefficients is equal. With the third argument the script prints the largest difference.

A new version of the file adds 6 MB to the history of the repository forever, so it is made only when a body, the span or a segment changes.

## How exact it is

Measured by the script on what is written, against DE440 at 13 places of every segment, both ends included.

| Table | Segment, days | Segments | Largest error | | Largest jump at a joint | |
|---|---|---|---|---|---|---|
| Sun | 25 | 2,908 | 0.0007 m | 6.6 × 10⁻⁸ m/s | 0.0009 m | 7.4 × 10⁻⁸ m/s |
| Mercury | 6.3 | 11,538 | 0.0018 m | 4.2 × 10⁻⁷ m/s | 0.0010 m | 4.4 × 10⁻⁷ m/s |
| Venus | 18.7 | 3,887 | 0.0055 m | 3.7 × 10⁻⁷ m/s | 0.0017 m | 5.2 × 10⁻⁷ m/s |
| Earth–Moon barycenter | 15.2 | 4,782 | 0.0011 m | 1.3 × 10⁻⁷ m/s | 0.0008 m | 1.5 × 10⁻⁷ m/s |
| Mars system | 34.4 | 2,113 | 0.0036 m | 1.5 × 10⁻⁷ m/s | 0.0011 m | 1.8 × 10⁻⁷ m/s |
| Jupiter system | 112.5 | 647 | 0.0100 m | 1.8 × 10⁻⁷ m/s | 0.0092 m | 6.5 × 10⁻⁸ m/s |
| Saturn system | 112.5 | 647 | 0.0016 m | 3.0 × 10⁻⁸ m/s | 0.0020 m | 1.8 × 10⁻⁸ m/s |
| Uranus system | 187.5 | 388 | 0.0036 m | 2.9 × 10⁻⁸ m/s | 0.0044 m | 3.2 × 10⁻⁸ m/s |
| Neptune system | 250 | 291 | 0.0059 m | 1.8 × 10⁻⁸ m/s | 0.0050 m | 2.9 × 10⁻⁸ m/s |
| Pluto system | 250 | 291 | 0.0080 m | 2.8 × 10⁻⁸ m/s | 0.0074 m | 3.9 × 10⁻⁸ m/s |
| Moon, from the Earth–Moon barycenter | 4.55 | 15,975 | 0.0006 m | 2.9 × 10⁻⁷ m/s | 0.0008 m | 3.9 × 10⁻⁷ m/s |

ORB-M1 allows 0.5 m, and 0.01 m and 10⁻⁵ m/s at the joints.

## The format

All numbers have their lowest byte first. The tables come in the order above. The bodies whose rotation is given are the Sun, Mercury, Venus, Earth, Mars, Jupiter, Saturn, Uranus, Neptune, Pluto and the Moon.

| Part | Contents |
|---|---|
| Start | The letters `HELIOEPH`, the version of the format (`u32`, now 1), the first and the last time (`i64`, ticks of 100 ns of TDB from J2000) |
| For each table | The length of a segment in ticks (`i64`), the number of segments (`u32`), and for each of the 14 coefficients how many bytes it takes (`u8`) |
| For each rotation | The number of periodic terms (`u32`). Right ascension and declination of the pole and angle of the prime meridian, each as three `f64` in degrees by the power of the time, in centuries for the pole and in days for the meridian. Then for each term three `f64` for its angle, in degrees by the power of centuries, and three for the amounts it adds to the three angles above, in degrees |
| For each table, segment and axis | The 14 coefficients as signed whole numbers of 2⁻¹³ m |

A whole number becomes a double by one conversion that rounds to the nearest, because those of Saturn and the planets beyond pass 2⁵³, and then one multiplication by 2⁻¹³, which is exact. A reader refuses a file with another version, span, segment or length.
