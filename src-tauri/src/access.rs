//! Device approval. A device gets no picture until it is allowed on the computer.
//! Decisions are remembered for the lifetime of the session.

use crate::i18n::tr;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::watch;

/// At most this many devices can wait for approval at once.
const MAX_PENDING: usize = 3;
/// After a denial, new requests do not bring the window to the front for this long;
/// otherwise someone generating new keys could keep interrupting.
const QUIET_AFTER_DENY: Duration = Duration::from_secs(60);
/// At most this many history entries are kept.
const MAX_HISTORY: usize = 50;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Decision {
    Pending,
    Approved,
    Denied,
    /// Not listed: disconnected on the computer, or it left before a decision.
    Gone,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Form {
    Phone,
    Tablet,
    Computer,
    Unknown,
}

/// What a device says it is.
#[derive(Clone, Copy, Serialize)]
pub struct Model {
    pub form: Form,
    pub name: &'static str,
}

/// What a watching device needs another permission for.
#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Right {
    /// Use the mouse and keyboard. One device at a time.
    Control,
    /// Be the microphone of the computer. One device at a time.
    Microphone,
    /// Hear the computer. Unlike the others, every device has it until it is taken away.
    Sound,
}

/// State of a right for one connection. For `Sound` only `Off` and `Asking` are used.
#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Permission {
    Off,
    /// The computer shows the question.
    Asking,
    On,
}

/// One live connection of an approved device.
struct Link {
    id: u64,
    device: u32,
    /// Indexed by `Right`.
    rights: [Permission; 3],
    /// It plays the computer's sound now.
    listening: bool,
}

/// The sound of a device, as shown in the UI.
#[derive(Clone, Copy, PartialEq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Hearing {
    Blocked,
    Asking,
    /// It may turn the sound on.
    Ready,
    On,
}

struct Device {
    id: u32,
    /// Random key stored by the browser.
    key: String,
    model: Model,
    address: String,
    /// 4-digit pairing code shown on both screens.
    code: String,
    decision: Decision,
    connections: usize,
    /// It may not hear the computer.
    muted: bool,
}

/// A device as shown in the UI.
#[derive(Serialize)]
pub struct DeviceInfo {
    pub id: u32,
    #[serde(flatten)]
    pub model: Model,
    pub address: String,
    pub code: String,
    pub pending: bool,
    pub control: Permission,
    pub microphone: Permission,
    pub sound: Hearing,
}

/// One line of the connection history.
#[derive(Serialize, Clone)]
pub struct Entry {
    #[serde(flatten)]
    pub model: Model,
    pub address: String,
    /// "connected", "left", "disconnected" or "blocked".
    pub kind: &'static str,
    /// Unix time, milliseconds.
    pub at: u64,
}

pub struct Access {
    history: Mutex<Vec<Entry>>,
    devices: Mutex<Vec<Device>>,
    /// Permission to control or to speak belongs to a connection, not to the device: it ends with the
    /// connection, and another one that shows the same key does not get it.
    links: Mutex<Vec<Link>>,
    next_link: AtomicU64,
    next_id: Mutex<u32>,
    last_denied: Mutex<Option<Instant>>,
    /// Sound was given to chosen devices only, so new ones start without it.
    mute_new: AtomicBool,
    /// Connections are notified when a decision changes.
    changed: watch::Sender<()>,
}

impl Default for Access {
    fn default() -> Self {
        Self {
            history: Mutex::default(),
            devices: Mutex::default(),
            links: Mutex::default(),
            next_link: AtomicU64::new(1),
            next_id: Mutex::new(1),
            last_denied: Mutex::default(),
            mute_new: AtomicBool::default(),
            changed: watch::Sender::new(()),
        }
    }
}

impl Access {
    /// Registers a new connection. `None` if too many devices are already waiting.
    pub fn join(&self, key: &str, model: Model, address: String) -> Option<(u32, String)> {
        let mut devices = self.devices.lock().ok()?;
        if let Some(device) = devices.iter_mut().find(|d| d.key == key) {
            device.connections += 1;
            device.address = address;
            if device.connections == 1 && device.decision == Decision::Approved {
                self.record(device, "connected");
            }
            return Some((device.id, device.code.clone()));
        }
        let pending = devices.iter().filter(|d| d.decision == Decision::Pending);
        if pending.count() >= MAX_PENDING {
            return None;
        }
        let mut next_id = self.next_id.lock().ok()?;
        let id = *next_id;
        *next_id += 1;
        let mut random = [0u8; 2];
        getrandom::fill(&mut random).ok()?;
        let code = format!("{:04}", u16::from_le_bytes(random) % 10_000);
        devices.push(Device {
            id,
            key: key.to_owned(),
            model,
            address,
            code: code.clone(),
            decision: Decision::Pending,
            connections: 1,
            muted: self.mute_new.load(Ordering::Relaxed),
        });
        Some((id, code))
    }

    /// A connection closed. A device that leaves before a decision is dropped.
    pub fn leave(&self, id: u32) {
        if let Ok(mut devices) = self.devices.lock() {
            if let Some(device) = devices.iter_mut().find(|d| d.id == id) {
                device.connections = device.connections.saturating_sub(1);
                if device.connections == 0 && device.decision == Decision::Approved {
                    self.record(device, "left");
                }
            }
            devices.retain(|d| d.connections > 0 || d.decision != Decision::Pending);
        }
    }

    /// Allows or blocks a device that waits for approval.
    pub fn decide(&self, id: u32, allow: bool) {
        if let Ok(mut devices) = self.devices.lock()
            && let Some(device) = devices.iter_mut().find(|d| d.id == id)
        {
            if !allow && let Ok(mut last) = self.last_denied.lock() {
                *last = Some(Instant::now());
            }
            let decision = if allow {
                Decision::Approved
            } else {
                Decision::Denied
            };
            if device.decision != decision {
                device.decision = decision;
                self.record(device, if allow { "connected" } else { "blocked" });
            }
        }
        if !allow {
            self.take_all(id);
        }
        self.changed.send_replace(());
    }

    /// Ends an approved device's connections and forgets it. It is not blocked, but has to be
    /// approved again if it retries.
    pub fn disconnect(&self, id: u32) {
        if let Ok(mut devices) = self.devices.lock()
            && let Some(at) = devices
                .iter()
                .position(|d| d.id == id && d.decision == Decision::Approved)
        {
            self.record(&devices.remove(at), "disconnected");
        }
        self.take_all(id);
        self.changed.send_replace(());
    }

    pub fn decision(&self, id: u32) -> Decision {
        self.devices
            .lock()
            .ok()
            .and_then(|devices| devices.iter().find(|d| d.id == id).map(|d| d.decision))
            .unwrap_or(Decision::Gone)
    }

    pub fn subscribe(&self) -> watch::Receiver<()> {
        self.changed.subscribe()
    }

    /// Lifts a block. Does not allow: the device is asked about again if it retries.
    pub fn unblock(&self, id: u32) {
        if let Ok(mut devices) = self.devices.lock() {
            devices.retain(|d| d.id != id || d.decision != Decision::Denied);
        }
        if let Ok(mut last) = self.last_denied.lock() {
            *last = None;
        }
    }

    /// An approved device starts watching. The result stands for this connection.
    pub fn open_link(&self, device: u32) -> u64 {
        let id = self.next_link.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut links) = self.links.lock() {
            links.push(Link {
                id,
                device,
                rights: [Permission::Off; 3],
                listening: false,
            });
        }
        id
    }

    pub fn close_link(&self, link: u64) {
        if let Ok(mut links) = self.links.lock() {
            links.retain(|l| l.id != link);
        }
    }

    pub fn right(&self, link: u64, right: Right) -> Permission {
        self.links
            .lock()
            .ok()
            .and_then(|links| {
                let link = links.iter().find(|l| l.id == link)?;
                Some(link.rights[right as usize])
            })
            .unwrap_or(Permission::Off)
    }

    /// The device asks for a right. Returns whether this is a new question.
    pub fn ask(&self, link: u64, right: Right) -> bool {
        self.change_link(link, right, Permission::Off, Permission::Asking)
    }

    /// The device gives a right back, or no longer wants it.
    pub fn give_back(&self, link: u64, right: Right) {
        self.change_link(link, right, self.right(link, right), Permission::Off);
    }

    fn change_link(&self, link: u64, right: Right, from: Permission, to: Permission) -> bool {
        let at = right as usize;
        let found = self.links.lock().is_ok_and(|mut links| {
            let link = links
                .iter_mut()
                .find(|l| l.id == link && l.rights[at] == from);
            link.map(|l| l.rights[at] = to).is_some()
        });
        self.changed.send_replace(());
        found
    }

    /// Asks the question for a device picked on the computer.
    pub fn offer(&self, device: u32, right: Right) {
        let at = right as usize;
        if let Ok(mut links) = self.links.lock()
            && !links
                .iter()
                .any(|l| l.device == device && l.rights[at] != Permission::Off)
            && let Some(newest) = links.iter_mut().rfind(|l| l.device == device)
        {
            newest.rights[at] = Permission::Asking;
        }
        self.changed.send_replace(());
    }

    /// Allows the connection that the question was about, and stops any other.
    /// Sound is for the device, and more than one can have it.
    pub fn allow(&self, device: u32, right: Right) {
        if right == Right::Sound {
            self.set_right(device, right, Permission::Off);
            self.set_muted(device, false);
            return;
        }
        let at = right as usize;
        if let Ok(mut links) = self.links.lock()
            && let Some(asked) = links
                .iter()
                .find(|l| l.device == device && l.rights[at] == Permission::Asking)
                .map(|l| l.id)
        {
            for link in links.iter_mut() {
                if link.id == asked {
                    link.rights[at] = Permission::On;
                } else if link.device == device || link.rights[at] == Permission::On {
                    link.rights[at] = Permission::Off;
                }
            }
        }
        self.changed.send_replace(());
    }

    /// Refuses a question, or takes the right away.
    pub fn stop(&self, device: u32, right: Right) {
        if self.right_of(device, right) == Permission::Asking
            && let Ok(mut last) = self.last_denied.lock()
        {
            *last = Some(Instant::now());
        }
        self.set_right(device, right, Permission::Off);
        if right == Right::Sound {
            self.set_muted(device, true);
        }
        self.changed.send_replace(());
    }

    /// Another session's device gets the right.
    pub fn take_back(&self, right: Right) {
        let at = right as usize;
        if let Ok(mut links) = self.links.lock() {
            for link in links.iter_mut().filter(|l| l.rights[at] == Permission::On) {
                link.rights[at] = Permission::Off;
            }
        }
        self.changed.send_replace(());
    }

    /// Whether the device may hear the computer, if the session sends sound at all.
    pub fn may_hear(&self, device: u32) -> bool {
        self.devices
            .lock()
            .is_ok_and(|devices| devices.iter().any(|d| d.id == device && !d.muted))
    }

    /// The computer starts to send sound: to every device, or `only` to one.
    pub fn share_sound(&self, only: Option<u32>) {
        self.mute_new.store(only.is_some(), Ordering::Relaxed);
        if let Ok(mut devices) = self.devices.lock() {
            for device in devices.iter_mut() {
                device.muted = only.is_some_and(|only| only != device.id);
            }
        }
        self.changed.send_replace(());
    }

    fn set_muted(&self, device: u32, muted: bool) {
        if let Ok(mut devices) = self.devices.lock() {
            for device in devices.iter_mut().filter(|d| d.id == device) {
                device.muted = muted;
            }
        }
        self.changed.send_replace(());
    }

    /// Only for showing it on the computer.
    pub fn set_listening(&self, link: u64, listening: bool) {
        if let Ok(mut links) = self.links.lock() {
            for link in links.iter_mut().filter(|l| l.id == link) {
                link.listening = listening;
            }
        }
    }

    fn set_right(&self, device: u32, right: Right, to: Permission) {
        if let Ok(mut links) = self.links.lock() {
            for link in links.iter_mut().filter(|l| l.device == device) {
                link.rights[right as usize] = to;
            }
        }
    }

    fn take_all(&self, device: u32) {
        for right in [Right::Control, Right::Microphone, Right::Sound] {
            self.set_right(device, right, Permission::Off);
        }
    }

    fn right_of(&self, device: u32, right: Right) -> Permission {
        let Ok(links) = self.links.lock() else {
            return Permission::Off;
        };
        let has = |state| {
            links
                .iter()
                .any(|l| l.device == device && l.rights[right as usize] == state)
        };
        if has(Permission::Asking) {
            Permission::Asking
        } else if has(Permission::On) {
            Permission::On
        } else {
            Permission::Off
        }
    }

    fn hearing(&self, device: &Device) -> Hearing {
        if self.right_of(device.id, Right::Sound) == Permission::Asking {
            return Hearing::Asking;
        }
        let listening = self
            .links
            .lock()
            .is_ok_and(|links| links.iter().any(|l| l.device == device.id && l.listening));
        match (device.muted, listening) {
            (true, _) => Hearing::Blocked,
            (false, true) => Hearing::On,
            (false, false) => Hearing::Ready,
        }
    }

    pub fn quiet(&self) -> bool {
        self.last_denied
            .lock()
            .is_ok_and(|last| last.is_some_and(|t| t.elapsed() < QUIET_AFTER_DENY))
    }

    fn record(&self, device: &Device, kind: &'static str) {
        let Ok(mut history) = self.history.lock() else {
            return;
        };
        let at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_millis() as u64);
        history.push(Entry {
            model: device.model,
            address: device.address.clone(),
            kind,
            at,
        });
        if history.len() > MAX_HISTORY {
            history.remove(0);
        }
    }

    /// Connection history, newest first.
    pub fn history(&self) -> Vec<Entry> {
        self.history
            .lock()
            .map(|history| history.iter().rev().cloned().collect())
            .unwrap_or_default()
    }

    /// Blocked devices; listed even while not connected.
    pub fn blocked(&self) -> Vec<DeviceInfo> {
        self.list(|d| d.decision == Decision::Denied)
    }

    /// Devices that are connected now and not denied.
    pub fn connected(&self) -> Vec<DeviceInfo> {
        self.list(|d| d.connections > 0 && d.decision != Decision::Denied)
    }

    fn list(&self, wanted: impl Fn(&Device) -> bool) -> Vec<DeviceInfo> {
        let Ok(devices) = self.devices.lock() else {
            return Vec::new();
        };
        devices
            .iter()
            .filter(|d| wanted(d))
            .map(|d| DeviceInfo {
                id: d.id,
                model: d.model,
                address: d.address.clone(),
                code: d.code.clone(),
                pending: d.decision == Decision::Pending,
                control: self.right_of(d.id, Right::Control),
                microphone: self.right_of(d.id, Right::Microphone),
                sound: self.hearing(d),
            })
            .collect()
    }
}

/// Rough device type from the browser's user agent. It cannot be verified;
/// it is only a hint for the user. `touch` tells apart tablets that ask for desktop
/// pages: an iPad then calls itself a Mac and an Android tablet a Linux computer.
pub fn device_model(user_agent: &str, touch: bool) -> Model {
    let has = |needle| user_agent.contains(needle);
    let (form, name) = if has("iPhone") {
        (Form::Phone, "iPhone")
    } else if has("iPad") || (has("Macintosh") && touch) {
        (Form::Tablet, "iPad")
    } else if has("Android") && has("Mobile") {
        (Form::Phone, tr("Android telefon", "Android phone"))
    } else if has("Android") || (has("Linux") && touch) {
        (Form::Tablet, tr("Android tablet", "Android tablet"))
    } else if has("Windows") {
        (Form::Computer, tr("Windows bilgisayar", "Windows computer"))
    } else if has("Macintosh") {
        (Form::Computer, "Mac")
    } else if has("Linux") {
        (Form::Computer, tr("Linux bilgisayar", "Linux computer"))
    } else {
        (Form::Unknown, tr("Bilinmeyen cihaz", "Unknown device"))
    };
    Model { form, name }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn join(access: &Access, key: &str) -> Option<u32> {
        access
            .join(key, device_model("iPhone", true), "192.0.2.2".into())
            .map(|(id, _)| id)
    }

    #[test]
    fn device_forms_are_recognized() {
        let form = |user_agent, touch| device_model(user_agent, touch).form;
        assert_eq!(form("(iPhone; CPU iPhone OS 18_0)", true), Form::Phone);
        assert_eq!(form("(Linux; Android 16) Mobile Safari", true), Form::Phone);
        assert_eq!(form("(Linux; Android 16) Safari", true), Form::Tablet);
        assert_eq!(form("(X11; Linux x86_64)", true), Form::Tablet);
        assert_eq!(form("(X11; Linux x86_64)", false), Form::Computer);
        assert_eq!(form("(Macintosh; Intel Mac OS X)", true), Form::Tablet);
        assert_eq!(form("(Macintosh; Intel Mac OS X)", false), Form::Computer);
        assert_eq!(form("(Windows NT 10.0)", true), Form::Computer);
        assert_eq!(form("", false), Form::Unknown);
    }

    #[test]
    fn history_records_connect_leave_and_block() {
        let access = Access::default();
        let id = join(&access, "a").unwrap();
        access.decide(id, true);
        access.leave(id);
        join(&access, "a").unwrap();
        access.decide(id, false);
        access.leave(id);
        let kinds: Vec<_> = access.history().iter().map(|e| e.kind).collect();
        assert_eq!(kinds, ["blocked", "connected", "left", "connected"]);
    }

    #[test]
    fn new_device_waits_until_approved() {
        let access = Access::default();
        let id = join(&access, "a").unwrap();
        assert_eq!(access.decision(id), Decision::Pending);
        assert!(access.connected()[0].pending);
        access.decide(id, true);
        assert_eq!(access.decision(id), Decision::Approved);
    }

    #[test]
    fn decisions_are_remembered_after_reconnect() {
        let access = Access::default();
        let approved = join(&access, "a").unwrap();
        let denied = join(&access, "b").unwrap();
        access.decide(approved, true);
        access.decide(denied, false);
        access.leave(approved);
        access.leave(denied);
        assert!(access.connected().is_empty());
        assert_eq!(join(&access, "a"), Some(approved));
        assert_eq!(access.decision(approved), Decision::Approved);
        assert_eq!(join(&access, "b"), Some(denied));
        assert_eq!(access.decision(denied), Decision::Denied);
    }

    #[test]
    fn pending_requests_are_limited_and_dropped_on_leave() {
        let access = Access::default();
        let first = join(&access, "a").unwrap();
        join(&access, "b").unwrap();
        join(&access, "c").unwrap();
        assert_eq!(join(&access, "d"), None);
        access.leave(first);
        assert!(join(&access, "d").is_some());
        assert_eq!(access.decision(first), Decision::Gone);
    }

    #[test]
    fn disconnected_device_is_asked_again_and_not_blocked() {
        let access = Access::default();
        let id = join(&access, "a").unwrap();
        access.decide(id, true);
        access.disconnect(id);
        assert_eq!(access.decision(id), Decision::Gone);
        assert!(access.connected().is_empty() && access.blocked().is_empty());
        assert!(!access.quiet());

        // It may retry before its old connection has closed.
        let again = join(&access, "a").unwrap();
        access.leave(id);
        assert_eq!(access.decision(again), Decision::Pending);
        let kinds: Vec<_> = access.history().iter().map(|e| e.kind).collect();
        assert_eq!(kinds, ["disconnected", "connected"]);
    }

    #[test]
    fn control_needs_permission_and_ends_with_the_connection() {
        let access = Access::default();
        let id = join(&access, "a").unwrap();
        access.decide(id, true);
        let link = access.open_link(id);
        assert_eq!(access.right(link, Right::Control), Permission::Off);
        // Nothing was asked, so there is nothing to allow.
        access.allow(id, Right::Control);
        assert_eq!(access.right(link, Right::Control), Permission::Off);

        assert!(access.ask(link, Right::Control));
        assert!(!access.ask(link, Right::Control));
        assert_eq!(access.connected()[0].control, Permission::Asking);
        access.allow(id, Right::Control);
        assert_eq!(access.right(link, Right::Control), Permission::On);

        // The same device, or one that copied its key, connects again.
        let copy = access.open_link(id);
        assert_eq!(access.right(copy, Right::Control), Permission::Off);
        access.close_link(link);
        assert_eq!(access.right(link, Right::Control), Permission::Off);
        assert_eq!(access.connected()[0].control, Permission::Off);
    }

    #[test]
    fn one_device_controls_at_a_time() {
        let access = Access::default();
        let mut links = Vec::new();
        for key in ["a", "b"] {
            let id = join(&access, key).unwrap();
            access.decide(id, true);
            let link = access.open_link(id);
            access.offer(id, Right::Control);
            access.allow(id, Right::Control);
            links.push((id, link));
        }
        let [(first, first_link), (second, second_link)] = links[..] else {
            unreachable!()
        };
        assert_eq!(access.right(first_link, Right::Control), Permission::Off);
        assert_eq!(access.right(second_link, Right::Control), Permission::On);

        // Refusing one does not touch the other.
        access.ask(first_link, Right::Control);
        access.stop(first, Right::Control);
        assert_eq!(access.right(first_link, Right::Control), Permission::Off);
        assert_eq!(access.right(second_link, Right::Control), Permission::On);
        access.disconnect(second);
        assert_eq!(access.right(second_link, Right::Control), Permission::Off);
    }

    #[test]
    fn unblocked_device_is_asked_again() {
        let access = Access::default();
        let id = join(&access, "a").unwrap();
        access.decide(id, false);
        access.leave(id);
        assert!(access.quiet());
        assert_eq!(access.blocked().len(), 1);

        access.unblock(id);
        assert!(access.blocked().is_empty() && !access.quiet());
        let again = join(&access, "a").unwrap();
        assert_eq!(access.decision(again), Decision::Pending);
    }

    #[test]
    fn rights_do_not_touch_each_other() {
        let access = Access::default();
        let id = join(&access, "a").unwrap();
        access.decide(id, true);
        let link = access.open_link(id);
        access.ask(link, Right::Microphone);
        access.allow(id, Right::Control);
        assert_eq!(access.right(link, Right::Control), Permission::Off);
        access.allow(id, Right::Microphone);
        assert_eq!(access.right(link, Right::Microphone), Permission::On);
        access.stop(id, Right::Control);
        assert_eq!(access.right(link, Right::Microphone), Permission::On);
        access.disconnect(id);
        assert_eq!(access.right(link, Right::Microphone), Permission::Off);
    }

    #[test]
    fn sound_is_taken_away_per_device_and_stays_so_after_reconnecting() {
        let access = Access::default();
        let [first, second] = ["a", "b"].map(|key| {
            let id = join(&access, key).unwrap();
            access.decide(id, true);
            id
        });
        let link = access.open_link(first);
        access.set_listening(link, true);
        assert_eq!(access.connected()[0].sound, Hearing::On);
        access.stop(first, Right::Sound);
        assert!(!access.may_hear(first) && access.may_hear(second));
        access.close_link(link);
        access.leave(first);
        join(&access, "a").unwrap();
        assert_eq!(access.connected()[0].sound, Hearing::Blocked);

        // It asks, and is allowed.
        let link = access.open_link(first);
        assert!(access.ask(link, Right::Sound));
        assert_eq!(access.connected()[0].sound, Hearing::Asking);
        access.allow(first, Right::Sound);
        assert!(access.may_hear(first));
        assert_eq!(access.connected()[0].sound, Hearing::Ready);

        access.share_sound(Some(second));
        let third = join(&access, "c").unwrap();
        assert!(!access.may_hear(first) && access.may_hear(second) && !access.may_hear(third));
        access.share_sound(None);
        assert!(access.may_hear(first) && access.may_hear(third));
    }
}
