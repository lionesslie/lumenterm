//! Klavye olaylarını terminale yazılacak bayt dizilerine çevirir.
//! Faz 2: temel ASCII + kontrol tuşları + Ctrl/Alt modifier kombinasyonları.
//! Kitty keyboard protocol / modifyOtherKeys gibi gelişmiş modlar ileride
//! (Faz 4+) eklenebilir; şu an xterm'in "legacy" moduna karşılık gelir.

use lumenterm_config::{Shortcut, ShortcutKey};
use winit::event::KeyEvent;
use winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};

pub fn key_to_bytes(event: &KeyEvent, mods: ModifiersState) -> Option<Vec<u8>> {
    // Ctrl+<harf> -> kontrol karakteri (Ctrl+A = 0x01 .. Ctrl+Z = 0x1a).
    if mods.control_key() {
        if let Key::Character(s) = &event.logical_key {
            let ch = s.chars().next()?;
            let upper = ch.to_ascii_uppercase();
            if upper.is_ascii_alphabetic() {
                let byte = (upper as u8) - b'A' + 1;
                return Some(vec![byte]);
            }
        }
    }

    let base = match &event.logical_key {
        Key::Character(s) => Some(s.as_bytes().to_vec()),
        Key::Named(NamedKey::Enter) => Some(vec![b'\r']),
        Key::Named(NamedKey::Backspace) => Some(vec![0x7f]),
        Key::Named(NamedKey::Tab) => Some(vec![b'\t']),
        Key::Named(NamedKey::Escape) => Some(vec![0x1b]),
        Key::Named(NamedKey::ArrowUp) => Some(b"\x1b[A".to_vec()),
        Key::Named(NamedKey::ArrowDown) => Some(b"\x1b[B".to_vec()),
        Key::Named(NamedKey::ArrowRight) => Some(b"\x1b[C".to_vec()),
        Key::Named(NamedKey::ArrowLeft) => Some(b"\x1b[D".to_vec()),
        Key::Named(NamedKey::Home) => Some(b"\x1b[H".to_vec()),
        Key::Named(NamedKey::End) => Some(b"\x1b[F".to_vec()),
        Key::Named(NamedKey::PageUp) => Some(b"\x1b[5~".to_vec()),
        Key::Named(NamedKey::PageDown) => Some(b"\x1b[6~".to_vec()),
        Key::Named(NamedKey::Delete) => Some(b"\x1b[3~".to_vec()),
        Key::Named(NamedKey::Space) => Some(vec![b' ']),
        _ => None,
    }?;

    // Alt+<tuş> -> ESC öneki (xterm metaSendsEscape davranışı).
    if mods.alt_key() {
        let mut out = vec![0x1b];
        out.extend(base);
        return Some(out);
    }

    Some(base)
}

pub fn ctrl_shift_held(mods: ModifiersState) -> bool {
    mods.control_key() && mods.shift_key()
}

/// Bir klavye event'inin, config'ten gelen bir kısayol tanımıyla
/// eşleşip eşleşmediğini kontrol eder. Modifier bayrakları birebir
/// (kati) karşılaştırılır: config "ctrl" diyorsa event'te yalnızca
/// Ctrl basılı olmalıdır.
pub fn shortcut_matches(sc: &Shortcut, event: &KeyEvent, mods: ModifiersState) -> bool {
    if mods.control_key() != sc.ctrl
        || mods.shift_key() != sc.shift
        || mods.alt_key() != sc.alt
    {
        return false;
    }
    match sc.key {
        ShortcutKey::Return => matches!(event.logical_key, Key::Named(NamedKey::Enter)),
        ShortcutKey::Tab => matches!(event.logical_key, Key::Named(NamedKey::Tab)),
        ShortcutKey::Space => matches!(event.logical_key, Key::Named(NamedKey::Space)),
        ShortcutKey::Char(c) => {
            // Ctrl basılıyken bazı platformlar logical_key'i kontrol
            // karakterine çevirir; harf/rakamları hem fiziksel tuş
            // konumu hem de üretilen karakter üzerinden eşleştiririz.
            if let PhysicalKey::Code(code) = event.physical_key {
                if physical_char(code).map(|p| p.eq_ignore_ascii_case(&c)) == Some(true) {
                    return true;
                }
            }
            match &event.logical_key {
                Key::Character(s) => s
                    .chars()
                    .next()
                    .map(|x| x.eq_ignore_ascii_case(&c))
                    .unwrap_or(false),
                _ => false,
            }
        }
    }
}

/// `KeyCode`'un temsil ettiği harf ('a'..'z') veya rakam ('0'..'9');
/// başka bir tuşsa `None`.
fn physical_char(code: KeyCode) -> Option<char> {
    let letter = match code {
        KeyCode::KeyA => 'a',
        KeyCode::KeyB => 'b',
        KeyCode::KeyC => 'c',
        KeyCode::KeyD => 'd',
        KeyCode::KeyE => 'e',
        KeyCode::KeyF => 'f',
        KeyCode::KeyG => 'g',
        KeyCode::KeyH => 'h',
        KeyCode::KeyI => 'i',
        KeyCode::KeyJ => 'j',
        KeyCode::KeyK => 'k',
        KeyCode::KeyL => 'l',
        KeyCode::KeyM => 'm',
        KeyCode::KeyN => 'n',
        KeyCode::KeyO => 'o',
        KeyCode::KeyP => 'p',
        KeyCode::KeyQ => 'q',
        KeyCode::KeyR => 'r',
        KeyCode::KeyS => 's',
        KeyCode::KeyT => 't',
        KeyCode::KeyU => 'u',
        KeyCode::KeyV => 'v',
        KeyCode::KeyW => 'w',
        KeyCode::KeyX => 'x',
        KeyCode::KeyY => 'y',
        KeyCode::KeyZ => 'z',
        KeyCode::Digit0 => '0',
        KeyCode::Digit1 => '1',
        KeyCode::Digit2 => '2',
        KeyCode::Digit3 => '3',
        KeyCode::Digit4 => '4',
        KeyCode::Digit5 => '5',
        KeyCode::Digit6 => '6',
        KeyCode::Digit7 => '7',
        KeyCode::Digit8 => '8',
        KeyCode::Digit9 => '9',
        _ => return None,
    };
    Some(letter)
}
