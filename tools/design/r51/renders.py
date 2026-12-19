"""Round 51 design: every picture the sheets use, rendered once into <out>/renders/.

python renders.py <out dir> [name…] [--force]
"""
import json
import os
import sys

import numpy as np
from PIL import Image

import engine
import mats
import player
import sax
import stage
from rast import Camera
from shade import Light, FINISHES

OUT = None
FORCE = False


def save(name, img):
    p = os.path.join(OUT, "renders", name + ".png")
    os.makedirs(os.path.dirname(p), exist_ok=True)
    Image.fromarray(img).save(p)
    print(p)


def todo(name):
    p = os.path.join(OUT, "renders", name + ".png")
    return FORCE or not os.path.exists(p)


def cam_az(c, az, dist, el=0.1, fov=28, shift=(0, 0)):
    c = np.asarray(c, float)
    eye = c + dist * np.array([np.sin(np.radians(az)) * np.cos(el), np.sin(el), np.cos(np.radians(az)) * np.cos(el)])
    return Camera(eye, c, fov=fov, shift=shift)


def warm(w):
    """0 white … 1 tungsten (linear gains), as calib.py and the app's concert light."""
    return (1.0, 1.0 - 0.18 * w, 1.0 - 0.45 * w)


def stage_light(kind="escenario", spot_c=(0, 100, 0), spot_r=120, mood="noche"):
    if kind == "club":
        L = Light(key=2.0, key_col=(1.0, 0.82, 0.6), fill=0.3, rim=2.6, rim_col=(1.0, 0.7, 0.45))
    elif kind == "estudio":
        L = Light(key=2.0, key_col=(1.0, 0.96, 0.9), fill=0.55, rim=1.4,
                  sky=(0.07, 0.07, 0.08), ground=(0.12, 0.09, 0.06))
    elif kind == "indigo":
        # the indigo curtain (a room of its own, not the default): a cool back light
        L = Light(key=2.4, key_col=(1.0, 0.9, 0.76), rim=3.6, rim_col=(0.72, 0.82, 1.0),
                  rim_dir=(0.3, 0.6, -0.74), fill=0.25, fill_col=(0.6, 0.7, 1.0))
        L.strips = L.strips + [(180, 40, 30, 14, 1.6, (0.55, 0.65, 1.0))]
    else:
        # the stage (the default, the red curtain): the light calibrated against the app's
        # Arcus picture (calib.py: key 2.2 at warmth 0.30, fill 0.5 at warmth 0.15, warm back
        # lights, exposure 0.9 — folded into the levels here) — one world with Arcus
        L = Light(key=2.0, key_col=warm(0.30), rim=1.4, rim_col=warm(0.25),
                  rim_dir=(0.3, 0.6, -0.74), fill=0.45, fill_col=warm(0.15))
        L.strips = L.strips + [(180, 40, 30, 14, 1.2, (1.0, 0.8, 0.62))]
    L.spot = (np.array(spot_c, float), spot_r, 0.18 if kind != "estudio" else 0.55)
    return L


def studio_light(az=0.0):
    """A product shot's light: big soft boxes either side and above the camera, a strip
    behind; their sharp edges give the lacquer the photos' white streaks beside dark ones.
    The boxes turn with the camera (azimuth `az`)."""
    L = Light(key_dir=(np.sin(np.radians(az - 40)), 0.7, np.cos(np.radians(az - 40))),
              key_col=(1.0, 0.97, 0.92), key=2.2, fill=0.5, fill_col=(0.92, 0.95, 1.0),
              rim=1.6, rim_col=(1.0, 0.95, 0.88), sky=(0.035, 0.036, 0.042), ground=(0.03, 0.03, 0.034))
    L.key_dir = L.key_dir / np.linalg.norm(L.key_dir)
    L.strips = [(az - 62, 8, 9, 46, 5.5, (1.0, 0.98, 0.95)),
                (az + 58, 14, 6, 40, 3.6, (0.95, 0.97, 1.0)),
                (az + 0, 66, 34, 8, 2.6, (1.0, 0.98, 0.94)),
                (az + 180, 20, 12, 30, 2.4, (1.0, 0.94, 0.86)),
                (az - 125, 30, 10, 28, 1.6, (1.0, 0.96, 0.9)),
                (az + 112, -6, 10, 22, 1.0, (0.9, 0.93, 1.0))]
    return L


def player_scene(who, inst, note, room="escenario", finish="oro", breath=0.0, sway=0.0,
                 mic=True, stand=False, offset=(0, 0, 0), yaw_body=0.0, room_yaw=0.0):
    s = engine.Scene()
    stage.props_mats(s)
    stage.room(s, room, yaw=room_yaw)
    pts = player.build(s, who, inst, note, finish=finish, breath=breath, sway=sway,
                       offset=offset, yaw_body=yaw_body)
    if mic:
        # on stage the microphone listens to the bell, a hand's breadth in front of it
        b = pts["bell"]
        d = pts["bell_dir"] * 0.3 + np.array([0.0, -0.1, 1.0])
        head = b + d / np.linalg.norm(d) * 24.0
        stage.mic(s, (head[0] - 55, 0, head[2] + 22), head, b - head)
    if stand:
        stage.music_stand(s, (40, 0, 70), face=(-0.3, 0, -1))
    return s, pts


def hero(name, who, inst, note, room="escenario", az=30, W=1600, H=900, dist=390, el=0.05,
         fov=26, finish="oro", target_y=None, shift=(0.0, 0.0), breath=0.0, sway=0.0, mic=True,
         ss=2, exposure=1.0):
    if not todo(name):
        return
    s, pts = player_scene(who, inst, note, room, finish, breath=breath, sway=sway, mic=mic,
                          room_yaw=az)
    ty = target_y if target_y is not None else pts["height"] * 0.5
    c = np.array([pts["bow"][0] * 0.3, ty, 0])
    cam = cam_az(c, az, dist, el=el, fov=fov, shift=shift)
    L = stage_light(room, spot_c=(0, 100, 0), spot_r=110)
    img, _ = engine.render(s, cam, W, H, L, ss=ss, shadow_center=(0, 90, 20), shadow_half=150,
                           floor=(0.0, 0.32 if room != "estudio" else 0.18, 3), dof=(dist, 0.7),
                           bg=(0.01, 0.01, 0.014), ao_radius=3.0, exposure=exposure, bloom=0.06)
    save(name, img)
    # where the hands fall in the picture (hands.py and sheet 09 crop by them)
    lms = {}
    for h in (0, 1):
        sx, sy, _ = cam.project(pts["landmarks"][h], W, H)
        lms[h] = np.stack([sx, sy], 1).tolist()
    json.dump(lms, open(os.path.join(OUT, "renders", name + ".hands.json"), "w"))


def sax_alone(name, inst, az, finish="oro", W=700, H=900, pressed=("B", "A", "G"), el=0.12,
              crop=None, fov=28, dist_k=2.5, center=None, bg=(0.02, 0.022, 0.03)):
    if not todo(name):
        return
    s = engine.Scene()
    mats.sax_mats(s, finish)
    parts, pts, I = sax.build(inst, pressed=pressed, finish=finish)
    for (p, t, n, uv), m in parts:
        s.add(p, t, m, normals=n, uv=uv)
    c = np.array([3.0, I["top"] * 0.64, 0]) if center is None else np.asarray(center, float)
    d = I["top"] * dist_k
    cam = cam_az(c, az, d, el=el, fov=fov)
    img, _ = engine.render(s, cam, W, H, studio_light(az), ss=2, shadow_center=c, shadow_half=60,
                           bg=bg, ao_radius=1.0, bloom=0.25)
    save(name, img)


def detail(name, inst, part, W=600, H=600, finish="oro", pressed=("B", "A", "G")):
    if not todo(name):
        return
    s = engine.Scene()
    mats.sax_mats(s, finish)
    parts, pts, I = sax.build(inst, pressed=pressed, finish=finish)
    for (p, t, n, uv), m in parts:
        s.add(p, t, m, normals=n, uv=uv)
    if part == "neck":
        c = (pts["mouth"] + pts["top"]) / 2 + np.array([0, 4, 0])
        cam = cam_az(c, 60, 48, el=0.15, fov=30)
    elif part == "keys":
        c = (pts["touch_B"] + pts["touch_G"]) / 2
        cam = cam_az(c, 22, 34, el=0.2, fov=30)
    else:  # bell
        c = pts["bell"] - np.array([0, 3, 0])
        cam = cam_az(c, 40, 46, el=0.45, fov=30)
    img, _ = engine.render(s, cam, W, H, Light(), ss=3, shadow_center=c, shadow_half=40,
                           bg=(0.02, 0.022, 0.03), ao_radius=0.4, bloom=0.25)
    save(name, img)


def hands(name, note, who="woman", inst="alto", W=520, H=640, az=14):
    if not todo(name):
        return
    s, pts = player_scene(who, inst, note, "escenario", mic=False)
    hl = pts["hands"]
    c = (hl[0][1][1] + hl[1][1][1]) / 2
    cam = cam_az(c, az, 70, el=0.12, fov=34)
    L = stage_light("escenario", spot_c=(0, 100, 0), spot_r=110)
    img, _ = engine.render(s, cam, W, H, L, ss=2, shadow_center=(0, 100, 20), shadow_half=80,
                           bg=(0.01, 0.01, 0.014), ao_radius=1.2, dof=(78, 0.4))
    save(name, img)


def shared(name, W=1600, H=760, seat=None):
    """One stage for every instrument: the two saxophonists in the winds' places, the chairs
    and stands of the sections still to come round them. `seat` = "alto" frames the shared
    stage from the alto's own camera (her view's medium shot), the others still there."""
    if not todo(name):
        return
    s = engine.Scene()
    stage.props_mats(s)
    stage.room(s, "escenario", yaw=-8)
    player.build(s, "woman", "alto", "G4", offset=(-48, 0, 30), yaw_body=14)
    player.build(s, "man", "tenor", "D4", offset=(95, 0, -55), yaw_body=-16)
    # the sections still to come sit in two arcs behind and beside the winds, every chair
    # and stand facing one conductor's point in front of the stage
    C = np.array([0.0, 0.0, 260.0])
    for radius, angles in ((400, (-62, -48, -34, 34, 48, 62)), (500, (-40, -27, -14, 0, 14, 27, 40))):
        for deg in angles:
            a = np.radians(deg)
            p = C + np.array([np.sin(a) * radius, 0, -np.cos(a) * radius])
            if p[2] < -120:
                continue      # behind the curtain: its desk came through the folds
            f = C - p
            stage.chair(s, p, face=f)
            stage.music_stand(s, p + geo_n(f) * 55, height=95, face=-f)
    cam = cam_az((10, 95, 0), -8, 560, el=0.16, fov=32)
    L = stage_light("escenario", spot_c=(0, 100, 0), spot_r=260)
    if seat == "alto":
        # her seat's camera: the view's medium shot (az 28, 250 cm) turned with her body
        cam = cam_az((-55, 104, 32), 28 + 14, 250, el=0.05, fov=30)
        L = stage_light("escenario", spot_c=(-48, 100, 30), spot_r=120)
    img, _ = engine.render(s, cam, W, H, L, ss=2, shadow_center=(0, 80, 0), shadow_half=320,
                           floor=(0.0, 0.14, 3), dof=(250 if seat else 560, 0.5), bg=(0.01, 0.01, 0.014),
                           ao_radius=4.0, bloom=0.1)
    save(name, img)


def geo_n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def motion(name, breath, sway, note):
    hero(name, "woman", "alto", note, W=520, H=640, dist=190, target_y=118, fov=30, az=28,
         breath=breath, sway=sway, mic=False)


def main():
    global OUT, FORCE
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    FORCE = "--force" in sys.argv
    OUT = args[0]
    only = args[1:]
    jobs = {
        "hero-alto": lambda: hero("hero-alto", "woman", "alto", "G4", dist=300, target_y=100),
        "hero-tenor": lambda: hero("hero-tenor", "man", "tenor", "D4", az=10, dist=330, target_y=112),
        "view-alto": lambda: hero("view-alto", "woman", "alto", "G4", W=1208, H=848, dist=250,
                                  target_y=104, fov=30, az=28),
        "view-alto-dia": lambda: hero("view-alto-dia", "woman", "alto", "G4", room="estudio", W=1208,
                                      H=848, dist=250, target_y=104, fov=30, az=28, exposure=1.15),
        "alto-front": lambda: sax_alone("alto-front", "alto", 34),
        "tenor-front": lambda: sax_alone("tenor-front", "tenor", 34),
        "alto-side": lambda: sax_alone("alto-side", "alto", 80),
        "detail-neck": lambda: detail("detail-neck", "alto", "neck"),
        "detail-keys": lambda: detail("detail-keys", "alto", "keys"),
        "detail-bell": lambda: detail("detail-bell", "alto", "bell"),
    }
    jobs["stage-shared"] = lambda: shared("stage-shared")
    jobs["stage-cam-alto"] = lambda: shared("stage-cam-alto", W=1208, H=848, seat="alto")
    jobs["motion-inhala"] = lambda: motion("motion-inhala", 1.0, 0.0, "C#5")
    jobs["motion-ataque"] = lambda: motion("motion-ataque", 0.0, 0.0, "G4")
    jobs["motion-vibrato"] = lambda: motion("motion-vibrato", 0.3, 1.0, "D4")
    for f in FINISHES:
        jobs["finish-" + f] = (lambda f=f: sax_alone("finish-" + f, "alto", 34, finish=f, W=360, H=480))
    for note in ("D4", "G4", "A4", "C#5"):
        jobs["hands-" + note] = (lambda note=note: hands("hands-" + note.replace("#", "s"), note))
    for room in ("escenario", "club", "estudio"):
        jobs["room-" + room] = (lambda room=room: hero("room-" + room, "woman", "alto", "G4", room=room,
                                                      W=640, H=400, dist=330, fov=28, ss=2, target_y=100))
    for k, f in jobs.items():
        if only and not any(o in k for o in only):
            continue
        print("==", k)
        f()


if __name__ == "__main__":
    main()
