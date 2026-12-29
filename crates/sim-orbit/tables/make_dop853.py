"""Prints src/dop853.rs: the coefficients of DOP853 as SciPy ships them, so that nobody types one.

Run: python make_dop853.py > ../src/dop853.rs   (made with scipy 1.18.1)
SciPy took them from Hairer and Wanner's own program, whose license is at the head of the printed file.
"""
import os

import scipy.integrate
import scipy.integrate._ivp.dop853_coefficients as dop

folder = os.path.dirname(scipy.integrate.__file__)
license = open(os.path.join(folder, "LICENSE_DOP")).read().split("DOP library")[0].strip()


def row(numbers):
    return "&[" + ", ".join(f"({k}, {float(x)!r})" for k, x in enumerate(numbers) if x) + "]"


print("//! The coefficients of DOP853 (ORB-M4), printed by tables/make_dop853.py. Don't edit them.")
print("//!\n//! They come from the program DOP853 of E. Hairer and G. Wanner, by way of SciPy, whose license is below.\n")
for line in license.splitlines():
    print(("// " + line.strip()).rstrip())
print("\n/// The numbers that aren't zero, each with the stage it belongs to.\npub type Row = &'static [(usize, f64)];\n")
print("/// For each stage how far along the step it lies, and how much of each earlier rate leads to it.")
print("/// The first 12 make the step, the 13th is the rate at its end, and the last 3 serve the polynomial.")
print("pub const STAGES: [(f64, Row); 16] = [")
for c, a in zip(dop.C, dop.A):
    print(f"    ({float(c)!r}, {row(a)}),")
print("];")
for name, numbers, what in (("B", dop.B, "The step itself, of order 8."), ("E3", dop.E3, "Its difference from one of order 3."), ("E5", dop.E5, "Its difference from one of order 5.")):
    print(f"/// {what}\npub const {name}: Row = {row(numbers)};")
print("/// The last four terms of the polynomial between start and end.\npub const D: [Row; 4] = [")
for d in dop.D:
    print(f"    {row(d)},")
print("];")
