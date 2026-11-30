"""A plate's scale: **predicted from its mass and diameter, then checked** — never fitted to
the lines, because this measures that it cannot be.

DESIGN.md §1.3 plans to make `E` "the one FITTED elastic constant, from the identified lines
below 1.5 kHz". This tool was written to do that and found it cannot be done, for a reason that
is arithmetic rather than a matter of care:

* the exact Rayleigh-Ritz ladder's **trusted** members are the `(m,0)` family,
  `1 : 2.327 : 4.091 : 6.283 : 8.896` (the `(0,s)` and `(1,s)` families are not trusted — a
  clamped centre lowers them 43–87 %);
* for DRSKit's 20-inch, 2 210 g ride those five land at about **17, 39, 68, 104 and 147 Hz**
  — the plate's own `(2,0)` is near **17 Hz**, which the design's own modal density says too
  (87.5 modes a kilohertz puts the first mode around 11 Hz);
* the recordings' identified lines **start at 79 Hz**. So at most one or two trusted members
  are inside the data at all, and a fit to one or two lines out of sixty is not a fit.

Measured, with this tool's own null (the same search over ladders whose ratios are drawn at
random, which keeps the member count and the line density and destroys only the structure):
with the ceiling at 1.5 kHz chance does as well or better **48.5 %** of the time, and even when
the search is allowed up to 3 kHz — where five members fit inside, but only because the grid
was looking in the wrong place — chance still wins **9.5 %** of the time. Sixty-two lines over
four octaves sit 82 cents apart on average, so the nearest line to *any* frequency is 20 cents
away for nothing.

So the scale comes from the two things that were actually measured — the **mass** and the
**diameter** — with `E` at its nominal 100 GPa, and the lines are a **check** in the one region
where they are sparse enough to mean something. That check carries `E`'s own ±5 %, which is
±2.5 % in every frequency, and this prints it.

    python -I plate_scale.py [--art Ride_tip] [--d 20] [--mass 2210] [--e 100]
                             [--rho 8573] [--nu 0.33] [--draws 200] [--fit]

`--fit` runs the old search anyway, with its null beside it, for whoever wants to see the
negative result rather than read about it.
"""
import json
import sys

import numpy as np

DATA = 'F:/projects/cantus-work/tympanum-r43/cymbals/ride-data'
# The exact ladder's (m,0) family: (2,0) (3,0) (4,0) (5,0) (6,0). The only trusted members.
LADDER = [1.0, 2.327, 4.091, 6.283, 8.896]
NAMES = ['(2,0)', '(3,0)', '(4,0)', '(5,0)', '(6,0)']
# omega a^2 sqrt(rho h / D) for the (2,0) mode of a free circular plate (Leissa SP-160).
LAMBDA_20 = 5.253


def lines_under(art, fmax=1.0e9):
    with open(f'{DATA}/partials-{art}.json', encoding='utf-8') as fh:
        d = json.load(fh)
    out = [(float(p['f']), float(p.get('f_spread_hz') or 0.0)) for p in d['partials']]
    return sorted((f, s) for f, s in out if 20.0 < f < fmax)


def predicted(d_inch, mass_g, e_gpa, rho, nu):
    """The `(2,0)` frequency from the geometry, the design's own derivation (§1.3).

    `S = 1.04 pi a^2` (a cymbal is not flat, so its surface is 4 % over the disc's),
    `h = m / rho S`, `D = E h^3 / 12(1 - nu^2)`, `f = lambda / 2 pi a^2 sqrt(D / rho h)`.
    """
    a = 0.0254 * d_inch / 2.0
    s = 1.04 * np.pi * a * a
    h = (mass_g * 1.0e-3) / (rho * s)
    dd = (e_gpa * 1.0e9) * h ** 3 / (12.0 * (1.0 - nu * nu))
    f = LAMBDA_20 / (2.0 * np.pi * a * a) * np.sqrt(dd / (rho * h))
    return f, h, dd


def score(scale, ladder, fs):
    out = []
    for r in ladder:
        want = scale * r
        if want < fs[0] or want > fs[-1]:
            continue
        near = fs[np.argmin(np.abs(fs - want))]
        out.append(abs(1200.0 * np.log2(near / want)))
    if len(out) < 3:
        return None
    return float(np.mean(out)), len(out)


def search(ladder, fs, lo, hi, n=20000):
    best = (1.0e9, 0.0, 0)
    for scale in np.linspace(lo, hi, n):
        s = score(scale, ladder, fs)
        if s and s[0] < best[0]:
            best = (s[0], float(scale), s[1])
    return best


def main(argv):
    art, draws, do_fit = 'Ride_tip', 200, False
    d_inch, mass_g, e_gpa, rho, nu = 20.0, 2210.0, 100.0, 8573.0, 0.33
    i = 0
    while i < len(argv):
        a = argv[i]
        if a in ('--art', '--d', '--mass', '--e', '--rho', '--nu', '--draws'):
            i += 1
            v = argv[i]
            if a == '--art':
                art = v
            elif a == '--d':
                d_inch = float(v)
            elif a == '--mass':
                mass_g = float(v)
            elif a == '--e':
                e_gpa = float(v)
            elif a == '--rho':
                rho = float(v)
            elif a == '--nu':
                nu = float(v)
            else:
                draws = int(v)
        elif a == '--fit':
            do_fit = True
        else:
            print(__doc__)
            return 2
        i += 1

    pairs = lines_under(art)
    fs = np.array([f for f, _ in pairs])
    span = 1200.0 * np.log2(fs[-1] / fs[0])
    print(f'{art}: {len(fs)} identified lines, {fs[0]:.1f} to {fs[-1]:.1f} Hz')
    print(
        f'  {span / len(fs):.0f} cents apart on average, so the nearest line to any '
        f'frequency is ~{span / len(fs) / 4:.0f} cents away by chance'
    )

    f20, h, dd = predicted(d_inch, mass_g, e_gpa, rho, nu)
    print(
        f'\npredicted from the geometry: {d_inch:.0f} in, {mass_g:.0f} g, E {e_gpa:.0f} GPa'
        f'  ->  h {h * 1000:.3f} mm, D {dd:.2f} N m, (2,0) at {f20:.1f} Hz'
    )
    print('  (E +-5 % moves every frequency +-2.5 %)')
    print('\n  the trusted ladder, and what the recordings have nearest:')
    inside = 0
    for r, nm in zip(LADDER, NAMES):
        want = f20 * r
        if want < fs[0]:
            print(f'  {nm} x{r:6.3f} -> {want:7.1f} Hz   under the lowest identified line')
            continue
        inside += 1
        j = int(np.argmin(np.abs(fs - want)))
        near, spread = pairs[j]
        print(
            f'  {nm} x{r:6.3f} -> {want:7.1f} Hz   nearest {near:8.2f} (+-{spread:.2f})'
            f'  {1200.0 * np.log2(near / want):+7.1f} cents'
        )
    print(
        f'\n  {inside} of {len(LADDER)} trusted members are inside the identified range at all.'
    )
    if inside < 3:
        print(
            '  SO THE SCALE IS NOT FITTABLE FROM THESE LINES. It comes from the mass and the\n'
            '  diameter, and the lines can only check it where they are sparse. A plate whose\n'
            '  identified lines begin an octave or two over its own (2,0) carries no ladder.'
        )

    if do_fit:
        lo, hi = fs[0] * 0.8, fs[0] * 4.0
        d, scale, used = search(LADDER, fs, lo, hi)
        print(f'\n--fit: best scale {scale:.3f} Hz, {d:.1f} cents mean, {used} members inside')
        rng = np.random.default_rng(20261130)
        nulls = []
        for _ in range(draws):
            fake = [1.0] + sorted(
                1.0 + (max(LADDER) - 1.0) * rng.random(len(LADDER) - 1)
            )
            s = search(fake, fs, lo, hi, n=2000)
            if s[2] >= 3:
                nulls.append(s[0])
        nulls = np.array(nulls)
        beat = int((nulls <= d).sum())
        print(
            f'  null of {len(nulls)} random ladders: median {np.median(nulls):.1f} cents; '
            f'chance did as well or better in {beat} '
            f'({100.0 * beat / max(1, len(nulls)):.1f} %)'
        )
        print(
            '  and the fitted scale is in the wrong place anyway: the physical (2,0) is at '
            f'{f20:.1f} Hz, not {scale:.1f}.'
        )
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
