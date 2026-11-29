# gap-methods

From round 43's design of the cymbals (a workflow of nine agents, 2026-11-28/29: five
gap experiments the verifiers had ranked, three independent designs, one judge).

## What it found

The pseudospectral SAV scheme DOES transfer to a free-edge tapered domed disc, but not the way the brief's question framed it: the released code recovers the Airy function by `xi = -dct_ext(2(Uxx*Uyy - Uxy^2)) / beta_ext**4`, an elementwise division by k^4, so the nonlinearity needs the transform's basis to DIAGONALISE the biharmonic as well as to move between modal and collocation points. A Chebyshev-Fourier disc is therefore not a candidate (Chebyshev is not a biharmonic eigenbasis). The candidate is the plate's own eigenbasis -- verify-theory's Rayleigh-Ritz solver already builds it, taper and dome absorbed into one offline eigenproblem -- with an exact FFT in theta and a dense matmul in r. Counted: 2.74 MFLOP/step on the disc against 1.69 on the rectangle at 1512 modes, i.e. 1.62x, NOT 4.5x. What breaks on a disc is the product-rule proof that f1 = grad V (radial eigenfunctions have no product-to-sum identity), and the fix costs nothing: implement f1 as the exact adjoint A(q)^T psi of the f2 map, same transform count, exact gradient on any basis. The paper's dimensionally odd "omega_ij < f_s" is a typo: the code uses omega < pi f_s (mode frequency below Nyquist) with pre-warping.

The drift does NOT matter spectrally. Measured on the staggered grid as the code does, a correct tensor drifts 0.47 % (control) / 0.55 % (no control) over a 10 s four-strike ring -- the 1.4-11 % figure is largely a half-step comparison artefact (comparing against V(q^n) gives 2.1-2.9 % on the same runs). Band energies with against without the control differ by 0.02 dB rms above 630 Hz, worst 0.07 dB: 20x inside the 1.5 dB bar. So the 2026 control term is an optimisation, and it is not free -- it is the 4 extra transforms of 12 in the released step, +50 % of the nonlinear cost. It does buy stroke-to-stroke glide repeatability (the fourth strike glides 29 cents flatter without it). What belongs in the ADR is not the control term but two tests: the existing passivity test is blind (H conserved to 4e-12 with the correct g, with g x1.7, AND with g = 0), determinism and golden hashes are blind, while g x1.7 moves the 315 Hz band +17.7 dB. A finite-difference gradient test and a bound on psi's drift (< 2 % over 10 s) separate right from wrong by 50-130x.

Cost, with throughput measured on this machine (45.5 GMAC/s peak f32 gemm, 16.8 at transform size, 4.8-18.9 for C x 1500 matvecs): the whole kit is 6197 modes to 16 kHz in FOUR systems, and a physical model costs per PLATE not per stroke -- a 10 s ride on eighths would need ~73 sampled voices and exactly four modelled ones, so cymbal cost is constant over a groove. Fits in real time: the linear modal bank with an exact f32 resonator (0.22 core for the kit), the bank plus an arrest ceiling or band cascade (0.28-0.43), the collision-coupled hat (+0.12 at K=4, +0.51 at the K=64 that "nearly the whole circumference" needs), and -- the only genuine von Karman option that fits -- the sparse-stress reduced form at C=8, OS 1-2: 0.78 to 1.55 core for the kit. Offline: the SAV pseudospectral scheme at a cymbal's mode count (12-31 cores for the kit; its real-time ceiling is 226 modes = a 2.4 kHz top mode in 1.0 core), every FDTD variant (5.7 cores for a flat rectangle, 40+ on a polar disc, where the azimuthal CFL at the clutch hole costs a factor 46 in dt, not the 4.5x generic solve). Model 7's f64 Verlet does not scale: 3.7 cores for the kit LINEAR. An exact modal resonator is the entry ticket.

Both refits came out. Constraining the crash's 500 Hz flux to its neighbours' scaling costs +0.31 dB (Giant Beat) and +0.26 dB (602) -- under the 0.5 dB rule, so the data do NOT distinguish one cascade from two subsystems: do not build the two-subsystem topology. The arrest ceiling alone does NOT reproduce the Giant Beat's band envelopes: 6.31 dB against the fitted cascade's 3.79 and damping-only's 7.82, because 43.9 % of the cells grow more than 3 dB after 15 ms (median +10.8 dB at 6.3 kHz) and a static shape cannot grow. Keep the cascade for transport and the ceiling as the attack's high limit.

## The questions it was given

| question | answer | number | method | confidence | changes |
|---|---|---|---|---|---|
| Does the pseudospectral SAV nonlinearity need the transform to diagonalise the biharmonic, or only to move between modal and collocation points? | BOTH, and the diagonalisation is the load-bearing half. In the released code (src/generators/plate.py, VKPlatePSTD) the Airy function is recovered as `xi = np.negative(self._dct_ext(2.0*(Uxx*Uyy - Uxy*Uxy))) / self._beta_ext**4` -- an elementwise division by k^4, legal only because the DCT-II basis is an eigenbasis of the biharmonic under the chosen in-plane conditions; and the transverse basis must diagonalise the plate operator too, because that is what makes omega = kappa*k^2 and lets the linear part be discretised exactly with the paper's pre-warped omega~, gamma~. A fast transform without diagonalisation turns the phi solve into a linear system, which is the gong FDTD's 72-76 %-of-step problem, not this scheme's. So a Chebyshev-Fourier disc is NOT a candidate. The candidate is the plate's own eigenbasis (free-edge transverse; clamped-type phi = d_n phi = 0 for the Airy; for a tapered plate the eigenbasis of Delta((1/Eh(r))Delta.)), which diagonalises by construction from one offline eigenproblem -- taper and dome included, since thickness variation changes only the linear operators -- with an exact FFT in theta and a dense matmul in r. What does break on a disc is the paper's product-rule proof that f1 = grad_q V (products of cos n*theta are still cosines, products of radial eigenfunctions are not in the basis' span), and with it the exact SAV energy identity. The fix costs nothing: V(q) = (1/4)\|\|k^2.psi\|\|^2 with psi = Lambda^-1 f2(q,q) is an explicit quartic, so grad_q V = A(q)^T psi with A(q): v -> f2(q,v); implement f1 as that adjoint (transpose each stage of the f2 route) instead of as a second collocation evaluation of L(u,phi). Same 8 transform applications each way, exact gradient on any basis. Also settled from the code: the paper's dimensionally odd 'omega_ij < f_s' is a typo -- omega_max = pi*f_s with pre-warping (mode frequency below Nyquist), 2*f_s (omega*T < 2) without. | transform cost on the disc 2.74 MFLOP/step at 1512 modes against 1.69 on the rectangle = 1.62x; radial matmul only 27 % of it; stability omega < pi f_s | Read the paper's extracted text (nonlinear-methods/txt/pseudospectral_fvk.txt sections 3.1-5) and then the released code at github.com/victorzheleznov/fa2026 (src/generators/plate.py, src/utils/sav.py) by targeted WebFetch; derived the adjoint identity by hand; counted the index set from verify-theory's exact eigenvalue table (lam(n,0)~1.34n^2, lam(0,s)~9.07s^2, Weyl N=lam/4) in q3_cost.py. | settled | The crash's top-ranked option is buildable on the real geometry: use the free-edge tapered domed eigenbasis with FFT in theta and a dense radial matmul, not a Chebyshev-Fourier disc. Write f1 as the exact adjoint of f2, not as a second collocation evaluation, and gate it with a finite-difference gradient test. Radial aliasing must be measured -- the 3/2 rule is exact only in theta. |
| Cost one step of the pseudospectral scheme for the plate sizes and mode counts this kit needs, and say what the FDTD fallback costs. | At 1512 modes to 16 kHz (one Giant Beat crash) and the 12 two-dimensional transforms the released code actually makes per step: the SS rectangle costs 1.69 MFLOP/step with FFTs and 3.98 with matmul transforms (M=44, grid 67x67); the free-edge disc costs 2.74 MFLOP/step (n<=68, s<=26, grid 207x40 = 8280), i.e. 1.62x the rectangle, not 4.5x. Converted with the measured throughput that is 131 GFLOP/s per plate = 2.9 core at peak f32 gemm and 7.8 at transform-size gemm, so 12-31 cores for the four-system kit: offline. The real-time ceiling on a disc is 81 modes (top mode ~0.9 kHz) in 0.30 core, 226 modes (~2.4 kHz) in 1.0 core, 831 modes (~8.8 kHz) in 4.0 core -- against the 1500 a cymbal needs at 95 modes/kHz. The paper's own 1027 modes reached 17 kHz only because its kappa = 8 plate has a sparse spectrum. For the fallback, verify-theory's '4.5x a rectangle for a generic polar solve' is the wrong penalty for the wrong reason: taper and dome are AXISYMMETRIC (h = h(r)), so the biharmonic stays separable in theta and an FFT in theta plus one precomputed banded LU per angular harmonic keeps a fast solve. What actually kills a polar FDTD is the azimuthal CFL at the clutch hole: r*dtheta at r = 6 mm with N_theta = 204 is 0.18 mm against the 8.3 mm the stability bound asks -- a factor ~46 in dt, which is exactly the bill Sekiguchi & Samejima's published polar hi-hat pays (480 kHz, >= 40 s/s for two plates). A flat SS rectangular FDTD is 5.70 s/s for the kit at 48 kHz (published, measured); a generic sparse solve on top is 25.7. | disc 2.74 MFLOP/step, 131 GFLOP/s/plate, 2.9-7.8 core/plate, 12-31 core/kit; real-time ceiling 226 modes in 1.0 core; FDTD 5.7 core (rectangle) to 40+ (polar disc) | q3_cost.py: index sets from the eigenvalue asymptotics, transform counts from the released code (8 transforms in _calc_potential with gradient + 4 in the half-step call), flop counts for separable matmul and FFT-based DCT/DST, divided by single-thread f32 gemm throughput measured on this machine at the exact shapes; FDTD figures from nonlinear-methods' reproduction of Bilbao et al. DAFx23 plus my own CFL arithmetic for the polar grid. | likely | The pseudospectral scheme is the right method and is 4-10x too expensive at a cymbal's mode count; the gap is in mode count, not constant factors, so do not plan to close it by optimisation. Use it as the offline reference that the real-time reduction is fitted against. Drop the polar FDTD entirely: it is not 4.5x, it is a factor 46 in dt. |
| Does the SAV auxiliary variable's drift matter over a 10 s cymbal ring, and what would Cantus's passivity and determinism tests catch? | The drift does not matter spectrally. Measured on the staggered grid as the released code does (V at mu_t.q^n, not at q^n), a correct coupling drifts 0.47 % with the control term and 0.55 % without over a 10 s ring with four strikes; comparing against V(q^n) instead gives 2.1-2.9 % on the same runs, so a good part of verify-theory's 1.4-11 % is the half-step offset, not accumulation. Third-octave band energies, no control against control: rms 0.02 dB and worst 0.07 dB above 630 Hz (20x inside the corrected 1.5 dB bar), rms 0.12 dB below. So the 2026 drift-regulation term is an OPTIMISATION, not mandatory -- and it is not free: it is the 4 of 12 two-dimensional transforms per step that exist only to evaluate V at the averaged state, i.e. +50 % of the nonlinear step (a cheap variant regulates against V(q^n), already in hand, at the price of an O(T) bias). It does buy one thing the band energies cannot see: stroke-to-stroke repeatability of the glide (+105.6/+134.8/+135.9/+107.0 cents with control against +105.7/+133.5/+138.7/+78.1 without -- 29 cents flatter on the fourth strike). On the tests: the passivity/energy test is blind, confirmed independently and more sharply than the verifier put it -- H's relative span over 2 s undamped and unforced is 4.07e-12 with the correct g, 4.49e-12 with g x1.7 and 4.02e-12 with g = 0, i.e. with the nonlinearity switched off entirely while psi is still carried. Determinism and golden hashes are blind (the scheme is bit-deterministic for any g; a hash minted on a wrong tensor locks it in as correct), the null tests are blind (the nonlinearity is not a control), block-size independence and offline-equals-real-time are blind. Meanwhile g x1.7 moves the 315 Hz band by +17.7 dB and doubles the glide (+246 to +272 cents). Two tests do see it: psi's relative drift (0.47 % correct against 67.4 % at g x1.7 -- a 50-130x separation) and a finite-difference gradient test, \|\|f1(q,psi(q)) - grad_q V(q)\|\|/\|\|grad_q V\|\| < 1e-6 at random q, which catches any mis-scaled, mis-indexed or mis-symmetrised coupling in microseconds with no audio. | drift 0.47 % (control) / 0.55 % (none) / 67.4 % (g x1.7); band energies >= 630 Hz differ 0.02 dB rms, 0.07 dB worst; H conserved to 4.0-4.5e-12 for every g including g = 0; g x1.7 = +17.7 dB at 315 Hz | q2_drift.py: a two-mode von Karman system (251.0 and 404.3 Hz measured ride lines, T60 10 s) with three Airy/stress channels, integrated by the quadratised SAV scheme of eqs 9-10 with the released code's own g_mod = -lam0(psi - psi_true)sign(p)/\|\|p\|\|_1 at lam0 = 1e3; nonlinear strength calibrated to +105.6 cents of glide, inside crash-data's measured +20 to +128; four strikes over 10 s at 44.1 kHz; third-octave energies from the whole-run FFT; conservation checked undamped and unforced. | settled | Build the drift term (cheap variant if the +50 % bites) but do not put it in the ADR as a correctness requirement. Put this sentence in instead: energy conservation is an identity of the SAV update and proves nothing about the nonlinearity; the coupling is gated by a finite-difference gradient test and by a bound on psi's relative drift over a 10 s ring (< 2 %). Those two tests are new and they are what stands between a right tensor and a 17.7 dB error that every existing test passes. |
| Cost every candidate on this machine's terms: modes carried, oversampling, operations a sample, the fraction of one core at 48 kHz, and what the kit needs when a hat, a ride and two crashes ring at once over a groove. | First, the structural point that changes every number: a physical model costs per PLATE, not per stroke. One plate struck repeatedly is one state re-excited, so a 10 s ride on eighths at 120 bpm would need 1.83*T60*rate ~ 73 overlapping SAMPLED voices and exactly FOUR modelled systems; cymbal cost is constant over a groove and independent of its density. The kit is 6197 modes to 16 kHz in 4 systems (hat pair 1549, Giant Beat 1512, 602 crash 1419, ride 1717), from verify-theory's confirmed densities. Throughput measured here, one thread: 45.5 GMAC/s peak f32 gemm (59.6 in an earlier run -- the machine is shared, so +-25 %), 16.8 at transform size, 4.8/8.2/12.5/17.3/18.9 GMAC/s for 4/8/16/32/64 x 1500 f32 matvecs. numpy's elementwise ufuncs measure 1.4 GMAC/s on a 1500-element array, which is call overhead 20x below a real SIMD loop and is not used; the modal bank uses Cantus's own measured anchors (0.0035 %/mode f32 phasor voice, 0.06 %/mode f64 Verlet). FIT IN REAL TIME: linear modal bank with an exact f32 resonator, ~4 MAC/mode, OS 1 -- 0.053 core/plate, 0.22 core/kit, 28571 modes in one core; bank plus an arrest ceiling or band cascade -- 0.28-0.43 core/kit (the 23-band cascade itself is 0.009 GFLOP/s, unmeasurable); collision-coupled hat plates, 2KN MAC/step -- +0.12 core at K = 4, +0.19 at K = 16, +0.51 at the K = 64 that verify-theory's 'nearly the whole circumference' needs (16x the plan's K = 2-4 assumption, and still affordable); sparse-stress reduced form with C rank-1 stress channels, 2CN MAC/step -- C = 8 OS 1 is 0.19 core/plate and 0.78 core/kit, C = 8 OS 2 is 1.55 core/kit, C = 32 OS 2 is 2.57, C = 8 OS 4 is 3.10. FIT ONLY OFFLINE: SAV pseudospectral at 1512 modes, 12-31 core/kit (real-time ceiling 81 modes in 0.30 core, 226 in 1.0, 831 in 4.0); FDTD flat SS rectangle 5.70 core/kit; FDTD polar disc 40+; Galerkin tensor ~5e12 MAC/s even with the free circle's angular selection rule; Harmonic Shells 3900 s/s. DOES NOT FIT AT ALL: model 7's f64 Verlet integration, 0.91 core for one plate and 3.72 (range 2.05-7.13) for the kit LINEAR -- an exact modal resonator is not an optimisation here, it is the entry ticket, which verify-theory's +88.5 cents of Verlet frequency error at 16 kHz at OS 2 says from the other side. | kit 6197 modes / 4 systems; linear f32 bank 0.22 core; sparse-stress C=8 OS1-2 0.78-1.55 core; SAV pseudospectral 12-31 core; FDTD 5.7-40 core; f64 Verlet 3.72 core linear | q3_cost.py: mode budgets from verify-theory's confirmed densities at 16 kHz; per-candidate operation counts derived (2CN for the stress channels, 2KN+K^2 for the contacts, 12 transforms for the pseudospectral step); throughputs measured on this machine at the exact shapes with BLAS pinned to one thread; the modal bank costed from Cantus's own measured per-mode anchors rather than any proxy; FDTD from nonlinear-methods' reproduction of the published measurement. | likely | Build the cymbal as an exact-f32 modal bank per plate (never Verlet) plus the sparse-stress reduced form at C = 8 and OS 1-2, with the pseudospectral disc as the offline reference the reduction is fitted against. Budget 0.8-1.6 core for the whole cymbal set, constant over any groove. Raise the hi-hat's contact count from the planned 2-4 to tens and pay 0.5 core for it. Everything here scales with the unstated diameters: an 18-inch-vs-20-inch error is 22 % in mode count and so 22 % in every figure. |
| Is the crash's near-zero fitted flux out of the 500 Hz band physics, or a freedom of a 23-parameter fit? | A freedom of the fit. Refitting crash-data's p = 1 cells over all ten takes, 15-400 ms, 23 bands, with c(500 Hz) constrained and every other c_b free (the unconstrained fit reproduces crash-data's own 3.791 dB and c(500) = 0.214 /s exactly): constraining the Giant Beat's c(500) to its neighbours' geometric mean, 9.32 /s, costs +0.31 dB; the verifier's ~100 /s costs +0.41 dB; the 602 thin crash costs +0.26 dB and +0.68 dB for the same two. Under the stated rule (under 0.5 dB = the data do not distinguish one cascade from two subsystems) the verdict is clear on both crashes with the neighbour-scaled value, and the penalty is a quarter of the recordings' own 1.0-1.5 dB scatter above 630 Hz. Note also that the 500 Hz cell is the worst-fitted band either way -- 11.8 dB (left) and 9.6 dB (right) per-band error against a 2-4 dB typical -- so its fitted coefficient was never load-bearing evidence about anything. | +0.31 dB (Giant Beat) and +0.26 dB (602 thin) to put a neighbour-scaled flux through the 500 Hz band; +0.41 and +0.68 dB at 100 /s | q4_refits.py part (a): crash-data's own s5_flux.py pipeline (41 ms-smoothed third-octave envelopes, late-decay tau_b, explicit Euler at 0.5 ms from the measured 15 ms state) with the 500 Hz coefficient held fixed and the other 22 refitted by least squares on the dB residual, three constraint values, both crashes. | settled | Do NOT build the two-subsystem topology (a loud struck 397-630 Hz reservoir separate from the high wash). One cascade with a smooth c_b(omega) is what the data support, which keeps the band network a simple chain and removes a whole branch of the crash design. crash-data was right to flag its own reading as the claim most worth re-testing. |
| Does the arrest ceiling alone, with no front-speed law, reproduce the measured band envelopes of the Giant Beat at all ten levels? | No. A model with one universal spectral shape S(f/f_max), f_max = f_ref (E/E_ref)^0.556, the measured per-band tau and no transport -- 21 free parameters against the cascade's 23 -- fits the Giant Beat's 10 takes x 23 bands x 38 frames to 6.31 dB mean absolute error, against the fitted p = 1 cascade's 3.79 dB and damping-only's 7.82 dB. It recovers only 1.5 dB of the 4.0 dB that separates a linear plate from the cascade, and sits 2.5 dB worse than the cascade, far outside the 1.5 dB bar. The reason is measurable: 43.9 % of the (take, band) cells GROW by more than 3 dB after 15 ms and 30.4 % by more than 6 dB, with a median growth of +10.8 dB at 6.3 kHz and about +9 dB at 3.2-5.0 kHz -- and a static shape with exponential decay cannot grow. Worse for the hypothesis, imposing the ceiling makes this model family fit LESS well than not imposing it (5.53 dB at beta = 0 against 6.31 at beta = 0.556; 5.90 at beta = 0.30, 6.39 at beta = 0.80), and the fitted f_max at the loudest take comes out at 1375 Hz, far below the measured f95, the fit buying error back elsewhere. This does not contradict verify-theory's confirmed +0.0566 dec/dB (r = 0.91): the arrest ceiling is a law about where the FRONT stands at ~20 ms, not a ceiling on the whole ring, and by 60-400 ms the content has grown past it. | 6.31 dB against the cascade's 3.79 and damping-only's 7.82; 43.9 % of cells grow > 3 dB after 15 ms, median +10.8 dB at 6.3 kHz; beta = 0 fits better (5.53 dB) than beta = 0.556 | q4_refits.py part (b): the same smoothed third-octave envelopes and late-decay tau_b as crash-data's flux fit; a 10-knot log-spaced universal shape plus one level per take plus f_ref, fitted by least squares on the dB residual over all takes/bands/frames, at beta = 0, 0.30, 0.556 and 0.80; growth measured as max-over-time minus the 15 ms value per cell. | settled | Keep the transport. Build what verify-theory already recommends -- p = 1 with fixed rates after 15 ms, the level dependence in the contact, the arrest ceiling imposed as the band set's high limit at the attack -- and do not try to replace the cascade with the ceiling. One caveat still owed: this assumes the 15-400 ms growth is the plate's. If the measured swell turns out to be the overheads and the room (Nguyen & Touze say a tapered cymbal reaches its maximal frequency right after the strike), the arrest-only model has to be re-judged against a de-reverberated target. |

## What it left on disk

- F:/projects/cantus-work/tympanum-r43/cymbals/gap-methods/q2_drift.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-methods/q2_drift.out
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-methods/q2_drift.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-methods/q3_cost.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-methods/q3_cost.out
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-methods/q3_cost.json
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-methods/q4_refits.py
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-methods/q4_refits.out
- F:/projects/cantus-work/tympanum-r43/cymbals/gap-methods/q4_refits.json

## The report, as it came

# gap-methods: which nonlinear method can actually run, and what each costs here

Round 43, 2026-11-28. The verifiers' priorities 5 and 8, plus the cost question the whole
cymbal design rests on. Everything below is either read out of the released code of
Zheleznov & Bilbao 2026, derived, or measured by the three scripts in this folder.
Nothing was built or run in either repository. (The harness refused a report.md write --
"subagents should return findings as text" -- so this report is the structured return.)

---

## 1. Does the pseudospectral SAV trick survive a free-edge, tapered, domed DISC?

**The brief's one question -- does the nonlinearity need the transform to diagonalise the
biharmonic, or only to move between modal and collocation points? -- has the answer: BOTH,
and the diagonalisation is the load-bearing half.** From the released code
(`github.com/victorzheleznov/fa2026`, `src/generators/plate.py`, class `VKPlatePSTD`):

```python
xi = np.negative(self._dct_ext(2.0 * (Uxx * Uyy - Uxy * Uxy))) / self._beta_ext**4
```

The Airy function is recovered by an **elementwise division by k^4**. That is legal only
because the DCT-II basis is an eigenbasis of the biharmonic under the in-plane conditions
the paper chooses (d_n phi = d_n Delta phi = 0, hence a cosine series). The transverse
basis must diagonalise the plate operator for the same structural reason: it is what makes
omega = kappa k^2 and lets the linear part be discretised *exactly* by the paper's
pre-warped omega~, gamma~ (section 4.2). The transforms also move between modal and
collocation points -- that is what kills the O(M^4) tensor -- but a basis with a fast
transform and no diagonalisation buys nothing: the phi solve would become a linear system,
which is precisely the gong FDTD's problem (72-76 % of its step) and not this scheme's.

**Consequence 1 -- a Chebyshev-Fourier disc is not the candidate.** Chebyshev polynomials
are not biharmonic eigenfunctions. FFT in theta and DCT in r would give fast transforms and
a dense fourth-order solve: the cheapness is gone.

**Consequence 2 -- the candidate is the plate's OWN eigenbasis, with FFT in theta and a
dense matmul in r.** Diagonalisation then comes free, because the basis *is* the
eigenbasis: verify-theory's exact-rational Rayleigh-Ritz solver already produces it for the
free edge, and taper and dome enter only the linear operators (Nguyen & Touze, II.A: "the
nonlinear terms are not affected by the thickness variations"), so they are absorbed into
one offline eigenproblem. For a free *in-plane* edge the Airy basis is the clamped-type
biharmonic eigenbasis (phi = d_n phi = 0 -- what VK-GONG uses on a circle), and for a
tapered plate it is the eigenbasis of Delta((1/E h(r)) Delta .), still axisymmetric, still
a one-off offline solve. The angular direction keeps an exact FFT (e^{i n theta} on an
equiangular grid); only the radial transform becomes a dense N_r x S_n matmul, which is
what the paper itself costs its scheme at ("naive matrix multiplication ... O(N_x^3)").

**It is not more expensive than the rectangle.** Counted in `q3_cost.py` at 1512 modes to
16 kHz (one Giant Beat crash):

| geometry | index set | collocation grid | flop per step (12 transforms) |
|---|---|---|---|
| SS rectangle, FFT transforms | M = 44 | 67 x 67 = 4 489 | **1.69 M** |
| SS rectangle, matmul transforms | M = 44 | 4 489 | 3.98 M |
| free-edge disc, FFT in theta + matmul in r | n <= 68, s <= 26 | 207 x 40 = 8 280 | **2.74 M** (1.62x) |

(The disc's index set comes from lam(n,0) ~ 1.34 n^2 and lam(0,s) ~ 9.07 s^2, fitted to
verify-theory's exact eigenvalue table, with Weyl's N(lam) = lam/4 counting multiplicity.
The radial matmul is only 27 % of the disc's transform cost; the angular FFT dominates,
so losing the radial log factor costs little.)

**What DOES break on a disc, and the fix that costs nothing.** The paper's section 3.5
proof that the collocation f1(q,psi) equals grad_q V exactly rests on product-to-sum
identities for sines and cosines plus brick-wall band-limiting. Products of cos n theta are
still sums of cosines, so the angular direction is safe; products of radial eigenfunctions
are *not* in the basis' span, so the discrete "triple self-adjointness" fails -- and with it
f1 = grad_q V, and with that the exact SAV energy identity, which is the scheme's whole
selling point.

The fix: V(q) = (1/4)||k^2 . psi(q)||^2 with psi = Lambda^-1 f2(q,q) is an explicit quartic,
so its exact gradient is **grad_q V = A(q)^T psi**, where A(q) is the linear map
v -> f2(q,v). Implement f1 as that adjoint -- transpose each stage of the f2 route (each
transform by its transpose, the same pointwise multiplies by the same grid functions) --
instead of as a second collocation evaluation of L(u,phi). Same transform count (8
applications each way), exact gradient on *any* basis, SAV identity restored. Then gate it
with a finite-difference gradient test, which is a real test of the coupling (see 2).

Residual radial aliasing is the one thing that must be *measured*: the 3/2 rule has an
exact meaning only where the products are band-limited in the basis -- true in theta, not
in r.

**Settled from the same code: the paper's "omega_ij < f_s" is a typo.** `plate.py` sets
`omega_max = np.pi * self._fs` with pre-warping and `2.0 * self._fs` without, then keeps
modes with `beta < sqrt(omega_max/kappa)`. So the condition is omega < pi f_s -- i.e. the
mode frequency below Nyquist -- with pre-warping, and omega T < 2 (the leapfrog bound)
without. "No oversampling" therefore means "modes up to Nyquist", which is exactly what a
cymbal needs. nonlinear-methods' open question on this is closed.

**The fallback's real price.** verify-theory's "FDTD on a polar grid, ~4.5x a rectangle's
cost" is the wrong penalty for the wrong reason. Because the taper and the dome are
*axisymmetric*, h = h(r), the biharmonic stays separable in theta: an FFT in theta plus one
precomputed banded LU per angular harmonic keeps a fast solve, so the 4.5x generic-solve
penalty is avoidable. What kills a polar FDTD instead is the **azimuthal CFL at the clutch
hole**: at r = 6 mm with N_theta = 204, r dtheta = 0.18 mm against the 8.3 mm the stability
bound asks -- a factor ~46 in dt. That is exactly the bill Sekiguchi & Samejima's published
polar hi-hat pays (480 kHz, >= 40 s per second of sound for two plates). Either way the
FDTD route is offline; and the modal/pseudospectral family avoids the whole CFL question
because its linear part is exact at any frequency below Nyquist.

---

## 2. Does the drift matter?

`q2_drift.py`: two transverse modes (251.0 and 404.3 Hz, measured ride lines, T60 = 10 s)
coupled through three Airy/stress channels, integrated with the quadratised SAV scheme
(eqs 9-10) and the released code's own drift term
`g_mod = -lam0 (psi - psi_true) sign(p)/||p||_1`, lam0 = 1e3 /s. Four strikes, at 0 / 2.5 /
5.0 / 7.5 s, 10 s at 44.1 kHz. The nonlinear strength is calibrated by the measurement:
c = 3e5 gives **+105.6 cents** of glide on mode 1 in the first 0.25 s, inside crash-data's
measured +20 to +128 cents on a hard crash stroke.

**(a) The drift itself, with a correct tensor, is 0.5 % -- not 1.4-11 %.** Measured on the
*staggered* grid, as the released code does (`_calc_potential(q_half)`, i.e. V at
mu_t.q^n, not at q^n):

| run | max relative psi drift over 10 s |
|---|---|
| lam0 = 1e3 (control) | **0.47 %** |
| lam0 = 0 (no control) | **0.55 %** |
| lam0 = 0, coupling g x 1.7 | **67.4 %** |
| lam0 = 1e3, g x 1.7 | 29.0 % |

Comparing psi^{n-1/2} against V(q^n) instead of V(mu_t.q^n) gives 2.1-2.9 % on the same
runs -- a factor ~5. So a good part of verify-theory's 1.4-11 % is the half-step offset
between the two grids, not accumulation; the physical drift with a correct tensor is
sub-percent.

**(b) Spectrally the control term is an OPTIMISATION, not a requirement.** Third-octave
band energies over the whole 10 s, no control against control:

- **>= 630 Hz: rms 0.02 dB, worst -0.07 dB** -- 20x inside the corrected 1.5 dB bar.
- < 630 Hz: rms 0.12 dB, worst +0.22 dB.

So by the stated acceptance bar the 2026 drift-regulation term is not mandatory. Two
qualifications, both design-relevant:

1. **It is not free.** Counted in the released code, a step makes 12 two-dimensional
   transforms: 8 in `_calc_potential(q1)` (with the gradient) and 4 in
   `_calc_potential(q_half)` (V only). Those last 4 exist *only* for the drift term, so
   **drift regulation costs +50 % of the nonlinear step.** A cheap variant exists: regulate
   against V(q^n), which the step already has, and accept an O(T) bias in the reference.
2. **It buys stroke-to-stroke repeatability of the glide, which the band energies do not
   see.** Glide per strike, in cents: control +105.6 / +134.8 / +135.9 / +107.0;
   no control +105.7 / +133.5 / +138.7 / **+78.1**. The fourth strike, after 7.5 s, glides
   29 cents flatter without the control. That is audible on a crash, and it does not show
   up in a 10 s band-energy average.

**(c) What Cantus's existing tests would and would not catch.** The verifier's point
confirmed independently, and sharpened:

| test | sees a coupling tensor scaled by 1.7? | evidence |
|---|---|---|
| passivity / energy conservation | **no** | H's relative span over 2 s, undamped and unforced: 4.07e-12 with the correct g, **4.49e-12 with g x 1.7, 4.02e-12 with g = 0** (the nonlinearity switched off entirely while psi is still carried). Conservation is an identity of the update. |
| determinism / golden hash | **no** | the scheme is bit-deterministic for any g; a hash minted on the wrong tensor locks the error in as "correct". |
| null test (a control at default touches no sample) | **no** | the nonlinearity is not a control. |
| block-size independence, offline = real time | **no** | all four runs are sample-identical regardless of g. |
| **the psi-drift monitor** | **yes, by 50-130x** | 0.47 % with the correct tensor against 67.4 % at g x 1.7. |
| **a finite-difference gradient test** | **yes, exactly** | assert \|\|f1(q,psi(q)) - grad_q V(q)\|\| / \|\|grad_q V\|\| < 1e-6 at random q; catches any mis-scaled, mis-indexed or mis-symmetrised coupling. No audio, deterministic, microseconds. |

Meanwhile a wrong tensor is loud: g x 1.7 moves the 315 Hz band by **+17.7 dB** and doubles
the glide (+246 to +272 cents against +103 to +136), while every existing test passes.

**What this changes for the design.** Put the drift-regulation term in, as the cheap
variant if its +50 % matters, but do *not* write it into the ADR as a correctness
requirement -- write the two tests in instead. The ADR sentence that earns its place is:
*"energy conservation is an identity of the SAV update and proves nothing about the
nonlinearity; the coupling is gated by a finite-difference gradient test and by a bound on
the relative drift of psi over a 10 s ring (< 2 %)."*

---

## 3. What every candidate costs on this machine

Throughput measured first, because verify-theory's open gap was exactly that ("the MAC
count is right; the conversion to cores assumes a throughput that is never stated -- and
that gap is the whole feasibility question"). One thread, BLAS pinned to one thread,
`q3_cost.py`:

| shape | measured |
|---|---|
| f32 gemm 256^3 (peak) | 45.5 GMAC/s (59.6 in an earlier run -- the machine is shared, so +-25 %) |
| f32 gemm 67x44x44 (transform size) | 16.8 GMAC/s |
| f32 matvec 4 / 8 / 16 / 32 / 64 x 1500 | 4.8 / 8.2 / 12.5 / 17.3 / 18.9 GMAC/s |
| scipy `dctn` 67x67 | 125 us -- call overhead; 12 of those is 72 s per second of sound, ~4 orders off a real implementation, so no feasibility conclusion may be drawn from a scipy prototype |

numpy's elementwise ufuncs measure 1.4 GMAC/s on a 1500-element f32 array; that is
call overhead, 20x below a real SIMD loop, and is *not* used below. The modal bank uses
Cantus's own measured anchors instead: **0.0035 % of a core per mode** (the shipped f32
phasor voice) and **0.06 % per mode** (model 7's f64 Verlet drums, range 0.033-0.115 %).

**Mode budget to 16 kHz**, from verify-theory's confirmed densities: hat top 851, hat
bottom 698 (pair 1 549), Giant Beat 18in 1 512, 602 18in 1 419, ride 20in 1 717 -- **kit
6 197 modes in 4 systems (5 plates)**.

### The structural point that changes every number

**A physical model costs per PLATE, not per stroke.** One plate struck repeatedly is one
state, re-excited; the measured/sampled voice pays per stroke. A 10 s ride hit on every
eighth at 120 bpm would need 1.83 x T60 x 4 ~ 73 overlapping sampled voices and exactly
**four** modelled systems. Cymbal cost is therefore constant over a groove and independent
of its density -- which inverts the usual expectation and is most of why a physical cymbal
is affordable at all. The figures below are whole-kit figures for a busy groove.

### The table (48 kHz, one core = 1.00)

| candidate | modes carried | OS | ops per sample | one plate | **kit (4 systems)** | verdict |
|---|---|---|---|---|---|---|
| linear modal bank, exact f32 resonator | 1 512 / 6 197 | 1 | ~4 MAC/mode | 0.053 | **0.22** | real time, with room to spare |
| linear modal bank, f64 Verlet (model 7's way) | 1 512 / 6 197 | 1 | -- | 0.91 | **3.72** (2.05-7.13) | **does not fit** -- use an exact resonator |
| modal bank + arrest ceiling / band cascade | 6 197 | 1 | +1-3 flop/mode | -- | **0.28-0.43** | real time; the cascade itself (23 bands x 8 flop) is 0.009 GFLOP/s, unmeasurable |
| sparse-stress reduced form, C = 8 rank-1 channels | 1 512 | 1 | 2CN = 24 192 MAC | 0.19 | **0.78** | real time |
| ... C = 8 | 1 512 | 2 | 24 192 | 0.39 | **1.55** | real time on 2 cores |
| ... C = 8 | 1 512 | 4 | 24 192 | 0.78 | **3.10** | marginal |
| ... C = 32, OS 2 | 1 512 | 2 | 96 768 | 0.64 | **2.57** | marginal |
| ... C = 4, OS 4 | 1 512 | 4 | 12 096 | 0.69 | **2.77** | marginal |
| collision-coupled plates, K = 4 contacts | 1 549 (pair) | 1 | 2KN = 12 408 | +0.12 | +0.12 | free |
| ... K = 16 | 1 549 | 1 | 49 824 | +0.19 | +0.19 | free |
| ... K = 64 (what "nearly the whole circumference" needs) | 1 549 | 1 | 202 368 | +0.51 | +0.51 | affordable, 16x the plan's assumption |
| **SAV pseudospectral, disc** | 1 512 | 1 | 2.74 MFLOP | **2.9-7.8** | **12-31** | **offline** |
| SAV pseudospectral, rectangle, FFT | 1 512 | 1 | 1.69 MFLOP | 1.8-4.8 | 7-19 | offline |
| SAV pseudospectral, disc, reduced | 226 (top ~ 2.4 kHz) | 1 | -- | 1.00 | 4.0 | real time only at a mode count no cymbal has |
| FDTD, flat SS rectangle (published, measured) | -- | 1 | -- | 1.1-1.4 | **5.7** | offline |
| FDTD, polar disc with the clutch hole | -- | ~10 | -- | ~20 | **~40+** | offline (Sekiguchi's measured 40 s/s for two plates) |

**Real-time mode ceiling of the SAV pseudospectral scheme on a disc**, solved numerically
against the measured transform-size throughput: **81 modes in 0.30 core (top mode ~0.9 kHz),
226 modes in 1.0 core (~2.4 kHz), 831 modes in 4.0 core (~8.8 kHz)**. A cymbal needs
1 500 modes to reach 16 kHz. That is the whole verdict: *the method is right and its cost
is 4-10x too high, and the gap is in mode count, not in constant factors.* Note also that
the paper's own 1 027 modes reached 17 kHz only because its kappa = 8 plate has a sparse
spectrum; a real cymbal has 95 modes/kHz, so the same frequency reach costs 1.6x its modes.

### Which fit

- **Real time, comfortably:** the linear modal bank (0.22 core for the whole kit at 16 kHz
  with an exact f32 resonator), the bank plus an arrest ceiling or a band cascade
  (0.28-0.43), and the collision-coupled hat (+0.12 to +0.51).
- **Real time, on a budget worth spending:** the sparse-stress reduced form at C = 8,
  OS 1-2 -- 0.78 to 1.55 core for the kit. This is the only candidate with genuine von
  Karman physics that fits, and it is the one to build.
- **Offline only:** the SAV pseudospectral scheme at a cymbal's mode count (12-31 cores for
  the kit), every FDTD variant (5.7 cores at best, 40+ on a polar disc), the Galerkin
  tensor form (~5e12 MAC/s even with the free circle's angular selection rule), and
  Harmonic Shells (3 900 s/s, unchanged).
- **The f64 Verlet integration model 7 uses for the drums does not scale to cymbals** at any
  mode count that matters: 3.7 cores for the kit *linear*. verify-theory's independent
  check of the Verlet frequency error (+88.5 cents at 16 kHz at OS 2) says the same thing
  from the other side. An exact modal resonator is not an optimisation here, it is the
  entry ticket.

**The single largest common-mode uncertainty is still the unstated diameters**
(verify-theory priority 1): an 18in-vs-20in error is 22 % in area, hence 22 % in mode count
and 22 % in every cost figure above, and +-33 % in impedance.

---

## 4. The two cheap refits

### (a) The crash's near-zero fitted flux out of the 500 Hz band

`q4_refits.py` refits crash-data's p = 1 cells with c(500 Hz) constrained, on all ten takes,
15-400 ms, 23 bands, with every other c_b free (the free fit reproduces crash-data's own
3.791 dB and its c(500) = 0.214 /s exactly).

| crash | free c(500) | constraint | mean abs error | penalty |
|---|---|---|---|---|
| left (Giant Beat) | 0.214 /s (err 3.791 dB) | neighbours' geometric mean, 9.32 /s | 4.104 dB | **+0.31 dB** |
| | | the verifier's ~100 /s | 4.204 dB | +0.41 dB |
| | | 10x the free value, 2.14 /s | 4.030 dB | +0.24 dB |
| right (602 thin) | 0.386 /s (err 3.169 dB) | neighbours' geometric mean, 10.61 /s | 3.425 dB | **+0.26 dB** |
| | | ~100 /s | 3.853 dB | +0.68 dB |

**Verdict: under the 0.5 dB rule, the data do NOT distinguish one cascade from two
subsystems.** Both crashes cost ~0.3 dB to put a neighbour-scaled flux through the 500 Hz
band -- a quarter of the recordings' own 1.0-1.5 dB scatter above 630 Hz. Even the
verifier's 100 /s costs only 0.41 dB on the Giant Beat. So **do not build the
two-subsystem topology**: one cascade with a smooth c_b(omega) is what the data support, and
crash-data was right to flag its own reading as the claim most worth re-testing. (The
500 Hz cell is also the worst-fitted band either way -- 11.8 dB and 9.6 dB per-band error
against a 2-4 dB typical -- so its fitted coefficient was never load-bearing evidence.)

### (b) Does the arrest ceiling alone reproduce the Giant Beat's band envelopes?

Model with no front-speed law and no transport: E_b(t) = A(take) . S(f_b/f_max(take)) .
exp(-(t-t0)/tau_b), one universal shape S on 10 log-spaced knots, f_max = f_ref .
(E/E_ref)^0.556, measured tau_b, 10 takes over a 17.9 dB energy ladder -- 21 free parameters
against the cascade's 23.

| model | mean abs error, 10 takes x 23 bands x 38 frames |
|---|---|
| fitted p = 1 cascade (crash-data) | **3.79 dB** |
| **arrest ceiling alone, beta = 0.556** | **6.31 dB** |
| the same static shape with no ceiling at all (beta = 0) | 5.53 dB |
| beta = 0.30 / 0.80 | 5.90 / 6.39 dB |
| damping only, no flux (the linear plate) | **7.82 dB** |

**Verdict: no.** The arrest ceiling alone recovers only 1.5 dB of the 4.0 dB that separates
a linear plate from the fitted cascade, and it is 2.5 dB worse than the cascade -- far
outside the 1.5 dB bar. The reason is measurable and physical: **43.9 % of the (take, band)
cells GROW by more than 3 dB after 15 ms, 30.4 % by more than 6 dB**, with a median growth
of **+10.8 dB at 6.3 kHz** and +9 dB at 3.2-5.0 kHz. A static spectral shape with
exponential decay cannot grow. Worse for the hypothesis, imposing the ceiling makes this
model family *fit less well* than not imposing it (5.53 against 6.31 dB), and the fitted
f_max at the loudest take comes out at 1 375 Hz -- far below the measured f95 of several
kHz, the fit buying error back elsewhere.

The reconciliation with verify-theory's confirmed +0.0566 dec/dB (r = 0.91) is that the
arrest ceiling is a law about **where the front stands at ~20 ms**, not a ceiling on the
whole ring: by 60-400 ms the content has grown well past it. So keep both, as
verify-theory's own recommendation already says -- **p = 1 with fixed rates after 15 ms for
the transport, the level dependence in the contact, and the arrest ceiling as the band
set's high limit at the attack** -- and do not try to replace the transport with the ceiling.

One caveat: this test assumes the growth between 15 and 400 ms is the plate's. If
nonlinear-methods' open question resolves the other way and the measured swell is the
overheads and the room (Nguyen & Touze: a tapered cymbal reaches its maximal frequency
"right after the strike, without an audible delay"), then the growth is not the plate's and
the arrest-only model would have to be re-judged against a de-reverberated target. That
measurement is cheap and is still owed.

---

## Recommended build order, from the above

1. One geometry per cymbal -- the free-edge tapered domed eigenproblem -- plus per-mode
   damping gamma = gamma_0 f^beta, as an **exact f32 modal resonator**, never Verlet.
   0.22 core for the whole kit at 16 kHz. nonlinear-methods is right that the ride's three
   measured deficits are all linear failures and this may be most of the win.
2. The **sparse-stress reduced form at C = 8, OS 1-2** for the nonlinearity (0.78-1.55 core
   for the kit), with the SAV quadratisation, its f1 implemented as the exact adjoint of
   f2, and the two new tests (finite-difference gradient; psi drift < 2 % over 10 s).
3. The **arrest ceiling at the attack plus p = 1 transport with fixed rates after 15 ms**,
   one cascade, no two-subsystem split, the level dependence left to the Hertz contact.
4. The hi-hat as two collision-coupled modal plates with **tens of contact points**, not
   2-4 (+0.51 core at K = 64), and resolved collisions only through the chick -- the closed
   state is noise plus the contact by README finding 2, the semi-open is the open plates
   with 4.4x damping by finding 3.
5. The **SAV pseudospectral disc as the offline reference** the reduction is fitted and
   judged against, never as the shipped voice. Nothing in this round should be costed from
   a scipy prototype: 12 scipy `dctn` calls per step is 72 s per second of sound here, which
   is Python overhead and says nothing about the method.
