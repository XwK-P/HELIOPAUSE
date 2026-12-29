"""Evidence script for docs/simulation/09-surface-contact-and-landing.md.

Reproduces the worked numbers and the validation cases marked "checked" or "fit".
A case is a FIT when an input or a tolerance was chosen after seeing the answer; a fit is never counted as a pass.
This is evidence for the design, not game code. Nothing in the game may import it.
Standard library plus numpy only. It runs for about three minutes, most of it for the stiffness of the terrain.
"""
import csv
import math
import os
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


def case(ident, what, got, pub, tol, unit="", kind="rel", fit=False):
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
    print(f"{ident:9s} {what:66s} {got:12.5g} {ps:>14s} {unit:6s} {e:>9s} tol {t:6s} {('FIT' if fit else 'PASS') if ok else 'MISS'}")
    results.append((ident, what, got, ps, e, fit, ok))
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


def pad_plane(ground, k, x, y, a):
    """Height under a pad and the normal of the ground across it: SRF-M1, four heights at half a pad width from the center."""
    e, w, n, s = ground(k, x + a, y), ground(k, x - a, y), ground(k, x, y + a), ground(k, x, y - a)
    nn = np.stack([(w - e)/(2*a), (s - n)/(2*a), np.ones_like(x)], -1)
    return ground(k, x, y), nn/np.sqrt(dot(nn, nn))[..., None]


def touchdown(m, inertia, geo, gear, g, slope, v0, q0, w0, soil, t_end, dt=1e-3, locked=False, trace=0, ground=None):
    """Batched touchdown. World: z normal to the ground plane, +x downhill. Pads carry their own lumped mass.

    With ground(k, x, y), the height of the ground for landing k, z is the vertical, slope is 0 and the ground is the
    plain surface of SRF-M15: rigid, one friction value, and for each pad the plane of pad_plane."""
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
    lane = np.broadcast_to(np.arange(N)[:, None], (N, L))
    x[:, 2] = ((0.0 if ground is None else ground(lane, rw[..., 0], rw[..., 1])) - rw[..., 2]).max(1) + 1e-6
    ww = np.einsum("nij,nj->ni", R, w)
    X = x[:, None] + rw
    V = v[:, None] + cross(np.broadcast_to(ww[:, None], rw.shape), rw)
    A, P0, nn, gone = np.zeros((N, L, 3)), np.zeros((N, L, 3)), np.zeros((N, L, 3)) + [0, 0, 1.0], np.full((N, L), 9.0)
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
        if ground is None:
            inside = had & ((X[..., 0]-A[..., 0])**2 + (X[..., 1]-A[..., 1])**2 < b*b)
            surf = np.where(inside, A[..., 2], 0.0)
            new = (~on) & (X[..., 2] < surf)
            A = np.where(new[..., None], np.stack([X[..., 0], X[..., 1], surf], -1), A)
        else:
            ask = np.nonzero((~on & (i % 10 == 0)) | (gone > 0.1))     # in the air every 10 ms, on the ground after 0.1 m of slide
            if len(ask[0]):
                at = np.where(on[..., None], A, X)[ask]
                h0, nn[ask] = pad_plane(ground, ask[0], at[:, 0], at[:, 1], b)
                P0[ask] = np.stack([at[:, 0], at[:, 1], h0], -1)
                A[ask] = np.where(on[ask][:, None], P0[ask], A[ask])
                gone[ask] = 0.0
            deep = dot(X - P0, nn)
            new = (~on) & (deep < 0)
            A = np.where(new[..., None], X - deep[..., None]*nn, A)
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
        if ground is None:
            z = np.maximum(-A[..., 2], 0)
            Q, Qp = kb*z**p, kb*p*np.maximum(z, 1e-3)**(p - 1)
            Nt = np.where(on, (ku*(A[..., 2]-X[..., 2]) - cu*V2[..., 2])/bg, 0.0)
            dz = np.where(Nt > Q, (Nt - Q)/(Kg + Qp), 0.0)
            Fn = np.maximum(Nt - Kg*dz, 0.0)
            A[..., 2] -= dz
            Tt = np.where(on[..., None], (ku*(A[..., :2]-X[..., :2]) - cu*V2[..., :2])/bg, 0.0)
            cap = mu*Fn + plow*z*(Fn > 0)
        else:
            Tt = np.where(on[..., None], (ku*(A - X) - cu*V2)/bg, 0.0)
            Fn = np.maximum(dot(Tt, nn), 0.0)
            Tt = Tt - dot(Tt, nn)[..., None]*nn
            cap = mu*Fn
        Tm = np.sqrt(dot(Tt, Tt))
        slip = np.where(Tm > cap, 1 - cap/np.maximum(Tm, 1e-30), 0.0)[..., None]*Tt/Kg
        A[..., :slip.shape[-1]] -= slip
        Tt = Tt - Kg*slip
        skid += np.sqrt(dot(slip, slip))
        gone += np.sqrt(dot(slip, slip))
        if ground is None:
            on &= X[..., 2] <= A[..., 2]
            Fg = np.concatenate([Tt, Fn[..., None]], -1)
        else:
            on &= dot(X - A, nn) <= 0
            Fg = Tt + Fn[..., None]*nn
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
    return dict(X=X, nn=nn, on=on, x=x, v=v, w=w, q=q, A=A, sp=sp, sc=sc, st=st, skid=skid, amax=amax, upmin=upmin, Fg=Fg, log=log)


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
case("SRF-V1a", "two-stage honeycomb: stroke plus elastic give, 3.05 m/s", r["sp"][0].mean() + give2, s_exact, 0.02, "m")
show("permanent stroke alone", float(r["sp"][0].mean()), "m")
rz = touchdown(m, inert, lm_geometry(vertical=True), dict(LM_GEAR, zeta=0.1), G_MOON, flat, np.array([[0, 0, -vz]]),
               upright_on_slope(flat, 0.0), np.zeros((1, 3)), hard, 0.5)
show("change of stroke with damping ratio 0.1 in place of 0.5", 100*(rz["sp"][0].mean()/r["sp"][0].mean() - 1), "%")
show("kinetic energy left at the settled limits", 1000*(0.5*m*1e-6 + 0.5*20800*1e-8), "mJ")
show("peak acceleration", float(r["amax"][0]/G0), "g")
case("SRF-V1b", "sum of pad loads at rest / weight", r["Fg"][0, :, 2].sum()/(m*G_MOON), 1.0, 1e-4)
show("speed left 3 s after contact", float(np.abs(r["v"]).max()), "m/s")

e_leg = (4500*10 + 9500*22)/12.0                    # ft lbf: crush loads and strokes of the primary strut [2]
show("energy one primary strut absorbs from the gear table; the Apollo report gives 21,200", e_leg, "ft lbf")
wn = math.sqrt((LM_GEAR["k"] + 8e6)/LM_GEAR["m_pad"])
show("fastest pad frequency times 1 ms (must stay below 0.8)", wn*1e-3)
al = np.radians(np.array([12.0]))
runs = [touchdown(m, inert, lm_geometry(), LM_GEAR, G_MOON, al, plane_velocity(al, 1.22, 2.13),
                  upright_on_slope(al, math.pi/4), np.zeros((1, 3)), dict(SOIL_LM, mu=0.4), 1.5, dt=d) for d in (1e-3, 2.5e-4)]
case("SRF-V2a", "largest primary stroke, 1 ms against 0.25 ms step", runs[0]["sp"].max(), runs[1]["sp"].max(), 0.03, "m")
case("SRF-V2b", "slide in the first 1.5 s, 1 ms against 0.25 ms step", runs[0]["skid"].max(), runs[1]["skid"].max(), 0.05, "m")

head("SRF-M6 tip-over: 1 ms contact against the momentum and energy criterion")


def tip_geometry(rf, h, n_leg=4):
    rt = rf*math.cos(math.pi/n_leg)
    return rt, math.hypot(rt, h), math.atan2(rt, h)


def v_trip(alpha, mass, i_tip, rf, h, g, n_leg=4):
    """Downhill speed that, if all pads are caught at once, just carries the center of mass over the tipping line."""
    rt, ell, ths = tip_geometry(rf, h, n_leg)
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
    case("SRF-V3a", f"speed that tips a rigid-leg lander, slope {math.degrees(a):.0f} deg", vc*(frac[max(j-1, 0)]+frac[j])/2, vc, 0.06, "m/s")
t = tip[-len(S3):]
case("SRF-V3b", "static tipping slope, released at rest", math.degrees(S3[int(np.argmax(t))]) - 0.25, math.degrees(ths), 1.0, "deg", "abs")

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
case("SRF-V4a", "tip-overs in 48 landings at the corners of the Apollo envelope", float(tip[n0:].sum()), 0.0, 0.0, "", "abs")
case("SRF-V4b", "largest primary stroke at those corners", strk[n0:].max(), (0.0, 0.812), 0.0, "m", "range")

head("Apollo 11 touchdown reconstruction")
# mapping: gear x = vehicle +Z (forward leg), gear y = vehicle -Y, gear z = vehicle +X (up)
photo = np.array([[np.nan, .1016], [.0635, .1143], [.0711, .0127], [.0813, 0.0]])    # +Z,-Z,+Y,-Y : right, left
legs = [0, 2, 3, 1]
# The two input sets of [1], each exactly as published. The first pairs the reconstructed touchdown state with the
# nominal mass; the second uses the lighter mass the paper calls Apollo 11's. The second soil set also has a damper
# whose law the paper does not define; it is left out, so that set's penetration is not comparable.
A11 = {"first set (7,063.5 kg, soil 350 kN/m, friction 0.33)":
       dict(mass=7063.5, inertia=(20800.0, 17409.0, 16492.0), vb=(-0.2130, 0.6147, -0.5730), pitch=0.943, roll=2.545,
            slope=4.5, soil=SOIL_LM),
       "second set (4,932 kg, soil 150 kN/m^1.5, friction 0.36)":
       dict(mass=4932.0, inertia=(5879.0, 6332.0, 7953.0), vb=(-0.0447, 0.6481, -0.5740), pitch=1.4827, roll=2.2937,
            slope=4.2, soil=dict(kb=150000.0, p=1.5, mu=0.36, plow=1454.0, b=0.47))}
SIMS = {"Rogers 1972": [(.51, 9.14), (8.13, .51), (8.64, 2.54), (3.56, 3.56)], "Zupp": [(0, 4.57), (3.81, 0), (4.57, 1.78), (2.54, 3.05)],
        "Adams": [(0, 6.10), (9.40, 0), (9.14, 2.29), (2.29, .25)], "GLASS": [(0, 7.01), (10.15, .57), (10.15, 1.66), (5.89, 2.55)]}


def apollo11(mass, inertia, vb, pitch, roll, slope, soil, held=False):
    """32 runs: the slope azimuth (8) and the signs of the two tilt angles (4) are not defined in the sources."""
    az = np.repeat(np.radians(np.arange(0, 360, 45)), 4)
    s1, s2 = np.tile([1, 1, -1, -1], 8), np.tile([1, -1, 1, -1], 8)
    al = np.full(32, math.radians(slope))
    q0 = upright_on_slope(al, -az, np.radians(pitch)*s1, np.radians(roll)*s2)
    v0 = np.einsum("nij,j->ni", qmat(q0), np.array(vb))
    w0 = np.zeros((32, 3))
    w0[:, 0], w0[:, 2] = np.radians(-2.8648)*s2, np.radians(-0.6188)
    r = touchdown(mass, inertia, lm_geometry(), LM_GEAR, 1.63, al, v0, q0, w0, dict(soil, mu=1e6) if held else soil, 4.0, trace=10)
    FG, AA = np.array([h[3][..., 2] for h in r["log"]]), np.array([h[4] for h in r["log"]])
    first = np.argmax(FG > 0, axis=0)
    net = np.array([[np.linalg.norm(r["A"][i, l, :2] - AA[first[i, l], i, l, :2]) for l in range(4)] for i in range(32)])*100
    return dict(slide=net.max(1), pen=-r["A"][..., 2]*100, sp=r["sp"], sec=r["sc"] + r["st"], amax=r["amax"])


def strut_error(sec, table_cm, order):
    t = np.asarray(table_cm, float)/100
    return 100*np.array([sum(np.nansum(np.abs(sec[i, legs[j]][::order] - t[j])) for j in range(4)) for i in range(32)])


A11R = {k: apollo11(**v) for k, v in A11.items()}
for k, r in A11R.items():
    e1, e2 = [float(np.median(strut_error(r["sec"], photo*100, o) + 100*r["sp"].sum(1))) for o in (-1, 1)]
    print(f"          {k}:\n             slide {np.median(r['slide']):.0f} cm median ({r['slide'].min():.0f} to {r['slide'].max():.0f}), "
          f"penetration {np.median(r['pen'].max(1)):.1f} cm ({r['pen'].min():.1f} to {r['pen'].max():.1f}), "
          f"primary stroke {100*np.median(r['sp'].max(1)):.1f} cm (up to {100*r['sp'].max():.1f}),\n             "
          f"side-strut sum {100*np.median(r['sec'].sum((1, 2))):.1f} cm, summed stroke error against photographs {e1:.1f} cm "
          f"(other reading of left and right {e2:.1f}), peak {r['amax'].min()/G0:.2f} to {r['amax'].max()/G0:.2f} g")
r = A11R["first set (7,063.5 kg, soil 350 kN/m, friction 0.33)"]
code = {k: [float(np.median(strut_error(r["sec"], t, o))) for o in (-1, 1)] for k, t in SIMS.items()}
for k, (a1, a2) in code.items():
    show(f"first set, side-strut difference from {k}: outward reading; opposite", f"{a1:.1f}; {a2:.1f} cm")
# The comparison rows use the first set, the only one whose soil law is fully defined. The limits are the sources' own
# figures, but which to use was settled after an exploratory run, so a row that lands inside its limit is a fit.
case("SRF-V5a", "median over runs: largest slide, against the mission report", float(np.median(r["slide"])), (2.54, 7.62), 0.0, "cm", "range")
show("the 1972 gear report's simulation gives a slide of", "45.7 to 55.9 cm")
case("SRF-V5b", "median over runs: largest pad penetration, against photographs", float(np.median(r["pen"].max(1))), (2.0, 7.62), 0.0, "cm", "range", fit=True)
case("SRF-V5c", "median over runs: largest primary stroke (report: under 1 in)", float(np.median(r["sp"].max(1)))*100, (0.0, 2.54), 0.0, "cm", "range", fit=True)
case("SRF-V5d", "median summed strut-stroke error (published sims 25 to 31)",
     float(np.median(strut_error(r["sec"], photo*100, -1) + 100*r["sp"].sum(1))), (0.0, 31.25), 0.0, "cm", "range", fit=True)
case("SRF-V5e", "worst summed side-strut difference from four published codes", max(c[0] for c in code.values()), (0.0, 31.25), 0.0, "cm", "range", fit=True)
for mass_, vb_, mu_ in ((7063.5, (0.6147, 0.2130), 0.33), (4932.0, (0.6481, 0.0447), 0.36)):
    show(f"{mass_:.1f} kg: sideways kinetic energy; distance to stop on friction {mu_} alone",
         f"{0.5*mass_*(vb_[0]**2 + vb_[1]**2):.0f} J; {100*(vb_[0]**2 + vb_[1]**2)/(2*mu_*1.63):.0f} cm")
show("side-strut stroke summed over the vehicle: photographs", float(np.nansum(photo))*100, "cm")
show("   work of that stroke at the 2,224 N tension load", float(np.nansum(photo))*2224.0, "J")
for k, v in A11.items():
    rh = apollo11(**v, held=True)
    show(f"pads held, {k[:10]}: slide; side-strut sum; primary stroke (medians)",
         f"{np.median(rh['slide']):.1f}; {100*np.median(rh['sec'].sum((1, 2))):.1f}; {100*np.median(rh['sp'].max(1)):.1f} cm")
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
    N_OCT = math.ceil(math.log2(d0/0.1)) + 1         # finest lattice at or below 0.1 m
    show("octaves for a 20 m grid", N_OCT)
    xs = np.arange(0, 6.0e5, 41.37)
    ys = 0.317*xs + 11.0
    worst = 0.0
    for hurst, a_h in AMP.items():
        z0 = detail(xs, ys, d0, hurst, a_h*s0*d0, N_OCT)
        for dl in (10.0, 5.0, 2.5, 1.25, 0.625):
            sd = math.sqrt(np.mean(((detail(xs + dl, ys, d0, hurst, a_h*s0*d0, N_OCT) - z0)/dl)**2))
            err = math.sqrt(s0**2 + sd**2)/(s0*(dl/d0)**(hurst - 1)) - 1
            worst = max(worst, abs(err))
            if hurst == 0.8:
                show(f"H 0.8, baseline {dl:g} m: rms slope made", math.degrees(math.atan(math.sqrt(s0**2 + sd**2))), "deg")
    case("SRF-V6a", "worst error in rms slope, H 0.6 to 0.95, 0.6 to 10 m baselines", worst, 0.0, 0.05, "", "abs", fit=True)
    gx, gy = np.arange(0, 400.0, 20.0), np.arange(0, 400.0, 20.0)
    case("SRF-V6b", "detail added at the measured grid points", float(np.abs(detail(gx, gy, d0, 0.8, 1.0, N_OCT)).max()), 0.0, 1e-12, "m", "abs")
    again = detail(xs[::-1], ys[::-1], d0, 0.95, a_h*s0*d0, N_OCT)[::-1]
    case("SRF-V6c", "difference on a second visit in reverse order", float(np.abs(again - z0).max()), 0.0, 0.0, "m", "abs")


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
case("SRF-V11a", "rover wheel slip on level soil (5% of the range end allowed)", 100*sl0, (2.0, 5.0), 0.25, "%", "range")
th = 10.0
while solve_slip(LRV["mass"]*G_MOON*math.cos(math.radians(th))/4, LRV["rad"], LRV["b"], LUNAR,
                 wheel(LRV["mass"]*G_MOON*math.cos(math.radians(th))/4, LRV["rad"], LRV["b"], LUNAR, 0.0)[1]
                 + LRV["mass"]*G_MOON*math.sin(math.radians(th))/4) < 1.0:
    th += 0.1
case("SRF-V11b", "steepest slope the rover can climb", th, (18.0, 23.0), 0.0, "deg", "range")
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
case("SRF-V7a", "depth at 1 to 2 m radius (cohesion scale fitted to it)", 100*dep, 6.0, 1.0, "cm", "abs", fit=True)
case("SRF-V7b", "soil removed by one Apollo landing (two fitted inputs)", M/1000, (11.0, 26.0), 0.0, "t", "range", fit=True)
show("exit temperature that PLUME carries for these values, T0/(1+(gam-1)/2 Me^2)", EXH["T0"]/(1 + 0.5*(EXH["gam"] - 1)*EXH["Me"]**2), "K")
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


def wet_plane(prof, tilt, sg, depths, n=1200):
    """Water plane through a hull of revolution whose lowest point is at each of the depths. prof: (station, radius) from
    the base, sg: station of the center of mass. Returns the area cut by the plane and the distance of its middle from
    the center of mass toward the low side."""
    xs, rs = (np.array(q) for q in zip(*prof))
    s = xs[0] + (np.arange(n) + 0.5)*(xs[-1] - xs[0])/n
    ds, r = (xs[-1] - xs[0])/n, np.interp(s, xs, rs)
    sn, cs = math.sin(max(abs(tilt), math.radians(1.0))), math.cos(max(abs(tilt), math.radians(1.0)))
    low, vol, mom = (s*cs - r*sn).min(), [], []
    for z in depths:
        d = np.clip((s*cs - low - z)/sn, -r, r)
        chord = np.sqrt(np.maximum(r*r - d*d, 0.0))
        area = r*r*np.arccos(np.clip(d/np.maximum(r, 1e-12), -1, 1)) - d*chord
        vol.append(area.sum()*ds)
        mom.append(((cs*2/3*chord**3 + sn*(s - sg)*area)*ds).sum())
    area = np.gradient(np.array(vol), depths)
    return area, np.gradient(np.array(mom), depths)/np.maximum(area, 1e-9)


def capsule(R, a_max, cone, height):
    """Profile of a spherical cap with a cone above it. Stations count from the lowest point of the cap."""
    sag = R - math.sqrt(R*R - a_max*a_max)
    cap = [(R*(1 - math.cos(u)), R*math.sin(u)) for u in np.linspace(0, math.asin(a_max/R), 60)]
    return cap + [(height, max(a_max - (height - sag)*math.tan(cone), 0.01))]


WET = {}


def splash(M, V, R, a_max, tilt_deg=0.0, w=1.15, rho=1025.0, I=None, sg=0.0, U=0.0, cone=0.0, height=None, dt=5e-5):
    """Added-mass (momentum) impact of a capsule. w = 1 von Karman, w = 1.5 Wagner. Flat, or tilted when I is given.
    Returns the peak along the axis in g and its time."""
    tilt, U = math.radians(abs(tilt_deg)), min(U, 0.55*V)
    if I is None:                        # flat: the water plane is a circle, and the force passes through the center of mass
        z = np.linspace(0, 1.0, 4001)
        area, arm = np.pi*np.minimum(2*R*z, a_max**2), 0*z
        I = 1e30
    else:
        key = (R, a_max, cone, height, tilt, sg)
        if key not in WET:
            z = np.linspace(0, 0.5, 251)
            WET[key] = (z, *wet_plane(capsule(R, a_max, cone, height), tilt, sg, z))
        z, area, arm = WET[key]
    ma = np.maximum.accumulate(4/3*rho*(np.maximum(area, 0)/np.pi)**1.5)
    dz = z[1]
    ma, dm, arm, area = (q.tolist() for q in (ma, np.gradient(ma, z), arm, area))
    dep, v, turn, t, pk, tp = 0.0, V, 0.0, 0.0, 0.0, 0.0
    while t < 0.6 and v > 0.05:
        i = min(int(w*dep/dz), len(z) - 2)
        f = min(w*dep/dz - i, 1.0)
        m, g, x, A = (q[i] + f*(q[i + 1] - q[i]) for q in (ma, dm, arm, area))
        vc = v + turn*x
        if vc <= 0:
            break
        push = w*g*(vc*vc + U*U) + (0.5*rho*A*vc*vc if g <= 0 else 0.0)
        F = (push + m*9.81)/(1 + m*(1/M + x*x/I))
        if F/M*math.cos(tilt) > pk:
            pk, tp = F/M*math.cos(tilt), t
        elif F/M*math.cos(tilt) < 0.5*pk:
            break
        v += dt*(9.81 - F/M)
        turn -= dt*F*x/I
        dep += vc*dt
        t += dt
    return pk/G0, tp


for V in (8.5, 9.5, 11.0):
    a, b, c = (splash(5300, V, 4.69, 1.95, w=w) for w in (1.0, 1.5, 1.15))
    show(f"Apollo command module flat at {V} m/s: von Karman / Wagner / w = 1.15", f"{a[0]:.1f} / {b[0]:.1f} / {c[0]:.1f} g")
for M, V, R, a_max in ((1051, 8.9, 2.03, 0.946), (9300, 8.0, 6.04, 2.51), (916, 8.3, 2.03, 0.946)):
    a, b, c = (splash(M, V, R, a_max, w=w)[0] for w in (1.0, 1.5, 1.15))
    show(f"{M} kg, {V} m/s, base radius {a_max} m, no bag: the two rules / w = 1.15", f"{a:.1f}, {b:.1f} / {c:.1f} g")
    show("  the same, sideways at 0.55 of the fall or faster; and on a wave that rises at 1.3 m/s",
         f"{splash(M, V, R, a_max, U=V)[0]:.1f} g; {splash(M, V + 1.3, R, a_max, U=V + 1.3)[0]:.1f} g")
# Drops of a capsule onto water by NASA Langley, oracles/seat/water_drops.csv
SEAT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "oracles", "seat")
DROPS = {"full": (975.0, 732.0, 0.710, 1025.0), "model": (1035.0, 611.0, 0.640, 1000.0)}
ratio = []
with open(os.path.join(SEAT, "water_drops.csv"), encoding="utf-8") as f:
    for row in csv.DictReader(q for q in f if q[0] != "#"):
        tilt, down, side, peak = (float(row[k]) for k in ("tilt_deg", "down_mps", "sideways_mps", "peak_g"))
        M, I, sg, rho = DROPS[row["scale"]]
        got = splash(M, down, 3.200, 1.067, tilt, 1.15, rho, I, sg, side, math.radians(14.5), 3.200)[0]
        still = splash(M, down, 3.200, 1.067, tilt, 1.15, rho, I, sg, 0.0, math.radians(14.5), 3.200)[0]
        ratio.append((abs(tilt), side, row["scale"], math.log(got/peak), math.log(still/peak)))
for name, ok in (("flat, straight down", lambda q: q[0] < 4.5 and q[1] == 0), ("flat, 65 deg path", lambda q: q[0] < 4.5 and q[1] > 0),
                 ("5 to 8 deg", lambda q: 4.5 < q[0] < 8), ("17 to 21 deg", lambda q: 15 < q[0] < 22),
                 ("23 to 27 deg", lambda q: 22 < q[0] < 28), ("33 to 38 deg", lambda q: q[0] > 30)):
    e = [q[3] for q in ratio if ok(q)]
    case("SRF-V12", f"capsule drops onto water, computed over measured, {name}, {len(e)}", math.exp(sum(e)/len(e)), 1.0, 0.20, fit=True)
    e = [q[4] for q in ratio if ok(q)]
    show("  the same without the sideways term", f"{math.exp(sum(e)/len(e)):.2f}")
for scale in DROPS:
    e = [q[3] for q in ratio if q[2] == scale]
    show(f"{len(e)} drops, {scale}: mean ratio, scatter", f"{math.exp(sum(e)/len(e)):.2f}, {100*math.sqrt(sum(x*x for x in e)/len(e)):.0f}%")


def righting(prof, vol, sg, eg, tilts, n=240):
    """Hull of revolution floating with displaced volume vol. prof: (station, radius) from the base. sg, eg: center of
    mass along the axis and across it, toward the side that goes down. Returns righting levers at the given tilts (rad)."""
    xs = np.array([q[0] for q in prof]); rs = np.array([q[1] for q in prof])
    ds = (xs[-1] - xs[0])/n
    s = xs[0] + (np.arange(n) + 0.5)*ds
    r = np.maximum(np.interp(s, xs, rs), 1e-6)
    out = []
    for th in tilts:
        sn, cs = math.sin(th), math.cos(th)
        sn = math.copysign(max(abs(sn), 1e-4), sn if sn else 1.0)
        lo, hi = -2*(xs[-1] + rs.max()), 2*(xs[-1] + rs.max())
        for _ in range(48):                                  # height of the water plane, by bisection on the volume
            h = 0.5*(lo + hi)
            d = np.clip((s*cs - h)/abs(sn), -r, r)
            A = r*r*np.arccos(d/r) - d*np.sqrt(r*r - d*d)
            lo, hi = (h, hi) if A.sum()*ds < vol else (lo, h)
        mom = 2/3*(r*r - d*d)**1.5*math.copysign(1.0, sn)    # first moment of each wetted segment, toward the low side
        xb = (((A*s).sum()*sn + mom.sum()*cs)*ds)/vol
        out.append(xb - (sg*sn + eg*cs))
    return np.array(out)


def rest_attitudes(prof, vol, sg, eg, step=1.0):
    """Tilts (degrees) at which the hull floats stably: the lever passes from below zero to above it."""
    t = np.arange(-180 + step/2, 180 + step, step)
    gz = righting(prof, vol, sg, eg, np.radians(t))
    return [t[i] - step*gz[i]/(gz[i+1] - gz[i]) for i in range(len(t) - 1) if gz[i] < 0 <= gz[i+1]]


def boundary(prof, vol, eg, test, lo, hi):
    """Height of the center of mass at which test(attitudes) changes from true (low) to false (high)."""
    for _ in range(12):
        m = 0.5*(lo + hi)
        lo, hi = (m, hi) if test(rest_attitudes(prof, vol, m, eg, 2.0)) else (lo, m)
    return 0.5*(lo + hi)


R_, H_ = 1.0, 3.0                                            # upright cylinder, relative density 0.5: closed form
gz_ = righting([(0, R_), (H_, R_)], math.pi*R_*R_*1.5, 0.6, 0.0, [math.radians(1.0)])[0]
case("SRF-V20a", "floating cylinder: righting lever at 1 deg", gz_,
     (0.75 + R_*R_/(4*1.5)*(1 + 0.5*math.tan(math.radians(1.0))**2) - 0.6)*math.sin(math.radians(1.0)), 0.01, "m")
# Outlines and zones read from figure 3 of NASA TN D-7081 (inches): models of the Apollo command module at 9,000 lb.
cap = [(184.8 - math.sqrt(184.8**2 - q*q), q) for q in range(0, 72, 4)]
OUT = [(a*INCH, b*INCH) for a, b in cap + [(20.0, 77.3), (85, 39), (85.01, 15), (118.7, 15), (126.5, 0)]]
INN = [(a*INCH, b*INCH) for a, b in ((5.4, 0), (7, 25), (15, 59), (46, 61), (84.7, 36), (84.71, 13.5), (118.7, 13.5), (126, 0))]
VOL = 9000*LB/1000.0
up = lambda a: any(abs(q) < 90 for q in a)
only_up = lambda a: all(abs(q) < 90 for q in a)
FLOAT = (("outer shape, centered: lowest center of mass that floats inverted", OUT, 0.0, only_up, 26.0),
         ("outer shape, 40 in off center: the same", OUT, 40.0, only_up, 35.4),
         ("outer shape, 10 in off center: highest that floats upright", OUT, 10.0, up, 68.0),
         ("outer shape, 20 in off center: the same", OUT, 20.0, up, 44.6),
         ("pressure vessel, centered: lowest that floats inverted", INN, 0.0, only_up, 36.5),
         ("pressure vessel, 40 in off center: the same", INN, 40.0, only_up, 41.0))
for what, prof, off, test, pub in FLOAT:
    case("SRF-V20c" if test is up else "SRF-V20b", what, boundary(prof, VOL, off*INCH, test, 0.1, 3.0), pub*INCH, 0.10, "m", kind="abs")


def land_cap(M, V, Rb, a_max, soil, g=G0, dt=1e-5):
    """Blunt base pressed into SRF-M2 soil: the area is that of the cap at the present depth. Returns peak g and depth."""
    kc, kphi, n, rho = soil
    z, v, pk = 0.0, V, 0.0
    while v > 0:
        area = min(math.pi*(2*Rb*z - z*z), math.pi*a_max**2)
        b = max(math.sqrt(area/math.pi), 1e-3)
        f = area*((kc/b + kphi)*z**n + rho*v*v)
        pk = max(pk, f/M)
        v += (g - f/M)*dt
        z += v*dt
    return pk/G0, z


for nm, soil in (("dry sand", (990, 1.528e6, 1.1, 1600)), ("bare soil or grass", (5270, 1.515e6, 0.7, 1500)), ("wet clay", (13190, 692.2e3, 0.5, 1700))):
    q = land_cap(1051, 8.9, 2.03, 0.946, soil)
    show(f"Mercury-size capsule without a bag on {nm}, 8.9 m/s: peak, depth", f"{q[0]:.0f} g, {q[1]:.2f} m")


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
    vs = [f"{float(v_trip(math.radians(a), mass, i_tip, rf, h, g, n_leg)):.2f}" for a in (0, 5, 10, 15)]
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
case("SRF-V8", "Philae first hop, 0.325 m/s vertical part of 0.38 m/s", t_hop/60, 111.0, 0.20, "min", fit=True)
show("same hop with the whole 0.38 m/s outward", hop(0.38, GM67P, R67P)[0]/60, "min")
show("height of that hop", top, "m")
show("escape speed at 2.4 km", math.sqrt(2*GM67P/R67P), "m/s")

m_or, a_tag = 1391.0, 0.08                    # spacecraft mass and head footprint [5]
p0 = m_or*0.004/0.7/a_tag
show("Bennu: soil pressure from the first 0.7 s of contact", p0, "Pa")
show("Bennu: time to stop at that pressure alone", 0.10/(p0*a_tag/m_or), "s")
A_BACK = 0.40/24.0                            # back-away burn: 0.40 m/s [14] over 24 s from 6 s after contact [13], taken as even


def bennu(a_soil):
    z, v, t = 0.0, 0.10, 0.0
    while v > 0:
        v -= (a_soil + (A_BACK if t >= 6.0 else 0.0))*1e-4
        z += v*1e-4
        t += 1e-4
    return t, z


t_rev, z_rev = bennu(p0*a_tag/m_or)
show("Bennu: with no soil resistance, reversal time and depth", "%.1f s, %.2f m" % bennu(0.0))
# The burn inputs are the published ones, but this comparison was set up after the numbers were known: a fit at best.
case("SRF-V9a", "Bennu: time from contact to reversal (reported: nine seconds)", t_rev, 9.0, 0.02, "s", fit=True)
case("SRF-V9b", "Bennu: deepest point (reported: nearly half a meter)", z_rev, 0.488, 0.10, "m")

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
case("SRF-V10a", "soft-capture peak load, 25 t at 0.10 m/s (ring values Tuned)", f, (0.0, 6500.0), 0.0, "N", "range", fit=True)
case("SRF-V10b", "soft-capture stroke, elastic closed form v sqrt(mu/k)", soft_capture(m1, m2, 0.10, 2e4, 0.0, t_end=2.0)[1], 0.10*math.sqrt(mu/2e4), 1e-6, "m")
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

head("SRF-M14 dust carried in")
for nm, a_suit, a_tool in (("Moon", 0.10, 0.02), ("Mars", 0.02, 0.005)):
    m_in = 2*a_suit + 1.0*a_tool
    show(f"{nm}: two suits and 1 m2 of tools, no cleaning, per airlock cycle", m_in, "kg")
    show(f"   after brushing (half removed); over 60 cycles", f"{0.5*m_in:.3f} kg; {60*0.5*m_in:.1f} kg")

head("SRF-M15 plain surface of a world that is not yet landable")
plain = dict(b=0.47, mu=0.4, kb=1e9, p=1.0, plow=0.0)      # kb, p and plow are used only on the tilted plane of the first case
m, inert = LM_FULL
a10, hd = np.full(8, math.radians(10.0)), np.linspace(0, 2*math.pi, 8, endpoint=False)
down = np.zeros((8, 3)) + [0, 0, -1.0]
one = touchdown(m, inert, lm_geometry(), LM_GEAR, G_MOON, a10, plane_velocity(a10, 0*a10, 0*a10 + 1.0), upright_on_slope(a10, hd),
                np.zeros((8, 3)), plain, 3.0, locked=True)
two = touchdown(m, inert, lm_geometry(), LM_GEAR, G_MOON, 0*a10, down, upright_on_slope(0*a10, hd), np.zeros((8, 3)), plain, 3.0, locked=True,
                ground=lambda k, x, y: -math.tan(math.radians(10.0))*x)
case("SRF-V21a", "10 deg slope given as heights against the same slope as a plane: longest slide", two["skid"].max(), one["skid"].max(), 0.02, "m")
print(f"          the far foot at the first touch, vehicle upright on 5 and 10 deg: {2*LM_RF*math.tan(math.radians(5)):.2f} and "
      f"{2*LM_RF*math.tan(math.radians(10)):.2f} m above the ground")
al = np.radians(np.arange(19.5, 24.6, 0.5))
n = len(al)
r = touchdown(m, inert, lm_geometry(), LM_GEAR, G_MOON, al, np.zeros((n, 3)), qmul(np.zeros((n, 4)) + [1.0, 0, 0, 0], qax([0, 0, 1], np.full(n, math.pi/4))),
              np.zeros((n, 3)), plain, 6.0, locked=True)
goes = r["v"][:, 0] > 1e-3
case("SRF-V21b", "steepest slope on which it stays where it was put", math.degrees(al[int(np.argmax(goes))]) - 0.25, math.degrees(math.atan(0.4)), 0.5, "deg", "abs")


def crater(x, depth):
    """Height of a crater of that depth at x rim radii: bowl and outer slope of SRF-M1, with the lip rounded from 0.75 to 1.25 (SRF-M15)."""
    lo, hi, w = 0.75, 1.25, 0.5
    t = np.clip((x - lo)/w, 0, 1)
    h0, h1, s0, s1 = lo*lo - 0.8, 0.2*(27/hi**3 - 1)/26, 2*lo*w, -0.2*81/hi**4/26*w
    lip = h0*(2*t**3 - 3*t*t + 1) + s0*(t**3 - 2*t*t + t) + h1*(3*t*t - 2*t**3) + s1*(t**3 - t*t)
    return depth*np.where(x < lo, x*x - 0.8, np.where(x > hi, 0.2*np.maximum(27/np.maximum(x, 1)**3 - 1, 0)/26, lip))


def generated(unit, d_grid, n_oct, n, seed, d_min=None):
    """Ground of SRF-M1 for n landings: a mean slope from the measured grid, n_oct octaves of detail below it, and craters from d_min to
    twice the grid's spacing, drawn at random in a square of 500 m around each landing. No crater reaches further than 1.5 times its
    width, so the sum over all of them is what the tiles of SRF-M1 give."""
    rng = np.random.default_rng(seed)
    s20, hurst = {"mare": (4.0, 0.8), "highland": (10.0, 0.95)}[unit]
    sg = math.tan(math.radians(s20))*(d_grid/20.0)**(hurst - 1)
    ox, oy, gx, gy = rng.uniform(0, 1e5, n), rng.uniform(0, 1e5, n), rng.normal(0, sg, n), rng.normal(0, sg, n)
    if d_min:
        many = int(500**2*0.079/d_min**2)
        D = d_min*rng.uniform((d_min/(2*d_grid))**2, 1, (n, many))**-0.5
        cx, cy = rng.uniform(-250, 250, (n, many)), rng.uniform(-250, 250, (n, many))
        depth = D*(0.05 + 0.15*rng.uniform(0, 1, (n, many))**3)

    def height(k, x, y):
        z = gx[k]*x + gy[k]*y + detail(x + ox[k], y + oy[k], d_grid, hurst, AMP[hurst]*sg*d_grid, n_oct)
        return z + crater(np.hypot(x[..., None] - cx[k], y[..., None] - cy[k])/(D[k]/2), depth[k]).sum(-1) if d_min else z
    return height


def crater_slope(base, d_grid=59.0, n=8000, seed=3):
    """rms slope over a baseline from the craters of SRF-M1 alone, drawn class by class around n places."""
    rng, z, D_k = np.random.default_rng(seed), np.zeros((n, 2)), 0.5
    while D_k < 2*d_grid:
        top = min(2*D_k, 2*d_grid)
        half = base/2 + 1.5*top
        lane = np.repeat(np.arange(n), rng.poisson(0.079*(D_k**-2 - top**-2)*2*half*3*top, n))
        cx, cy = rng.uniform(-half, half, len(lane)), rng.uniform(-1.5*top, 1.5*top, len(lane))
        D = D_k/np.sqrt(1 - (1 - (D_k/top)**2)*rng.random(len(lane)))
        depth = D*(0.05 + 0.15*rng.random(len(lane))**3)
        for j in (0, 1):
            r_ = np.hypot(cx - (j - 0.5)*base, cy)/(D/2)
            np.add.at(z[:, j], lane, depth*np.where(r_ < 1, r_*r_ - 0.8, 0.2*np.maximum(27/np.maximum(r_, 1)**3 - 1, 0)/26))
        D_k *= 2
    return math.degrees(math.atan(np.sqrt(np.mean(((z[:, 1] - z[:, 0])/base)**2))))


mare = lambda base: math.degrees(math.atan(math.tan(math.radians(4.0))*(base/20)**-0.2))
show("rms slope of craters alone on a 59 m grid, over 2, 5, 10 and 20 m", ", ".join(f"{crater_slope(b):.1f}" for b in (2, 5, 10, 20)), "deg")
show("   slope law of lunar mare", ", ".join(f"{mare(b):.1f}" for b in (2, 5, 10, 20)), "deg")

px = 100*2*20.0*math.tan(math.radians(30.0))/1080           # one pixel at 20 m, view 60 deg tall at 1080p, cm
turn = np.linspace(0, 2*math.pi, 24, endpoint=False)
rim = 0.47*np.stack([np.cos(turn), np.sin(turn)], -1)
with np.errstate(over="ignore"):
    for ident, unit in (("SRF-V21c", "mare"), ("SRF-V21d", "highland")):
        gr, rng, at = generated(unit, 59.0, 4, 1500, 11, 16.0), np.random.default_rng(3), (1500, 40)
        lane, x, y = np.broadcast_to(np.arange(1500)[:, None], at), rng.uniform(-60, 60, at), rng.uniform(-60, 60, at)
        h0, nn = pad_plane(gr, lane, x, y, 0.47)
        off = 100*np.max([np.abs(h0 - (nn[..., 0]*u + nn[..., 1]*w)/nn[..., 2] - gr(lane, x + u, y + w)) for u, w in rim], 0)
        off = off[nn[..., 2] > math.cos(math.radians(18.0))]
        show(f"{unit}: ring of 0.47 m radius on {len(off)} places under 18 deg: middle and largest gap", f"{np.median(off):.2f}, {off.max():.2f}", "cm")
        show(f"{unit}: places worse than one pixel", f"{(off > px).sum()}")
        case(ident, f"{unit}, finest lattice 7.4 m: gap under that ring, all but 1 place in 1,000", np.percentile(off, 99.9), (0.0, px), 0.0, "cm", "range")
    for unit, n_oct, d_min in (("mare", 4, 16.0), ("highland", 4, 16.0), ("mare", 10, None)):
        n = 24
        gr = generated(unit, 59.0, n_oct, n, 5, d_min)
        r = touchdown(m, inert, lm_geometry(), LM_GEAR, G_MOON, np.zeros(n), np.zeros((n, 3)) + [0, 0, -1.0],
                      upright_on_slope(np.zeros(n), np.linspace(0, 6, n)), np.zeros((n, 3)), plain, 8.0, ground=gr)
        X, on, lane = r["X"], r["on"], np.broadcast_to(np.arange(n)[:, None], (n, 4))
        rest = (np.sqrt(dot(r["v"], r["v"])) < 1e-3)[:, None] & on
        under = [X[..., 2] - (r["nn"][..., 0]*u + r["nn"][..., 1]*w)/r["nn"][..., 2] - gr(lane, X[..., 0] + u, X[..., 1] + w) for u, w in rim]
        off = 100*np.abs(np.array(under))[:, rest]
        lone = 100*(X[..., 2] - gr(lane, X[..., 0], X[..., 1]))[(np.sqrt(dot(r["v"], r["v"])) < 1e-3)[:, None] & ~on]
        name = f"{unit}, finest lattice {59.0/2**(n_oct - 1):.2g} m"
        show(f"{name}: landings at rest of {n}", float(rest.any(1).sum()))
        show(f"{name}: feet that bear / fourth feet in the air", f"{rest.sum()} / {len(lone)}")
        if len(lone):
            show(f"{name}: middle and largest height of those in the air", f"{np.median(lone):.0f}, {lone.max():.0f}", "cm")
        show(f"{name}: edge of a bearing pad off the ground, middle and largest", f"{np.median(off.max(0)):.1f}, {off.max():.1f}", "cm")


slow = touchdown(m, inert, lm_geometry(), LM_GEAR, 0.0057, np.zeros(1), np.array([[0, 0, -0.3]]), upright_on_slope(np.zeros(1), 0.3),
                 np.zeros((1, 3)), plain, 3.0)
show("on Phobos, arriving at 0.3 m/s: speed away from the ground", float(slow["v"][0, 2]), "m/s")
show("   time until it is back", 2*float(slow["v"][0, 2])/0.0057, "s")


def rims(rim, mass, inertia, alpha, axis, v0=0.0, n_pt=72, crush=6.4e3, mu=0.4, g=G_MOON, t_end=20.0, dt=1e-3, roll=0.0):
    """A rigid body on round rims, each given by its height on the axis and its radius, let go on a rigid slope: the hull points of
    SRF-M3. x points downhill, z along the normal, and the axis of the body starts along `axis`. New contacts are looked for at the
    lowest place, the one on either side of it and 8 spread evenly. `roll` is the speed at which it already rolls
    downhill. Returns the speed at the end, the deepest dip, the deepest dent and the time at which it leaned 40 deg, if it did."""
    turn = np.arange(n_pt)*2*math.pi/n_pt
    P = np.concatenate([np.stack([rr*np.cos(turn), rr*np.sin(turn), np.full(n_pt, h)], 1) for h, rr in rim])
    I, up = np.array(inertia, float), np.array([-math.sin(alpha), 0, math.cos(alpha)])
    far = 1 + (((P**2).sum(1)[:, None] - P**2).max(0)*mass/I).max()
    c = np.array(axis, float)
    b = np.cross([0, 1.0, 0] if abs(c[1]) < 0.9 else [1.0, 0, 0], c)
    b /= np.linalg.norm(b)
    Q = np.stack([b, np.cross(c, b), c], 1)
    x, v, w = np.array([0, 0, 1e-6 - (P@Q.T)[:, 2].min()]), -v0*up + [roll, 0, 0], np.array([0, roll/rim[0][1], 0])
    on, A, dent, dip = np.zeros(len(P), bool), np.zeros_like(P), np.zeros_like(P), 0.0
    ninth, leans = np.arange(len(P)) % n_pt % (n_pt//8) == 0, abs(c@up) > 0.5
    for i in range(int(t_end/dt)):
        r = (P + dent)@Q.T
        X, V = x + r, v + np.cross(w, r)
        low = round(math.atan2(-Q[2, 1], -Q[2, 0])*n_pt/(2*math.pi))
        look = on | ninth
        for j in range(len(rim)):
            look[[j*n_pt + (low + k) % n_pt for k in (-1, 0, 1)]] = True
        new = look & ~on & (X[:, 2] < 0)
        A[new] = X[new]                                        # where it is found, or the spring would start loaded
        on = (on | new) & (X[:, 2] <= A[:, 2])
        n = max(on.sum(), 1)
        ku = min(crush/0.01, 0.04*mass/(n*dt*dt*far))
        cu = math.sqrt(ku*mass/n)                              # 0.5 of critical on each place's part of the mass
        Kg = ku + cu/dt
        F = np.where(on[:, None], ku*(A - X) - cu*V, 0)
        N0 = np.maximum(F[:, 2], 0)
        N = N0.copy()
        for j, (h, rr) in enumerate(rim):                      # each run of neighbors bears one load for each chord that fits into it
            here = on[j*n_pt:(j + 1)*n_pt]
            start = 0 if here.all() else int(np.argmin(here))
            order = (np.arange(n_pt) + start) % n_pt
            edge = np.flatnonzero(np.diff(np.concatenate([[0], here[order].astype(int), [0]])))
            for lo, hi in zip(edge[::2], edge[1::2]):
                gaps = n_pt if hi - lo == n_pt else hi - lo - 1
                bears = crush*max(1.0, gaps*2*math.pi*rr/n_pt/(2*math.sqrt(2*rr*0.01)))
                run = order[lo:hi] + j*n_pt
                N[run] *= min(1.0, bears/max(N[run].sum(), 1e-9))
        dent += np.outer((N0 - N)/Kg, Q[2])                    # what is too much dents the hull along the normal
        T = F[:, :2]
        size = np.hypot(T[:, 0], T[:, 1])
        keep = np.where(size > mu*N, mu*N/np.maximum(size, 1e-30), 1.0)[:, None]
        A[:, :2] -= (1 - keep)*T/Kg
        F = np.concatenate([keep*T, N[:, None]], 1)
        v = v + (F.sum(0)/mass - g*up)*dt
        wb = Q.T@w
        w = Q@(wb + (Q.T@np.cross(r, F).sum(0) - np.cross(wb, I*wb))/I*dt)
        x = x + v*dt
        a = np.linalg.norm(w)*dt
        if a > 0:
            K = np.cross(np.eye(3), w/np.linalg.norm(w))
            Q = (np.eye(3) + math.sin(a)*K + (1 - math.cos(a))*K@K)@Q
        dip = max(dip, -(x + (P + dent)@Q.T)[:, 2].min())
        if leans and Q[:, 2]@up < math.cos(math.radians(40.0)):
            return np.linalg.norm(v), dip, np.linalg.norm(dent, axis=1).max(), i*dt
    return np.linalg.norm(v), dip, np.linalg.norm(dent, axis=1).max(), None


a5, a12, tank = math.radians(5.0), math.radians(12.0), ([(-1.5, 1.83), (1.5, 1.83)], 5000.0, (15000.0, 15000.0, 0.9*5000*1.83**2))
smooth = lambda a: G_MOON*math.sin(a)*20/1.9
for n_pt in (8, 16, 72):
    v5, dip, dent, _ = rims(*tank, a5, (0, 1.0, 0), n_pt=n_pt)
    print(f"          5 t tank of 1.83 m radius on its side, {n_pt} places: after 20 s on 5 deg {v5:.2f} m/s, {100*v5/smooth(a5):.0f}% of a smooth one, "
          f"dips by {100*dip:.1f} cm, dented by {100*dent:.1f} cm")
case("SRF-V22a", "speed of that tank after 20 s on 12 deg, 72 places", rims(*tank, a12, (0, 1.0, 0))[0], smooth(a12), 0.15, "m/s")
case("SRF-V22b", "deepest dip of its rim into the ground on 5 deg, 72 places", 100*dip, (0.0, px), 0.0, "cm", "range")

show("   the same tank from rest on 0.2 deg: speed after 20 s", rims(*tank, math.radians(0.2), (0, 1.0, 0))[0], "m/s")
show("   the same tank rolling on level ground at 0.3 m/s: part of its speed left after 20 s", 100*rims(*tank, 0.0, (0, 1.0, 0), roll=0.3)[0]/0.3, "%")
gr, rng, at = generated("mare", 59.0, 4, 400, 11, 16.0), np.random.default_rng(5), (400, 20)
lane, x, y, turn = np.broadcast_to(np.arange(400)[:, None], at), rng.uniform(-60, 60, at), rng.uniform(-60, 60, at), np.arange(72)*math.pi/36
with np.errstate(over="ignore"):
    h0, nn = pad_plane(gr, lane, x, y, 0.1)
    for R in (0.5, 1.83, 4.5):
        edge = [(R*math.cos(a), R*math.sin(a)) for a in turn]
        high = 100*np.stack([gr(lane, x + u, y + w) - h0 + (nn[..., 0]*u + nn[..., 1]*w)/nn[..., 2] for u, w in edge])[:, nn[..., 2] > math.cos(math.radians(18.0))]
        gap = high.max(0) - high[::9].max(0)
        show(f"mare, rim of {R:g} m radius: ground at its edge above the plane under its middle, middle and largest", f"{np.median(high.max(0)):.1f}, {high.max():.0f}", "cm")
        show("   of that, not seen by every ninth of 72 places, middle and largest", f"{np.median(gap):.1f}, {gap.max():.0f}", "cm")

show("5 t on a nozzle 1 m across that takes 17 kN, center of mass 3 m up: static limit", math.degrees(math.atan(0.5/3)), "deg")
for name, v0, off, slopes in (("upright at 0.05 m/s", 0.05, 0, (2.0, 2.5)), ("upright at 1 m/s", 1.0, 0, (0.0, 4.0, 5.0)), ("upright at 2 m/s", 2.0, 0, (0.0, 7.0)),
                               ("parallel to the ground at 0.05 m/s", 0.05, 0, (8.0, 8.5)), ("parallel but for 0.3 deg uphill", 0.05, 0.3, (6.0, 6.5))):
    for deg in slopes:
        a, tilt = math.radians(deg), math.radians(off if "par" in name else deg)
        _, _, dent, gone = rims([(-3.0, 0.5)], 5000.0, (16000.0, 16000.0, 2000.0), a, (-math.sin(tilt), 0, math.cos(tilt)), v0=v0, crush=17e3)
        show(f"   {name} on {deg:g} deg: {'topples' if gone else 'stands'}, rim dented by", 100*dent, "cm")

n_miss = sum(not k[-1] for k in results)
n_fit = sum(k[-1] and k[-2] for k in results)
print(f"\n{len(results)} comparisons: {len(results)-n_miss-n_fit} PASS, {n_fit} FIT, {n_miss} MISS, {time.time()-T0:.1f} s")
