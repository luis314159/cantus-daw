//! Model 7's **uneven head**: a real head is not pulled the same at every lug. Its tension
//! is `T₀ (1 + Σ_p ε_p (r/a)^p cos(p θ − φ_p))` — each harmonic of the pull around the hoop
//! reaching inwards as a field set at the edge does — and its modes are then no longer the
//! pure `(m, n)` of the textbook: every one is a mixture, the twins `cos mθ` and `sin mθ`
//! part in frequency (the beating doublets of a recorded drum), and a mode that was all
//! nodal diameters gains a net volume. That volume is what lets the shell's air drive it and
//! a microphone on the axis hear it: on a recorded kick the resonant head's `(1,1)`, `(1,2)`,
//! `(2,2)` … ring for a second ten decibels under the fundamental, though no beater touched
//! that head and a perfect head would keep them silent.
//!
//! All of it happens when the drum is built: the stiffness of the uneven head in the pure
//! modes' basis, `K₀ + E` with `E_cc' = ∫ (δT/T₀) ∇φ_c·∇φ_c' dA`, is brought to its own axes
//! (cyclic Jacobi: arithmetic and square roots alone, the same bits on every machine). The
//! voice then integrates the head's true modes exactly as it does a perfect head's — the
//! stretch, taken as `½ Σ λ_i q_i² / A`, is the uneven head's own, so the energy law holds —
//! and the sound costs nothing more a sample.

use super::bessel;
use crate::math;

/// Points of the radial and the angular quadrature.
const NR: usize = 256;
const NA: usize = 64;

/// A pure mode: its zero `j`, its nodal diameters `m`, and whether it is the sine twin.
pub(crate) type Pure = (f64, u8, bool);

/// The uneven head's own modes over a set of pure ones.
pub(crate) struct Mixed {
    /// Stiffness per unit tension of each (its mass is 1), ascending.
    pub lambda: Vec<f64>,
    /// `u[c * n + i]`: the pure mode `c`'s share in the mode `i` (displacement per unit
    /// modal displacement).
    pub u: Vec<f64>,
    /// The pure mode that leads each.
    pub lead: Vec<usize>,
}

/// `E / T₀` in the pure modes' basis for the harmonics `(p, ε, φ)`: symmetric, `n × n`.
pub(crate) fn stiffness(a: f64, modes: &[Pure], harmonics: &[(usize, f64, f64)]) -> Vec<f64> {
    let n = modes.len();
    let mmax = modes.iter().map(|x| x.1 as usize).max().unwrap_or(0);
    // radial tables: R(r) and dR/dr at the quadrature's radii
    let mut rad = vec![0.0; n * NR];
    let mut drad = vec![0.0; n * NR];
    let mut jv = Vec::new();
    for (c, &(j, m, _)) in modes.iter().enumerate() {
        let m = m as usize;
        for k in 0..NR {
            let x = j * (k as f64 + 0.5) / NR as f64;
            bessel::bessel_j_all(m + 1, x, &mut jv);
            rad[c * NR + k] = jv[m];
            // J_m' = (m / x) J_m − J_{m+1}
            drad[c * NR + k] = (j / a) * (m as f64 / x * jv[m] - jv[m + 1]);
        }
    }
    // angular tables
    let mut cs = vec![0.0; (mmax + 1) * NA];
    let mut sn = vec![0.0; (mmax + 1) * NA];
    for m in 0..=mmax {
        for k in 0..NA {
            let (s, c) = math::sin_cos(std::f64::consts::TAU * (m * k % NA) as f64 / NA as f64);
            cs[m * NA + k] = c;
            sn[m * NA + k] = s;
        }
    }
    let dr = a / NR as f64;
    let da = std::f64::consts::TAU / NA as f64;
    let mut e = vec![0.0; n * n];
    for &(p, eps, phi) in harmonics {
        if eps == 0.0 {
            continue;
        }
        let pert: Vec<f64> = (0..NA)
            .map(|k| math::cos(std::f64::consts::TAU * (p * k % NA) as f64 / NA as f64 - phi))
            .collect();
        let rp: Vec<f64> = (0..NR)
            .map(|k| {
                let x = (k as f64 + 0.5) / NR as f64;
                let mut y = 1.0;
                for _ in 0..p {
                    y *= x;
                }
                y
            })
            .collect();
        for c in 0..n {
            let (_, mc, sc) = modes[c];
            let mc = mc as usize;
            for d in c..n {
                let (_, md, sd) = modes[d];
                let md = md as usize;
                if mc + md != p && mc.abs_diff(md) != p {
                    continue;
                }
                // ∫ pert Θ_c Θ_d dθ and ∫ pert Θ_c' Θ_d' dθ
                let (mut g1, mut g2) = (0.0, 0.0);
                for k in 0..NA {
                    let (tc, dtc) = if sc {
                        (sn[mc * NA + k], mc as f64 * cs[mc * NA + k])
                    } else {
                        (cs[mc * NA + k], -(mc as f64) * sn[mc * NA + k])
                    };
                    let (td, dtd) = if sd {
                        (sn[md * NA + k], md as f64 * cs[md * NA + k])
                    } else {
                        (cs[md * NA + k], -(md as f64) * sn[md * NA + k])
                    };
                    g1 += pert[k] * tc * td;
                    g2 += pert[k] * dtc * dtd;
                }
                g1 *= da;
                g2 *= da;
                if g1.abs() < 1e-12 && g2.abs() < 1e-12 {
                    continue;
                }
                let (mut i1, mut i2) = (0.0, 0.0);
                for k in 0..NR {
                    let r = (k as f64 + 0.5) * dr;
                    i1 += rp[k] * drad[c * NR + k] * drad[d * NR + k] * r;
                    i2 += rp[k] * rad[c * NR + k] * rad[d * NR + k] / r;
                }
                let v = eps * (i1 * g1 + i2 * g2) * dr;
                e[c * n + d] += v;
                if d != c {
                    e[d * n + c] += v;
                }
            }
        }
    }
    e
}

/// The eigenvalues (ascending) and eigenvectors (`v[r * n + i]`: row `r` of vector `i`) of
/// the symmetric `a` (`n × n`, destroyed): cyclic Jacobi.
pub(crate) fn eigen(a: &mut [f64], n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut v = vec![0.0; n * n];
    for i in 0..n {
        v[i * n + i] = 1.0;
    }
    for _sweep in 0..60 {
        let mut off = 0.0;
        let mut diag = 0.0;
        for i in 0..n {
            diag += a[i * n + i] * a[i * n + i];
            for j in i + 1..n {
                off += a[i * n + j] * a[i * n + j];
            }
        }
        if off <= 1e-26 * diag {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                let apq = a[p * n + q];
                if apq == 0.0 {
                    continue;
                }
                let theta = (a[q * n + q] - a[p * n + p]) / (2.0 * apq);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..n {
                    let (akp, akq) = (a[k * n + p], a[k * n + q]);
                    a[k * n + p] = c * akp - s * akq;
                    a[k * n + q] = s * akp + c * akq;
                }
                for k in 0..n {
                    let (apk, aqk) = (a[p * n + k], a[q * n + k]);
                    a[p * n + k] = c * apk - s * aqk;
                    a[q * n + k] = s * apk + c * aqk;
                }
                for k in 0..n {
                    let (vkp, vkq) = (v[k * n + p], v[k * n + q]);
                    v[k * n + p] = c * vkp - s * vkq;
                    v[k * n + q] = s * vkp + c * vkq;
                }
            }
        }
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&x, &y| a[x * n + x].total_cmp(&a[y * n + y]));
    let lambda = order.iter().map(|&i| a[i * n + i]).collect();
    let mut out = vec![0.0; n * n];
    for (to, &from) in order.iter().enumerate() {
        for r in 0..n {
            out[r * n + to] = v[r * n + from];
        }
    }
    (lambda, out)
}

/// The uneven head's modes over the pure `modes` (their masses and their stiffness per unit
/// tension given): `(K₀ + E) u = λ M u`, each `u` with unit mass.
pub(crate) fn mix(
    a: f64,
    modes: &[Pure],
    mass: &[f64],
    k0: &[f64],
    harmonics: &[(usize, f64, f64)],
) -> Mixed {
    let n = modes.len();
    let mut m = stiffness(a, modes, harmonics);
    for c in 0..n {
        m[c * n + c] += k0[c];
    }
    let root: Vec<f64> = mass.iter().map(|x| 1.0 / x.sqrt()).collect();
    for c in 0..n {
        for d in 0..n {
            m[c * n + d] *= root[c] * root[d];
        }
    }
    let (lambda, mut u) = eigen(&mut m, n);
    let mut lead = vec![0; n];
    for i in 0..n {
        let mut best = 0.0;
        for c in 0..n {
            if u[c * n + i].abs() > best {
                best = u[c * n + i].abs();
                lead[i] = c;
            }
        }
    }
    for c in 0..n {
        for i in 0..n {
            u[c * n + i] *= root[c];
        }
    }
    Mixed { lambda, u, lead }
}
