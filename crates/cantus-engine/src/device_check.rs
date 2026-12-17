//! What a recovery needs from the devices (round 50, ADR 0192): open **exactly** the device
//! named — never another in its place —, what a running device said it supports, and the
//! system's own word on a device that is silent: a plain shared stream of silence with
//! nothing of Cantus's engine in it.
//!
//! [`EngineHandle::start`] falls back to the system's default when a device is gone, which is
//! right when the program starts and wrong in a recovery: the sound of a concert moved to the
//! laptop's speakers is not the interface working again.

use crate::backend::{AudioConfig, EngineError, EngineHandle};
use crate::devices::{self, DeviceTelemetry};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// The system's own audio layer, by the name its users know: "Windows", "Core Audio", or on
/// Linux the server or driver in use ("PipeWire", "JACK", "ALSA").
pub fn system_layer() -> String {
    if cfg!(windows) {
        "Windows".into()
    } else if cfg!(target_os = "macos") {
        "Core Audio".into()
    } else {
        devices::host(None).id().name().to_string()
    }
}

/// Whether the driver lists an output (or an input) of exactly this name now. ASIO lists its
/// drivers from the registry — installed, not plugged in — without loading any.
pub fn listed(driver: Option<&str>, name: &str, input: bool) -> bool {
    if input {
        devices::input_devices(driver)
            .iter()
            .any(|d| d.name == name)
    } else {
        devices::output_devices_on(driver)
            .iter()
            .any(|d| d.name == name)
    }
}

/// What the system's own driver made of a plain stream to a device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plain {
    /// It opened and never called back: the device is silent for every program.
    Silent,
    /// It called back this many times.
    Calls(u64),
    /// It did not open (or its stream broke), and why.
    Refused(String),
    /// The system does not list the device.
    Missing,
}

/// Open `name` on the system's own driver as plainly as can be — shared, its own rate, format
/// and buffer, no input, no engine — play silence for `wait` and count the callbacks. Slow
/// (`wait`, and what the driver takes): never on the interface's thread.
pub fn plain_stream(name: &str, wait: Duration) -> Plain {
    let host = devices::host(None);
    let device = match host.output_devices() {
        Ok(mut it) => it.find(|d| devices::name_of(d).as_deref() == Some(name)),
        Err(e) => return Plain::Refused(devices::describe_error(&e)),
    };
    let Some(device) = device else {
        return Plain::Missing;
    };
    let own = match device.default_output_config() {
        Ok(c) => c,
        Err(e) => return Plain::Refused(devices::describe_error(&e)),
    };
    let calls = Arc::new(AtomicU64::new(0));
    let broke = Arc::new(std::sync::Mutex::new(None::<String>));
    let (n, b) = (calls.clone(), broke.clone());
    let stream = device.build_output_stream_raw(
        own.config(),
        own.sample_format(),
        move |data: &mut cpal::Data, _: &cpal::OutputCallbackInfo| {
            silence(data.sample_format(), data.bytes_mut());
            n.fetch_add(1, Ordering::Relaxed);
        },
        move |e: cpal::Error| {
            if e.kind() != cpal::ErrorKind::Xrun {
                if let Ok(mut w) = b.lock() {
                    w.get_or_insert_with(|| devices::describe_error(&e));
                }
            }
        },
        None,
    );
    let stream = match stream {
        Ok(s) => s,
        Err(e) => return Plain::Refused(devices::describe_error(&e)),
    };
    if let Err(e) = stream.play() {
        return Plain::Refused(devices::describe_error(&e));
    }
    std::thread::sleep(wait);
    drop(stream);
    let error = broke.lock().ok().and_then(|mut w| w.take());
    verdict(calls.load(Ordering::Relaxed), error)
}

/// Silence in a device's own format: zeros, and an unsigned one's middle value.
fn silence(format: cpal::SampleFormat, bytes: &mut [u8]) {
    use cpal::SampleFormat as F;
    bytes.fill(0);
    if matches!(format, F::U8 | F::U16 | F::U24 | F::U32 | F::U64) {
        // Little-endian on every machine Cantus runs on: the top byte is the last (24 bits
        // travel in the low three of four).
        let w = format.sample_size().max(1);
        let top = if format == F::U24 { 2 } else { w - 1 };
        for s in bytes.chunks_exact_mut(w) {
            s[top] = 0x80;
        }
    }
}

/// A plain stream's outcome from what it counted. One callback is the buffer a driver fills
/// before it starts: a device that plays calls back again and again.
pub fn verdict(calls: u64, error: Option<String>) -> Plain {
    match (calls, error) {
        (n, _) if n > 2 => Plain::Calls(n),
        (_, Some(e)) => Plain::Refused(e),
        _ => Plain::Silent,
    }
}

fn is_asio(driver: Option<&str>) -> bool {
    driver.is_some_and(|d| d.eq_ignore_ascii_case("ASIO"))
}

/// `config` as it can be opened with what is `there` (a name, and whether it is an input's),
/// and why its input is left out when it is. An error when its output is not there.
fn exactly(
    config: &AudioConfig,
    there: impl Fn(&str, bool) -> bool,
) -> Result<(AudioConfig, Option<String>), EngineError> {
    let Some(output) = config.device_name.as_deref() else {
        return Err(EngineError::Config("no device named".into()));
    };
    if !there(output, false) {
        return Err(EngineError::Config(format!("{output} is not there")));
    }
    let mut config = config.clone();
    // An ASIO driver's inputs are its own.
    let missing = (config.input_device_name.clone())
        .filter(|i| !i.is_empty() && !is_asio(config.driver.as_deref()) && !there(i, true));
    if missing.is_some() {
        config.input_device_name = Some(String::new());
    }
    Ok((config, missing.map(|i| format!("{i} is not there"))))
}

impl EngineHandle {
    /// [`EngineHandle::start`] for exactly the devices `config` names: an error when the
    /// output named is not there, where `start` opens the default instead. An input that is
    /// not there (a microphone of its own, unplugged) is no reason to have no sound: the
    /// output opens without one, and [`Self::input_error`] says why.
    pub fn start_exactly(config: &AudioConfig) -> Result<Self, EngineError> {
        let driver = config.driver.as_deref();
        let (config, missing) = exactly(config, |name, input| listed(driver, name, input))?;
        let mut h = Self::start(&config)?;
        let named = config.device_name.as_deref();
        if named != Some(h.device_name.as_str()) && !is_asio(driver) {
            // It left between the list and the opening: what opened is another device.
            let name = named.unwrap_or_default();
            return Err(EngineError::Config(format!("{name} is not there")));
        }
        if missing.is_some() {
            h.dev.input_error = missing;
        }
        Ok(h)
    }

    /// The rate the open device runs at by its own choice (Windows' format, the ASIO
    /// driver's setting), as it said when it opened; `None` without a device.
    pub fn own_rate(&self) -> Option<u32> {
        self.dev.own_rate.filter(|r| *r > 0)
    }

    /// The least and most frames a buffer may have on the open device, when it says.
    pub fn buffer_range(&self) -> Option<(u32, u32)> {
        self.dev.buffer_range
    }

    /// A pretend output device, for the tests that stand in for a driver: the handle says it
    /// is `name` on `driver`, and its state is what the telemetry returned says — tick
    /// `output_beat` as a callback would, or stop. Nothing is opened.
    pub fn attach_fake_output(&mut self, driver: &str, name: &str) -> Arc<DeviceTelemetry> {
        let t = Arc::new(DeviceTelemetry::default());
        self.device_name = name.to_string();
        self.dev.driver = driver.to_string();
        self.dev.telemetry = Some(t.clone());
        self.dev.opened = Some(std::time::Instant::now());
        self.dev.pretend = true;
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_streams_verdict() {
        assert_eq!(verdict(0, None), Plain::Silent);
        assert_eq!(verdict(1, None), Plain::Silent, "the buffer filled first");
        assert_eq!(verdict(40, None), Plain::Calls(40));
        assert_eq!(
            verdict(0, Some("gone".into())),
            Plain::Refused("gone".into())
        );
        assert_eq!(
            verdict(40, Some("late".into())),
            Plain::Calls(40),
            "it played"
        );
    }

    #[test]
    fn silence_is_the_formats_own() {
        let mut b = [7u8; 4];
        silence(cpal::SampleFormat::F32, &mut b);
        assert_eq!(b, [0; 4]);
        silence(cpal::SampleFormat::U8, &mut b);
        assert_eq!(b, [0x80; 4]);
        silence(cpal::SampleFormat::U16, &mut b);
        assert_eq!(b, [0, 0x80, 0, 0x80]);
    }

    #[test]
    fn a_device_that_is_not_there_is_never_replaced_by_another() {
        // No machine has a device of this name; `start` would open the default.
        let c = AudioConfig {
            device_name: Some("Cantus test: no such device".into()),
            ..Default::default()
        };
        assert!(matches!(
            EngineHandle::start_exactly(&c),
            Err(EngineError::Config(_))
        ));
        assert!(EngineHandle::start_exactly(&AudioConfig::default()).is_err());
        assert_eq!(
            plain_stream("Cantus test: no such device", Duration::ZERO),
            Plain::Missing
        );
    }

    /// Review of round 50: a microphone of its own, unplugged, left the whole program
    /// without sound.
    #[test]
    fn an_input_that_is_gone_does_not_keep_the_output_closed() {
        let c = AudioConfig {
            device_name: Some("Speakers (X)".into()),
            input_device_name: Some("Mic (Y)".into()),
            ..Default::default()
        };
        let (open, why) = exactly(&c, |_, _| true).unwrap();
        assert_eq!(open.input_device_name.as_deref(), Some("Mic (Y)"));
        assert_eq!(why, None);
        let (open, why) = exactly(&c, |_, input| !input).unwrap();
        assert_eq!(open.device_name.as_deref(), Some("Speakers (X)"));
        assert_eq!(open.input_device_name.as_deref(), Some(""), "no other one");
        assert_eq!(why.as_deref(), Some("Mic (Y) is not there"));
        // An ASIO driver's input is the driver: never looked for by name.
        let asio = AudioConfig {
            driver: Some("ASIO".into()),
            ..c.clone()
        };
        assert_eq!(exactly(&asio, |_, input| !input).unwrap().1, None);
        assert!(
            exactly(&c, |_, input| input).is_err(),
            "never another output"
        );
    }

    #[test]
    fn a_pretend_output_is_as_its_telemetry_says() {
        use crate::DeviceState as S;
        let (mut h, _p) = EngineHandle::manual(48_000.0);
        assert_eq!(h.device_state(), S::Off);
        let t = h.attach_fake_output("WASAPI", "Speakers (X)");
        assert_eq!(h.device_state(), S::Starting);
        t.output_beat.tick();
        assert_eq!(h.device_state(), S::Running);
        t.restart_requested.store(true, Ordering::Release);
        assert_eq!(h.device_state(), S::RestartRequested);
        assert!(!h.is_live(), "nothing is open");
    }

    /// A handle is opened on one thread and kept by another (a dead device can block its
    /// opening for seconds).
    #[test]
    fn a_handle_crosses_threads() {
        fn send<T: Send>() {}
        send::<EngineHandle>();
    }
}
