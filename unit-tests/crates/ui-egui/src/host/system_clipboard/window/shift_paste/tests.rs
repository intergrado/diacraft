use super::*;

/// V with Shift and the command key: the plain words on a Mac, the alignment elsewhere, and nothing for any other press.
#[test]
fn shift_command_v_is_plain_on_a_mac_and_an_alignment_elsewhere() {
    let none = Modifiers::NONE;
    let ctrl = Modifiers { ctrl: true, command: true, shift: true, ..none };
    let cmd = Modifiers { mac_cmd: true, command: true, shift: true, ..none };
    for os in [OperatingSystem::Windows, OperatingSystem::Nix, OperatingSystem::Unknown] {
        assert_eq!(shift_paste(Key::V, ctrl, os), Some(ShiftPaste::Align), "{os:?}");
        assert_eq!(shift_paste(Key::V, Modifiers { alt: true, ..ctrl }, os), None, "{os:?}");
        assert_eq!(shift_paste(Key::V, Modifiers { shift: false, ..ctrl }, os), None, "{os:?}");
        assert_eq!(shift_paste(Key::C, ctrl, os), None, "{os:?}");
    }
    let mac = OperatingSystem::Mac;
    assert_eq!(shift_paste(Key::V, cmd, mac), Some(ShiftPaste::PlainWords));
    assert_eq!(shift_paste(Key::V, Modifiers { ctrl: true, ..cmd }, mac), None, "Control+Command+V applies formatting");
    assert_eq!(shift_paste(Key::V, Modifiers { alt: true, ..cmd }, mac), None);
}
