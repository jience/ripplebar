//! GDBus callbacks run on the same GLib main context as GTK. Calls are
//! asynchronous, and stale replies from departed players are discarded.
use crate::{
    app::{self, App, now},
    chat::{self, Client, Event},
    model::*,
    native::*,
};
use std::{collections::BTreeMap, ffi::CStr, ptr::null};

#[cfg(test)]
mod tests {
    use super::*;
    unsafe extern "C" {
        fn g_variant_parse(ty: Ptr, input: Str, end: Ptr, cursor: Ptr, error: Ptr) -> Ptr;
    }

    #[test]
    fn wechat_tray_signals_and_unity_badges() {
        for (member, payload, expected) in [
            ("NewIcon", "()", Some(Event::Icon)),
            ("NewStatus", "('NeedsAttention',)", Some(Event::Attention)),
            ("NewStatus", "('Passive',)", Some(Event::Clear)),
            ("NewOverlayIcon", "()", Some(Event::Overlay)),
            (
                "PropertiesChanged",
                "('org.kde.StatusNotifierItem', {'IconName': <'wechat'>}, @as [])",
                Some(Event::Icon),
            ),
            (
                "Update",
                "('application://wechat.desktop', {'count': <int64 4>, 'count-visible': <true>})",
                Some(Event::Count(4)),
            ),
            (
                "Update",
                "('application://wechat.desktop', {'count': <uint32 0>})",
                Some(Event::Clear),
            ),
            (
                "Update",
                "('application://wechat.desktop', {'count': <3>, 'count-visible': <false>})",
                Some(Event::Clear),
            ),
            (
                "Update",
                "('application://other.desktop', {'count': <int64 4>})",
                None,
            ),
            ("NewToolTip", "()", None),
        ] {
            let raw = unsafe { g_variant_parse(NIL, string(payload).as_ptr(), NIL, NIL, NIL) };
            assert!(!raw.is_null(), "{payload}");
            assert_eq!(tray_event(member, &Value(raw)), expected, "{member}");
        }
    }

    #[test]
    fn parse_player_response_from_glib() {
        let fields = string(
            r#"({
            'CanControl': <true>, 'CanGoNext': <true>, 'CanSeek': <true>,
            'PlaybackStatus': <'Playing'>, 'Position': <int64 53200000>, 'Rate': <1.25>,
            'Metadata': <{'xesam:title': <'落日航线'>, 'xesam:artist': <['A', 'B']>,
            'mpris:length': <int64 246000000>, 'mpris:trackid': <objectpath '/track/7'>}>
        },)"#,
        );
        let parsed = unsafe { g_variant_parse(NIL, fields.as_ptr(), NIL, NIL, NIL) };
        assert!(!parsed.is_null());
        let reply = Value(parsed);
        assert_eq!(reply.kind(), "(a{sv})");
        let t = decode(&reply.child(0), ":1.24".into(), None, 2.);
        assert!(t.playing && t.seekable() && t.can_next && !t.can_prev);
        assert_eq!(t.title, "落日航线");
        assert_eq!(t.artist, "A · B");
        assert_eq!(t.length, 246.);
        assert_eq!(t.elapsed(6.), 58.2);
    }
    #[test]
    fn wrong_fields_use_fallbacks() {
        let raw = unsafe {
            g_variant_parse(
                NIL,
                c"{'Metadata': <42>, 'PlaybackStatus': <'Stopped'>}".as_ptr(),
                NIL,
                NIL,
                NIL,
            )
        };
        assert!(!raw.is_null());
        let t = decode(&Value(raw), "owner".into(), None, 0.);
        assert!(!t.playing && !t.seekable());
    }
}

const DAEMON: &CStr = c"org.freedesktop.DBus";
const ROOT: &CStr = c"/org/freedesktop/DBus";
const PATH: &CStr = c"/org/mpris/MediaPlayer2";
const PLAYER: &CStr = c"org.mpris.MediaPlayer2.Player";
const PROPS: &CStr = c"org.freedesktop.DBus.Properties";
const SHELL: &CStr = c"org.gnome.Shell";
const BRIDGE: &CStr = c"io.github.island.Bridge";
const OBJECT: &CStr = c"/io/github/island/Bridge";
const PREFIX: &str = "org.mpris.MediaPlayer2.";
const TRAY: &CStr = c"org.kde.StatusNotifierItem";
const LAUNCHER: &CStr = c"com.canonical.Unity.LauncherEntry";

struct Value(Ptr);
impl Drop for Value {
    fn drop(&mut self) {
        unsafe { g_variant_unref(self.0) }
    }
}
impl Value {
    fn kind(&self) -> &str {
        unsafe { CStr::from_ptr(g_variant_get_type_string(self.0)) }
            .to_str()
            .unwrap_or("")
    }
    fn child(&self, i: usize) -> Self {
        // Used only after checking the full tuple/array signature.
        unsafe { Self(g_variant_get_child_value(self.0, i)) }
    }
    fn lookup(&self, key: &CStr) -> Option<Self> {
        if self.kind() != "a{sv}" {
            return None;
        }
        let p = unsafe { g_variant_lookup_value(self.0, key.as_ptr(), NIL) };
        (!p.is_null()).then(|| Self(p))
    }
    fn str(&self) -> String {
        if matches!(self.kind(), "s" | "o") {
            unsafe { text(g_variant_get_string(self.0, NIL)) }
        } else {
            String::new()
        }
    }
    fn field(&self, key: &CStr) -> String {
        self.lookup(key).map(|x| x.str()).unwrap_or_default()
    }
    fn flag(&self, key: &CStr) -> bool {
        self.lookup(key)
            .is_some_and(|x| x.kind() == "b" && unsafe { g_variant_get_boolean(x.0) } != 0)
    }
    fn number(&self, key: &CStr, default: f64) -> f64 {
        self.lookup(key)
            .filter(|v| v.kind() == "d")
            .map(|v| unsafe { g_variant_get_double(v.0) })
            .filter(|n| n.is_finite())
            .unwrap_or(default)
    }
    fn seconds(&self, key: &CStr) -> Option<f64> {
        self.lookup(key)
            .filter(|v| v.kind() == "x")
            .map(|x| unsafe { g_variant_get_int64(x.0) } as f64 / 1e6)
    }
    fn strings(&self) -> Vec<String> {
        if self.kind() != "as" {
            return vec![];
        }
        (0..unsafe { g_variant_n_children(self.0) })
            .map(|i| self.child(i).str())
            .collect()
    }
}

fn decode(props: &Value, owner: String, old: Option<&Track>, at: f64) -> Track {
    let status = props.field(c"PlaybackStatus");
    let mut t = Track {
        owner,
        playing: status == "Playing",
        paused: status == "Paused",
        sampled: at,
        rate: 1.,
        ..Track::default()
    };
    if let Some(m) = props.lookup(c"Metadata") {
        t.id = m
            .lookup(c"mpris:trackid")
            .filter(|v| v.kind() == "o")
            .map_or(String::new(), |v| v.str());
        t.title = m.field(c"xesam:title");
        t.artist = m
            .lookup(c"xesam:artist")
            .map(|v| v.strings().join(" · "))
            .unwrap_or_default();
        t.art = m.field(c"mpris:artUrl");
        t.length = m.seconds(c"mpris:length").unwrap_or(0.).max(0.);
    }
    if props.flag(c"CanControl") {
        if props.lookup(c"Volume").is_some() {
            t.volume = Some(props.number(c"Volume", 1.));
        }
        if props.lookup(c"Shuffle").is_some() {
            t.shuffle = Some(props.flag(c"Shuffle"));
        }
        t.repeat = props.field(c"LoopStatus");
        t.can_pause = props.flag(if t.playing { c"CanPause" } else { c"CanPlay" });
        t.can_next = props.flag(c"CanGoNext");
        t.can_prev = props.flag(c"CanGoPrevious");
        t.can_seek = props.flag(c"CanSeek");
    }
    if let Some(r) = props.lookup(c"Rate").filter(|r| r.kind() == "d") {
        let rate = unsafe { g_variant_get_double(r.0) };
        if rate.is_finite() {
            t.rate = rate;
        }
    }
    t.position = props.seconds(c"Position").unwrap_or_else(|| {
        old.filter(|prev| prev.id == t.id && prev.title == t.title)
            .map_or(0., |prev| prev.elapsed(at))
    });
    t
}

type Reply = Box<dyn FnOnce(Option<Value>)>;
unsafe extern "C" fn completed(conn: Ptr, result: Ptr, data: Ptr) {
    let done = unsafe { Box::from_raw(data as *mut Reply) };
    let mut error = std::ptr::null_mut();
    let v = unsafe { g_dbus_connection_call_finish(conn, result, &mut error) };
    if !error.is_null() {
        if std::env::var_os("ISLAND_DEBUG").is_some() {
            eprintln!("Island: {}", unsafe { text((*error).message) });
        }
        unsafe { g_error_free(error) };
    }
    done((!v.is_null()).then(|| Value(v)));
}

fn call(
    conn: Ptr,
    dest: &CStr,
    path: &CStr,
    iface: &CStr,
    method: &CStr,
    args: Ptr,
    done: impl FnOnce(Option<Value>) + 'static,
) {
    let data = Box::new(Box::new(done) as Reply);
    unsafe {
        g_dbus_connection_call(
            conn,
            dest.as_ptr(),
            path.as_ptr(),
            iface.as_ptr(),
            method.as_ptr(),
            args,
            NIL,
            1,
            2500,
            NIL,
            completed,
            Box::into_raw(data).cast(),
        );
    }
}

#[derive(Default)]
pub struct Media {
    pub peers: BTreeMap<String, String>,
    requests: BTreeMap<String, u64>,
    generation: u64,
}

pub fn start(conn: Ptr) {
    unsafe {
        for (iface, signal, arg) in [
            (TRAY, c"NewIcon", null()),
            (TRAY, c"NewStatus", null()),
            (TRAY, c"NewAttentionIcon", null()),
            (TRAY, c"NewOverlayIcon", null()),
            (PROPS, c"PropertiesChanged", TRAY.as_ptr()),
            (LAUNCHER, c"Update", null()),
        ] {
            g_dbus_connection_signal_subscribe(
                conn,
                null(),
                iface.as_ptr(),
                signal.as_ptr(),
                null(),
                arg,
                0,
                tray_signal,
                NIL,
                NIL,
            );
        }
        for (sender, iface, signal, path, arg) in [
            (DAEMON.as_ptr(), DAEMON, c"NameOwnerChanged", ROOT, null()),
            (null(), PROPS, c"PropertiesChanged", PATH, PLAYER.as_ptr()),
            (null(), PLAYER, c"Seeked", PATH, null()),
            (SHELL.as_ptr(), BRIDGE, c"State", OBJECT, null()),
            (SHELL.as_ptr(), BRIDGE, c"Desktop", OBJECT, null()),
            (SHELL.as_ptr(), BRIDGE, c"Configure", OBJECT, null()),
            (SHELL.as_ptr(), BRIDGE, c"ToggleTools", OBJECT, null()),
            (SHELL.as_ptr(), BRIDGE, c"ClockHover", OBJECT, null()),
            (SHELL.as_ptr(), BRIDGE, c"ClockAction", OBJECT, null()),
            (SHELL.as_ptr(), BRIDGE, c"Indicator", OBJECT, null()),
            (SHELL.as_ptr(), BRIDGE, c"CancelIndicator", OBJECT, null()),
        ] {
            g_dbus_connection_signal_subscribe(
                conn,
                sender,
                iface.as_ptr(),
                signal.as_ptr(),
                path.as_ptr(),
                arg,
                0,
                signal_received,
                NIL,
                NIL,
            );
        }
    }
    call(
        conn,
        DAEMON,
        ROOT,
        DAEMON,
        c"ListNames",
        NIL,
        move |reply| {
            let Some(list) = reply.filter(|v| v.kind() == "(as)") else {
                return;
            };
            for name in list
                .child(0)
                .strings()
                .into_iter()
                .filter(|s| s.starts_with(PREFIX))
            {
                let args = unsafe { g_variant_new(c"(s)".as_ptr(), string(&name).as_ptr()) };
                call(
                    conn,
                    DAEMON,
                    ROOT,
                    DAEMON,
                    c"GetNameOwner",
                    args,
                    move |owner| {
                        if let Some(owner) = owner.filter(|v| v.kind() == "(s)") {
                            app::with(|a| {
                                if !a.media.peers.contains_key(&name) {
                                    owner_changed(a, name, owner.child(0).str());
                                }
                            });
                        }
                    },
                );
            }
        },
    );
}

fn owner_changed(a: &mut App, name: String, owner: String) {
    if let Some(old) = a.media.peers.remove(&name) {
        if !a.media.peers.values().any(|o| *o == old) {
            a.media.requests.remove(&old);
            a.ui.players.remove(&old);
            a.wake();
        }
    }
    if !owner.is_empty() {
        a.media.peers.insert(name, owner.clone());
        refresh(a, owner);
    }
}

fn refresh(a: &mut App, owner: String) {
    a.media.generation += 1;
    let seq = a.media.generation;
    a.media.requests.insert(owner.clone(), seq);
    let args = unsafe { g_variant_new(c"(s)".as_ptr(), PLAYER.as_ptr()) };
    call(
        a.conn,
        &string(&owner),
        PATH,
        PROPS,
        c"GetAll",
        args,
        move |reply| {
            let Some(reply) = reply.filter(|r| r.kind() == "(a{sv})") else {
                return;
            };
            app::with(|a| {
                if a.media.requests.get(&owner) != Some(&seq) {
                    return;
                }
                let at = now();
                let old = a.ui.players.get(&owner);
                let t = decode(&reply.child(0), owner.clone(), old, at);
                a.ui.players.update(t, at);
                a.wake();
            });
        },
    );
}

fn tray_event(member: &str, v: &Value) -> Option<Event> {
    match (member, v.kind()) {
        ("NewIcon", "()") => Some(Event::Icon),
        ("NewAttentionIcon", "()") => Some(Event::Attention),
        ("NewOverlayIcon", "()") => Some(Event::Overlay),
        ("NewStatus", "(s)") => match v.child(0).str().as_str() {
            "NeedsAttention" => Some(Event::Attention),
            "Active" | "Passive" => Some(Event::Clear),
            _ => None,
        },
        ("PropertiesChanged", "(sa{sv}as)") => {
            let fields = v.child(1);
            if fields.field(c"Status") == "NeedsAttention"
                || !fields.field(c"OverlayIconName").is_empty()
                || fields.lookup(c"OverlayIconPixmap").is_some_and(|p| {
                    p.kind() == "a(iiay)" && unsafe { g_variant_n_children(p.0) } > 0
                })
            {
                return Some(Event::Attention);
            }
            if fields.lookup(c"IconName").is_some() || fields.lookup(c"IconPixmap").is_some() {
                return Some(Event::Icon);
            }
            matches!(fields.field(c"Status").as_str(), "Active" | "Passive").then_some(Event::Clear)
        }
        ("Update", "(sa{sv})") => {
            Client::from_id(&v.child(0).str())?;
            let fields = v.child(1);
            if fields.lookup(c"count-visible").is_some() && !fields.flag(c"count-visible") {
                return Some(Event::Clear);
            }
            if let Some(count) = fields.lookup(c"count") {
                let n = match count.kind() {
                    "x" => unsafe { g_variant_get_int64(count.0) },
                    "i" => i64::from(unsafe { g_variant_get_int32(count.0) }),
                    "u" => i64::from(unsafe { g_variant_get_uint32(count.0) }),
                    _ => return None,
                };
                return Some(if n > 0 { Event::Count(n) } else { Event::Clear });
            }
            (fields.flag(c"urgent") || fields.flag(c"count-visible")).then_some(Event::Attention)
        }
        _ => None,
    }
}

// NewOverlayIcon can also mean that an unread dot was removed. Inspect
// presence only, never the pixels, and never request the tooltip or menu.
pub fn check_overlay(conn: Ptr, owner: String, path: String, pixmap: bool) {
    let key = if pixmap {
        c"OverlayIconPixmap"
    } else {
        c"OverlayIconName"
    };
    let args = unsafe { g_variant_new(c"(ss)".as_ptr(), TRAY.as_ptr(), key.as_ptr()) };
    call(
        conn,
        &string(&owner),
        &string(&path),
        PROPS,
        c"Get",
        args,
        move |reply| {
            let value = reply
                .filter(|v| v.kind() == "(v)")
                .map(|v| Value(unsafe { g_variant_get_variant(v.child(0).0) }));
            let present = value.as_ref().is_some_and(|v| match v.kind() {
                "s" => !v.str().is_empty(),
                "a(iiay)" => unsafe { g_variant_n_children(v.0) > 0 },
                _ => false,
            });
            app::with(|a| {
                let Some(client) = a.chat.owners.get(&owner).copied().flatten() else {
                    return;
                };
                if !present && !pixmap {
                    check_overlay(a.conn, owner, path, true);
                } else if value.is_some() {
                    a.chat_event(
                        client,
                        owner,
                        Some(path),
                        if present {
                            Event::Attention
                        } else {
                            Event::Clear
                        },
                        now(),
                    );
                }
            });
        },
    );
}

unsafe extern "C" fn tray_signal(
    _: Ptr,
    sender: Str,
    path: Str,
    iface: Str,
    member: Str,
    args: Ptr,
    _: Ptr,
) {
    let v = std::mem::ManuallyDrop::new(Value(args));
    if unsafe { text(member) } == "Update" && v.kind() == "(sa{sv})" {
        let props = v.child(1);
        if props.lookup(c"progress-visible").is_some() || props.lookup(c"progress").is_some() {
            let id = v.child(0).str();
            let visible =
                props.lookup(c"progress-visible").is_none() || props.flag(c"progress-visible");
            app::with(|a| a.launcher_progress(&id, visible, props.number(c"progress", -1.)));
        }
    }
    let Some(event) = tray_event(&unsafe { text(member) }, &v) else {
        return;
    };
    let owner = unsafe { text(sender) };
    let path = (unsafe { CStr::from_ptr(iface) } != LAUNCHER).then(|| unsafe { text(path) });
    let target = if path.is_none() {
        Client::from_id(&v.child(0).str())
    } else {
        None
    };
    let at = now();
    app::with(|a| {
        if let Some(client) = a.chat.owners.get(&owner).copied() {
            if let Some(client) = client.filter(|id| target.is_none_or(|t| t == *id)) {
                a.chat_event(client, owner, path, event, at);
            }
            return;
        }
        // Resolve the D-Bus unique owner once. A tray label alone is not
        // sufficient to identify a client and can be localized or changed.
        let query = unsafe { g_variant_new(c"(s)".as_ptr(), string(&owner).as_ptr()) };
        call(
            a.conn,
            DAEMON,
            ROOT,
            DAEMON,
            c"GetConnectionUnixProcessID",
            query,
            move |reply| {
                let Some(reply) = reply.filter(|r| r.kind() == "(u)") else {
                    return;
                };
                let pid = unsafe { g_variant_get_uint32(reply.child(0).0) };
                let client = chat::sender(pid);
                app::with(|a| {
                    a.chat.owners.insert(owner.clone(), client);
                    if let Some(client) = client.filter(|id| target.is_none_or(|t| t == *id)) {
                        a.chat_event(client, owner, path, event, at);
                    }
                });
            },
        );
    });
}

fn launch_chat(client: Client) {
    unsafe {
        let app = g_desktop_app_info_new(client.desktop().as_ptr());
        if !app.is_null() {
            g_app_info_launch(app, NIL, NIL, NIL);
            g_object_unref(app);
        }
    }
}

pub fn open_chat(conn: Ptr, client: Client, item: Option<&(String, String)>) {
    if let Some((owner, path)) = item {
        let args = unsafe { g_variant_new(c"(ii)".as_ptr(), 0_i32, 0_i32) };
        call(
            conn,
            &string(owner),
            &string(path),
            TRAY,
            c"Activate",
            args,
            move |result| {
                if result.is_none() {
                    launch_chat(client);
                }
            },
        );
    } else {
        launch_chat(client);
    }
}

unsafe extern "C" fn signal_received(
    _: Ptr,
    sender: Str,
    _: Str,
    _: Str,
    member: Str,
    args: Ptr,
    _: Ptr,
) {
    // GDBus owns the callback argument.
    let v = std::mem::ManuallyDrop::new(Value(args));
    let owner = unsafe { text(sender) };
    let member = unsafe { text(member) };
    app::with(|a| match (member.as_str(), v.kind()) {
        ("NameOwnerChanged", "(sss)") => {
            let name = v.child(0).str();
            if name.starts_with(PREFIX) {
                owner_changed(a, name, v.child(2).str());
            } else if name.starts_with(':') && v.child(2).str().is_empty() {
                let client = a.chat.owners.get(&name).copied().flatten();
                if a.chat.forget(&name) {
                    if let Some(client) = client {
                        a.clear_light(client);
                    }
                    a.refresh_chat();
                }
            } else if name == "org.gnome.Shell" {
                a.sync(0, false, None);
            }
        }
        ("PropertiesChanged", "(sa{sv}as)") | ("Seeked", "(x)") => {
            if a.media.peers.values().any(|id| *id == owner) {
                refresh(a, owner);
            }
        }
        ("Indicator", "(usis)") => {
            let serial = unsafe { g_variant_get_uint32(v.child(0).0) };
            let percent = unsafe { g_variant_get_int32(v.child(2).0) };
            if let Some(event) =
                Indicator::new(serial, &v.child(1).str(), percent, v.child(3).str())
            {
                a.indicate(event);
            }
        }
        ("CancelIndicator", "(u)") => {
            a.cancel_indicator(unsafe { g_variant_get_uint32(v.child(0).0) });
        }
        ("ClockHover", "(bd)") => {
            let inside = unsafe { g_variant_get_boolean(v.child(0).0) } != 0;
            let dx = unsafe { g_variant_get_double(v.child(1).0) };
            a.clock_hover(inside, dx);
        }
        ("ClockAction", "(s)") => a.clock_action(&v.child(0).str()),
        ("Desktop", "(sss)") => {
            a.desktop_event(&v.child(0).str(), &v.child(1).str(), &v.child(2).str())
        }
        ("ToggleTools", "()") => {
            a.panel(if a.ui.panel.is_some() {
                None
            } else {
                Some(a.tools.hub.default_panel())
            });
        }
        ("Configure", "(a{sv})") => {
            let dict = v.child(0);
            crate::i18n::select(&dict.field(c"language"));
            a.chat.hidden = [dict.flag(c"hideWechat"), dict.flag(c"hideDing")];
            for client in chat::CLIENTS {
                if a.chat.hidden[client as usize] {
                    a.chat.dismiss(client, now());
                }
            }
            a.refresh_chat();
            let opts = |s: &str| dict.field(&string(s));
            let flag = |s: &str| dict.flag(&string(s));
            let number = |s: &str, d: f64| dict.number(&string(s), d);
            a.configure_hub(opts, flag, number);
            let u = &mut a.tools.usage;
            u.system_summary = dict.flag(c"summary");
            u.summary = dict.flag(c"aiSummary");
            u.summary |= matches!(opts("idle").as_str(), "mix" | "ai");
            let notify = u.alerts;
            u.alerts = dict.flag(c"aiAlerts");
            u.threshold = dict.number(c"aiThreshold", 80.).clamp(1., 100.);
            u.low_balance = [c"DeepSeekLowCny", c"DeepSeekLowUsd"]
                .map(|key| dict.number(key, 0.).clamp(0., 100000.));
            u.list = dict.field(c"aiLayout") == "list";
            for (i, name) in crate::usage::NAMES.iter().enumerate() {
                u.limits[i] = number(&format!("{name}Threshold"), 0.).clamp(0., 100.);
                u.order[i] = number(&format!("{name}Order"), (i + 1) as f64).clamp(1., 4.) as u8;
                let key = |suffix: &str| string(&format!("{name}{suffix}"));
                let enabled = key("Enabled");
                u.services[i].enabled = dict.lookup(&enabled).is_none() || dict.flag(&enabled);
                u.services[i].auto = dict.flag(&key("Auto")) && !dict.flag(&key("Manual"));
                u.services[i].manual = dict
                    .flag(&key("Manual"))
                    .then(|| dict.number(&key("Percent"), 0.));
            }
            a.refresh_usage(notify);
            let prefs = Preferences {
                inline: dict.flag(c"inline"),
                effect: Effect::parse(&dict.field(c"effect")),
                opacity: dict.number(c"opacity", 1.).clamp(0.65, 1.),
                scale: dict.number(c"scale", 1.25).clamp(MIN_SCALE, MAX_SCALE),
                compact_scale: dict.number(c"compactScale", 1.).clamp(MIN_SCALE, MAX_SCALE),
                notice_scale: dict
                    .number(c"noticeScale", 1.15)
                    .clamp(MIN_SCALE, MAX_SCALE),
                available: Surface {
                    width: dict
                        .number(c"availableWidth", SURFACE_WIDTH as f64)
                        .clamp(1., SURFACE_WIDTH as f64) as i32,
                    height: dict
                        .number(c"availableHeight", HEIGHT as f64)
                        .clamp(1., HEIGHT as f64) as i32,
                },
                radius: dict.number(c"radius", 28.).clamp(8., 40.),
                hover: dict.number(c"hover", 150.).clamp(0., 1000.) / 1000.,
                leave: dict.number(c"leave", 400.).clamp(0., 1500.) / 1000.,
                animate: dict.flag(c"animate"),
                idle_monitor: dict.flag(c"summary"),
                tray: dict.flag(c"tray") && dict.flag(c"banners"),
                middle: dict.flag(c"middle"),
            };
            a.configure(
                prefs,
                dict.flag(c"online"),
                dict.number(c"glow", 0.6).clamp(0., 1.),
            );
        }
        ("State", "(ubsss)") => {
            let serial = unsafe { g_variant_get_uint32(v.child(0).0) };
            let allowed = unsafe { g_variant_get_boolean(v.child(1).0) } != 0;
            let title = v.child(2).str();
            let notice = (allowed && !title.is_empty()).then(|| Notice {
                serial,
                title,
                body: v.child(3).str(),
                icon: v.child(4).str(),
            });
            a.sync(serial, allowed, notice);
        }
        _ => (),
    });
}

pub fn send(conn: Ptr, event: &CStr, serial: u32) {
    if conn.is_null() {
        return;
    }
    unsafe {
        g_dbus_connection_emit_signal(
            conn,
            SHELL.as_ptr(),
            OBJECT.as_ptr(),
            BRIDGE.as_ptr(),
            event.as_ptr(),
            g_variant_new(c"(u)".as_ptr(), serial),
            NIL,
        );
    }
}
pub fn compact(conn: Ptr, kind: &str, value: &str) {
    pair(conn, c"Compact", kind, value)
}
pub fn desktop(conn: Ptr, kind: &str, value: &str) {
    pair(conn, c"DesktopAction", kind, value)
}
fn pair(conn: Ptr, event: &CStr, kind: &str, value: &str) {
    if conn.is_null() {
        return;
    }
    unsafe {
        let args = g_variant_new(
            c"(ss)".as_ptr(),
            string(kind).as_ptr(),
            string(value).as_ptr(),
        );
        g_dbus_connection_emit_signal(
            conn,
            SHELL.as_ptr(),
            OBJECT.as_ptr(),
            BRIDGE.as_ptr(),
            event.as_ptr(),
            args,
            NIL,
        );
    }
}
pub fn raise_player(conn: Ptr, owner: &str) {
    call(
        conn,
        &string(owner),
        PATH,
        c"org.mpris.MediaPlayer2",
        c"Raise",
        NIL,
        |_| {},
    );
}
pub fn control(a: &mut App, owner: String, id: &str, length: f64, command: Hit) {
    let (method, args) = match command {
        Hit::Previous => (c"Previous", NIL),
        Hit::Toggle => (c"PlayPause", NIL),
        Hit::Next => (c"Next", NIL),
        Hit::Seek(f) => (c"SetPosition", unsafe {
            g_variant_new(
                c"(ox)".as_ptr(),
                string(id).as_ptr(),
                (f * length * 1e6) as i64,
            )
        }),
        Hit::Open(_) | Hit::Tool(_) | Hit::Companion(_) => return,
    };
    call(
        a.conn,
        &string(&owner),
        PATH,
        PLAYER,
        method,
        args,
        move |_| {
            app::with(|a| {
                if a.media.peers.values().any(|o| o == &owner) {
                    refresh(a, owner);
                }
            })
        },
    );
}

pub fn media_option(a: &mut App, button: usize) {
    let Some(track) = a.ui.track(now()) else {
        return;
    };
    let owner = track.owner.clone();
    if !a.media.peers.values().any(|id| id == &owner) {
        return;
    }
    let (property, value) = unsafe {
        match button {
            0 if track.shuffle.is_some() => (
                c"Shuffle",
                g_variant_new(c"b".as_ptr(), i32::from(!track.shuffle.unwrap())),
            ),
            1 if !track.repeat.is_empty() => (
                c"LoopStatus",
                g_variant_new(
                    c"s".as_ptr(),
                    match track.repeat.as_str() {
                        "None" => c"Track",
                        "Track" => c"Playlist",
                        _ => c"None",
                    }
                    .as_ptr(),
                ),
            ),
            2 | 3 if track.volume.is_some() => (
                c"Volume",
                g_variant_new(
                    c"d".as_ptr(),
                    (track.volume.unwrap() + if button == 2 { -0.05 } else { 0.05 }).clamp(0., 1.),
                ),
            ),
            _ => return,
        }
    };
    let args =
        unsafe { g_variant_new(c"(ssv)".as_ptr(), PLAYER.as_ptr(), property.as_ptr(), value) };
    call(
        a.conn,
        &string(&owner),
        PATH,
        PROPS,
        c"Set",
        args,
        move |res| {
            app::with(|a| {
                if res.is_none() {
                    a.tools.hub.flash = crate::i18n::tr("不可用").into();
                }
                if a.media.peers.values().any(|id| id == &owner) {
                    refresh(a, owner);
                }
                a.wake();
            })
        },
    );
}
