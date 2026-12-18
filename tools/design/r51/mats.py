"""Round 51 design: the materials of the saxophone, the player and the rooms."""
import numpy as np

from shade import Mat, brass, lin


def sax_mats(scene, finish="oro"):
    scene.mat("brass", brass(finish))
    scene.mat("nickel", Mat("metal", f0=lin((214, 216, 222)), rough=0.08))
    scene.mat("rubber", Mat("diel", albedo=lin((14, 13, 13)), rough=0.16, f0=0.045))
    scene.mat("reed", Mat("diel", albedo=lin((214, 186, 120)), rough=0.5, f0=0.03, wrap=0.3,
                          sss=(0.2, 0.12, 0.0)))
    scene.mat("cork", Mat("diel", albedo=lin((150, 110, 74)), rough=0.8, f0=0.02))
    scene.mat("pad", Mat("diel", albedo=lin((120, 78, 48)), rough=0.55, f0=0.03))
    scene.mat("pearl", Mat("diel", albedo=lin((236, 228, 214)), rough=0.12, f0=0.05, iri=0.22,
                           wrap=0.4, sss=(0.08, 0.06, 0.07)))
    return scene


def room_mats(scene, kind="escenario"):
    if kind == "escenario":
        scene.mat("floor", Mat("diel", albedo=lin((58, 38, 26)), rough=0.35, f0=0.04))
        scene.mat("wall", Mat("cloth", albedo=lin((40, 14, 16)), rough=0.9, f0=0.02, sheen=0.6,
                              sheen_col=lin((150, 60, 60))))
    elif kind == "club":
        scene.mat("floor", Mat("diel", albedo=lin((40, 30, 24)), rough=0.3, f0=0.04))
        scene.mat("wall", Mat("diel", albedo=lin((84, 46, 34)), rough=0.85, f0=0.02))
    elif kind == "estudio":
        scene.mat("floor", Mat("diel", albedo=lin((110, 86, 62)), rough=0.4, f0=0.04))
        scene.mat("wall", Mat("diel", albedo=lin((54, 58, 66)), rough=0.85, f0=0.02))
    else:  # sala de conciertos
        scene.mat("floor", Mat("diel", albedo=lin((96, 62, 36)), rough=0.3, f0=0.04))
        scene.mat("wall", Mat("diel", albedo=lin((112, 74, 44)), rough=0.6, f0=0.03))
    scene.mat("stand", Mat("metal", f0=lin((40, 40, 42)), rough=0.35))
    scene.mat("black", Mat("diel", albedo=lin((16, 16, 18)), rough=0.5, f0=0.04))
    scene.mat("wood", Mat("diel", albedo=lin((92, 52, 28)), rough=0.3, f0=0.04))
    scene.mat("lamp", Mat("emit", albedo=(1.0, 0.86, 0.62), emit=6.0))
    return scene
