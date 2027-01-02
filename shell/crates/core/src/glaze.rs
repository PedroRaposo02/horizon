//! GlazeWM, which puts windows side by side: how to talk to it, what it answers, and its settings in the look of Horizon.
//! It listens on this computer only, by WebSocket (RFC 6455).
use crate::config::Skin;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tiling {
    /// Its corners and border follow the look.
    pub dress: bool,
    /// We draw a frame around the windows that it has placed.
    pub frames: bool,
}
impl Default for Tiling {
    fn default() -> Self {
        Tiling { dress: true, frames: true }
    }
}

pub const PORT: u16 = 6123;
pub const HELLO: &str = "GET / HTTP/1.1\r\nHost: 127.0.0.1:6123\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: SG9yaXpvbiB0aWxlcyAhIQ==\r\nSec-WebSocket-Version: 13\r\n\r\n";
/// Whatever can change which windows it has placed, or its settings.
pub const LISTEN: &str = "sub --events window_managed window_unmanaged focus_changed focused_container_moved workspace_activated workspace_deactivated workspace_updated tiling_direction_changed monitor_updated user_config_changed application_exiting";
pub const ASK: &str = "query windows";
/// The displays with their workspaces, and the windows in those.
pub const SCREENS: &str = "query monitors";
pub const ARRIVALS: &str = "sub --events window_managed";
pub const RELOAD: &str = "command wm-reload-config";

const TEXT: u8 = 1;
const CLOSE: u8 = 8;
const PING: u8 = 9;
const PONG: u8 = 10;
/// Nothing it says is longer.
const MOST: usize = 8 << 20;

fn sent(kind: u8, data: &[u8]) -> Vec<u8> {
    // What a client says has to be mixed with something. That is for old proxies, and there is none here.
    const MIX: [u8; 4] = [0x48, 0x5a, 0x4e, 0x21];
    let mut out = vec![0x80 | kind];
    match data.len() {
        n @ 0..=125 => out.push(0x80 | n as u8),
        n => {
            out.push(0x80 | 126);
            out.extend((n.min(u16::MAX as usize) as u16).to_be_bytes());
        }
    }
    out.extend(MIX);
    out.extend(data.iter().take(u16::MAX as usize).zip(MIX.iter().cycle()).map(|(b, m)| b ^ m));
    out
}
pub fn say(text: &str) -> Vec<u8> {
    sent(TEXT, text.as_bytes())
}

#[derive(Debug, PartialEq)]
pub enum Heard {
    Text(String),
    /// Send this back.
    Answer(Vec<u8>),
    End,
}
/// Puts together what comes in pieces.
#[derive(Default)]
pub struct Ear {
    raw: Vec<u8>,
    text: Vec<u8>,
}
impl Ear {
    pub fn hear(&mut self, more: &[u8]) -> Vec<Heard> {
        self.raw.extend_from_slice(more);
        let mut out = vec![];
        while let Some((last, kind, data)) = self.frame() {
            match kind {
                0 | 1 | 2 => {
                    self.text.extend(data);
                    if last {
                        out.push(Heard::Text(String::from_utf8_lossy(&std::mem::take(&mut self.text)).into_owned()));
                    }
                }
                PING => out.push(Heard::Answer(sent(PONG, &data))),
                CLOSE => out.push(Heard::End),
                _ => {}
            }
        }
        if self.raw.len() + self.text.len() > MOST {
            out.push(Heard::End);
        }
        out
    }
    fn frame(&mut self) -> Option<(bool, u8, Vec<u8>)> {
        let b = &self.raw;
        let (head, short) = (*b.first()?, *b.get(1)? & 0x7f);
        let (from, n): (usize, usize) = match short {
            126 => (4, u16::from_be_bytes(b.get(2..4)?.try_into().ok()?) as usize),
            127 => (10, usize::try_from(u64::from_be_bytes(b.get(2..10)?.try_into().ok()?)).unwrap_or(usize::MAX)),
            n => (2, n as usize),
        };
        let data = b.get(from..from.checked_add(n)?)?.to_vec();
        self.raw.drain(..from + n);
        Some((head & 0x80 != 0, head & 15, data))
    }
}

#[derive(Debug, PartialEq)]
pub enum Said {
    /// The windows that stand side by side.
    Tiled(Vec<isize>),
    /// One of those in `LISTEN`.
    Event(String),
    /// It has read its settings, from this file.
    Config(String),
    Other,
}
/// In its place, or as one big tile in front of the others.
fn stands(state: &Value) -> bool {
    state["type"] == "tiling" || one_big(state)
}
pub fn read(text: &str) -> Said {
    let v: Value = serde_json::from_str(text).unwrap_or_default();
    let d = &v["data"];
    match (v["messageType"].as_str(), d["eventType"].as_str()) {
        (_, Some("user_config_changed")) => Said::Config(d["configPath"].as_str().unwrap_or_default().into()),
        (_, Some(e)) => Said::Event(e.into()),
        (Some("client_response"), _) if v["clientMessage"] == ASK => match d["windows"].as_array() {
            Some(w) => Said::Tiled(w.iter().filter(|w| stands(&w["state"])).filter_map(|w| w["handle"].as_i64()).map(|h| h as isize).collect()),
            None => Said::Other,
        },
        _ => Said::Other,
    }
}

fn one_big(state: &Value) -> bool {
    state["type"] == "fullscreen" && state["maximized"] == true
}
fn within(v: &Value, window: isize) -> Option<&Value> {
    v["children"].as_array()?.iter().find_map(|c| if c["handle"].as_i64() == Some(window as i64) { Some(c) } else { within(c, window) })
}
/// Whether this window is its one big tile now, from its answer to `SCREENS`.
pub fn is_big(text: &str, window: isize) -> bool {
    let v: Value = serde_json::from_str(text).unwrap_or_default();
    v["data"]["monitors"].as_array().is_some_and(|all| all.iter().find_map(|m| within(m, window)).is_some_and(|w| one_big(&w["state"])))
}
/// What it is told to make this window its one big tile, from its answer to `SCREENS`: first to bring it to the display
/// with this point of the desktop, if it is on another. Nothing: leave it, it is fullscreen or goes back to that. `None`:
/// it does not have that window. `back`: one that is that already goes back to its tile, or to floating.
pub fn big(text: &str, window: isize, at: Option<(i32, i32)>, back: bool) -> Option<Vec<String>> {
    let v: Value = serde_json::from_str(text).ok()?;
    let all = v["data"]["monitors"].as_array()?;
    let (on, w) = all.iter().find_map(|m| Some((m, within(m, window)?)))?;
    let state = if w["state"]["type"] == "minimized" { &w["prevState"] } else { &w["state"] };
    if state["type"] == "fullscreen" && state["maximized"] != true {
        return Some(vec![]);
    }
    let id = w["id"].as_str()?;
    let holds = |m: &Value, (x, y): (i32, i32)| [("x", "width", x), ("y", "height", y)].iter().all(|(from, size, at)| m[*from].as_i64().zip(m[*size].as_i64()).is_some_and(|(f, s)| (f..f + s).contains(&(*at as i64))));
    let to = at.and_then(|p| all.iter().find(|m| holds(m, p))).filter(|m| m["id"] != on["id"]);
    let shown = to.and_then(|m| m["children"].as_array()?.iter().find(|w| w["isDisplayed"] == true)?["name"].as_str());
    if back && to.is_none() && one_big(&w["state"]) {
        return Some(vec![format!("command --id {id} toggle-fullscreen --maximized=true")]);
    }
    let there = shown.map(|name| format!("command --id {id} move --workspace {name}"));
    Some(there.into_iter().chain([format!("command --id {id} set-fullscreen --maximized=true")]).collect())
}

/// What it is told to keep this window over the others, or no longer, from its answer to `ASK`. By itself it puts every
/// window back among the others with the next change of focus. `tiled`: it had a place of its own before, and goes back to it.
pub fn kept(text: &str, window: isize, up: bool, tiled: bool) -> Option<String> {
    let v: Value = serde_json::from_str(text).ok()?;
    let w = v["data"]["windows"].as_array()?.iter().find(|w| w["handle"].as_i64() == Some(window as i64))?;
    let to = match w["state"]["type"].as_str()? {
        "floating" if !up && tiled => "set-tiling".into(),
        "floating" | "tiling" if up => "set-floating --shown-on-top=true --centered=false".to_string(),
        "floating" => "set-floating --shown-on-top=false --centered=false".into(),
        _ => return None,
    };
    Some(format!("command --id {} {to}", w["id"].as_str()?))
}
/// Whether this window has a place among the others.
pub fn tiled(text: &str, window: isize) -> bool {
    matches!(read(text), Said::Tiled(all) if all.contains(&window))
}

/// What it leaves free above the windows, in its own words. The islands keep their room themselves, on their display only.
const ABOVE: &str = "12px";
/// How its settings are to be. `None`: that stays as the user has it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dress {
    /// Corners and border.
    pub look: Option<(String, String)>,
}
/// Does it say how much is free above the windows, so that we can?
pub fn says_above(yaml: &str) -> bool {
    dressed(yaml, &Dress::default()).is_some() || yaml.lines().any(|l| l.trim().starts_with("top:") && l.contains(ABOVE))
}
/// What it calls the corners that go with a look.
pub fn corners(s: Skin) -> &'static str {
    match s {
        Skin::Orbit | Skin::Seasons => "rounded",
        Skin::Cockpit => "square",
        Skin::Eclipse => "small_rounded",
    }
}
/// Its settings dressed like this, everything else as it was; `None` if they are like that already.
pub fn dressed(yaml: &str, to: &Dress) -> Option<String> {
    let mut within = String::new();
    let line = |l: &str| {
        let bare = l.trim_start();
        if !bare.trim_end().is_empty() && !bare.starts_with('#') && bare.len() == l.len() {
            within = l.split(':').next().unwrap_or_default().into();
        }
        let Some((name, v)) = bare.split_once(':') else { return l.to_string() };
        let new = match (within.as_str(), name, &to.look) {
            ("gaps", "top", _) => ABOVE,
            ("window_effects", "color", Some((_, border))) => border,
            ("window_effects", "style", Some((corners, _))) => corners,
            _ => return l.to_string(),
        };
        let key = l.len() - v.len();
        // What stands behind it stays: a note, and the end of the line.
        let v = v.trim_start();
        let after = match v.chars().next() {
            Some(q @ ('\'' | '"')) => v[1..].find(q).map_or("", |i| &v[i + 2..]),
            _ => v.find([' ', '\r', '\n']).map_or("", |i| &v[i..]),
        };
        format!("{} '{new}'{after}", &l[..key])
    };
    let new: String = yaml.split_inclusive('\n').map(line).collect();
    (new != yaml).then_some(new)
}

#[cfg(test)]
mod tests {
    use super::*;
    const YAML: &str = "general:\r\n  color: 'mine'\r\n  top: '1px'\r\ngaps:\r\n  outer_gap:\r\n    top: '58px'\r\n    right: '9px'\r\n# note\r\nwindow_effects:\r\n  focused_window:\r\n    border:\r\n      enabled: true\r\n      color: '#f2a65a' # lit\r\n    corner_style:\r\n      style: rounded\r\n  # style: 'none'\r\nkeybindings:\r\n  style: 'x'\r\n";
    #[test]
    fn only_corners_border_and_the_gap_above_change() {
        let to = Dress { look: Some(("square".into(), "#102030".into())) };
        let new = dressed(YAML, &to).unwrap();
        assert_eq!(new, YAML.replace("'#f2a65a' # lit", "'#102030' # lit").replace("style: rounded", "style: 'square'").replace("58px", "12px"));
        assert_eq!(dressed(&new, &to), None, "nothing to read again");
        assert_eq!(dressed(YAML, &Dress::default()).unwrap(), YAML.replace("58px", "12px"), "the look is not wanted");
        assert!(says_above(YAML) && says_above(&new) && !says_above("general:\n  x: 1\n"));
        assert_eq!(dressed("general:\n  x: 1\n", &to), None);
        assert_eq!([Skin::Orbit, Skin::Cockpit, Skin::Eclipse].map(corners), ["rounded", "square", "small_rounded"]);
    }
    #[test]
    fn talks_in_frames() {
        let m = say("hello");
        assert_eq!((m[0], m[1], m.len()), (0x81, 0x85, 11));
        assert_eq!(m[6..].iter().zip(m[2..6].iter().cycle()).map(|(a, b)| a ^ b).collect::<Vec<_>>(), b"hello");
        assert_eq!(say(LISTEN)[1..4], [0xfe, (LISTEN.len() >> 8) as u8, LISTEN.len() as u8], "longer than 125");
        let long = "x".repeat(70_000);
        let mut raw = vec![0x01, 2, b'a', b'b', 0x89, 1, b'!', 0x80, 1, b'c', 0x81, 127];
        raw.extend(70_000u64.to_be_bytes());
        raw.extend(long.bytes());
        raw.extend([0x88, 0]);
        let mut e = Ear::default();
        let all: Vec<_> = raw.chunks(7).flat_map(|c| e.hear(c)).collect();
        assert_eq!(all, [Heard::Answer(sent(PONG, b"!")), Heard::Text("abc".into()), Heard::Text(long), Heard::End]);
    }
    /// Two displays as it describes them, the left one with a second workspace that is not shown.
    fn screens() -> String {
        let (tile, away) = (r#"{"type":"tiling"}"#, r#"{"type":"minimized"}"#);
        let full = |big: bool| format!(r#"{{"type":"fullscreen","maximized":{big},"maximizeAsTile":true,"shownOnTop":false}}"#);
        let w = |h: u8, state: &str, was: &str| format!(r#"{{"type":"window","id":"id{h}","x":0,"y":0,"width":900,"height":500,"state":{state},"prevState":{was},"handle":{h}}}"#);
        let space = |name: &str, shown: bool, kids: &[String]| format!(r#"{{"type":"workspace","id":"w{name}","name":"{name}","isDisplayed":{shown},"x":12,"y":58,"width":1896,"height":954,"children":[{}]}}"#, kids.join(","));
        let screen = |id: &str, x: i32, kids: &[String]| format!(r#"{{"type":"monitor","id":"{id}","x":{x},"y":0,"width":1920,"height":1080,"handle":65537,"children":[{}]}}"#, kids.join(","));
        let split = format!(r#"{{"type":"split","id":"s","children":[{},{}]}}"#, w(3, away, tile), w(4, away, &full(false)));
        let left = screen("left", -1920, &[space("3", false, &[w(5, &full(true), tile)]), space("1", true, &[w(1, tile, "null"), split])]);
        let main = screen("main", 0, &[space("2", true, &[w(2, &full(false), tile)])]);
        format!(r#"{{"messageType":"client_response","clientMessage":"query monitors","data":{{"monitors":[{left},{main}]}},"error":null,"success":true}}"#)
    }
    #[test]
    fn a_pinned_window_floats_and_finds_its_place_again() {
        let w = |h: i32, state: &str| format!(r#"{{"id":"id{h}","handle":{h},"state":{{"type":"{state}"}}}}"#);
        let all = format!(r#"{{"messageType":"client_response","clientMessage":"{ASK}","data":{{"windows":[{},{},{}]}}}}"#, w(1, "tiling"), w(2, "floating"), w(3, "minimized"));
        let up = |h| Some(format!("command --id id{h} set-floating --shown-on-top=true --centered=false"));
        assert_eq!([1, 2, 3, 4].map(|h| kept(&all, h, true, false)), [up(1), up(2), None, None]);
        assert_eq!(kept(&all, 2, false, true), Some("command --id id2 set-tiling".into()));
        assert_eq!(kept(&all, 2, false, false), Some("command --id id2 set-floating --shown-on-top=false --centered=false".into()));
        assert_eq!(kept(&all, 1, false, true), None, "it has its place already");
        assert!(tiled(&all, 1) && !tiled(&all, 2));
    }
    #[test]
    fn makes_the_right_window_big() {
        let all = screens();
        let say = |n: u8| Some(vec![format!("command --id id{n} set-fullscreen --maximized=true")]);
        assert_eq!([1, 2, 3, 4, 5, 6].map(|h| big(&all, h, None, false)), [say(1), Some(vec![]), say(3), Some(vec![]), say(5), None]);
        assert_eq!(big("", 1, None, false), None);
    }
    #[test]
    fn a_big_one_goes_back_to_its_place() {
        let all = screens();
        let back = Some(vec!["command --id id5 toggle-fullscreen --maximized=true".to_string()]);
        let (left, main) = (Some((-1, 500)), Some((0, 1079)));
        assert_eq!([left, None].map(|at| big(&all, 5, at, true)), [back.clone(), back]);
        // On the other display, not big yet, or a game: as without it.
        for (h, at) in [(5, main), (1, left), (3, left), (2, main), (4, left)] {
            assert_eq!(big(&all, h, at, true), big(&all, h, at, false), "{h}");
        }
        assert_eq!([1, 2, 3, 4, 5, 6].map(|h| is_big(&all, h)), [false, false, false, false, true, false]);
        assert!(!is_big("", 5));
    }
    #[test]
    fn brings_it_to_the_display_of_the_mouse() {
        let all = screens();
        let (left, main) = (Some((-1, 500)), Some((0, 1079)));
        let moved = |n: u8, to: u8| Some(vec![format!("command --id id{n} move --workspace {to}"), format!("command --id id{n} set-fullscreen --maximized=true")]);
        // Tiled, minimised between others, and big already where nobody sees it.
        assert_eq!([1, 3, 5].map(|h| big(&all, h, main, false)), [moved(1, 2), moved(3, 2), moved(5, 2)]);
        assert_eq!(big(&all, 1, left, false), big(&all, 1, None, false), "it is there");
        assert_eq!([2, 4].map(|h| big(&all, h, left, false)), [Some(vec![]), Some(vec![])], "games stay where they are");
        assert_eq!(big(&all, 1, Some((5000, 0)), false), big(&all, 1, None, false), "no display there");
        // With one display there is nowhere to go.
        let mut one: Value = serde_json::from_str(&all).unwrap();
        one["data"]["monitors"].as_array_mut().unwrap().pop();
        assert_eq!(big(&one.to_string(), 1, main, false), big(&all, 1, None, false));
    }
    #[test]
    fn understands_what_it_says() {
        let w = |h: i64, s: &str| format!(r#"{{"type":"window","handle":{h},"state":{{"type":"{s}"}}}}"#);
        let all = format!(r#"{{"messageType":"client_response","clientMessage":"query windows","data":{{"windows":[{},{},{}]}},"error":null,"success":true}}"#, w(5, "tiling"), w(6, "floating"), w(7, "tiling"));
        assert_eq!(read(&all), Said::Tiled(vec![5, 7]));
        let big = |on: bool| serde_json::json!({ "type": "fullscreen", "maximized": on });
        assert!(stands(&big(true)) && !stands(&big(false)));
        assert_eq!(read(r#"{"messageType":"event_subscription","data":{"eventType":"focus_changed"},"success":true}"#), Said::Event("focus_changed".into()));
        assert_eq!(read(r#"{"messageType":"event_subscription","data":{"eventType":"user_config_changed","configPath":"C:\\x.yaml"}}"#), Said::Config("C:\\x.yaml".into()));
        for s in ["", "[]", r#"{"messageType":"client_response","clientMessage":"query windows","data":null}"#] {
            assert_eq!(read(s), Said::Other);
        }
    }
}
