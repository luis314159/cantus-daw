//! r47:inserts — the interface's own channel names (ADR 0181): read when the device opens,
//! carried by the handle as data, one per channel; a fake device stands for a driver that
//! names its channels (ASIO's `ASIOGetChannelInfo`), and one that names none gives nothing.

use cantus_engine::*;

#[test]
fn a_named_device_reports_one_name_per_channel_and_an_unnamed_one_none() {
    let (mut h, mut p) = EngineHandle::manual(48_000.0);
    assert!(h.input_channel_names().is_empty(), "no device, no names");
    let (_tx, rx) = rtrb::RingBuffer::<f32>::new(1024);
    h.attach_fake_input(&mut p, rx, 4, "Fake");
    assert_eq!(h.input_channel_names(), ["", "", "", ""], "named none");
    // A driver naming more channels than the stream opened, and fewer.
    h.set_fake_input_names(&[" Analog In 1 ", "Analog In 2", "Hi-Z 3", "Hi-Z 4", "ADAT 5"]);
    assert_eq!(
        h.input_channel_names(),
        ["Analog In 1", "Analog In 2", "Hi-Z 3", "Hi-Z 4"]
    );
    h.set_fake_input_names(&["Mic 1"]);
    assert_eq!(h.input_channel_names(), ["Mic 1", "", "", ""]);
    assert_eq!(
        devices::names_for(vec!["a".into(), "b".into()], 3),
        ["a", "b", ""]
    );
}
