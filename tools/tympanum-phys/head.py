"""Model 7's physics, off line: a two-head drum struck by a mass (round 43, the prototype
the Rust voice is written from and checked against).

The drum (docs/round43/tympanum-plan.md §2):

- two circular membranes, each a set of Bessel modes (m, n) with the air's mass on every mode
  (the less the shorter its wavelength) and one tension that rises with the head's stretch
  (Berger's form: the glide);
- the shell's air between them as a spring on the heads' volume displacement (the m = 0
  modes couple into doublets), with an optional port (a Helmholtz plug of air);
- a beater or stick: a mass that meets the batter head through a Hunt-Crossley contact,
  F = K x^alpha (1 + mu dx/dt), spread over a disc whose radius grows with the compression;
- microphones as the heads' volume acceleration and the acceleration under the mic.

Integration: velocity Verlet at `os` times the output rate (explicit; the prototype checks
its own energy). Units SI.
"""
import numpy as np
from scipy import special

RHO0, C0 = 1.2, 343.0

# DRSKit's kick microphones by the side they stand on. Its "front" (a Shure SM57) is the
# batter side: the stroke reaches it 0.9 ms before the other, as a rarefaction, with 13 dB
# more above 2 kHz; its "back" (an AKG D112) is the resonant side (docs/round43/tympanum.md).
REC = dict(batter='Kdrum_front', resonant='Kdrum_back')


def modes(a, jmax, mmax, r_s, r_mic, d_mic):
    """The Bessel modes (m, n) with j_mn < jmax, m <= mmax (the cosine twin: the one a
    stroke on the theta = 0 radius excites): j, m, the squared norm over pi a^2, the volume
    displacement over pi a^2, the shape at the mic (theta = 0)."""
    js, ms = [], []
    for m in range(mmax + 1):
        n = int(jmax / np.pi) + 4
        z = special.jn_zeros(m, n)
        z = z[z < jmax]
        js += list(z)
        ms += [m] * len(z)
    j, m = np.array(js), np.array(ms)
    o = np.argsort(j)
    j, m = j[o], m[o]
    jm1 = special.jv(m + 1, j)
    norm = np.where(m == 0, jm1 ** 2, 0.5 * jm1 ** 2)
    vol = np.where(m == 0, 2 * special.jv(1, j) / j, 0.0)
    mic = special.jv(m, j * r_mic / a) * np.exp(-j * d_mic / a)
    return j, m, norm, vol, mic


def shape_disc(j, m, a, r_s, r_c):
    """A mode's shape averaged over the contact disc (radius r_c about r_s on theta = 0):
    its value at the centre of the disc times the disc's spatial low-pass 2 J1(k r)/(k r)."""
    k = j / a
    x = np.maximum(k * r_c, 1e-9)
    return special.jv(m, k * r_s) * 2 * special.jv(1, x) / x


class Head:
    def __init__(self, a, sigma, tension, jmax, mmax, r_s, r_mic, d_mic, sides_air, eh, loss):
        self.a, self.T0, self.eh = a, tension, eh
        self.j, self.m, norm, vol, self.mic = modes(a, jmax, mmax, r_s, r_mic, d_mic)
        area = np.pi * a * a
        # The air moving with the head: about rho0 / k a side (a piston's 8a/3pi at the
        # lowest mode, less as the pattern gets finer).
        sig = sigma + sides_air * RHO0 * a / self.j
        self.mass = sig * area * norm
        self.k0 = area * norm * (self.j / a) ** 2  # stiffness per unit tension
        self.S = area * vol
        self.f0 = np.sqrt(self.T0 * self.k0 / self.mass) / (2 * np.pi)
        self.sig = loss(self.f0)
        self.q = np.zeros(len(self.j))
        self.v = np.zeros(len(self.j))
        self.r_s = r_s

    def stretch(self):
        """The head's relative stretch dA / A0 (Berger): half the mean squared slope."""
        return 0.5 * np.dot(self.k0, self.q * self.q) / (np.pi * self.a ** 2)

    def tension(self):
        return self.T0 + self.eh * self.stretch()


class Drum:
    """Batter and resonant heads on one volume of air, a beater on the batter."""

    def __init__(self, p):
        self.p = p
        loss = lambda f: np.interp(np.log(f), np.log(p['loss_hz']), p['loss_sigma'])
        self.b = Head(p['a'], p['sigma_b'], p['T_b'], p['jmax'], p['mmax'], p['r_s'],
                      p['r_mic_b'], p.get('d_mic_b', p['d_mic']), 2.0, p['eh_b'], loss)
        self.r = Head(p['a'], p['sigma_r'], p['T_r'], p['jmax_r'], 0, 0.0, p['r_mic_r'],
                      p.get('d_mic_r', p['d_mic']), 2.0, p['eh_r'], lambda f: p.get('loss_r', 1.0) * loss(f))
        self.V = np.pi * p['a'] ** 2 * p['depth']
        self.kair = RHO0 * C0 * C0 / self.V
        # the port: a plug of air of area Ap and effective length Lp in the resonant head
        self.Ap = np.pi * p['port_r'] ** 2
        self.mp = RHO0 * self.Ap * (p['port_len'] + 1.7 * p['port_r']) if self.Ap > 0 else 1.0
        self.xp = self.vp = 0.0
        nax = p['axial']
        self.wn = np.pi * C0 * np.arange(1, nax + 1) / p['depth']
        self.sgn = (-1.0) ** np.arange(1, nax + 1)
        self.R = np.zeros(nax)
        self.Rv = np.zeros(nax)

    def render(self, v0, seconds, sr=48000, os=4):
        p, b, r = self.p, self.b, self.r
        dt = 1.0 / (sr * os)
        n = int(seconds * sr)
        out = {k: np.zeros(n) for k in ('batter', 'resonant', 'force', 'f01', 'energy')}
        # the beater: position y (into the head positive), speed
        y, vy = 0.0, v0
        mb, K, al, mu = p['m_beater'], p['K'], p['alpha'], p['mu']
        R = p['beater_R']
        on = True
        ph_b0 = shape_disc(b.j, b.m, b.a, b.r_s, p['r_c0'])
        ph = ph_b0
        acc_b = np.zeros_like(b.q)
        acc_r = np.zeros_like(r.q)
        accp = 0.0
        accR = np.zeros_like(self.R)
        F = 0.0
        ttau = p.get('tension_tau', 0.0)
        sb = sr_ = 0.0
        for i in range(n * os):
            # half kick, drift
            b.v += 0.5 * dt * acc_b
            r.v += 0.5 * dt * acc_r
            self.vp += 0.5 * dt * accp
            self.Rv += 0.5 * dt * accR
            b.q += dt * b.v
            r.q += dt * r.v
            self.xp += dt * self.vp
            self.R += dt * self.Rv
            if on:
                y += dt * vy
            # forces
            if ttau > 0.0:
                # the stretch's short-time mean (Avanzini, Marogna & Bank 2012: the tension
                # follows the energy; its double-frequency part left out)
                sb += (b.stretch() - sb) * (dt / ttau)
                sr_ += (r.stretch() - sr_) * (dt / ttau)
                Tb, Tr = b.T0 + b.eh * sb, r.T0 + r.eh * sr_
            else:
                Tb, Tr = b.tension(), r.tension()
            # cavity pressure: batter moving in (+) compresses, resonant moving out (+)
            # and the port's plug moving out (+) release
            Vb = np.dot(b.S, b.q)
            Vr = np.dot(r.S, r.q) + self.Ap * self.xp
            dV = Vb - Vr
            pc = self.kair * dV
            # the axial modes: P_n = 2 kair U_n + R_n, U_n = Vb - (-1)^n Vr; R_n an oscillator
            Un = Vb - self.sgn * Vr
            Pn = 2 * self.kair * Un + self.R
            # ... lossy as a spring with a damper beside it (the loss on the pressure's own
            # rate: none on the column moving with the heads far under its resonance)
            Ud = np.dot(b.S, b.v) - self.sgn * (np.dot(r.S, r.v) + self.Ap * self.vp)
            Pn = Pn + p['axial_loss'] / self.wn * (2 * self.kair * Ud + self.Rv)
            accR = -self.wn ** 2 * Pn
            pb = pc + Pn.sum()
            pr = pc + np.dot(self.sgn, Pn)
            F = 0.0
            if on:
                # the contact disc grows with the compression (Hertz: r^2 = R x)
                u = np.dot(ph, b.q)
                x = y - u
                if x > 0.0:
                    if (i & 15) == 0:
                        rc = min(np.sqrt(R * x) + p['r_c0'], p['r_cmax'])
                        ph = shape_disc(b.j, b.m, b.a, b.r_s, rc)
                        # the face re-seats on the head's mean place under the new disc,
                        # the felt pressed as it was (no energy stored or freed by the change)
                        y = x + np.dot(ph, b.q)
                    xd = vy - np.dot(ph, b.v)
                    F = max(K * x ** al * (1.0 + mu * xd), 0.0)
                elif y < -0.02:
                    on = False
                vy += dt * (-F + p['push']) / mb
            # the losses grow with the stretch (`loss_nl`): what a stretched head hands to its
            # higher modes and to the air faster than a linear head does (the recording's hard
            # stroke falls about 2.5 times as fast as its soft one over the first 100 ms)
            nl = p.get('loss_nl', 0.0)
            lb = 1.0 + nl * (Tb / b.T0 - 1.0)
            lr = 1.0 + nl * (Tr / r.T0 - 1.0)
            acc_b = (-Tb * b.k0 * b.q - b.S * pb + ph * F) / b.mass - 2 * lb * b.sig * b.v
            acc_r = (-Tr * r.k0 * r.q + r.S * pr) / r.mass - 2 * lr * r.sig * r.v
            accp = (self.Ap * pr - p['port_res'] * self.vp) / self.mp
            b.v += 0.5 * dt * acc_b
            r.v += 0.5 * dt * acc_r
            self.vp += 0.5 * dt * accp
            self.Rv += 0.5 * dt * accR
            if i % os == 0:
                k = i // os
                w = p.get('mic_near_b', p['mic_near'])
                out['batter'][k] = -np.dot((1 - w) * b.S / (np.pi * b.a ** 2) + w * b.mic, acc_b)
                w = p.get('mic_near_r', p['mic_near'])
                out['resonant'][k] = (np.dot((1 - w) * r.S / (np.pi * r.a ** 2) + w * r.mic, acc_r)
                                   + p['port_mix'] * accp * self.Ap / (np.pi * r.a ** 2))
                out['force'][k] = F
                out['f01'][k] = np.sqrt(Tb * b.k0[0] / b.mass[0]) / (2 * np.pi)
                A = np.pi * b.a ** 2
                out['energy'][k] = (0.5 * np.dot(b.mass, b.v ** 2) + 0.5 * b.T0 * np.dot(b.k0, b.q ** 2)
                                    + 0.5 * b.eh * A * b.stretch() ** 2
                                    + 0.5 * np.dot(r.mass, r.v ** 2) + 0.5 * r.T0 * np.dot(r.k0, r.q ** 2)
                                    + 0.5 * r.eh * A * r.stretch() ** 2
                                    + 0.5 * self.kair * dV * dV + 0.5 * self.mp * self.vp ** 2)
        return out


# A 22 x 16 inch kick as a first guess (DRSKit's rings at 44 Hz with a second low partial
# at 65-70 Hz): two-ply batter, single-ply resonant head with a port, a felt beater.
KICK = dict(
    a=0.279, depth=0.40,
    sigma_b=0.50, sigma_r=0.26, T_b=900.0, T_r=700.0,
    eh_b=3.5e9 * 0.00036 / (1 - 0.09), eh_r=3.5e9 * 0.00019 / (1 - 0.09),
    jmax=70.0, mmax=10, jmax_r=70.0,
    r_s=0.03, r_mic_b=0.10, r_mic_r=0.08, mic_near=0.5,
    d_mic=0.08, axial=6, axial_loss=0.05,
    port_r=0.06, port_len=0.001, port_res=0.02, port_mix=1.0,
    m_beater=0.11, K=4.0e8, alpha=2.5, mu=0.3, beater_R=0.03, r_c0=0.004, r_cmax=0.03,
    push=0.0,
    loss_hz=[30.0, 60.0, 250.0, 800.0, 2500.0, 8000.0],
    loss_sigma=[4.0, 4.0, 6.3, 16.0, 28.0, 45.0],
)

if __name__ == '__main__':
    import sys
    import soundfile as sf
    outdir = sys.argv[1]
    for name, v0 in (('pp', 0.6), ('mf', 2.5), ('ff', 6.0)):
        d = Drum(dict(KICK))
        print(name, 'modes', len(d.b.j), '+', len(d.r.j), 'f(b) low', np.round(d.b.f0[:6], 1),
              'f(r) low', np.round(d.r.f0[:4], 1))
        o = d.render(v0, 1.2)
        f = o['force']
        on = np.nonzero(f > 0)[0]
        print(f'  contact {(on[-1] - on[0]) / 48.0:.1f} ms, peak F {f.max():.0f} N, '
              f'f01 at 1 ms {o["f01"][48]:.1f}, max {o["f01"].max():.1f}, end {o["f01"][-1]:.1f}; '
              f'energy max {o["energy"].max():.3f} J of {0.5 * KICK["m_beater"] * v0 ** 2:.3f}')
        e = o['energy'][on[-1] + 2:]
        print('  energy rises after contact:', bool(np.any(np.diff(e) > 1e-9 * e.max())))
        for k in ('batter', 'resonant'):
            x = o[k]
            np.save(f'{outdir}/kick-{name}-{k}.npy', x)
            sf.write(f'{outdir}/kick-{name}-{k}.wav', 0.5 * x / (np.abs(x).max() + 1e-12), 48000, 'PCM_24')
        np.save(f'{outdir}/kick-{name}-force.npy', f)
