"""Evidence script for docs/simulation/09-surface-contact-and-landing.md.

Reproduces the worked numbers and the validation cases marked "checked".
This is evidence for the design, not game code. Nothing in the game may import it.
Standard library plus numpy only. Run time is under a minute.
"""
import math
import time
import numpy as np

T0 = time.time()
G0 = 9.80665
FT, INCH, LB, LBF = 0.3048, 0.0254, 0.45359237, 4.4482216152605
G_MOON, G_MARS = 1.62, 3.71
results = []


def head(title):
    print("\n== " + title)


def show(what, val, unit=""):
    print(f"          {what:66s} {val:>12} {unit}" if isinstance(val, str) else f"          {what:66s} {val:12.5g} {unit}")


def case(ident, what, got, pub, tol, unit="", kind="rel"):
    """kind 'rel': tol is a fraction. 'abs': tol in the unit. 'range': pub is (lo, hi) and tol widens it (absolute)."""
    if kind == "range":
        lo, hi = pub
        err = 0.0 if lo <= got <= hi else (got - hi if got > hi else got - lo)
        ok, ps, e, t = abs(err) <= tol, f"{lo:g}..{hi:g}", f"{err:+.3g}", f"{tol:g}"
    else:
        err = (got - pub) / pub if kind == "rel" else got - pub
        ok, ps = abs(err) <= tol, f"{pub:.5g}"
        e = f"{100*err:+.2g}%" if kind == "rel" else f"{err:+.2e}"
        t = f"{100*tol:g}%" if kind == "rel" else f"{tol:g}"
    print(f"{ident:9s} {what:66s} {got:12.5g} {ps:>14s} {unit:6s} {e:>9s} tol {t:6s} {'PASS' if ok else 'MISS'}")
    results.append((ident, what, got, ps, e, ok))
    return ok


# ---------------------------------------------------------------- vector helpers
def dot(a, b):
    return (a * b).sum(-1)


def cross(a, b):
    return np.stack([a[..., 1]*b[..., 2] - a[..., 2]*b[..., 1], a[..., 2]*b[..., 0] - a[..., 0]*b[..., 2],
                     a[..., 0]*b[..., 1] - a[..., 1]*b[..., 0]], -1)


def qmul(a, b):
    w, x, y, z = np.moveaxis(a, -1, 0)
    W, X, Y, Z = np.moveaxis(b, -1, 0)
    return np.stack([w*W - x*X - y*Y - z*Z, w*X + x*W + y*Z - z*Y, w*Y - x*Z + y*W + z*X, w*Z + x*Y - y*X + z*W], -1)


def qax(ax, ang):
    ang = np.atleast_1d(np.asarray(ang, float))
    return np.concatenate([np.cos(ang/2)[..., None], np.sin(ang/2)[..., None]*np.asarray(ax, float)], -1)


def qmat(q):
    w, x, y, z = np.moveaxis(q, -1, 0)
    return np.stack([np.stack([1-2*(y*y+z*z), 2*(x*y-w*z), 2*(x*z+w*y)], -1),
                     np.stack([2*(x*y+w*z), 1-2*(x*x+z*z), 2*(y*z-w*x)], -1),
                     np.stack([2*(x*z-w*y), 2*(y*z+w*x), 1-2*(x*x+y*y)], -1)], -2)


# ---------------------------------------------------------------- SRF-M3/M4 contact and landing gear
# Local gear frame used here: z up along the vehicle axis, x and y across. (+z here is +X of the vehicle frame.)
STOP = 1e12
LM_GEAR = dict(m_pad=24.6, k=4.0e6, zeta=0.5,          # pad 11 kg + inner piston 13.6 kg [1]; k and zeta Tuned
               prim=[(0.254, 20017.0), (0.812, 42358.0)], sec_c=[(0.305, 20017.0)],
               sec_t=[(0.102, 2224.0), (0.407, 22241.0)], joint=1.257)
LM_HCG, LM_RF = 3.62, 4.242
LM_FULL = (7063.5, (20800.0, 17409.0, 16492.0))     # gear x = vehicle Z, y = vehicle -Y, z = vehicle X (up)
I_TIP = 0.5*(20800.0 + 17409.0)                     # about a tipping edge at 45 deg to the legs
SOIL_LM = dict(kb=350254.0, p=1.0, mu=0.33, plow=1454.0, b=0.47)   # paper's "Zupp-like" set [1]


def stage_cap(stages, s):
    c = np.full(s.shape, STOP)
    for lim, force in reversed(stages):
        c = np.where(s < lim, force, c)
    return c


def lm_geometry(vertical=False):
    P, T, B1, B2 = [], [], [], []
    z = np.array([0, 0, 1.0])
    for j in range(4):
        a = j*math.pi/2
        r, t = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
        P.append(LM_RF*r - LM_HCG*z)
        T.append((LM_RF if vertical else 3.061)*r + (2.874 - LM_HCG)*z)
        B1.append(2.996*r + 1.1195*t + (1.19 - LM_HCG)*z)
        B2.append(2.996*r - 1.1195*t + (1.19 - LM_HCG)*z)
    return dict(P=np.array(P), T=np.array(T), B1=np.array(B1), B2=np.array(B2))


def touchdown(m, inertia, geo, gear, g, slope, v0, q0, w0, soil, t_end, dt=1e-3, locked=False, trace=0):
    """Batched touchdown. World: z normal to the ground plane, +x downhill. Pads carry their own lumped mass."""
    N, L, mp, ks = v0.shape[0], geo["P"].shape[0], gear["m_pad"], gear["k"]
    ku, mleg = soil.get("ku", 8e6), m/L
    cs, cu, mdt = 2*gear["zeta"]*math.sqrt(ks*mleg), 2*gear["zeta"]*math.sqrt(ku*mleg), mp/dt
    I, mb = np.asarray(inertia, float), m - L*mp
    mu, plow, kb, p, b = soil["mu"], soil["plow"], soil["kb"], soil["p"], soil["b"]
    gv = np.stack([g*np.sin(slope), 0*slope, -g*np.cos(slope)], -1)
    q, v, w = q0.copy(), v0.copy(), w0.copy()
    R = qmat(q)
    pl = np.broadcast_to(geo["P"], (N, L, 3)).copy()
    rw = np.einsum("nij,nlj->nli", R, pl)
    x = np.zeros((N, 3))
    x[:, 2] = -rw[..., 2].min(1) + 1e-6
    ww = np.einsum("nij,nj->ni", R, w)
    X = x[:, None] + rw
    V = v[:, None] + cross(np.broadcast_to(ww[:, None], rw.shape), rw)
    A = np.zeros((N, L, 3))
    on, had = np.zeros((N, L), bool), np.zeros((N, L), bool)
    sp, sc, st, skid = np.zeros((N, L)), np.zeros((N, L, 2)), np.zeros((N, L, 2)), np.zeros((N, L))
    amax, upmin, log = np.zeros(N), np.ones(N), []
    bg = 1 + cu/mdt
    Kg = (ku + cu/dt)/bg
    for i in range(int(round(t_end/dt))):
        R = qmat(q)
        ww = np.einsum("nij,nj->ni", R, w)
        rP = X - x[:, None]
        ev = rP - np.einsum("nij,nlj->nli", R, pl)
        vb = v[:, None] + cross(np.broadcast_to(ww[:, None], rP.shape), rP)
        inside = had & ((X[..., 0]-A[..., 0])**2 + (X[..., 1]-A[..., 1])**2 < b*b)
        surf = np.where(inside, A[..., 2], 0.0)
        new = (~on) & (X[..., 2] < surf)
        A = np.where(new[..., None], np.stack([X[..., 0], X[..., 1], surf], -1), A)
        on |= new
        had |= new
        o3 = on[..., None]*1.0
        V1 = (mdt*V + mp*gv[:, None] + o3*ku*(A - X) - ks*ev + cs*vb)/(mdt + cs + o3*cu)
        f = ks*ev + cs*(V1 - vb)
        Kp = (ks + cs/dt)*(mdt + o3*cu)/(mdt + cs + o3*cu)
        if not locked:
            a = np.einsum("nij,lj->nli", R, geo["T"]) - rP
            Ln = np.sqrt(dot(a, a))
            a = a/Ln[..., None]
            d = np.maximum(gear["joint"] - sp, 0.2)
            J = rP + a*d[..., None]
            U = []
            for B in (geo["B1"], geo["B2"]):
                u = np.einsum("nij,lj->nli", R, B) - J
                u = u/np.sqrt(dot(u, u))[..., None]
                U.append(u - dot(u, a)[..., None]*a)
            u1, u2 = U
            g11, g12, g22 = dot(u1, u1), dot(u1, u2), dot(u2, u2)
            det, lev = g11*g22 - g12*g12, Ln/(Ln - d)
            Cp = dot(f, a)
            fl = f - Cp[..., None]*a
            b1, b2 = lev*dot(fl, u1), lev*dot(fl, u2)
            C1, C2 = (g22*b1 - g12*b2)/det, (g11*b2 - g12*b1)/det
            Cpn = np.minimum(Cp, stage_cap(gear["prim"], sp))
            C1n = np.clip(C1, -stage_cap(gear["sec_t"], st[..., 0]), stage_cap(gear["sec_c"], sc[..., 0]))
            C2n = np.clip(C2, -stage_cap(gear["sec_t"], st[..., 1]), stage_cap(gear["sec_c"], sc[..., 1]))
            fn = Cpn[..., None]*a + (C1n[..., None]*u1 + C2n[..., None]*u2)/lev[..., None]
            dpl = (f - fn)/Kp
            f = fn
            pl += np.einsum("nji,nlj->nli", R, dpl)
            dax = dot(dpl, a)
            sp += dax
            dl = dpl - dax[..., None]*a
            for j, (u, act) in enumerate(((u1, C1 != C1n), (u2, C2 != C2n))):
                ds = np.where(act, dot(dl, u)/lev, 0.0)
                sc[..., j] += np.maximum(ds, 0)
                st[..., j] += np.maximum(-ds, 0)
        V2 = V + (gv[:, None] - f/mp)*dt
        z = np.maximum(-A[..., 2], 0)
        Q, Qp = kb*z**p, kb*p*np.maximum(z, 1e-3)**(p - 1)
        Nt = np.where(on, (ku*(A[..., 2]-X[..., 2]) - cu*V2[..., 2])/bg, 0.0)
        dz = np.where(Nt > Q, (Nt - Q)/(Kg + Qp), 0.0)
        Fn = np.maximum(Nt - Kg*dz, 0.0)
        A[..., 2] -= dz
        Tt = np.where(on[..., None], (ku*(A[..., :2]-X[..., :2]) - cu*V2[..., :2])/bg, 0.0)
        Tm = np.sqrt(dot(Tt, Tt))
        cap = mu*Fn + plow*z*(Fn > 0)
        slip = np.where(Tm > cap, 1 - cap/np.maximum(Tm, 1e-30), 0.0)[..., None]*Tt/Kg
        A[..., :2] -= slip
        Tt = Tt - Kg*slip
        skid += np.sqrt(dot(slip, slip))
        on &= X[..., 2] <= A[..., 2]
        Fg = np.concatenate([Tt, Fn[..., None]], -1)
        Fw = f.sum(1)
        Mb = np.einsum("nji,nj->ni", R, cross(rP, f).sum(1))
        amax = np.maximum(amax, np.sqrt(dot(Fw, Fw))/mb)
        v += (Fw/mb + gv)*dt
        w += (Mb - cross(w, I*w))/I*dt
        V += ((Fg - f)/mp + gv[:, None])*dt
        x += v*dt
        X += V*dt
        th = 0.5*dt*w
        t2 = dot(th, th)
        q = qmul(q, np.concatenate([(1 - t2/2 + t2*t2/24)[:, None], th*(1 - t2/6 + t2*t2/120)[:, None]], -1))
        q /= np.sqrt(dot(q, q))[:, None]
        upmin = np.minimum(upmin, -(R[:, 0, 2]*gv[:, 0] + R[:, 2, 2]*gv[:, 2])/g)
        if trace and i % trace == 0:
            log.append((i*dt, x.copy(), v.copy(), Fg.copy(), A.copy()))
    return dict(x=x, v=v, w=w, q=q, A=A, sp=sp, sc=sc, st=st, skid=skid, amax=amax, upmin=upmin, Fg=Fg, log=log)


def upright_on_slope(alpha, heading, pitch=0.0, roll=0.0):
    """Vehicle vertical with respect to gravity, turned by heading, then tilted; result is body -> plane frame."""
    n = alpha.shape[0]
    q = qmul(qax([0, 1, 0], -alpha), qax([0, 0, 1], np.broadcast_to(heading, (n,))))
    q = qmul(q, qax([0, 1, 0], np.broadcast_to(pitch, (n,))))
    return qmul(q, qax([1, 0, 0], np.broadcast_to(roll, (n,))))


def plane_velocity(alpha, vh, vz):
    """Horizontal speed vh downhill and descent speed vz, both measured against gravity."""
    return np.stack([vh*np.cos(alpha) + vz*np.sin(alpha), 0*alpha, vh*np.sin(alpha) - vz*np.cos(alpha)], -1)


head("SRF-M4 crush struts: 1 ms contact against closed forms")
m, inert = LM_FULL
flat = np.zeros(1)
vz = 3.05
hard = dict(SOIL_LM, kb=1e9)
r = touchdown(m, inert, lm_geometry(vertical=True), LM_GEAR, G_MOON, flat, np.array([[0, 0, -vz]]),
              upright_on_slope(flat, 0.0), np.zeros((1, 3)), hard, 3.0)
mb = m - 4*LM_GEAR["m_pad"]
F1, F2 = 4*20017.0, 4*42358.0
give1, give2 = [c*(1/LM_GEAR["k"] + 1/8e6) for c in (20017.0, 42358.0)]     # elastic give of strut and ground
s_exact = (0.5*mb*vz**2 + (F2 - F1)*(0.254 + give1))/(F2 - mb*G_MOON)
case("SRF-V1", "two-stage honeycomb: stroke plus elastic give, 3.05 m/s", r["sp"][0].mean() + give2, s_exact, 0.02, "m")
show("permanent stroke alone", float(r["sp"][0].mean()), "m")
rz = touchdown(m, inert, lm_geometry(vertical=True), dict(LM_GEAR, zeta=0.1), G_MOON, flat, np.array([[0, 0, -vz]]),
               upright_on_slope(flat, 0.0), np.zeros((1, 3)), hard, 0.5)
show("change of stroke with damping ratio 0.1 in place of 0.5", 100*(rz["sp"][0].mean()/r["sp"][0].mean() - 1), "%")
show("kinetic energy left at the settled limits", 1000*(0.5*m*1e-6 + 0.5*20800*1e-8), "mJ")
show("peak acceleration", float(r["amax"][0]/G0), "g")
case("SRF-V1", "sum of pad loads at rest / weight", r["Fg"][0, :, 2].sum()/(m*G_MOON), 1.0, 1e-4)
show("speed left 3 s after contact", float(np.abs(r["v"]).max()), "m/s")

e_leg = (4500*10 + 9500*22)/12.0                    # ft lbf: crush loads and strokes of the primary strut [2]
case("SRF-V1", "energy one primary strut absorbs, against the Apollo report", e_leg, 21200.0, 0.02, "ft lbf")
wn = math.sqrt((LM_GEAR["k"] + 8e6)/LM_GEAR["m_pad"])
show("fastest pad frequency times 1 ms (must stay below 0.8)", wn*1e-3)
al = np.radians(np.array([12.0]))
runs = [touchdown(m, inert, lm_geometry(), LM_GEAR, G_MOON, al, plane_velocity(al, 1.22, 2.13),
                  upright_on_slope(al, math.pi/4), np.zeros((1, 3)), dict(SOIL_LM, mu=0.4), 1.5, dt=d) for d in (1e-3, 2.5e-4)]
case("SRF-V2", "largest primary stroke, 1 ms against 0.25 ms step", runs[0]["sp"].max(), runs[1]["sp"].max(), 0.03, "m")
case("SRF-V2", "slide in the first 1.5 s, 1 ms against 0.25 ms step", runs[0]["skid"].max(), runs[1]["skid"].max(), 0.05, "m")

head("SRF-M6 tip-over: 1 ms contact against the momentum and energy criterion")


def tip_geometry(rf, h, n_leg=4):
    rt = rf*math.cos(math.pi/n_leg)
    return rt, math.hypot(rt, h), math.atan2(rt, h)


def v_trip(alpha, mass, i_tip, rf, h, g):
    """Downhill speed that, if all pads are caught at once, just carries the center of mass over the tipping line."""
    rt, ell, ths = tip_geometry(rf, h)
    Ie = i_tip + mass*ell**2
    return np.sqrt(2*Ie*mass*g*ell*(1 - np.cos(np.maximum(ths - alpha, 0))))/(mass*h)


rt, ell, ths = tip_geometry(LM_RF, LM_HCG)
show("static tipping slope, lunar module, two legs downhill", math.degrees(ths), "deg")
slopes = np.radians([0, 5, 10, 15, 20, 25])
frac = np.linspace(0.88, 1.12, 13)
S, F = [a.ravel() for a in np.meshgrid(slopes, frac, indexing="ij")]
S3 = np.radians(np.arange(37.0, 42.01, 0.5))
Sall = np.concatenate([S, S3])
vall = np.concatenate([v_trip(S, m, I_TIP, LM_RF, LM_HCG, G_MOON)*F, 0*S3])
n = len(Sall)
q0 = np.zeros((n, 4))
q0[:, 0] = 1.0
q0 = qmul(q0, qax([0, 0, 1], np.full(n, math.pi/4)))
v0 = np.zeros((n, 3))
v0[:, 0] = vall
r = touchdown(m, inert, lm_geometry(), LM_GEAR, G_MOON, Sall, v0, q0, np.zeros((n, 3)), dict(hard, mu=1e6), 12.0, locked=True)
tip = r["upmin"] < math.cos(ths + math.radians(1))
for i, a in enumerate(slopes):
    t = tip[i*13:(i+1)*13]
    j = int(np.argmax(t)) if t.any() else 12
    vc = float(v_trip(a, m, I_TIP, LM_RF, LM_HCG, G_MOON))
    case("SRF-V3", f"speed that tips a rigid-leg lander, slope {math.degrees(a):.0f} deg", vc*(frac[max(j-1, 0)]+frac[j])/2, vc, 0.06, "m/s")
t = tip[-len(S3):]
case("SRF-V3", "static tipping slope, released at rest", math.degrees(S3[int(np.argmax(t))]) - 0.25, math.degrees(ths), 1.0, "deg", "abs")

head("SRF-M4/M6 lunar module gear: stability boundary with crushing struts")
sl = np.radians([0.0, 6.0, 12.0, 20.0])
vh = np.arange(0.5, 4.01, 0.25)
grid = [(hd, mu, a, u) for hd in (math.pi/4, 0.0) for mu in (0.4, 1e6) for a in sl for u in vh]
hd, mu, a, u = [np.array(k) for k in zip(*grid)]
n0 = len(a)
al = np.radians(np.full(48, 12.0))                      # corners of the Apollo design envelope, appended to the same batch
hds = np.tile(np.radians([0, 22.5, 45, 67.5]), 12)
vv = np.repeat([[2.13, 1.22], [2.13, -1.22], [3.05, 0.0]], 16, axis=0)
pt = np.tile(np.repeat(np.radians([-6.0, 6.0]), 4), 6)
muv = np.tile(np.repeat([0.4, 1e6], 8), 3)
a, hd, mu = np.concatenate([a, al]), np.concatenate([hd, hds]), np.concatenate([mu, muv])
r = touchdown(m, inert, lm_geometry(), LM_GEAR, G_MOON, a,
              plane_velocity(a, np.concatenate([u, vv[:, 1]]), np.concatenate([0*u + 2.13, vv[:, 0]])),
              upright_on_slope(a, hd, pitch=np.concatenate([0*u, pt])), np.zeros((len(a), 3)), dict(SOIL_LM, mu=mu[:, None]), 9.0)
tip = r["upmin"] < math.cos(ths + math.radians(2))
strk = r["sp"].max(1)
k = 0
for hname in ("two legs downhill", "one leg downhill"):
    for mname in ("friction 0.4", "pads caught"):
        row = []
        for aa in sl:
            t = tip[k:k+len(vh)]
            row.append(f"{vh[int(np.argmax(t))]-0.125:.2f}" if t.any() else ">4.0")
            k += len(vh)
        print(f"          tip speed at 2.13 m/s descent, {hname}, {mname}: slope 0/6/12/20 deg = {row} m/s")
print("          rigid criterion, slope 0/6/12/20 deg =", [f"{float(v_trip(x, m, I_TIP, LM_RF, LM_HCG, G_MOON)):.2f}" for x in sl], "m/s")
case("SRF-V4", "tip-overs in 48 landings at the corners of the Apollo envelope", float(tip[n0:].sum()), 0.0, 0.0, "", "abs")
case("SRF-V4", "largest primary stroke at those corners", strk[n0:].max(), (0.0, 0.812), 0.0, "m", "range")

head("Apollo 11 touchdown reconstruction")
# mapping: gear x = vehicle +Z (forward leg), gear y = vehicle -Y, gear z = vehicle +X (up)
photo = np.array([[np.nan, .1016], [.0635, .1143], [.0711, .0127], [.0813, 0.0]])    # +Z,-Z,+Y,-Y : right, left
legs = [0, 2, 3, 1]
az = np.repeat(np.radians(np.arange(0, 360, 45)), 4)
s1, s2 = np.tile([1, 1, -1, -1], 8), np.tile([1, -1, 1, -1], 8)
al = np.full(32, math.radians(4.5))
q0 = upright_on_slope(al, -az, np.radians(0.943)*s1, np.radians(2.545)*s2)
v0 = np.einsum("nij,j->ni", qmat(q0), np.array([-0.2130, 0.6147, -0.5730]))
w0 = np.zeros((32, 3))
w0[:, 0], w0[:, 2] = np.radians(-2.8648)*s2, np.radians(-0.6188)
r = touchdown(4932.0, (5879.0, 6332.0, 7953.0), lm_geometry(), LM_GEAR, 1.63, al, v0, q0, w0, SOIL_LM, 4.0, trace=10)
pen = -r["A"][..., 2]*100
FG, AA = np.array([h[3][..., 2] for h in r["log"]]), np.array([h[4] for h in r["log"]])
first = np.argmax(FG > 0, axis=0)
net = np.array([[np.linalg.norm(r["A"][i, l, :2] - AA[first[i, l], i, l, :2]) for l in range(4)] for i in range(32)])*100
sec = r["sc"] + r["st"]
# "left" and "right" are not defined in the paper. The reading is chosen by comparing with the four published
# simulations [1], not with the photographs that are the validation data.
SIMS = {"Rogers 1972": [(.51, 9.14), (8.13, .51), (8.64, 2.54), (3.56, 3.56)], "Zupp": [(0, 4.57), (3.81, 0), (4.57, 1.78), (2.54, 3.05)],
        "Adams": [(0, 6.10), (9.40, 0), (9.14, 2.29), (2.29, .25)], "GLASS": [(0, 7.01), (10.15, .57), (10.15, 1.66), (5.89, 2.55)]}


def strut_error(table_cm, order):
    t = np.asarray(table_cm, float)/100
    return 100*np.array([sum(np.nansum(np.abs(sec[i, legs[j]][::order] - t[j])) for j in range(4)) for i in range(32)])


code = {k: [float(np.median(strut_error(t, o))) for o in (-1, 1)] for k, t in SIMS.items()}
for k, (a1, a2) in code.items():
    show(f"side-strut difference from {k}: seen looking outward; opposite", f"{a1:.1f}; {a2:.1f} cm")
diff = strut_error(photo*100, -1) + 100*r["sp"].sum(1)
diff2 = strut_error(photo*100, 1) + 100*r["sp"].sum(1)
print(f"          32 runs (slope azimuth and signs not published): penetration {pen.min():.1f} to {pen.max():.1f} cm, "
      f"slide {net.max(1).min():.0f} to {net.max(1).max():.0f} cm, primary stroke 0 to {r['sp'].max()*100:.1f} cm, "
      f"peak {r['amax'].min()/G0:.2f} to {r['amax'].max()/G0:.2f} g")
case("SRF-V5", "median over runs: largest pad penetration", float(np.median(pen.max(1))), (2.0, 7.62), 0.0, "cm", "range")
case("SRF-V5", "median over runs: largest slide against 1972 simulation", float(np.median(net.max(1))), (45.7, 55.9), 5.0, "cm", "range")
case("SRF-V5", "same slide against the 2026 paper's photo reading", float(np.median(net.max(1))), (0.0, 7.62), 5.0, "cm", "range")
case("SRF-V5", "median over runs: largest primary stroke", float(np.median(r["sp"].max(1)))*100, 0.0, 2.5, "cm", "abs")
case("SRF-V5", "median summed strut-stroke error (published sims 25 to 31)", float(np.median(diff)), (0.0, 31.25), 0.0, "cm", "range")
case("SRF-V5", "worst summed side-strut difference from four published codes", max(c[0] for c in code.values()), (0.0, 31.25), 0.0, "cm", "range")
show("same error if left and right mean the opposite", float(np.median(diff2)), "cm")
show("distance to stop 0.65 m/s with friction 0.33 under lunar weight alone", 100*0.65**2/(2*0.33*1.63), "cm")
print(f"          [{time.time()-T0:.1f} s so far]")

# ---------------------------------------------------------------- SRF-M1 terrain
head("SRF-M1 procedural terrain below the data")


def h64(x):
    """splitmix64 finalizer, the same integer arithmetic on every platform."""
    x = x + np.uint64(0x9E3779B97F4A7C15)
    x = (x ^ (x >> np.uint64(30)))*np.uint64(0xBF58476D1CE4E5B9)
    x = (x ^ (x >> np.uint64(27)))*np.uint64(0x94D049BB133111EB)
    return x ^ (x >> np.uint64(31))


def u01(seed, octave, i, j):
    k = h64(np.uint64(seed) ^ h64(np.uint64(octave) + np.uint64(1)))
    return (h64(h64(k ^ i.astype(np.int64).view(np.uint64)) ^ j.astype(np.int64).view(np.uint64)) >> np.uint64(11)).astype(float)*2.0**-53


def gnoise(seed, o, x, y):
    i, j = np.floor(x), np.floor(y)
    fx, fy = x - i, y - j
    u, v = [t*t*t*(t*(6*t - 15) + 10) for t in (fx, fy)]
    out = 0.0
    for di in (0, 1):
        for dj in (0, 1):
            ang = 2*math.pi*u01(seed, o, i + di, j + dj)
            wt = (u if di else 1 - u)*(v if dj else 1 - v)
            out = out + wt*(np.cos(ang)*(fx - di) + np.sin(ang)*(fy - dj))
    return out


def detail(x, y, lam0, hurst, amp0, n_oct, seed=9):
    return sum(amp0*2.0**(-hurst*o)*gnoise(seed, o, x*2.0**o/lam0, y*2.0**o/lam0) for o in range(n_oct))


AMP = {0.6: 1.25, 0.8: 0.883, 0.95: 0.432}      # first-octave amplitude / (rms slope at the data spacing * spacing)
with np.errstate(over="ignore"):
    d0 = 20.0                                        # spacing of the measured grid, m; also the lattice of octave 0
    s0 = math.tan(math.radians(7.0))                 # rms slope at that spacing
    xs = np.arange(0, 6.0e5, 41.37)
    ys = 0.317*xs + 11.0
    worst = 0.0
    for hurst, a_h in AMP.items():
        z0 = detail(xs, ys, d0, hurst, a_h*s0*d0, 9)
        for dl in (10.0, 5.0, 2.5, 1.25, 0.625):
            sd = math.sqrt(np.mean(((detail(xs + dl, ys, d0, hurst, a_h*s0*d0, 9) - z0)/dl)**2))
            err = math.sqrt(s0**2 + sd**2)/(s0*(dl/d0)**(hurst - 1)) - 1
            worst = max(worst, abs(err))
            if hurst == 0.8:
                show(f"H 0.8, baseline {dl:g} m: rms slope made", math.degrees(math.atan(math.sqrt(s0**2 + sd**2))), "deg")
    case("SRF-V6", "worst error in rms slope, H 0.6 to 0.95, 0.6 to 10 m baselines", worst, 0.0, 0.05, "", "abs")
    gx, gy = np.arange(0, 400.0, 20.0), np.arange(0, 400.0, 20.0)
    case("SRF-V6", "detail added at the measured grid points", float(np.abs(detail(gx, gy, d0, 0.8, 1.0, 9)).max()), 0.0, 1e-12, "m", "abs")
    again = detail(xs[::-1], ys[::-1], d0, 0.95, a_h*s0*d0, 9)[::-1]
    case("SRF-V6", "difference on a second visit in reverse order", float(np.abs(again - z0).max()), 0.0, 0.0, "m", "abs")


def rocks_cum(D, k):
    """Golombek exponential model: number per m2 with diameter above D, from the cumulative area F = k exp(-q D)."""
    q = 1.79 + 0.152/k
    d = np.linspace(D, D + 12/q, 4001)
    f = 4*k*q/(math.pi*d*d)*np.exp(-q*d)
    return float(np.sum((f[1:] + f[:-1])*np.diff(d))/2)


for k in (0.05, 0.10, 0.20):
    n1 = rocks_cum(1.0, k)
    show(f"Mars, rock abundance {100*k:.0f}%: rocks over 1 m per 100 m2; chance under a 10 m2 pad set",
         f"{100*n1:.3f}; {100*(1-math.exp(-10*n1)):.2f}%")
show("crater equilibrium: craters over 1 m, 10 m, 100 m per km2 (0.079 D^-2)", f"{7.9e4:.0f}, {790:.0f}, {7.9:.1f}")

head("SRF-M2 soil")
a_pad = math.pi*0.47**2
kp_lun = math.tan(math.radians(45 + 35/2))**2
show("lunar module pad: soil stiffness from the paper's set, per area", SOIL_LM["kb"]/a_pad/1000, "kPa/m")
show("same from the lunar nominal soil (kc/b + kphi)", (1400/0.47 + 820000)/1000, "kPa/m")
show("top of the rover report's cohesion range, 0.05 lb/in2", 0.05*6894.757, "Pa")
show("cohesion that gives the 1454 N/m plowing coefficient", 1454/(2*0.94*math.sqrt(kp_lun)), "Pa")
show("static pressure under a landed 7.06 t lunar module", LM_FULL[0]*G_MOON/4/a_pad/1000, "kPa")
show("dynamic soil term 1600 v^2 on one pad at 0.57 m/s / at 3.05 m/s", f"{1600*0.57**2*a_pad:.0f} / {1600*3.05**2*a_pad:.0f} N")

# ---------------------------------------------------------------- SRF-M8 wheels
head("SRF-M8 wheels")
LUNAR = dict(kc=1400.0, kphi=820000.0, n=1.0, c=170.0, phi=math.radians(35.0), K=0.018)
MARS = dict(kc=1400.0, kphi=820000.0, n=1.0, c=1000.0, phi=math.radians(30.0), K=0.018)


def wheel(W, rad, b, s, slip):
    kk = s["kc"] + b*s["kphi"]
    z = (3*W/((3 - s["n"])*kk*math.sqrt(2*rad)))**(2/(2*s["n"] + 1))
    Rc = kk*z**(s["n"] + 1)/(s["n"] + 1)
    ell = math.sqrt(2*rad*z)
    j = slip*ell/s["K"]
    H = (b*ell*s["c"] + W*math.tan(s["phi"]))*(1 - (1 - math.exp(-j))/j) if j > 1e-9 else 0.0
    return z, Rc, ell, H


def solve_slip(W, rad, b, s, need):
    lo, hi = 0.0, 1.0
    if wheel(W, rad, b, s, 1.0)[3] < need:
        return 1.0
    for _ in range(40):
        mid = 0.5*(lo + hi)
        lo, hi = (mid, hi) if wheel(W, rad, b, s, mid)[3] < need else (lo, mid)
    return 0.5*(lo + hi)


def drive(mass, g, rad, b, nw, s, slope_deg, eta):
    t = math.radians(slope_deg)
    W = mass*g*math.cos(t)/nw
    z, Rc, ell, _ = wheel(W, rad, b, s, 0.0)
    need = Rc + mass*g*math.sin(t)/nw
    sl_ = solve_slip(W, rad, b, s, need)
    e = nw*max(need, 0)/(eta*max(1 - sl_, 1e-3)) if sl_ < 1 else float("inf")
    return z, sl_, e


LRV = dict(mass=707.0, rad=0.409, b=0.23, nw=4)
for th in (0, 5, 10, 15, 20, 25, 27, 29):
    z, sl_, e = drive(LRV["mass"], G_MOON, LRV["rad"], LRV["b"], 4, LUNAR, th, 0.6)
    print(f"          LRV slope {th:2d} deg: sinkage {100*z:.2f} cm, slip {100*sl_:5.1f}%, battery energy {e/3.6:7.1f} W h/km")
z, sl0, e0 = drive(LRV["mass"], G_MOON, LRV["rad"], LRV["b"], 4, LUNAR, 0.0, 0.6)
case("SRF-V11", "rover wheel slip on level soil", 100*sl0, (2.0, 5.0), 1.0, "%", "range")
th = 10.0
while solve_slip(LRV["mass"]*G_MOON*math.cos(math.radians(th))/4, LRV["rad"], LRV["b"], LUNAR,
                 wheel(LRV["mass"]*G_MOON*math.cos(math.radians(th))/4, LRV["rad"], LRV["b"], LUNAR, 0.0)[1]
                 + LRV["mass"]*G_MOON*math.sin(math.radians(th))/4) < 1.0:
    th += 0.1
case("SRF-V11", "steepest slope the rover can climb", th, (18.0, 23.0), 1.0, "deg", "range")
s1m = math.tan(math.radians(4.0))*(1/20.0)**(0.8 - 1)
show("rover speed limit from bumps on lunar mare, 1.3 sqrt(g r / s)", 3.6*1.3*math.sqrt(G_MOON*LRV["rad"]/s1m), "km/h")


# ---------------------------------------------------------------- SRF-M7 plume and soil
head("SRF-M7 plume erosion")
EPS_ER, E_TH = 0.0029, 0.123                 # Metzger 2024 part 2
D_LIFT = 1.5*2.3*77.5e-6                     # 1.5 D84, D84 = 2.3 D50, D50 = 77.5 um
EXH = dict(gam=1.3, Me=5.0, T0=3000.0, M=0.0205)


def plume_ground(F, h, r, gam, Me, T0, M):
    """Vacuum plume on flat ground: source flow plus isentropic spreading from the stagnation point (after Roberts)."""
    Rs = 8.314462618/M
    vlim = math.sqrt(2*gam/(gam - 1)*Rs*T0)
    kap = gam*(gam - 1)*Me**2
    cs = h/np.sqrt(h*h + r*r)
    p0 = (kap + 2)/(2*math.pi)*F/h**2
    P = p0*cs**(kap + 4)
    X = (P/p0)**((gam - 1)/gam)
    T = T0*X
    return P, P/(Rs*T), vlim*np.sqrt(np.maximum(1 - X, 0)), np.sqrt(8*Rs*T/math.pi), vlim


def energy_flux(F, h, r, cf):
    P, rho, v, vth, _ = plume_ground(F, h, r, **EXH)
    return 0.75*cf*cf*rho*v**4/vth


rr = np.linspace(0.01, 150, 20001)
CF = math.sqrt(E_TH/energy_flux(13000.0, 31.5, rr, 1.0).max())
show("friction coefficient fitted to first dust at 31.5 m (FIT)", CF)


def erode(F_of_h, vdown, lam, g=G_MOON, h0=31.5, h1=1.5, rho0=1100.0, rhom=1800.0, L=0.068, c0=0.35, n=48, dt=0.1, nengine=1):
    ed = np.geomspace(0.3, 200, n + 1)
    ed[0] = 0
    rc, ar = 0.5*(ed[1:] + ed[:-1]), math.pi*np.diff(ed**2)
    z, M, h, peak = np.zeros(n), 0.0, h0, 0.0
    while h > h1:
        E = energy_flux(F_of_h, h, rc, CF)
        rho = rhom - (rhom - rho0)*np.exp(-z/L)
        c = c0*np.exp((rho - rho0)/lam)
        md = rho*EPS_ER*np.maximum(E - E_TH, 0)/(rho*g*D_LIFT + c)
        z += md/rho*dt
        rate = float((md*ar).sum())
        M += rate*dt
        peak = max(peak, rate)
        h -= vdown*dt
    return M, float(z[(rc > 1) & (rc < 2)].mean()), peak


for lam in (80.0, 130.0, 200.0):
    M, dep, pk = erode(13000.0, 0.7, lam)
    show(f"cohesion scale {lam:.0f} kg/m3: mass, depth at 1-2 m, peak rate", f"{M/1000:.1f} t, {100*dep:.1f} cm, {pk:.0f} kg/s")
LAM = 160.0
M, dep, pk = erode(13000.0, 0.7, LAM)
case("SRF-V7", "depth at 1 to 2 m radius (FIT of the cohesion scale)", 100*dep, 6.0, 1.0, "cm", "abs")
case("SRF-V7", "soil removed by one Apollo landing", M/1000, (11.0, 26.0), 0.0, "t", "range")
for v in (0.3, 1.0, 1.5):
    show(f"same landing at {v} m/s descent", f"{erode(13000.0, v, LAM)[0]/1000:.1f} t")
SSA = 500.0                                   # m2/kg, lunar soil specific surface (unconfirmed)
show("peak erosion rate", pk, "kg/s")
for rad, vp in ((5.0, 300.0), (20.0, 600.0)):
    sig = pk/(2*math.pi*rad*vp)
    show(f"vertical optical depth at {rad:.0f} m, peak rate, dust at {vp:.0f} m/s", 2*SSA/4*sig)
D_S3 = 163.0
flu = M/(2*math.pi*D_S3**2*math.tan(math.radians(3.0)))
show("ejecta mass per m2 of a vertical face 163 m away, sheet 0 to 3 deg", flu, "kg/m2")
for name, F, h in (("Apollo, 13 kN at 1.5 m", 13e3, 1.5), ("100 t lunar lander, 162 kN at 5 m", 162e3, 5.0),
                   ("same at 30 m (engines high on the hull)", 162e3, 30.0)):
    show(f"peak ground pressure, {name}", float(plume_ground(F, h, np.array([0.0]), **EXH)[0][0]), "Pa")



def jet_in_air(F, pc, pa, gam=1.3):
    """Plume confined by an atmosphere: fully expanded jet, its momentum flux, diameter and core length (8 diameters, Tuned)."""
    mj2 = 2/(gam - 1)*((pc/pa)**((gam - 1)/gam) - 1)
    p0 = gam*pa*mj2
    d = math.sqrt(4*F/(math.pi*p0))
    return p0, d, 8*d


for name, F, pc in (("3 kN rover descent engine", 3e3, 5e6), ("2.3 MN engine, 10 MPa", 2.3e6, 1e7)):
    p0_, d_, lc_ = jet_in_air(F, pc, 610.0)
    show(f"Mars at 610 Pa, {name}: ground pressure, jet width, core length", f"{p0_/1000:.0f} kPa, {d_:.2f} m, {lc_:.1f} m")
nq = math.exp(math.pi*math.tan(math.radians(35)))*math.tan(math.radians(62.5))**2
show("bearing factor Nc for 35 deg; failure pressure at 0.5 kPa cohesion", f"{(nq-1)/math.tan(math.radians(35)):.1f}; {500*(nq-1)/math.tan(math.radians(35))/1000:.0f} kPa")

# ---------------------------------------------------------------- SRF-M9 splashdown and airbags
head("SRF-M9 splashdown and airbags")


def splash(M, V, R, a_max, tilt_deg=0.0, w=1.0, rho=1025.0, dt=1e-4):
    """Added-mass (momentum) impact of a spherical cap. w = 1 von Karman, w = 1.5 Wagner. Returns peak g, time."""
    z, v, t, pk, tp = 0.0, V, 0.0, 0.0, 0.0
    a_edge = a_max
    while t < 0.6 and v > 0.05:
        a = min(math.sqrt(2*w*R*z), a_edge)
        ma = 4/3*rho*a**3
        dm = 2*rho*(2*w*R)**1.5*math.sqrt(z) if a < a_edge else 0.0
        drag = 0.5*rho*math.pi*a*a*v*v if a >= a_edge else 0.0
        acc = (dm*v*v + drag)/(M + ma)
        if acc > pk:
            pk, tp = acc, t
        v += (M*9.81/(M + ma) - acc)*dt
        z += v*dt
        t += dt
    return pk/G0, tp


for V in (8.5, 9.5, 11.0):
    a, b = splash(5300, V, 4.69, 1.95), splash(5300, V, 4.69, 1.95, w=1.5)
    show(f"Apollo command module flat at {V} m/s: von Karman / Wagner", f"{a[0]:.1f} / {b[0]:.1f} g")


def airbag(M, V, R, p_abs, p_atm, gam=1.4, dt=1e-5, g=G_MARS):
    V0 = 4/3*math.pi*R**3
    s, v, pk, smax = 0.0, V, 0.0, 0.0
    while s >= 0:
        A = math.pi*(2*R*s - s*s)
        vol = V0 - math.pi*s*s*(R - s/3)
        p = p_abs*(V0/vol)**gam
        a = (p - p_atm)*A/M
        pk, smax = max(pk, a), max(smax, s)
        v += (g - a)*dt
        s += v*dt
    return pk/G0, smax, -v


pf = airbag(360.0, 14.0, 2.6, 6900.0 + 650.0, 650.0)
show("Pathfinder-like bag, 14 m/s, 6.9 kPa gauge, one 2.6 m sphere: peak g", pf[0], "g")
show("   stroke and rebound speed with no losses", f"{pf[1]:.2f} m, {pf[2]:.1f} m/s")

# ---------------------------------------------------------------- SRF-M6 boosters, SRF-M10 small bodies, SRF-M11 docking
head("Landing limits for other vehicles")


def tip_table(name, mass, i_tip, rf, h, g, n_leg):
    rt_, _, th_ = tip_geometry(rf, h, n_leg)
    vs = [f"{float(v_trip(math.radians(a), mass, i_tip, rf, h, g)):.2f}" for a in (0, 5, 10, 15)]
    print(f"          {name:58s} static {math.degrees(th_):5.1f} deg; trip speed at 0/5/10/15 deg {vs} m/s")


tip_table("empty booster, 25 t, legs 9 m out, mass 12 m up, Earth", 25e3, 25e3*41**2/12, 9.0, 12.0, 9.81, 4)
tip_table("tall lander, 1.9 t, 6 legs 2.3 m out, mass 2.0 m up, Moon", 1900.0, 1900*1.2, 2.3, 2.0, G_MOON, 6)
tip_table("tall crew lander, 120 t, 4 legs 7 m out, mass 20 m up, Moon", 120e3, 120e3*50**2/12, 7.0, 20.0, G_MOON, 4)

head("SRF-M10 small bodies")


def hop(v_up, GM, r0, dt=0.5):
    r_, v, t, top = r0, v_up, 0.0, 0.0
    while r_ >= r0:
        v -= GM/r_**2*dt
        r_ += v*dt
        t += dt
        top = max(top, r_ - r0)
    return t, top


GM67P, R67P = 666.2, 2400.0                  # Philae's comet; radius at the first touchdown site (unconfirmed)
t_hop, top = hop(0.325, GM67P, R67P)
case("SRF-V8", "Philae first hop, 0.325 m/s vertical part of 0.38 m/s", t_hop/60, 111.0, 0.20, "min")
show("height of that hop", top, "m")
show("escape speed at 2.4 km", math.sqrt(2*GM67P/R67P), "m/s")

m_or, a_tag = 1391.0, 0.08                    # spacecraft mass and head footprint [5]
p0 = m_or*0.004/0.7/a_tag
show("Bennu: soil pressure from the first 0.7 s (FIT)", p0, "Pa")
z, v, t, pk = 0.0, 0.10, 0.0, 0.0
while t < 6.0:
    v -= p0*a_tag/m_or*1e-3
    z += v*1e-3
    t += 1e-3
show("Bennu: time to stop at that pressure", 0.10/(p0*a_tag/m_or), "s")
case("SRF-V9", "Bennu: depth when the thrusters fired after 6 s", z, 0.488, 0.10, "m")

head("SRF-M11 docking")
IDSS = {"5 t": (5e3, 18e3, 2.3), "10 t": (10e3, 42e3, 3.5), "15 t": (15e3, 71e3, 4.1), "25 t": (25e3, 169e3, 5.4),
        "350 t station": (350e3, 6.2e7, 20.0)}


def soft_capture(m1, m2, v, k, c, t_end=6.0, dt=1e-3):
    mu, x, F_pk, x_pk = m1*m2/(m1 + m2), 0.0, 0.0, 0.0
    for _ in range(int(t_end/dt)):
        F = k*x + c*v
        F_pk, x_pk = max(F_pk, F), max(x_pk, x)
        v -= F/mu*dt
        x += v*dt
    return F_pk, x_pk, x, v


for a in ("5 t", "15 t", "25 t"):
    m1, m2 = IDSS[a][0], IDSS["350 t station"][0]
    mu = m1*m2/(m1 + m2)
    f, s, xe, ve = soft_capture(m1, m2, 0.10, 2.0e4, 1.4*math.sqrt(2.0e4*mu))
    print(f"          {a} onto a 350 t station at 0.10 m/s: energy {0.5*mu*0.01:.0f} J, peak load {f:.0f} N, stroke {100*s:.1f} cm")
m1, m2 = 25e3, 350e3
mu = m1*m2/(m1 + m2)
f, s, xe, ve = soft_capture(m1, m2, 0.10, 2.0e4, 1.4*math.sqrt(2.0e4*mu))
case("SRF-V10", "soft-capture peak load, 25 t at 0.10 m/s, against the 0.1 s limit", f, (0.0, 6500.0), 0.0, "N", "range")
case("SRF-V10", "soft-capture stroke, elastic closed form v sqrt(mu/k)", soft_capture(m1, m2, 0.10, 2e4, 0.0, t_end=2.0)[1], 0.10*math.sqrt(mu/2e4), 1e-3, "m")
show("closing speed at which 25 t reaches the 6500 N limit", 0.10*6500/f, "m/s")
seal = 110000.0*math.pi/4*1.25**2
show("pressure load on a 1.25 m seal at 1100 hPa", seal/1000, "kN")
need = seal + 97150 + 17700 + 4*68700/1.3
show("worst hook demand / preload of 24 engaged hooks at 31.3 kN", need/(24*31300))

head("SRF-M4 sizing example")
for g_, vz_, nn in ((1.62, 3.0, 3.0), (3.71, 3.0, 3.0), (9.81, 6.0, 5.0)):
    show(f"stroke to stop {vz_} m/s at {nn:g} times {g_} m/s2 of strut force per mass", vz_**2/(2*(nn - 1)*g_), "m")

head("SRF-M12 decks, tower catch")
for mm, vv_, st_ in ((250e3, 0.5, 0.3), (250e3, 1.0, 0.3), (250e3, 2.0, 0.3)):
    show(f"tower catch, {mm/1000:.0f} t at {vv_} m/s, {st_} m stroke: mean load", mm*(9.81 + vv_**2/(2*st_))/1e6, "MN")
for hs in (1.0, 2.0, 4.0):
    show(f"deck heave speed (1 sigma) for {hs:g} m waves, 8 s period, response 0.7", 0.7*hs/4*2*math.pi/8, "m/s")

show("arm tip speed with 100 t in hand, 25 J of braking", math.sqrt(2*25/1e5), "m/s")

head("SRF-M13 walking")
for nm, g in (("Earth", 9.81), ("Mars", 3.71), ("Moon", 1.62)):
    show(f"walk-to-run speed on {nm}, Froude 0.5, leg 0.9 m", math.sqrt(0.5*g*0.9), "m/s")

n_miss = sum(not k[-1] for k in results)
print(f"\n{len(results)} checks, {len(results)-n_miss} PASS, {n_miss} MISS, {time.time()-T0:.1f} s")
