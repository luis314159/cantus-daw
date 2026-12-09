#!/usr/bin/env python3
"""The winds' per-file notes (W0, 2026-12-09): one `notes.tsv` per set under
`tools/sound-refs/sources/winds/<set>/`, read from the files under `$CANTUS_REFS/winds/<set>/`
and their sources' own metadata.

    python -I tools/sound-refs/sources/winds/make_notes.py [set ...]

Columns: path (relative to the set's folder), kind (sax-soprano, sax-alto, sax-tenor,
sax-baritone, saxello, flute, oboe, clarinet, bassoon, trumpet, horn, trombone, tuba),
instrument (the physical instrument: ADR 0160 counts each once), player, articulation, note,
dynamic, licence, credit. Empty where the source does not say. Standard library only.
"""
import csv
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import cantus_paths  # noqa: E402

REFS = cantus_paths.refs() / "winds"
COLS = ("path", "kind", "instrument", "player", "articulation", "note", "dynamic", "licence", "credit")
AUDIO = (".wav", ".aif", ".aiff", ".flac", ".mp3", ".ogg")


def audio(d):
    return sorted(p for p in d.rglob("*") if p.is_file() and p.suffix.lower() in AUDIO)


def write(name, rows):
    out = HERE / name / "notes.tsv"
    rows = sorted(rows, key=lambda r: r["path"])
    with open(out, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(f"# {name}: one row per audio file under $CANTUS_REFS/winds/{name}/ (make_notes.py)\n")
        fh.write("\t".join(COLS) + "\n")
        for r in rows:
            fh.write("\t".join(str(r.get(c, "") or "").replace("\t", " ").replace("\n", " ") for c in COLS) + "\n")
    print(f"{name}: {len(rows)} rows")


# ------------------------------------------------------------------ Good-sounds

GS_KIND = {"sax_alto": "sax-alto", "sax_tenor": "sax-tenor", "sax_soprano": "sax-soprano",
           "sax_baritone": "sax-baritone", "flute": "flute", "oboe": "oboe", "clarinet": "clarinet",
           "trumpet": "trumpet"}


def good_sounds():
    d = REFS / "good-sounds"
    meta = cantus_paths.refs() / "study" / "good-sounds" / "meta"
    sounds = json.loads((meta / "sounds.json").read_text(encoding="utf-8"))
    takes = json.loads((meta / "takes.json").read_text(encoding="utf-8"))
    packs = json.loads((meta / "packs.json").read_text(encoding="utf-8"))
    by_file = {t["filename"]: t for t in takes.values()}
    rows = []
    for p in audio(d):
        rel = p.relative_to(d).as_posix()
        t = by_file.get(rel.split("good-sounds/", 1)[-1])
        s = sounds.get(str(t["sound_id"])) if t else None
        if not s:
            rows.append({"path": rel})
            continue
        kind = GS_KIND.get(s["instrument"] or "", s["instrument"] or "")
        pack = packs.get(str(s["pack_id"]), {}).get("name", "")
        klass = s.get("klass") or ""
        art = klass + (f" ({pack})" if pack else "")
        if t.get("freesound_id"):
            art += f" freesound:{t['freesound_id']}"
        note = f"{s['note']}{s['octave']}" if s.get("note") else ""
        rows.append({"path": rel, "kind": kind, "instrument": f"Good-sounds {kind} ({s['player']})",
                     "player": s["player"], "articulation": art, "note": note,
                     "dynamic": s.get("dynamics") or "", "licence": "CC-BY-4.0 (owner's ruling 2026-12-09)",
                     "credit": "Good-sounds dataset, MTG-UPF (Romani Picas, Parra Rodriguez, Dabiri, Serra)"})
    write("good-sounds", rows)


# ------------------------------------------------------------------ Iowa

def iowa():
    d = REFS / "iowa"
    rows = []
    for p in audio(d):
        rel = p.relative_to(d).as_posix()
        sub, name = rel.split("/", 1)
        f = name.split(".")
        kind = "sax-alto" if f[0] == "AltoSax" else "sax-soprano"
        horn = "alto" if kind == "sax-alto" else "soprano"
        if f[1] == "ambient":
            rows.append({"path": rel, "kind": kind, "articulation": "the chamber's noise floor"})
            continue
        vib = "vibrato" if f[1].lower() == "vib" else "non-vibrato"
        old = sub.endswith("1997")
        rows.append({"path": rel, "kind": kind,
                     "instrument": f"Iowa {horn} 1997 (Michael Giles)" if old else f"Iowa {horn} post-2012 (player not stated)",
                     "player": "Michael Giles" if old else "",
                     "articulation": f"sustain, {vib}" + (", chromatic run" if old else ""),
                     "note": f[3] if len(f) > 3 else "", "dynamic": f[2],
                     "licence": "custom ('without restrictions'; ADR 0042 amendment 2026-12-09)",
                     "credit": "University of Iowa Electronic Music Studios (Lawrence Fritts)"})
    write("iowa", rows)


# ------------------------------------------------------------------ VCSL

def vcsl():
    d = REFS / "vcsl"
    rows = []
    for p in audio(d):
        rel = p.relative_to(d).as_posix()
        horn = "saxello" if "/Saxello/" in rel else "sax-tenor"
        folder = rel.split("/")[-2]
        note = re.search(r"_([A-G]#?\d)_", p.name)
        vl = re.search(r"_vl(\d)", p.name)
        art = {"Non-Vibrato": "sustain, non-vibrato", "Vibrato": "sustain, vibrato", "Staccato": "staccato"}.get(folder, folder)
        rows.append({"path": rel, "kind": horn, "instrument": f"VCSL {horn} (Brett)", "player": "Brett",
                     "articulation": art, "note": note.group(1) if note else "",
                     "dynamic": f"vl{vl.group(1)}" if vl else "", "licence": "CC0-1.0",
                     "credit": "Versilian Studios LLC (courtesy)"})
    write("vcsl", rows)


# ------------------------------------------------------------------ Karoryfer

def sfz_keys(files):
    """sample file name -> pitch_keycenter (or key) from SFZ maps (opcodes may share a line)."""
    out = {}
    for f in files:
        text = f.read_text(encoding="utf-8", errors="replace")
        for region in re.split(r"<region>", text)[1:]:
            region = region.split("<", 1)[0]
            s = re.search(r"sample=(\S+?\.wav)", region, flags=re.I)
            k = re.search(r"(?:pitch_keycenter|key)=(\S+)", region)
            if s and k:
                out.setdefault(Path(s.group(1).replace("\\", "/")).name.lower(), k.group(1))
    return out


def karoryfer():
    d = REFS / "karoryfer"
    keys = sfz_keys(sorted((d / "Bear_Sax" / "Programs").rglob("*.sfz")))
    rows = []
    for p in audio(d):
        rel = p.relative_to(d).as_posix()
        n = p.stem
        if rel.startswith("Weresax/"):
            m = re.match(r"([a-g]b?\d)_(f|p)_rr(\d)_(cnd|dnm)", n)
            rows.append({"path": rel, "kind": "sax-alto", "instrument": "Karoryfer Weresax alto",
                         "articulation": "sustain, " + ("clean condenser" if m and m.group(4) == "cnd" else "overdriven dynamic"),
                         "note": m.group(1) if m else "", "dynamic": m.group(2) if m else "",
                         "licence": "CC0-1.0", "credit": "Karoryfer Lecolds (courtesy)"})
            continue
        m = re.match(r"([a-g]b?\d)_(vl\d|close|open|looped|single)", n)
        if m:
            art = {"close": "staccato, close mic", "open": "staccato, open mic", "looped": "sustain, looped",
                   "single": "single cycle (synth mode, not a recording to judge)"}.get(m.group(2), "sustain")
            note, dyn = m.group(1), (m.group(2) if m.group(2).startswith("vl") else "")
            if m.group(2) == "looped":
                dyn = "f" if "_f" in n[len(m.group(0)):] else "p"
        else:
            art = ("growl" if n.startswith("growl") else "subtone" if n.startswith("subtone")
                   else "breath / key noise" if "breath" in n or "noise" in n else n)
            note, dyn = keys.get(p.name.lower(), ""), ""
        rows.append({"path": rel, "kind": "sax-baritone", "instrument": "Karoryfer Bear Sax (1926 Conn baritone)",
                     "articulation": art, "note": note, "dynamic": dyn, "licence": "CC0-1.0",
                     "credit": "Karoryfer Lecolds (courtesy)"})
    write("karoryfer", rows)


# ------------------------------------------------------------------ TinySOL

TS_KIND = {"Sax_Alto": "sax-alto", "Flute": "flute", "Oboe": "oboe", "Clarinet_Bb": "clarinet",
           "Bassoon": "bassoon", "Trumpet_C": "trumpet", "Horn": "horn", "Trombone": "trombone",
           "Bass_Tuba": "tuba"}


def tinysol():
    d = REFS / "tinysol"
    meta = {}
    with open(d / "TinySOL_metadata.csv", encoding="utf-8") as fh:
        for r in csv.DictReader(fh):
            meta[r["Path"]] = r
    rows = []
    for p in audio(d):
        rel = p.relative_to(d).as_posix()
        r = meta.get(rel, {})
        folder = rel.split("/")[1]
        retuned = r.get("Needed digital retuning") == "TRUE"
        rows.append({"path": rel, "kind": TS_KIND.get(folder, folder), "instrument": f"TinySOL {folder}",
                     "articulation": (r.get("Technique (in full)") or "") + (", retuned digitally" if retuned else ""),
                     "note": r.get("Pitch", ""), "dynamic": r.get("Dynamics", ""), "licence": "CC-BY-4.0",
                     "credit": "TinySOL, Cella et al., IRCAM"})
    write("tinysol", rows)


# ------------------------------------------------------------------ SaxTimbre

def saxtimbre():
    d = REFS / "saxtimbre"
    rows = []
    for p in audio(d):
        rel = p.relative_to(d).as_posix()
        folder = rel.split("/")[0]
        n = p.stem
        dyn = re.search(r"(VeryLoud|Loud|Medium|VerySoft|Soft)$", n)
        note = re.search(r"(Low|Medium|High|Altissimo)-([A-G]b?)", n)
        if folder == "Subtones":
            nn = re.search(r"\.\s*([A-G]b?)", n)
            note_s = nn.group(1) if nn else ""
        else:
            note_s = f"{note.group(1)} {note.group(2)}" if note else ""
        rows.append({"path": rel, "kind": "sax-tenor", "instrument": "SaxTimbre tenor",
                     "articulation": {"Long NON Vibrato": "long tone, non-vibrato", "Long Vibrato": "long tone, vibrato"}.get(folder, folder.lower()),
                     "note": note_s if folder != "Multiphonics" else f"fingering {n}",
                     "dynamic": dyn.group(1) if dyn else "", "licence": "CC0-1.0",
                     "credit": "Nadia Carvalho et al., INESC TEC (courtesy)"})
    write("saxtimbre", rows)


# ------------------------------------------------------------------ ChoraleBricks

CB_KIND = {"as": "sax-alto", "bs": "sax-baritone", "fl": "flute", "ob": "oboe", "cl": "clarinet", "tp": "trumpet"}
CB_PART = {"01": "soprano part", "02": "alto part", "03": "tenor part", "04": "bass part"}


def chorale_bricks():
    d = REFS / "chorale-bricks"
    base = d / "01_AudioAndAnnotations"
    players = {}
    mt = base / "metadata_tracks.csv"
    if mt.exists():
        with open(mt, encoding="utf-8") as fh:
            sample = fh.read(2048)
            fh.seek(0)
            rd = csv.DictReader(fh, delimiter=";" if sample.count(";") > sample.count(",") else ",")
            for r in rd:
                key = (r.get("song") or r.get("song_id") or "", r.get("track") or r.get("filename") or r.get("track_id") or "")
                players[key] = r
    rows = []
    for p in audio(d):
        rel = p.relative_to(d).as_posix()
        m = re.match(r"(\d\d)_([a-z]+)$", p.stem)
        if not m or "/tracks/" not in rel:
            continue
        song = rel.split("/")[1]
        r = next((v for (s, t), v in players.items() if s and s in song and t and p.stem in t), {})
        player = r.get("performer") or r.get("performer_id") or r.get("player") or ""
        rows.append({"path": rel, "kind": CB_KIND.get(m.group(2), m.group(2)),
                     "instrument": f"ChoraleBricks {CB_KIND.get(m.group(2), m.group(2))}" + (f" ({player})" if player else ""),
                     "player": player, "articulation": f"legato chorale line, {CB_PART.get(m.group(1), '')} of {song}",
                     "note": "see annotations/*_notes.csv", "dynamic": "", "licence": "CC-BY-4.0",
                     "credit": "ChoraleBricks, Balke, Berndt, Mueller (AudioLabs Erlangen)"})
    write("chorale-bricks", rows)


# ------------------------------------------------------------------ Freesound previews

FS_LIC = {"Creative Commons 0": "CC0-1.0", "Attribution 4.0": "CC-BY-4.0", "Attribution 3.0": "CC-BY-3.0"}


def freesound():
    d = REFS / "freesound"
    man = {m["id"]: m for m in json.loads((HERE / "freesound" / "manifest.json").read_text(encoding="utf-8"))}
    rows = []
    for p in audio(d):
        rel = p.relative_to(d).as_posix()
        sid = int(p.name.split("_", 1)[0])
        m = man.get(sid, {})
        rows.append({"path": rel, "kind": m.get("kind", ""), "instrument": m.get("instrument", ""),
                     "player": m.get("player", ""), "articulation": m.get("articulation", m.get("title", "")),
                     "note": m.get("note", ""), "dynamic": m.get("dynamic", ""),
                     "licence": FS_LIC.get(m.get("licence_text", ""), m.get("licence_text", "")),
                     "credit": f"{m.get('user', '')} (freesound.org/s/{sid}/)"})
    write("freesound", rows)


# ------------------------------------------------------------------ PD 78s and Commons

def pd_commons():
    d = REFS / "pd-commons"
    info = {
        "saxarella": ("sax-alto", "Rudy Wiedoeft (1923, Victor)", "Rudy Wiedoeft", "solo with piano (Frank E. Banta); acoustic 78"),
        "saxema": ("sax-alto", "Rudy Wiedoeft (1924)", "Rudy Wiedoeft", "solo with piano (Frank E. Banta); acoustic 78"),
        "saxanola": ("sax-alto", "Clyde Doerr (1922, Victor)", "Clyde Doerr", "solo with piano (Rosario Bourdon); acoustic 78"),
        "Sax_growl": ("sax-baritone", "thanvannispen's brother's baritone", "Matthias", "growl"),
    }
    rows = []
    for p in audio(d):
        rel = p.relative_to(d).as_posix()
        k = next(k for k in info if k in p.name)
        kind, inst, player, art = info[k]
        pd = rel.startswith("pd78/")
        rows.append({"path": rel, "kind": kind if not pd else "saxophone (C-melody or alto NV)",
                     "instrument": inst, "player": player, "articulation": art,
                     "licence": "US public domain (17 U.S.C. 1401; PD Mark 1.0)" if pd else "CC-BY-3.0",
                     "credit": "Library of Congress National Jukebox" if pd else "thanvannispen (Wikimedia Commons / freesound 37958)"})
    write("pd-commons", rows)


SETS = {"good-sounds": good_sounds, "iowa": iowa, "vcsl": vcsl, "karoryfer": karoryfer, "tinysol": tinysol,
        "saxtimbre": saxtimbre, "chorale-bricks": chorale_bricks, "freesound": freesound, "pd-commons": pd_commons}

if __name__ == "__main__":
    for name in sys.argv[1:] or SETS:
        SETS[name]()
