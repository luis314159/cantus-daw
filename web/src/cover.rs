//! The cover (round 51): under the headline, the program with one unit's window in front of
//! it and a shelf to change which; then what is new, led by the five themes, Aurora first
//! (the owner's pick). The pictures are `assets/cover/` (`tools/cover_pictures.py`), in both
//! languages; only the ones on show are fetched large.

use yew::prelude::*;

use crate::lang::{use_lang, Lang};
use crate::nav::href;
use crate::units::pic_lang;

/// One unit on the cover: its file (and page) and what it is. Its line is [`LINES`]' own.
struct Face {
    file: &'static str,
    name: &'static str,
    /// Its page's group: `/instruments/` or `/effects/`.
    group: &'static str,
    kind: (&'static str, &'static str),
}

const FACES: [Face; 8] = [
    Face {
        file: "arca",
        name: "Arca",
        group: "/effects/",
        kind: ("Amplifier", "Amplificador"),
    },
    Face {
        file: "chorda",
        name: "Chorda",
        group: "/instruments/",
        kind: ("Modelled grand piano", "Piano de cola modelado"),
    },
    Face {
        file: "cedo",
        name: "Cedo",
        group: "/effects/",
        kind: ("Ducker", "Ducker"),
    },
    Face {
        file: "caelum",
        name: "Caelum",
        group: "/effects/",
        kind: ("Shimmer reverb", "Reverb shimmer"),
    },
    Face {
        file: "tympanum",
        name: "Tympanum",
        group: "/instruments/",
        kind: ("Acoustic drummer", "Batería acústica"),
    },
    Face {
        file: "vetus",
        name: "Vetus",
        group: "/effects/",
        kind: ("Lo-fi", "Lo-fi"),
    },
    Face {
        file: "vinculum",
        name: "Vinculum",
        group: "/effects/",
        kind: ("Bus compressor", "Compresor de bus"),
    },
    Face {
        file: "arcus",
        name: "Arcus",
        group: "/instruments/",
        kind: ("Bowed strings", "Cuerdas con arco"),
    },
];

/// The new themes: the picture's file and the name the program gives them.
const THEMES: [(&str, (&str, &str)); 5] = [
    ("aurora", ("Aurora", "Aurora")),
    ("vitral", ("Stained Glass", "Vitral")),
    (
        "obsidiana",
        ("Obsidian & Marigold", "Obsidiana y cempasúchil"),
    ),
    ("talavera", ("Talavera", "Talavera")),
    ("neon", ("Neon Rain", "Neón bajo la lluvia")),
];

/// What is seen in each of [`FACES`], one line (out of the WebAssembly: `unit_text::PAGES`).
#[cfg(not(target_arch = "wasm32"))]
pub const LINES: [(&str, &str); 8] = [
    (
        "Each valve glows with the work it is doing. Move the cabinet and the microphone, and the curve says what changed.",
        "Cada válvula brilla según lo que está trabajando. La caja y el micrófono se mueven, y la curva dice qué cambia.",
    ),
    (
        "Open the lid, choose the room, move the microphones. It plays recorded pianos too.",
        "Abre la tapa, elige la sala y mueve los micrófonos. También toca pianos grabados.",
    ),
    (
        "A machine that bows at every hit of the kick. What you see move is the volume going down.",
        "Una máquina que se agacha con cada golpe del bombo. Lo que ves moverse es lo que baja el volumen.",
    ),
    (
        "The sky is the reverb’s tail as measured: each band an octave on its way up.",
        "El cielo es la cola de la reverb tal como se mide: cada banda, una octava que sube.",
    ),
    (
        "A drummer with microphones you move.",
        "Un baterista con micrófonos que mueves tú.",
    ),
    (
        "Turn the year and the tape ages: the pitch, the noise and what is lost, in plain sight.",
        "Gira el año y la cinta envejece: el tono, el ruido y lo que se pierde, a la vista.",
    ),
    (
        "The needles show what the engine does. Below them is the part that compresses.",
        "Las agujas marcan lo que hace el motor. Abajo está la pieza que comprime.",
    ),
    (
        "Violin, viola, cello and double bass, played by the physics of the bow.",
        "Violín, viola, violonchelo y contrabajo, tocados por la física del arco.",
    ),
];

/// What is new, a paragraph each (out of the WebAssembly too).
#[cfg(not(target_arch = "wasm32"))]
pub const NEWS: [(&str, &str); 4] = [
    (
        "Five new themes, each with its own picture and track colours. The light in the background has an off switch.",
        "Cinco temas nuevos, cada uno con su dibujo y sus colores de pista. La luz del fondo se puede apagar.",
    ),
    (
        "When the loudness you ask for is out of reach, adjusting a four-minute song went from 187 to 55 seconds on our test computer.",
        "Cuando el volumen que pides no se puede alcanzar, ajustar una canción de cuatro minutos pasó de 187 a 55 segundos en nuestro equipo de prueba.",
    ),
    (
        "A folder or the whole song on one page, with slurs, bows and articulations. You edit across its staves.",
        "Una carpeta o la canción entera en una página, con ligaduras, arcos y articulaciones. Editas en todos sus pentagramas.",
    ),
    (
        "Modelled from the reed, with no recordings. It is in development and open to try; it does not sound like a real one yet.",
        "Modelado desde la caña, sin grabaciones. Está en desarrollo y ya se puede probar; todavía no suena como uno real.",
    ),
];

/// The `i`-th text of `key` in this language.
fn text(key: &str, i: usize, l: Lang) -> String {
    crate::unit_text::page(key, i, l).unwrap_or_default()
}

fn face_picture(f: &Face, l: Lang) -> String {
    format!("/cover/{}{}.webp", f.file, pic_lang(l))
}

/// A row of buttons that chooses one of several: which, and a click on each.
fn pick(at: &UseStateHandle<usize>, i: usize, inside: Html) -> Html {
    let on = **at == i;
    let at = at.clone();
    html! {
        <button type="button" aria-pressed={if on { "true" } else { "false" }} onclick={move |_: MouseEvent| at.set(i)}>{ inside }</button>
    }
}

/// The program with the chosen unit's window in front, what it is, and the shelf.
#[function_component(CoverStage)]
pub fn cover_stage() -> Html {
    let l = use_lang().lang;
    let at = use_state(|| 0usize);
    let f = &FACES[*at];
    let (w, h) = crate::picture::SIZE;
    html! {
        <div class="hero-stage cover">
            <figure class="hero-window">
                <img src={crate::picture::program(l)} srcset={crate::picture::program_srcset(l)} sizes={crate::picture::PROGRAM_SIZES}
                     width={w.to_string()} height={h.to_string()}
                     alt={crate::picture::program_alt(l)} fetchpriority="high" decoding="async" />
                <div class="cover-face">
                    <img key={f.file} src={face_picture(f, l)} alt={format!("{}: {}", f.name, l.t(f.kind.0, f.kind.1))} decoding="async" />
                </div>
            </figure>
            <div class="cover-cap" aria-live="polite">
                <b>{ f.name }<small>{ l.t(f.kind.0, f.kind.1) }</small></b>
                <p>{ text("cover", *at, l) }</p>
                <a href={href(l, &format!("{}{}", f.group, f.file))}>{ l.t("Hear it", "Escúchalo") }<i aria-hidden="true">{ " →" }</i></a>
            </div>
            <div class="cover-shelf" role="group" aria-label={l.t("Instruments and effects on show", "Instrumentos y efectos a la vista")}>
                { for FACES.iter().enumerate().map(|(i, x)| pick(&at, i, html! {
                    <>
                        <img src={format!("/cover/{}-thumb{}.webp", x.file, pic_lang(l))} width="300" height="200" alt="" loading="lazy" decoding="async" />
                        <span>{ x.name }</span>
                    </>
                })) }
            </div>
        </div>
    }
}

/// What is new: the five themes, then three things in a few words each.
#[function_component(News)]
pub fn news() -> Html {
    let l = use_lang().lang;
    let at = use_state(|| 0usize);
    let (file, name) = THEMES[*at];
    html! {
        <section class="section news" id="news">
            <div class="wrap">
                <div class="news-themes">
                    <div>
                        <h2>{ l.t("Your studio, in the light you like", "Tu estudio, con la luz que quieras") }</h2>
                        <p>{ text("news", 0, l) }</p>
                        <div class="news-pick" role="group" aria-label={l.t("Themes", "Temas")}>
                            { for THEMES.iter().enumerate().map(|(i, (_, n))| pick(&at, i, html! { l.t(n.0, n.1) })) }
                        </div>
                    </div>
                    <img class="news-picture" src={format!("/cover/theme-{file}{}.webp", pic_lang(l))} width="1440" height="789" loading="lazy" decoding="async"
                         alt={format!("{} {}", l.t("Cantus in the theme", "Cantus con el tema"), l.t(name.0, name.1))} />
                </div>
                <div class="news-row">
                    <div>
                        <h3>{ l.t("Less waiting at export", "Menos espera al exportar") }</h3>
                        <p>{ text("news", 1, l) }</p>
                    </div>
                    <div>
                        <h3>{ l.t("A conductor’s score", "Partitura de director") }</h3>
                        <p>{ text("news", 2, l) }</p>
                    </div>
                    <div>
                        <h3>{ l.t("Halitus, a saxophone on its way", "Halitus, un saxofón en camino") }</h3>
                        <p>{ text("news", 3, l) }</p>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units_data::{EFFECTS, INSTRUMENTS};

    /// Each face on the cover is a unit of the site under the group its link names, and every
    /// picture the cover can show is in `assets/cover/`, in both languages.
    #[test]
    fn the_cover_links_to_real_pages_and_has_its_pictures() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/cover");
        assert_eq!(LINES.len(), FACES.len(), "a line for each face");
        for f in &FACES {
            let units = if f.group == "/effects/" {
                &EFFECTS[..]
            } else {
                &INSTRUMENTS[..]
            };
            assert!(
                units.iter().any(|u| u.file == f.file && u.name == f.name),
                "{} is no unit of {}",
                f.file,
                f.group
            );
            for es in ["", "-es"] {
                for part in ["", "-thumb"] {
                    let p = dir.join(format!("{}{part}{es}.webp", f.file));
                    assert!(p.is_file(), "{} is missing", p.display());
                }
            }
        }
        for (file, _) in THEMES {
            for es in ["", "-es"] {
                let p = dir.join(format!("theme-{file}{es}.webp"));
                assert!(p.is_file(), "{} is missing", p.display());
            }
        }
        assert_eq!(THEMES[0].0, "aurora", "the owner's pick comes first");
    }
}
