//! An editor reads nothing from an insert that is not heard (round 51), on the boot path: an
//! app made by `CantusApp::assemble`, the insert added to a strip and its editor open, the song
//! played through the real engine.
//!
//! The engine keeps the last reading an insert sent, and only a new one replaces it. An insert
//! it does not run sends none, so its face kept the needles up for as long as that lasted. Three
//! ways to it, each held here: the insert is bypassed, its strip's whole chain is switched off,
//! or low-latency monitoring turns it off. A bypassed insert that has latency still runs (its
//! dry line is what is heard, ADR 0022): its numbers are not of anything heard, so they are not
//! read either. Back in, the readings go on.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::views::fx::host::{DawHost, FxHost};
use cantus_ui::CantusApp;
use egui::{Pos2, Rect, Vec2};

struct Rig {
    app: CantusApp,
    proc: cantus_engine::Processor,
    ctx: egui::Context,
    t: f64,
    strip: StripId,
    fx: EffectId,
}

impl Rig {
    /// A band playing through a `kind` on its first track's strip, its editor open.
    fn new(kind: EffectKind) -> Rig {
        static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
        let data = DIR.get_or_init(|| {
            let d = tempfile::tempdir().unwrap();
            std::env::set_var("CANTUS_DATA_DIR", d.path());
            std::fs::write(
                d.path().join("settings.json"),
                r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
            )
            .unwrap();
            d
        });
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        let files = Files::read(data.path(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
        let (engine, proc) = EngineHandle::manual(48_000.0);
        let mut app = CantusApp::assemble(&ctx, files, Some(band), engine, None, None, None, false);
        let strip = app.project().tracks[0].strip.expect("a strip");
        app.add_effect(strip, kind);
        let slot = app.project().strip(strip).unwrap().effects.last();
        let fx = slot.unwrap().id;
        let mut r = Rig {
            app,
            proc,
            ctx,
            t: 0.0,
            strip,
            fx,
        };
        r.run(3);
        r.app.open_effect_editor(strip, fx);
        r.app.toggle_play();
        r
    }

    /// `n` frames, a block of the song before each; the loudest sample heard.
    fn run(&mut self, n: usize) -> f32 {
        let mut most = 0f32;
        for _ in 0..n {
            let mut out = vec![0f32; 512 * 2];
            self.proc.process(&mut out, 2);
            most = out.iter().fold(most, |m, x| m.max(x.abs()));
            self.t += 1.0 / 60.0;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1700.0, 1000.0))),
                time: Some(self.t),
                predicted_dt: 1.0 / 60.0,
                ..Default::default()
            };
            let app = &mut self.app;
            let mut full = self.ctx.run_ui(input, |ui| app.frame(ui));
            full.textures_delta.clear();
        }
        most
    }

    /// What its editor is given.
    fn reads(&mut self) -> bool {
        let host = DawHost::new(&mut self.app, self.strip, self.fx, "test");
        host.telemetry().iter().any(|v| *v != 0.0)
    }

    /// Read while it runs, not while `off`, and again once back.
    fn holds(&mut self, what: &str, set: impl Fn(&mut Rig, bool)) {
        self.run(30);
        assert!(self.reads(), "{what}: in the chain, it is read");
        set(self, true);
        let loud = self.run(30);
        assert!(loud > 1e-3, "{what}: the song plays on past it");
        assert!(!self.reads(), "{what}: not heard, and read");
        set(self, false);
        self.run(30);
        assert!(self.reads(), "{what}: back, it is read again");
    }
}

fn bypass(r: &mut Rig, bypass: bool) {
    let (strip, effect) = (r.strip, r.fx);
    r.app.exec(Command::SetEffectBypass {
        strip,
        effect,
        bypass,
    });
}

#[test]
fn a_bypassed_insert_is_not_read() {
    Rig::new(EffectKind::BusCompressor).holds("bypassed", bypass);
}

#[test]
fn a_bypassed_insert_with_latency_is_not_read() {
    let mut r = Rig::new(EffectKind::Limiter);
    r.run(4);
    r.holds("bypassed with latency", bypass);
}

#[test]
fn an_insert_of_a_chain_switched_off_is_not_read() {
    Rig::new(EffectKind::BusCompressor).holds("the chain off", |r, off| {
        let id = r.strip;
        r.app.exec(Command::SetStripFxEnabled { id, enabled: !off });
    });
}

/// Arm the song's track and hold the rig's insert to it while monitoring turns `off` inserts
/// off.
fn off_for_monitoring(mut r: Rig, off: usize) {
    use cantus_ui::views::freeze_monitor as monitor;
    let id = r.app.project().tracks[0].id;
    r.app.exec(Command::SetTrackArmed { id, armed: true });
    r.app.settings.low_latency_ms = 1.0;
    r.holds("off for monitoring", |r, on| {
        r.app.settings.low_latency = on;
        cantus_ui::freeze::apply_low_latency(&mut r.app);
        r.run(2);
        assert_eq!(monitor::turned_off(&r.app, r.strip, r.fx), on, "named");
        let names = monitor::bypassed_names(&r.app);
        let all = if on {
            names.len() >= off
        } else {
            names.is_empty()
        };
        assert!(all, "every one of {off} by name: {names:?}");
    });
}

#[test]
fn an_insert_low_latency_monitoring_turns_off_is_not_read() {
    off_for_monitoring(Rig::new(EffectKind::Limiter), 1);
}

/// The engine named the first eight it turned off, and an editor of the ninth went on reading
/// what its unit last said.
#[test]
fn nor_is_the_twelfth_it_turns_off() {
    let mut r = Rig::new(EffectKind::Limiter);
    for _ in 0..11 {
        r.app.add_effect(r.strip, EffectKind::Limiter);
    }
    let chain = &r.app.project().strip(r.strip).unwrap().effects;
    assert!(chain.len() >= 12, "{}", chain.len());
    r.fx = chain.last().unwrap().id;
    r.app.open_effect_editor(r.strip, r.fx);
    r.run(4);
    off_for_monitoring(r, 12);
}
