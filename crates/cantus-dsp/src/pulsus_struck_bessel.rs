//! Bessel functions of the first kind and their zeros for model 7's heads, by arithmetic
//! alone (the same bits on every machine): Miller's backward recurrence for `J_m(x)` at any
//! `x`, and each order's zeros bracketed from the previous one and closed by bisection.
//! Used when a kit is built, never on the audio thread.

/// `J_0(x) … J_mmax(x)` into `out` (cleared first), by Miller's backward recurrence
/// normalised with `J_0 + 2 Σ J_2k = 1`.
pub(crate) fn bessel_j_all(mmax: usize, x: f64, out: &mut Vec<f64>) {
    out.clear();
    out.resize(mmax + 1, 0.0);
    let ax = x.abs();
    if ax < 1e-12 {
        out[0] = 1.0;
        return;
    }
    // Start well above both the order and the argument (the recurrence is stable downwards).
    let start = 2 * ((mmax.max(ax as usize) + 20 + (ax.sqrt() as usize) * 4) / 2 + 8);
    let (mut jp, mut j) = (0.0f64, 1e-300f64);
    let mut sum = 0.0f64;
    for k in (1..=start).rev() {
        // J_{k-1} = (2k / x) J_k − J_{k+1}
        let jm = 2.0 * k as f64 / ax * j - jp;
        jp = j;
        j = jm;
        if j.abs() > 1e250 {
            j *= 1e-250;
            jp *= 1e-250;
            sum *= 1e-250;
            for o in out.iter_mut() {
                *o *= 1e-250;
            }
        }
        let order = k - 1;
        if order <= mmax {
            out[order] = j;
        }
        if order.is_multiple_of(2) {
            sum += if order == 0 { j } else { 2.0 * j };
        }
    }
    for (m, o) in out.iter_mut().enumerate() {
        *o /= sum;
        // J_m(−x) = (−1)^m J_m(x)
        if x < 0.0 && m % 2 == 1 {
            *o = -*o;
        }
    }
}

/// `J_m(x)`.
pub(crate) fn bessel_j(m: usize, x: f64) -> f64 {
    let mut v = Vec::new();
    bessel_j_all(m, x, &mut v);
    v[m]
}

/// The first positive zero of `J_m′` (`m ≥ 1`): where a rigid wall puts the air's first
/// mode with `m` nodal diameters. It lies between `m` and `J_m`'s first zero.
pub(crate) fn dzero(m: usize) -> f64 {
    let d = |x: f64| {
        let mut v = Vec::new();
        bessel_j_all(m + 1, x, &mut v);
        m as f64 / x * v[m] - v[m + 1]
    };
    let (mut lo, mut hi) = (
        0.5 * m as f64,
        zeros(m, m as f64 + 6.0 + 2.0 * (m as f64).sqrt())[0],
    );
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if d(mid) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The positive zeros of `J_m` below `jmax`, ascending.
pub(crate) fn zeros(m: usize, jmax: f64) -> Vec<f64> {
    let mut out = Vec::new();
    // The first zero of J_m lies above m (and above 2.4 for m = 0); zeros are more than 3
    // apart, so a step of 0.4 never skips one.
    let mut a = if m == 0 { 1.0 } else { m as f64 };
    let mut fa = bessel_j(m, a);
    while a < jmax {
        let b = a + 0.4;
        let fb = bessel_j(m, b);
        if fa * fb < 0.0 {
            let (mut lo, mut hi, mut flo) = (a, b, fa);
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                let fm = bessel_j(m, mid);
                if flo * fm <= 0.0 {
                    hi = mid;
                } else {
                    lo = mid;
                    flo = fm;
                }
            }
            let z = 0.5 * (lo + hi);
            if z < jmax {
                out.push(z);
            }
        }
        a = b;
        fa = fb;
    }
    out
}
