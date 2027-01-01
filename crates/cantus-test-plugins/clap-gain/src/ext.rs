//! The extensions: params, state, latency, audio-ports.

use crate::plugin::{me, name_bytes, PARAMS, PARAM_COUNT, P_LATENCY, P_PROCESS, STATE_PARAMS};
use clap_sys::events::{
    clap_event_param_value, clap_input_events, clap_output_events, CLAP_CORE_EVENT_SPACE_ID,
    CLAP_EVENT_PARAM_VALUE,
};
use clap_sys::ext::audio_ports::{
    clap_audio_port_info, clap_plugin_audio_ports, CLAP_AUDIO_PORT_IS_MAIN, CLAP_EXT_AUDIO_PORTS,
    CLAP_PORT_STEREO,
};
use clap_sys::ext::latency::{clap_plugin_latency, CLAP_EXT_LATENCY};
use clap_sys::ext::params::{
    clap_param_info, clap_plugin_params, CLAP_EXT_PARAMS, CLAP_PARAM_IS_AUTOMATABLE,
    CLAP_PARAM_IS_HIDDEN, CLAP_PARAM_IS_READONLY, CLAP_PARAM_IS_STEPPED,
};
use clap_sys::ext::state::{clap_plugin_state, CLAP_EXT_STATE};
use clap_sys::id::{clap_id, CLAP_INVALID_ID};
use clap_sys::plugin::clap_plugin;
use clap_sys::stream::{clap_istream, clap_ostream};
use std::ffi::{c_char, c_void, CStr};
use std::sync::atomic::Ordering;

pub unsafe extern "C" fn get_extension(
    _plugin: *const clap_plugin,
    id: *const c_char,
) -> *const c_void {
    if id.is_null() {
        return std::ptr::null();
    }
    let id = CStr::from_ptr(id);
    #[cfg(target_os = "linux")]
    if let Some(ext) = crate::x11gui::extension(id) {
        return ext;
    }
    if id == CLAP_EXT_PARAMS {
        (&PARAMS_EXT as *const clap_plugin_params).cast()
    } else if id == CLAP_EXT_STATE {
        (&STATE_EXT as *const clap_plugin_state).cast()
    } else if id == CLAP_EXT_LATENCY {
        (&LATENCY_EXT as *const clap_plugin_latency).cast()
    } else if id == clap_sys::ext::gui::CLAP_EXT_GUI && !crate::NO_GUI.load(Ordering::Relaxed) {
        (&crate::gui::GUI_EXT as *const clap_sys::ext::gui::clap_plugin_gui).cast()
    } else if id == CLAP_EXT_AUDIO_PORTS {
        (&PORTS_EXT as *const clap_plugin_audio_ports).cast()
    } else {
        std::ptr::null()
    }
}

// ---- params -----------------------------------------------------------------------------

static PARAMS_EXT: clap_plugin_params = clap_plugin_params {
    count: Some(params_count),
    get_info: Some(params_info),
    get_value: Some(params_value),
    value_to_text: Some(params_to_text),
    text_to_value: Some(params_from_text),
    flush: Some(params_flush),
};

unsafe extern "C" fn params_count(_p: *const clap_plugin) -> u32 {
    crate::fault::params_read();
    PARAM_COUNT as u32
}

unsafe extern "C" fn params_info(
    _p: *const clap_plugin,
    index: u32,
    out: *mut clap_param_info,
) -> bool {
    let Some((id, name, module, min, max, default, stepped, hidden)) = PARAMS.get(index as usize)
    else {
        return false;
    };
    let info = &mut *out;
    info.id = *id;
    info.flags = CLAP_PARAM_IS_AUTOMATABLE;
    if *stepped {
        info.flags |= CLAP_PARAM_IS_STEPPED;
    }
    if *hidden {
        info.flags = CLAP_PARAM_IS_HIDDEN | if *stepped { CLAP_PARAM_IS_STEPPED } else { 0 };
    }
    if *id == P_PROCESS {
        info.flags |= CLAP_PARAM_IS_READONLY;
    }
    info.cookie = std::ptr::null_mut();
    name_bytes(&mut info.name, name);
    name_bytes(&mut info.module, module);
    info.min_value = *min;
    info.max_value = *max;
    info.default_value = *default;
    true
}

unsafe extern "C" fn params_value(p: *const clap_plugin, id: clap_id, out: *mut f64) -> bool {
    if id as usize >= PARAM_COUNT {
        return false;
    }
    *out = me(p).get(id);
    true
}

unsafe extern "C" fn params_to_text(
    _p: *const clap_plugin,
    id: clap_id,
    value: f64,
    out: *mut c_char,
    capacity: u32,
) -> bool {
    let text = match id {
        0 => format!("{value:.1} dB"),
        1 => format!("{} smp", value.round()),
        2 => (if value >= 0.5 { "On" } else { "Off" }).to_string(),
        3..=5 => format!("{}", value.round()),
        _ => return false,
    };
    if capacity == 0 {
        return false;
    }
    let dst = std::slice::from_raw_parts_mut(out, capacity as usize);
    name_bytes(dst, &text);
    true
}

unsafe extern "C" fn params_from_text(
    _p: *const clap_plugin,
    _id: clap_id,
    text: *const c_char,
    out: *mut f64,
) -> bool {
    let s = CStr::from_ptr(text).to_string_lossy();
    let number: String = s
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    match number.parse::<f64>() {
        Ok(v) => {
            *out = v;
            true
        }
        Err(_) => false,
    }
}

unsafe extern "C" fn params_flush(
    p: *const clap_plugin,
    input: *const clap_input_events,
    _out: *const clap_output_events,
) {
    let me = me(p);
    let events = &*input;
    let count = events.size.map_or(0, |f| f(events));
    for i in 0..count {
        let Some(h) = events.get.map(|f| f(events, i)).filter(|h| !h.is_null()) else {
            continue;
        };
        if (*h).space_id == CLAP_CORE_EVENT_SPACE_ID && (*h).type_ == CLAP_EVENT_PARAM_VALUE {
            me.apply(&*(h as *const clap_event_param_value), false);
        }
    }
}

// ---- state ------------------------------------------------------------------------------

const MAGIC: &[u8; 4] = b"CTG1";

static STATE_EXT: clap_plugin_state = clap_plugin_state {
    save: Some(state_save),
    load: Some(state_load),
};

unsafe extern "C" fn state_save(p: *const clap_plugin, stream: *const clap_ostream) -> bool {
    let me = me(p);
    me.fault.fire(crate::fault::ABORT_SAVE);
    if me.fault.refuse_save() {
        return false;
    }
    let mut bytes = MAGIC.to_vec();
    for (id, ..) in &PARAMS[..STATE_PARAMS] {
        let id = *id;
        bytes.extend_from_slice(&me.get(id).to_le_bytes());
    }
    let tag = me.tag.lock().map(|t| t.clone()).unwrap_or_default();
    // A state it rewrote is a heavy one: saved in 800 ms (its echo comes more than a second
    // after the load that caused it — the final review's case).
    if tag == b"rewritten" {
        std::thread::sleep(std::time::Duration::from_millis(800));
    }
    bytes.extend_from_slice(&(tag.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&tag);
    let s = &*stream;
    let Some(write) = s.write else { return false };
    let mut at = 0;
    while at < bytes.len() {
        let n = write(
            stream,
            bytes[at..].as_ptr().cast(),
            (bytes.len() - at) as u64,
        );
        if n <= 0 {
            return false;
        }
        at += n as usize;
    }
    true
}

unsafe extern "C" fn state_load(p: *const clap_plugin, stream: *const clap_istream) -> bool {
    let me = me(p);
    me.fault.fire(crate::fault::ABORT_LOAD);
    crate::fault::prints();
    crate::fault::pump_load();
    let s = &*stream;
    let Some(read) = s.read else { return false };
    let mut bytes = Vec::new();
    let mut buf = [0u8; 256];
    loop {
        let n = read(stream, buf.as_mut_ptr().cast(), buf.len() as u64);
        if n < 0 {
            return false;
        }
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&buf[..n as usize]);
    }
    if bytes.len() < 4 + 8 * STATE_PARAMS + 4 || &bytes[..4] != MAGIC {
        return false;
    }
    let mut at = 4;
    for (id, ..) in &PARAMS[..STATE_PARAMS] {
        let id = *id;
        let v = f64::from_le_bytes(bytes[at..at + 8].try_into().unwrap_or([0; 8]));
        me.set(id, v);
        at += 8;
    }
    let len = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap_or([0; 4])) as usize;
    at += 4;
    let Some(tag) = bytes.get(at..at + len) else {
        return false;
    };
    if tag == b"dirty" || tag == b"rewrite" {
        echo_load(me.host);
    }
    // Tag `rewrite`: it echoes its load and keeps its state in bytes of its own (a plug-in
    // that re-serialises what it is given) — its echo is not the bytes it was given.
    let tag: &[u8] = if tag == b"rewrite" { b"rewritten" } else { tag };
    // Tag `count:<n>`: loaded, it holds `count:<n+1>` and says nothing — its state moves
    // with no word to the host (a parked state as it is now tells from one last said).
    let counted;
    let tag: &[u8] = match tag
        .strip_prefix(b"count:")
        .and_then(|n| std::str::from_utf8(n).ok()?.parse::<u32>().ok())
    {
        Some(n) => {
            counted = format!("count:{}", n + 1).into_bytes();
            &counted
        }
        None => tag,
    };
    me.doubled
        .store(tag == b"x2", std::sync::atomic::Ordering::Release);
    if let Ok(mut t) = me.tag.lock() {
        *t = tag.to_vec();
    }
    // A loaded latency that differs from the one in force needs a restart.
    if me.get(P_LATENCY) as u32 != me.active_latency.load(Ordering::Acquire) {
        if let Some(f) = (*me.host).request_restart {
            f(me.host);
        }
    }
    true
}

// ---- latency ----------------------------------------------------------------------------

static LATENCY_EXT: clap_plugin_latency = clap_plugin_latency {
    get: Some(latency_get),
};

unsafe extern "C" fn latency_get(p: *const clap_plugin) -> u32 {
    me(p).active_latency.load(Ordering::Acquire)
}

// ---- audio ports ------------------------------------------------------------------------

static PORTS_EXT: clap_plugin_audio_ports = clap_plugin_audio_ports {
    count: Some(ports_count),
    get: Some(ports_get),
};

unsafe extern "C" fn ports_count(_p: *const clap_plugin, is_input: bool) -> u32 {
    if is_input {
        2
    } else {
        1
    }
}

unsafe extern "C" fn ports_get(
    _p: *const clap_plugin,
    index: u32,
    is_input: bool,
    out: *mut clap_audio_port_info,
) -> bool {
    let info = &mut *out;
    match (is_input, index) {
        (_, 0) => {
            info.id = 0;
            name_bytes(&mut info.name, "Main");
            info.flags = CLAP_AUDIO_PORT_IS_MAIN;
            info.in_place_pair = 0;
        }
        (true, 1) => {
            info.id = 1;
            name_bytes(&mut info.name, "Sidechain");
            info.flags = 0;
            info.in_place_pair = CLAP_INVALID_ID;
        }
        _ => return false,
    }
    info.channel_count = 2;
    info.port_type = CLAP_PORT_STEREO.as_ptr();
    true
}

/// Tag `dirty` (review 4 of round 29's freeze): every load of the state says the state
/// changed and asks for the values to be read again — as JUCE's VST3 wrapper does from
/// `setComponentState` — so a host that takes its own load's echo for an edit is seen.
pub(crate) unsafe fn echo_load(host: *const clap_sys::host::clap_host) {
    let Some(get) = (*host).get_extension else {
        return;
    };
    let st = get(host, clap_sys::ext::state::CLAP_EXT_STATE.as_ptr())
        as *const clap_sys::ext::state::clap_host_state;
    if let Some(mark) = st.as_ref().and_then(|s| s.mark_dirty) {
        mark(host);
    }
    let pr = get(host, clap_sys::ext::params::CLAP_EXT_PARAMS.as_ptr())
        as *const clap_sys::ext::params::clap_host_params;
    if let Some(rescan) = pr.as_ref().and_then(|e| e.rescan) {
        rescan(host, clap_sys::ext::params::CLAP_PARAM_RESCAN_VALUES);
    }
}
