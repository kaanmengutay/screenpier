//! Mouse and keyboard input from a device that may control the computer. Whether it may is decided in
//! `access`; nothing here checks it.

use serde::Deserialize;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::{Pointer, Screen};

#[cfg(not(windows))]
mod unsupported;
#[cfg(not(windows))]
pub use self::unsupported::{Pointer, Screen};

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    Left,
    Middle,
    Right,
}

/// What the device did. Places are parts of the picture, from 0 to 1.
#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(tag = "action", rename_all = "lowercase")]
pub enum Input {
    Move {
        x: f64,
        y: f64,
    },
    Down {
        x: f64,
        y: f64,
        button: Button,
    },
    Up,
    /// The picture follows the finger by this much.
    Scroll {
        x: f64,
        y: f64,
        dx: f64,
        dy: f64,
    },
    /// Characters to type. A line break or tab presses that key.
    Text {
        text: String,
    },
    /// Presses a key and lets go of it, so that a lost connection leaves none pressed.
    Key {
        /// A name from the browser's `KeyboardEvent.key`, or one character.
        key: String,
        #[serde(default)]
        ctrl: bool,
        #[serde(default)]
        alt: bool,
        #[serde(default)]
        shift: bool,
        #[serde(default)]
        win: bool,
    },
}

/// Pixel at `part` of a side that starts at `start` and is `length` long.
fn pixel(part: f64, start: i32, length: i32) -> i32 {
    // NaN becomes 0 in the cast.
    start + ((part.clamp(0.0, 1.0) * f64::from(length)) as i32).min(length - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_stay_on_the_screen() {
        assert_eq!(pixel(0.0, -1920, 1920), -1920);
        assert_eq!(pixel(0.5, -1920, 1920), -960);
        assert_eq!(pixel(1.0, -1920, 1920), -1);
        assert_eq!(pixel(-3.0, 0, 1080), 0);
        assert_eq!(pixel(9.0, 0, 1080), 1079);
        assert_eq!(pixel(f64::NAN, 100, 1080), 100);
    }

    #[test]
    fn unknown_input_is_refused() {
        let read = |text| serde_json::from_str::<Input>(text).ok();
        assert_eq!(
            read(r#"{"type":"input","action":"down","x":0.5,"y":1,"button":"left"}"#),
            Some(Input::Down {
                x: 0.5,
                y: 1.0,
                button: Button::Left
            })
        );
        assert_eq!(
            read(r#"{"action":"down","x":0.5,"y":1,"button":"x1"}"#),
            None
        );
        assert_eq!(read(r#"{"action":"key","code":13}"#), None);
        assert_eq!(
            read(r#"{"type":"input","action":"key","key":"c","ctrl":true}"#),
            Some(Input::Key {
                key: "c".into(),
                ctrl: true,
                alt: false,
                shift: false,
                win: false
            })
        );
        assert_eq!(read(r#"{"action":"move","x":0.5}"#), None);
    }
}
