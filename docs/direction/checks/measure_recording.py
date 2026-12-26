#!/usr/bin/env python3
"""Measure a sound recording the way the reference sets do.

Usage:
    python3 measure_recording.py file.wav [--track t0 t1] [--step s] [--quiet t0 t1] [--burn t0 t1] [--tones t0 t1]

The file must be 16-bit PCM WAV. To get one from a published file:
    ffmpeg -i published.m4a -vn -ac 2 -ar 48000 -c:a pcm_s16le file.wav

--track  level over time, in dB relative to full scale, in steps of --step seconds (default 0.5)
--quiet  a stretch of background; prints when the sound first holds 6, 10 and 20 dB above it
--burn   a stretch of steady sound; prints level, peak, crest factor, the skewness and kurtosis of the
         waveform and of its rate of change, how much of it sits at full scale, octave-band levels
         relative to the total, and how far the level wanders
--tones  a stretch to search for narrow tones and for level movement at the rate of speech

"skew(diff)" is the skewness of the rate of change of pressure. It is the statistic that check AUD-04
applies to the game's own sound, and a value near 3 or above means the sound plainly crackles. It is
only meaningful where the recording does not reach full scale, so read "n>=0.999FS" beside it.

Needs Python 3 and numpy. Levels are relative to full scale: no published recording here is calibrated.
"""
import sys, wave, numpy as np
def load(path):
    w = wave.open(path, "rb")
    n, ch, sr, sw = w.getnframes(), w.getnchannels(), w.getframerate(), w.getsampwidth()
    raw = w.readframes(n); w.close()
    assert sw == 2
    x = np.frombuffer(raw, dtype="<i2").astype(np.float64) / 32768.0
    x = x.reshape(-1, ch)
    return x, sr
def db(v): return 10 * np.log10(np.maximum(v, 1e-12))
def skew(d):
    d = d - d.mean(); s = d.std()
    return float((d**3).mean() / (s**3 + 1e-30))
def kurt(d):
    d = d - d.mean(); s = d.std()
    return float((d**4).mean() / (s**4 + 1e-30))
def octave(x, sr):
    N = 8192
    win = np.hanning(N)
    nseg = max(1, (len(x) - N) // (N // 2))
    P = np.zeros(N // 2 + 1)
    for i in range(nseg):
        seg = x[i * N // 2: i * N // 2 + N]
        if len(seg) < N: break
        P += np.abs(np.fft.rfft(seg * win))**2
    f = np.fft.rfftfreq(N, 1 / sr)
    tot = P[1:].sum()
    out = []
    for fc in (31.5, 63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000):
        lo, hi = fc / 2**0.5, fc * 2**0.5
        m = (f >= lo) & (f < hi)
        out.append((fc, db(P[m].sum() / tot)))
    # spectral peak
    sm = np.convolve(P, np.ones(5) / 5, mode="same")
    pk = f[np.argmax(sm[2:]) + 2]
    cent = (f[1:] * P[1:]).sum() / tot
    return out, pk, cent
args = sys.argv[1:]
path = args[0]
def opt(name, n, default=None):
    if name in args:
        i = args.index(name); return [float(v) for v in args[i + 1:i + 1 + n]]
    return default
x, sr = load(path)
dur = len(x) / sr
ch = x.shape[1]
m = x.mean(axis=1)
print(f"file dur={dur:.2f}s sr={sr} ch={ch} peak={np.abs(x).max():.4f} ({20*np.log10(np.abs(x).max()+1e-12):.1f} dBFS)")
if ch == 2:
    l, r = x[:, 0], x[:, 1]
    c = np.corrcoef(l, r)[0, 1] if l.std() > 0 and r.std() > 0 else float('nan')
    print(f"L rms={db((l**2).mean()):.1f} R rms={db((r**2).mean()):.1f} dBFS  L/R corr={c:.3f}  identical={bool(np.array_equal(l, r))}")
step = (opt("--step", 1) or [0.5])[0]
tr = opt("--track", 2) or [0, dur]
n = int(step * sr)
print(f"level track ({step}s steps, dBFS rms of mono mix) from {tr[0]} to {tr[1]}:")
row = []
i0 = int(tr[0] * sr)
k = 0
while i0 + n <= min(len(m), int(tr[1] * sr) + 1):
    seg = m[i0:i0 + n]
    row.append(f"{tr[0] + k*step:6.1f}:{db((seg**2).mean()):6.1f}")
    i0 += n; k += 1
for j in range(0, len(row), 8): print("  " + "  ".join(row[j:j + 8]))
# onset: first 20 ms frame exceeding quiet median + 10 dB, sustained
q = opt("--quiet", 2)
fr = int(0.02 * sr)
nf = len(m) // fr
e = db((m[:nf * fr].reshape(nf, fr)**2).mean(axis=1))
if q:
    base = np.median(e[int(q[0] / 0.02):int(q[1] / 0.02)])
    print(f"quiet floor median {q[0]}-{q[1]}s: {base:.1f} dBFS")
    for thr in (6, 10, 20):
        idx = np.where(e > base + thr)[0]
        idx = [i for i in idx if i * 0.02 >= q[0]]
        # sustained 5 frames
        t = None
        for i in idx:
            if i + 5 < nf and (e[i:i + 5] > base + thr).all(): t = i * 0.02; break
        print(f"  first sustained rise > floor+{thr} dB at t={t}")
b = opt("--burn", 2)
if b:
    for name, sig in (("mono", m),) + ((("L", x[:, 0]), ("R", x[:, 1])) if ch == 2 else ()):
        s = sig[int(b[0] * sr):int(b[1] * sr)]
        clip = (np.abs(s) >= 0.999).sum()       # counted before the mean is removed, or an offset hides it
        s = s - s.mean()
        rms = np.sqrt((s**2).mean()); pk = np.abs(s).max()
        d = np.diff(s)
        near = (np.abs(s) > 0.98 * pk).mean()
        print(f"burn {b[0]}-{b[1]}s [{name}]: rms={20*np.log10(rms+1e-12):.1f} dBFS peak={20*np.log10(pk+1e-12):.1f} dBFS crest={20*np.log10(pk/(rms+1e-12)):.1f} dB  skew(wave)={skew(s):+.3f} kurt(wave)={kurt(s):.2f}  skew(diff)={skew(d):+.3f} kurt(diff)={kurt(d):.2f}  frac>0.98pk={near:.2e} n>=0.999FS={clip}")
    s = m[int(b[0] * sr):int(b[1] * sr)]
    o, pk, cent = octave(s, sr)
    print("octave bands dB re total: " + "  ".join(f"{int(fc) if fc >= 100 else fc}:{v:.1f}" for fc, v in o))
    print(f"spectral peak ~{pk:.0f} Hz, centroid {cent:.0f} Hz")
    # level stability within burn in 0.5 s steps
    nn = int(0.5 * sr); lv = [db((s[i:i + nn]**2).mean()) for i in range(0, len(s) - nn + 1, nn)]
    if lv: print(f"burn level min/max/median in 0.5s steps: {min(lv):.1f}/{max(lv):.1f}/{np.median(lv):.1f} dBFS, first-last drift {lv[-1]-lv[0]:+.1f} dB")
t = opt("--tones", 2)
if t:
    s = m[int(t[0] * sr):int(t[1] * sr)]
    N = 8192; win = np.hanning(N)
    P = np.mean([np.abs(np.fft.rfft(s[i:i + N] * win))**2 for i in range(0, len(s) - N, N // 2)], axis=0)
    f = np.fft.rfftfreq(N, 1 / sr); L = 10 * np.log10(P + 1e-20)
    peaks = []
    for i in range(8, len(f) - 1):
        if f[i] < 40 or f[i] > 12000: continue
        lo = np.searchsorted(f, f[i] / 1.12); hi = np.searchsorted(f, f[i] * 1.12)
        over = L[i] - np.median(L[lo:hi + 1])
        if over > 8 and L[i] >= L[i - 1] and L[i] >= L[i + 1]: peaks.append((f[i], over))
    peaks.sort(key=lambda p: -p[1])
    print(f"tones {t[0]}-{t[1]}s: {len(peaks)} narrow peaks more than 8 dB above their surroundings: " + ", ".join(f"{a:.0f} Hz (+{b:.1f} dB)" for a, b in peaks[:8]))
    nn = int(0.05 * sr); k = len(s) // nn
    ee = db((s[:k * nn].reshape(k, nn)**2).mean(axis=1))
    E = np.abs(np.fft.rfft(ee - ee.mean()))**2; fe = np.fft.rfftfreq(k, 0.05)
    print(f"level in 50 ms steps: spread from 5th to 95th percentile {np.percentile(ee, 95) - np.percentile(ee, 5):.1f} dB, share of its movement at 2 to 8 Hz {E[(fe >= 2) & (fe <= 8)].sum() / E[1:].sum():.2f}")
