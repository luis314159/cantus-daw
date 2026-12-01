"""The piece being identified: which recorded articulation, which microphones stand on which
side of it, which takes are the soft, mid and hard strokes, the partials that name its
structure, and where its fit starts. Chosen by the environment's `CANTUS_PIECE` (default
`kick`); every tool of this folder that reads the recording asks here.

    CANTUS_PIECE=tom1 python -I cells.py <mics dir> <params.json>
"""
import os


class Piece:
    def __init__(self, name, art, mics, takes, a, named, f1, start=None, space=None, label=''):
        self.name, self.art, self.mics, self.a = name, art, mics, a
        self.takes = takes                  # [('pp', '03'), ('mf', '16'), ('ff', '29')]
        self.named = named                  # [(Hz at rest, side)]: the partials that name the structure
        self.f1 = f1                        # (lo, hi) Hz: where the fundamental glides
        self.start = start or {}            # the fit's start, over the parameter file's
        self.space = space or {}            # bounds, over fit_all.SPACE
        self.label = label
        self.sides = list(mics)


# A tom under a stick: where its fit may go, and where it starts (ordinary single-ply heads,
# a wooden tip).
TOM_SPACE = dict(T_b=(300, 5000, 0), T_r=(300, 5000, 0), sigma_b=(0.2, 0.8, 0), sigma_r=(0.2, 0.8, 0), depth=(0.15, 0.45, 0),
                 v_pp=(0.2, 4.0, 0), v_mf=(1.0, 12.0, 0), v_ff=(3.0, 30.0, 0), m_beater=(0.005, 0.12, 0), K=(1e5, 1e12, 0),
                 mu=(0.5, 30.0, 1), beater_R=(0.002, 0.03, 0), r_cmax=(0.003, 0.03, 0), r_s=(0.0, 0.1, 1), r_mic_b=(0.0, 0.2, 1), r_mic_r=(0.0, 0.2, 1))


def tom_start(a, f01, depth):
    """Both heads tuned alike for a fundamental near `f01`."""
    sig = 0.35
    t = (f01 * 1.06 * 6.2832 * a / 2.4048) ** 2 * (sig + 2 * 1.2 * a / 2.4048)
    return dict(a=a, depth=depth, T_b=t, T_r=t, sigma_b=sig, sigma_r=0.3, eh_b=1.2e6, eh_r=1.2e6, port_r=0.003,
                m_beater=0.015, K=3e8, alpha=1.5, mu=2.0, beater_R=0.006, r_c0=0.003, r_cmax=0.008, r_s=0.03,
                d_mic_b=0.04, mic_near_b=0.7, r_mic_b=0.6 * a, d_mic_r=0.1, mic_near_r=0.5, r_mic_r=0.3 * a,
                v_pp=0.8, v_mf=3.5, v_ff=8.0, rad_b=40.0, rad_r=40.0, axial_loss=0.02, loss_nl=3.0, loss_r=1.0)


# A snare: a 14-inch drum under a stick, a thin tight snare-side head, and the wires.
SNARE_SPACE = dict(TOM_SPACE)
SNARE_SPACE.update(T_b=(1500, 8000, 0), T_r=(800, 8000, 0), sigma_b=(0.25, 0.6, 0), sigma_r=(0.07, 0.3, 0), depth=(0.10, 0.20, 0),
                   eh_b=(1e5, 4e7, 0), eh_r=(3e4, 2e7, 0))
SNARE_START = dict(a=0.178, depth=0.14, T_b=5000.0, T_r=2950.0, sigma_b=0.35, sigma_r=0.11, eh_b=1.3e6, eh_r=0.4e6, port_r=0.0,
                   m_beater=0.015, K=3e8, alpha=1.5, mu=3.0, beater_R=0.006, r_c0=0.003, r_cmax=0.008, r_s=0.02,
                   d_mic_b=0.04, mic_near_b=0.7, r_mic_b=0.1, d_mic_r=0.05, mic_near_r=0.7, r_mic_r=0.06,
                   v_pp=0.8, v_mf=3.5, v_ff=8.0, rad_b=10.0, rad_r=10.0, rad_net=20.0, axial_loss=0.02, loss_nl=3.0, loss_r=1.0,
                   w_count=16, w_span=0.85, w_mass=3e-4, w_k=80.0, w_loss=0.05, w_press=3e-4, w_kc=3e4, w_mu=0.5, w_spread=0.3, w_jmax=30.0)


PIECES = {p.name: p for p in [
    # DRSKit's kick. Its "front" (a Shure SM57) is the batter side, its "back" (an AKG D112)
    # the resonant side (docs/round43/tympanum.md).
    Piece('kick', 'Kdrum_without_contact', dict(batter='Kdrum_front', resonant='Kdrum_back'),
          [('pp', '03'), ('mf', '16'), ('ff', '29')], 0.279,
          [(44.1, 'resonant'), (64.6, 'batter'), (88.0, 'resonant')], (38, 66), label='bombo'),
    # DRSKit's toms: one microphone each, over the batter head.
    Piece('tom1', 'Tom1', dict(batter='Tom1'), [('pp', '03'), ('mf', '15'), ('ff', '27')], 0.152,
          [(121.0, 'batter'), (178.9, 'batter'), (210.8, 'batter'), (274.7, 'batter')], (110, 150), start=tom_start(0.152, 121.0, 0.22), space=TOM_SPACE, label='tom 1'),
    Piece('tom2', 'Tom2', dict(batter='Tom2'), [('pp', '03'), ('mf', '17'), ('ff', '30')], 0.178,
          [(77.0, 'batter'), (123.2, 'batter'), (153.4, 'batter')], (70, 100), start=tom_start(0.178, 77.0, 0.30), space=TOM_SPACE, label='tom 2'),
    Piece('tom3', 'Tom3', dict(batter='Tom3'), [('pp', '02'), ('mf', '16'), ('ff', '30')], 0.203,
          [(61.4, 'batter'), (85.7, 'batter'), (100.7, 'batter'), (118.7, 'batter')], (56, 82), start=tom_start(0.203, 62.0, 0.38), space=TOM_SPACE, label='tom 3'),
    # DRSKit's snare: a microphone over the batter, one under the snare-side head.
    Piece('snare', 'Snare', dict(batter='Snare_top', resonant='Snare_bottom'), [('pp', '04'), ('mf', '17'), ('ff', '29')], 0.178,
          [(195.0, 'batter'), (294.0, 'batter')], (170, 230), start=SNARE_START, space=SNARE_SPACE, label='caja'),
]}

CUR = PIECES[os.environ.get('CANTUS_PIECE', 'kick')]
