//! The hero (round 51): the headline beside what Cantus is, "Hear a song" and the cover
//! (`cover.rs`), the measured proof strip under it, and the playable rack in its own section.

use yew::prelude::*;

use crate::icons;
use crate::lang::use_lang;
use crate::platform::Os;
use crate::rack::Rack;

/// The longest paragraphs, in their order on the page: compiled natively only; the WebAssembly
/// reads them from `/unit-text.json` (`unit_text::page`), to stay inside its budget (round 51).
#[cfg(not(target_arch = "wasm32"))]
pub const PROSE: [(&str, &str); 1] = [
    (
        "Same quiet laptop (AMD Ryzen 7 7735HS, Windows 11), same script, five starts each: Cantus beta 14 on 2026-11-11, REAPER 7.85 and FL Studio 24.1.2 on 2026-11-09. ",
        "La misma laptop tranquila (AMD Ryzen 7 7735HS, Windows 11), el mismo script, cinco arranques cada uno: Cantus beta 14 el 2026-11-11, REAPER 7.85 y FL Studio 24.1.2 el 2026-11-09. ",
    ),
];

pub const GITHUB: &str = "https://github.com/luis314159/cantus-daw";
pub const RELEASES: &str = "https://github.com/luis314159/cantus-daw/releases";
/// The newest release's installer, straight down: GitHub redirects `releases/latest/download/`
/// to the latest release's file of that name, which every release also publishes under this
/// stable name (ADR 0048 §7; an xtask test keeps it equal to the packager's and the release
/// workflow's). It answers only once the repository and its releases are public.
pub const DOWNLOAD: &str =
    "https://github.com/luis314159/cantus-daw/releases/latest/download/Cantus-windows-x64-setup.exe";
/// Linux's AppImage and the Mac's disk image, the same way (ADR 0067). The download card
/// links them only when the latest release holds them (`shelf.rs`). The AppImage under the
/// AppImage catalogue's naming (beta.16 on, ADR 0067's amendment); every release still
/// publishes it as `Cantus-linux-x86_64.AppImage` too, for the links already out there.
pub const DOWNLOAD_LINUX: &str =
    "https://github.com/luis314159/cantus-daw/releases/latest/download/Cantus-x86_64.AppImage";
pub const DOWNLOAD_MACOS: &str =
    "https://github.com/luis314159/cantus-daw/releases/latest/download/Cantus-macos-universal.dmg";
/// The stable names those links end in, which the latest release's file list is searched for.
pub const STABLE_APPIMAGE: &str = "Cantus-x86_64.AppImage";
pub const STABLE_DMG: &str = "Cantus-macos-universal.dmg";
/// The calm line beside every download button (round 41): what a beta means for your work.
pub const BETA_NOTE: (&str, &str) = (
    "It is a beta: save often and keep backups of your projects.",
    "Es una beta: guarda a menudo y conserva copias de seguridad de tus proyectos.",
);
/// Where a Windows 10 user tells us how it went (the hardware report has a field for the
/// system): Windows 10 is not tried yet, and only its users can try it.
pub const WIN10_REPORT: &str = "https://github.com/luis314159/cantus-daw/issues/new?template=hardware_report.yml&title=%5BWindows%2010%5D%20";
/// The issues already fixed: the honest answer to "does anyone listen?".
pub const CLOSED_ISSUES: &str =
    "https://github.com/luis314159/cantus-daw/issues?q=is%3Aissue+is%3Aclosed";
/// The DAW's version, from the repository's `Cargo.toml` at build time (`build.rs`).
pub const VERSION: &str = env!("CANTUS_VERSION");

/// `0.1.0-beta.13` → `beta 13`, as the hero's line says it.
pub fn version_short() -> String {
    match VERSION.split_once("-beta.") {
        Some((_, n)) => format!("beta {n}"),
        None => VERSION.to_string(),
    }
}

#[function_component(Hero)]
pub fn hero() -> Html {
    let l = use_lang().lang;
    let os = use_state(Os::detect);
    let shelf = crate::shelf::use_shelf();
    let to = crate::nav::href(l, "/download");
    let primary = match *os {
        Os::Mobile => html! { <crate::nav::SendLink /> },
        Os::Linux if shelf.linux => html! {
            <a class="btn btn-primary" href={to}>{ icons::arrow_down() }{ l.t("Download for Linux", "Descargar para Linux") }<small>{ "AppImage" }</small></a>
        },
        Os::MacOs if shelf.macos => html! {
            <a class="btn btn-primary" href={to}>{ icons::arrow_down() }{ l.t("Download the macOS preview", "Descargar la vista previa para macOS") }</a>
        },
        Os::Linux | Os::MacOs => html! {
            <a class="btn btn-primary" href={to}>{ icons::arrow_down() }{ l.t("Get Cantus", "Consigue Cantus") }</a>
        },
        Os::Windows => html! {
            <a class="btn btn-primary" href={to}>{ icons::arrow_down() }{ l.t("Download for Windows", "Descargar para Windows") }<small>{ "64-bit" }</small></a>
        },
    };
    html! {
        <>
        <section class="hero" id="top">
            <div class="wrap hero-copy">
                <h1>{ l.t("Finish the song", "Termina la canción") }<span class="stop">{ "." }</span></h1>
                <div class="hero-side">
                    <p class="hero-sub">{ l.t("A complete DAW, free and open source. It brings its own instruments and effects, each drawn by hand so you can see what it does to your sound.", "Un DAW completo, gratis y de código abierto. Trae sus propios instrumentos y efectos, cada uno dibujado a mano para que veas lo que hace con tu sonido.") }</p>
                    <div class="hero-cta">
                        { primary }
                        <HearSong />
                    </div>
                    if *os == Os::Mobile {
                        <p class="hero-phone">{ icons::desktop() }{ l.t("Cantus is a desktop program: Windows, Linux", "Cantus es un programa de escritorio: Windows, Linux") }{ " · " }{ shelf.mac(l) }</p>
                    } else {
                        <p class="hero-facts">
                            <span class="hero-ver">{ version_short() }</span>
                            <span><b>{ "Windows" }</b>{ l.t(" & ", " y ") }<b>{ "Linux" }</b></span>
                            <span>{ shelf.mac(l) }</span>
                            <span>{ l.t("No account, no subscription", "Sin cuenta ni suscripción") }</span>
                        </p>
                    }
                </div>
            </div>
            <crate::cover::CoverStage />
        </section>
        <Proof />
        </>
    }
}

/// "Hear a song": Neon Tide, the house demo, made and mastered in Cantus — the excerpt
/// the listening section plays (`assets/demos/house.mp3`).
#[function_component(HearSong)]
pub fn hear_song() -> Html {
    let l = use_lang().lang;
    let playing = use_state(|| false);
    let audio = use_mut_ref(|| None::<web_sys::HtmlAudioElement>);
    {
        let (audio, playing_h) = (audio.clone(), playing.clone());
        use_effect_with(*playing, move |on| {
            let timer = on.then(|| {
                gloo_timers::callback::Interval::new(200, move || {
                    if let Some(a) = audio.borrow().as_ref() {
                        if a.ended() {
                            playing_h.set(false);
                        }
                    }
                })
            });
            move || drop(timer)
        });
    }
    {
        let audio = audio.clone();
        use_effect_with((), move |_| {
            move || {
                if let Some(a) = audio.borrow_mut().take() {
                    let _ = a.pause();
                }
            }
        });
    }
    let click = {
        let (audio, playing) = (audio.clone(), playing.clone());
        Callback::from(move |_| {
            let mut slot = audio.borrow_mut();
            if slot.is_none() {
                *slot = web_sys::HtmlAudioElement::new_with_src("/demos/house.mp3").ok();
            }
            if let Some(a) = slot.as_ref() {
                if *playing {
                    let _ = a.pause();
                    playing.set(false);
                } else {
                    if a.ended() {
                        a.set_current_time(0.0);
                    }
                    let _ = a.play();
                    playing.set(true);
                }
            }
        })
    };
    html! {
        <button type="button" class="btn btn-quiet hear-song" onclick={click} aria-pressed={playing.to_string()}
                aria-label={if *playing { l.t("Pause Neon Tide", "Pausar Neon Tide") } else { l.t("Hear a song: Neon Tide, made in Cantus", "Escuchar una canción: Neon Tide, hecha en Cantus") }}>
            { if *playing { icons::pause() } else { icons::play() } }
            { if *playing { l.t("Pause Neon Tide", "Pausar Neon Tide") } else { l.t("Hear a song", "Escuchar una canción") } }
        </button>
    }
}

/// The measured proof under the hero: three rows won and the one lost, each with what it is
/// compared with (docs/scorecard/README.md, 2026-11-09 and 2026-11-11).
#[function_component(Proof)]
pub fn proof() -> Html {
    let l = use_lang().lang;
    let stat = |won: bool, n: &'static str, unit: &'static str, what: &'static str| {
        html! {
            <li class={classes!("stat", (!won).then_some("lost"))}>
                <span class="tag">{ if won { l.t("Won", "Ganado") } else { l.t("Lost", "Perdido") } }</span>
                <span class="n">{ n }<small>{ unit }</small></span>
                <p>{ what }</p>
            </li>
        }
    };
    html! {
        <section class="proof" aria-label={l.t("Measured against FL Studio and REAPER", "Medido frente a FL Studio y REAPER")}>
            <div class="wrap proof-in">
                <ul class="stats-row">
                    { stat(true, l.t("0.76", "0,76"), " s", l.t("to a ready window on an empty song — 2.3× sooner than REAPER", "hasta la ventana lista con una canción vacía — 2,3× antes que REAPER")) }
                    { stat(true, l.t("3.2×", "3,2×"), "", l.t("sooner than FL Studio, each on a comparable starter", "antes que FL Studio, cada uno con una plantilla comparable")) }
                    { stat(true, l.t("1.1", "1,1"), " %", l.t("of a core at rest — REAPER 2.3–3.7 %; on a starter 1.7–2.0 % against FL Studio's 6.6 %", "de un núcleo en reposo — REAPER 2,3–3,7 %; con una plantilla 1,7–2,0 % frente al 6,6 % de FL Studio")) }
                    { stat(false, "140", " MB", l.t("of memory on an empty song, down from 237 — REAPER 62 MB; on a starter 143 against FL Studio's 133", "de memoria con una canción vacía, antes 237 — REAPER 62 MB; con una plantilla 143 frente a los 133 de FL Studio")) }
                </ul>
                <p class="how">{ crate::unit_text::page("proof", 0, l).unwrap_or_default() }
                    { crate::pages::measured::newer_note(l).map(|n| format!("{n} ")).unwrap_or_default() }
                    <a href={crate::nav::href(l, "/measured")}>{ l.t("See how it was measured →", "Mira cómo se midió →") }</a></p>
            </div>
        </section>
    }
}

/// The playable channel rack, in a section of its own under the proof (round 39: the hero
/// shows the program; the rack stays one click away, "Play a groove in your browser").
#[function_component(Groove)]
pub fn groove() -> Html {
    let l = use_lang().lang;
    html! {
        <section class="section groove" id="play">
            <div class="wrap">
                <header class="sec-head">
                    <h2>{ l.t("Play a groove first", "Toca un ritmo primero") }</h2>
                    <p>{ l.t("A channel rack like the program's, in your browser: click the cells, change the tempo, press play.", "Un rack de canales como el del programa, en tu navegador: pulsa las celdas, cambia el tempo, dale a reproducir.") }</p>
                </header>
                <Rack />
            </div>
        </section>
    }
}
