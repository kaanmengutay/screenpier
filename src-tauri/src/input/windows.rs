use super::{Button, Input, pixel};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITORINFO};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC, MOUSE_EVENT_FLAGS,
    MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN,
    MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK, MOUSEEVENTF_WHEEL, MOUSEINPUT, MapVirtualKeyW,
    SendInput, VIRTUAL_KEY, VK_BACK, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_F1,
    VK_HOME, VK_INSERT, VK_LEFT, VK_LWIN, VK_MENU, VK_NEXT, VK_PRIOR, VK_RETURN, VK_RIGHT,
    VK_SHIFT, VK_SPACE, VK_TAB, VK_UP, VkKeyScanW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_SWAPBUTTON, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN,
};
use windows_capture::monitor::Monitor;

/// A wheel step of 120 moves most programs by about 100 pixels.
const WHEEL_PER_PIXEL: f64 = 1.2;
/// Longest scroll in one message, in wheel units.
const MAX_WHEEL: f64 = 2400.0;
/// Longest text in one message, in characters.
const MAX_TEXT: usize = 1000;

/// The shared monitor. Only monitors can be controlled: another window could lie over a
/// shared window, and the click would go there unseen.
#[derive(Clone, Copy)]
pub struct Screen {
    /// `HMONITOR`; as a number, so that it can move between threads.
    handle: isize,
}

impl Screen {
    /// `None`: this source cannot be controlled.
    pub fn of(source_id: &str) -> Option<Self> {
        let index = source_id.strip_prefix("monitor:")?.parse().ok()?;
        let monitor = Monitor::from_index(index).ok()?;
        Some(Self {
            handle: monitor.as_raw_hmonitor() as isize,
        })
    }

    /// Asked every time: the monitor can be moved, resized or unplugged.
    fn area(self) -> Option<RECT> {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let found = unsafe { GetMonitorInfoW(HMONITOR(self.handle as *mut _), &mut info) };
        found.as_bool().then_some(info.rcMonitor)
    }
}

/// The mouse and keyboard, as used by one device. Lets go of a held button when dropped.
pub struct Pointer {
    screen: Screen,
    held: Option<Button>,
    /// Parts of a wheel unit that were not sent yet.
    rest: (f64, f64),
}

impl Pointer {
    pub fn new(screen: Screen) -> Self {
        Self {
            screen,
            held: None,
            rest: (0.0, 0.0),
        }
    }

    pub fn holding(&self) -> bool {
        self.held.is_some()
    }

    pub fn apply(&mut self, input: Input) {
        let Some(area) = self.screen.area() else {
            return self.release();
        };
        match input {
            Input::Move { x, y } => move_to(area, x, y),
            Input::Down { x, y, button } => {
                self.release();
                move_to(area, x, y);
                send(button_flag(button, true), 0, 0, 0);
                self.held = Some(button);
            }
            Input::Up => self.release(),
            Input::Scroll { x, y, dx, dy } => {
                move_to(area, x, y);
                let wheel = |moved: f64, length: i32, rest: f64| {
                    let wanted = moved * f64::from(length) * WHEEL_PER_PIXEL + rest;
                    let wanted = wanted.clamp(-MAX_WHEEL, MAX_WHEEL);
                    (wanted.trunc() as i32, wanted.fract())
                };
                let (down, rest_y) = wheel(dy, area.bottom - area.top, self.rest.1);
                let (right, rest_x) = wheel(dx, area.right - area.left, self.rest.0);
                self.rest = (rest_x, rest_y);
                if down != 0 {
                    send(MOUSEEVENTF_WHEEL, 0, 0, down);
                }
                if right != 0 {
                    // The horizontal wheel turns the other way.
                    send(MOUSEEVENTF_HWHEEL, 0, 0, -right);
                }
            }
            Input::Text { text } => type_text(&text),
            Input::Key {
                key,
                ctrl,
                alt,
                shift,
                win,
            } => {
                let Some((code, shifted)) = key_code(&key) else {
                    return;
                };
                let with = [
                    (ctrl, VK_CONTROL),
                    (alt, VK_MENU),
                    (shift || shifted, VK_SHIFT),
                    (win, VK_LWIN),
                ];
                let with: Vec<_> = with.iter().filter(|key| key.0).map(|key| key.1).collect();
                press(&with, code);
            }
        }
    }

    pub fn release(&mut self) {
        if let Some(button) = self.held.take() {
            send(button_flag(button, false), 0, 0, 0);
        }
    }
}

impl Drop for Pointer {
    fn drop(&mut self) {
        self.release();
    }
}

fn button_flag(button: Button, down: bool) -> MOUSE_EVENT_FLAGS {
    // Windows swaps the buttons of left-handed users after this point.
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let button = match button {
        Button::Left if swapped => Button::Right,
        Button::Right if swapped => Button::Left,
        other => other,
    };
    match (button, down) {
        (Button::Left, true) => MOUSEEVENTF_LEFTDOWN,
        (Button::Left, false) => MOUSEEVENTF_LEFTUP,
        (Button::Middle, true) => MOUSEEVENTF_MIDDLEDOWN,
        (Button::Middle, false) => MOUSEEVENTF_MIDDLEUP,
        (Button::Right, true) => MOUSEEVENTF_RIGHTDOWN,
        (Button::Right, false) => MOUSEEVENTF_RIGHTUP,
    }
}

fn move_to(area: RECT, x: f64, y: f64) {
    let x = pixel(x, area.left, area.right - area.left);
    let y = pixel(y, area.top, area.bottom - area.top);
    let metric = |index| unsafe { GetSystemMetrics(index) };
    // All monitors together measure 65536 × 65536; aim at the middle of the pixel.
    let whole = |at: i32, start: i32, length: i32| {
        ((f64::from(at - start) + 0.5) * 65536.0 / f64::from(length.max(1))) as i32
    };
    send(
        MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
        whole(x, metric(SM_XVIRTUALSCREEN), metric(SM_CXVIRTUALSCREEN)),
        whole(y, metric(SM_YVIRTUALSCREEN), metric(SM_CYVIRTUALSCREEN)),
        0,
    );
}

/// Windows ignores this over programs that run as administrator, and on the
/// administrator permission screen.
fn send(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32, wheel: i32) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: wheel as u32,
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    unsafe { SendInput(&[input], size_of::<INPUT>() as i32) };
}

/// The key for a name of the browser, and whether Shift belongs to it.
fn key_code(name: &str) -> Option<(VIRTUAL_KEY, bool)> {
    let key = match name {
        "Enter" => VK_RETURN,
        "Backspace" => VK_BACK,
        "Tab" => VK_TAB,
        "Escape" => VK_ESCAPE,
        "Delete" => VK_DELETE,
        "Insert" => VK_INSERT,
        "Home" => VK_HOME,
        "End" => VK_END,
        "PageUp" => VK_PRIOR,
        "PageDown" => VK_NEXT,
        "ArrowLeft" => VK_LEFT,
        "ArrowUp" => VK_UP,
        "ArrowRight" => VK_RIGHT,
        "ArrowDown" => VK_DOWN,
        "Meta" => VK_LWIN,
        " " => VK_SPACE,
        _ => return character_code(name),
    };
    Some((key, false))
}

/// F1 to F12, or the key that has this character.
fn character_code(name: &str) -> Option<(VIRTUAL_KEY, bool)> {
    if let Some(number) = name.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()) {
        return (1..=12)
            .contains(&number)
            .then(|| (VIRTUAL_KEY(VK_F1.0 + number - 1), false));
    }
    let mut units = name.encode_utf16();
    let (Some(unit), None) = (units.next(), units.next()) else {
        return None;
    };
    // Shortcuts such as Ctrl+I must not depend on the keyboard layout.
    if let Some(letter) = u8::try_from(unit).ok().filter(u8::is_ascii_alphanumeric) {
        let key = VIRTUAL_KEY(letter.to_ascii_uppercase().into());
        return Some((key, false));
    }
    let [key, with] = unsafe { VkKeyScanW(unit) }.to_le_bytes();
    // No key, or one that needs more than Shift.
    (with <= 1).then_some((VIRTUAL_KEY(key.into()), with == 1))
}

/// Goes to the program in use, in any alphabet and whatever the keyboard layout.
fn type_text(text: &str) {
    let mut inputs = Vec::new();
    for character in text.chars().take(MAX_TEXT) {
        match character {
            '\n' => inputs.extend(press_and_release(VK_RETURN)),
            '\t' => inputs.extend(press_and_release(VK_TAB)),
            _ if character.is_control() => {}
            _ => {
                for unit in character.encode_utf16(&mut [0; 2]) {
                    let key = |flags| keyboard(VIRTUAL_KEY(0), *unit, KEYEVENTF_UNICODE | flags);
                    inputs.extend([key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)]);
                }
            }
        }
    }
    unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
}

fn press(with: &[VIRTUAL_KEY], key: VIRTUAL_KEY) {
    let mut inputs: Vec<_> = with.iter().map(|key| key_input(*key, true)).collect();
    inputs.extend(press_and_release(key));
    inputs.extend(with.iter().rev().map(|key| key_input(*key, false)));
    unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
}

fn press_and_release(key: VIRTUAL_KEY) -> [INPUT; 2] {
    [key_input(key, true), key_input(key, false)]
}

fn key_input(key: VIRTUAL_KEY, down: bool) -> INPUT {
    // Without this, Windows takes them for keys of the number pad.
    let extended = [
        VK_DELETE, VK_INSERT, VK_HOME, VK_END, VK_PRIOR, VK_NEXT, VK_LEFT, VK_UP, VK_RIGHT,
        VK_DOWN, VK_LWIN,
    ];
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if extended.contains(&key) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if !down {
        flags |= KEYEVENTF_KEYUP;
    }
    // Some programs read the position of the key instead of its name.
    let position = unsafe { MapVirtualKeyW(key.0.into(), MAPVK_VK_TO_VSC) };
    keyboard(key, position as u16, flags)
}

fn keyboard(key: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                wScan: scan,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_names_become_keys() {
        assert_eq!(key_code("ArrowLeft"), Some((VK_LEFT, false)));
        assert_eq!(key_code("F12"), Some((VIRTUAL_KEY(VK_F1.0 + 11), false)));
        assert_eq!(key_code("c"), Some((VIRTUAL_KEY(b'C'.into()), false)));
        assert_eq!(key_code("F"), Some((VIRTUAL_KEY(b'F'.into()), false)));
        for unknown in ["", "F0", "F13", "Power", "ab"] {
            assert_eq!(key_code(unknown), None, "{unknown}");
        }
    }
}
