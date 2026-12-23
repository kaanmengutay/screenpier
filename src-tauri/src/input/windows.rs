use super::{Button, Input, pixel};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITORINFO};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_MOUSE, MOUSE_EVENT_FLAGS, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_HWHEEL,
    MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP,
    MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK,
    MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput,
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

/// The mouse, as moved by one device. Lets go of a held button when dropped.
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
