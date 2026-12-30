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
mod media_tests;

#[cfg(test)]
mod tests {
    use super::*;
    unsafe extern "C" {
        pub(super) fn g_variant_parse(
            ty: Ptr,
            input: Str,
            end: Ptr,
            cursor: Ptr,
            error: Ptr,
        ) -> Ptr;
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
const MEDIA_PLAYER: &CStr = c"org.mpris.MediaPlayer2";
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
        self.boolean(key).unwrap_or(false)
    }
    fn boolean(&self, key: &CStr) -> Option<bool> {
        self.lookup(key)
            .filter(|v| v.kind() == "b")
            .map(|v| unsafe { g_variant_get_boolean(v.0) != 0 })
    }
    fn double(&self, key: &CStr) -> Option<f64> {
        self.lookup(key)
            .filter(|v| v.kind() == "d")
            .map(|v| unsafe { g_variant_get_double(v.0) })
            .filter(|n| n.is_finite())
    }
    fn number(&self, key: &CStr, default: f64) -> f64 {
        self.double(key).unwrap_or(default)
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
        rate: props.double(c"Rate").filter(|r| *r != 0.).unwrap_or(1.),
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
    if (t.playing || t.paused) && props.flag(c"CanControl") {
        t.volume = props.double(c"Volume").filter(|v| *v >= 0.);
        t.shuffle = props.boolean(c"Shuffle");
        let repeat = props.field(c"LoopStatus");
        if matches!(repeat.as_str(), "None" | "Track" | "Playlist") {
            t.repeat = repeat;
        }
        t.can_pause = props.flag(if t.playing { c"CanPause" } else { c"CanPlay" });
        t.can_next = props.flag(c"CanGoNext");
        t.can_prev = props.flag(c"CanGoPrevious");
        t.can_seek = props.flag(c"CanSeek");
    }
    t.position = props
        .seconds(c"Position")
        .filter(|position| *position >= 0.)
        .unwrap_or_else(|| {
            old.filter(|prev| {
                prev.owner == t.owner
                    && (prev.playing || prev.paused)
                    && prev.id == t.id
                    && prev.title == t.title
                    && prev.artist == t.artist
            })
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
    requests: BTreeMap<String, PlayerRequest>,
    pending: BTreeMap<(String, &'static CStr), Pending>,
    generation: u64,
}

#[derive(Clone, Copy)]
enum Refresh {
    Startup,
    Changed,
    Status(bool),
}

impl Refresh {
    fn properties(fields: &Value) -> Self {
        match fields.field(c"PlaybackStatus").as_str() {
            "Playing" => Self::Status(true),
            "Paused" | "Stopped" => Self::Status(false),
            _ => Self::Changed,
        }
    }
}

#[derive(Default)]
struct PlayerRequest {
    seq: u64,
    playing: Option<bool>,
    started: u64,
}

impl PlayerRequest {
    fn begin(&mut self, seq: u64, cause: Refresh) {
        // Players already running at startup must not outrank a later Play
        // event just because ListNames or GetNameOwner completed slowly.
        if self.seq == 0 && !matches!(cause, Refresh::Startup) {
            self.started = seq;
        }
        self.seq = seq;
        if let Refresh::Status(playing) = cause {
            if playing && self.playing != Some(true) {
                self.started = seq;
            }
            self.playing = Some(playing);
        }
    }

    fn received(&mut self, playing: bool) -> u64 {
        // An invalidated property may only become known from GetAll.
        if playing && self.playing == Some(false) {
            self.started = self.seq;
        }
        self.playing = Some(playing);
        self.started
    }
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
                                    owner_changed(a, name, owner.child(0).str(), Refresh::Startup);
                                }
                            });
                        }
                    },
                );
            }
        },
    );
}

fn owner_changed(a: &mut App, name: String, owner: String, cause: Refresh) {
    if let Some(old) = a.media.detach(&name) {
        a.ui.players.remove(&old);
    }
    if !owner.is_empty() {
        a.media.peers.insert(name, owner.clone());
        refresh(a, owner, cause);
    }
    a.refresh_sources();
    a.wake();
}

fn refresh(a: &mut App, owner: String, cause: Refresh) {
    a.media.generation += 1;
    let seq = a.media.generation;
    a.media
        .requests
        .entry(owner.clone())
        .or_default()
        .begin(seq, cause);
    let args = unsafe { g_variant_new(c"(s)".as_ptr(), PLAYER.as_ptr()) };
    call(
        a.conn,
        &string(&owner),
        PATH,
        PROPS,
        c"GetAll",
        args,
        move |reply| {
            app::with(|a| {
                let Some(request) = a.media.requests.get_mut(&owner).filter(|r| r.seq == seq)
                else {
                    return;
                };
                // A completed Set remains the basis for subsequent wheel steps
                // until this owner's authoritative GetAll response arrives.
                a.media
                    .pending
                    .retain(|(id, _), p| id != &owner || !p.confirmed);
                let Some(reply) = reply.filter(|r| r.kind() == "(a{sv})") else {
                    return;
                };
                let at = now();
                let old = a.ui.players.get(&owner);
                let t = decode(&reply.child(0), owner.clone(), old, at);
                let order = request.received(t.playing);
                a.ui.players.update_ordered(t, at, order);
                a.refresh_sources();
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
                owner_changed(a, name, v.child(2).str(), Refresh::Changed);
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
                if member == "Seeked" {
                    let at = now();
                    let position = unsafe { g_variant_get_int64(v.child(0).0) };
                    if let Some(track) =
                        a.ui.players
                            .get(&owner)
                            .and_then(|t| seeked(t, position, at))
                    {
                        a.ui.players.update(track, at);
                        a.refresh_sources();
                        a.wake();
                    }
                }
                let cause = if member == "PropertiesChanged" {
                    Refresh::properties(&v.child(1))
                } else {
                    Refresh::Changed
                };
                refresh(a, owner, cause);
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
fn current_player<'a>(a: &'a App, owner: Option<&str>) -> Option<&'a Track> {
    if !a.ui.allowed || a.ui.demo.is_some() {
        return None;
    }
    let track = a.ui.track(now())?;
    a.media
        .active(track, owner.unwrap_or(&track.owner))
        .then_some(track)
}

fn can_raise(reply: &Value) -> bool {
    if reply.kind() != "(v)" {
        return false;
    }
    let value = Value(unsafe { g_variant_get_variant(reply.child(0).0) });
    value.kind() == "b" && unsafe { g_variant_get_boolean(value.0) != 0 }
}

pub fn raise_player(conn: Ptr, owner: &str) {
    let owner = owner.to_owned();
    let args = unsafe {
        g_variant_new(
            c"(ss)".as_ptr(),
            MEDIA_PLAYER.as_ptr(),
            c"CanRaise".as_ptr(),
        )
    };
    call(
        conn,
        &string(&owner),
        PATH,
        PROPS,
        c"Get",
        args,
        move |reply| {
            if reply.as_ref().is_some_and(can_raise) {
                app::with(|a| {
                    if a.conn == conn && current_player(a, Some(&owner)).is_some() {
                        call(
                            conn,
                            &string(&owner),
                            PATH,
                            MEDIA_PLAYER,
                            c"Raise",
                            NIL,
                            |_| {},
                        );
                    }
                });
            }
        },
    );
}

fn seeked(track: &Track, position: i64, at: f64) -> Option<Track> {
    if position < 0 || !(track.playing || track.paused) {
        return None;
    }
    let mut track = track.clone();
    track.position = position as f64 / 1e6;
    track.sampled = at;
    Some(track)
}

fn transport(
    t: &Track,
    id: &str,
    length: f64,
    command: Hit,
) -> Option<(&'static CStr, Option<i64>)> {
    if t.id != id || !(t.playing || t.paused) {
        return None;
    }
    Some(match command {
        Hit::Previous if t.can_prev => (c"Previous", None),
        Hit::Next if t.can_next => (c"Next", None),
        Hit::Toggle if t.can_pause => (if t.playing { c"Pause" } else { c"Play" }, None),
        Hit::Seek(f)
            if t.seekable() && f.is_finite() && length.is_finite() && length == t.length =>
        {
            let micros = (f.clamp(0., 1.) * length * 1e6).round() as i64;
            (c"SetPosition", Some(micros))
        }
        _ => return None,
    })
}

pub fn control(a: &mut App, owner: String, id: &str, length: f64, command: Hit) {
    let Some(track) = current_player(a, Some(&owner)) else {
        return;
    };
    let Some((method, position)) = transport(track, id, length, command) else {
        return;
    };
    let args = position.map_or(NIL, |micros| unsafe {
        // Only a typed object path from this track's metadata reaches SetPosition.
        g_variant_new(c"(ox)".as_ptr(), string(id).as_ptr(), micros)
    });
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
                    refresh(a, owner, Refresh::Changed);
                }
            })
        },
    );
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Setting {
    Shuffle(bool),
    Repeat(&'static CStr),
    Volume(f64),
}

impl Setting {
    fn name(self) -> &'static CStr {
        match self {
            Self::Shuffle(_) => c"Shuffle",
            Self::Repeat(_) => c"LoopStatus",
            Self::Volume(_) => c"Volume",
        }
    }
    fn supported(self, track: &Track) -> bool {
        match self {
            Self::Shuffle(_) => track.shuffle.is_some(),
            Self::Repeat(_) => !track.repeat.is_empty(),
            Self::Volume(_) => track.volume.is_some(),
        }
    }
    fn args(self) -> Ptr {
        unsafe {
            let value = match self {
                Self::Shuffle(on) => g_variant_new(c"b".as_ptr(), i32::from(on)),
                Self::Repeat(mode) => g_variant_new(c"s".as_ptr(), mode.as_ptr()),
                Self::Volume(level) => g_variant_new(c"d".as_ptr(), level),
            };
            g_variant_new(
                c"(ssv)".as_ptr(),
                PLAYER.as_ptr(),
                self.name().as_ptr(),
                value,
            )
        }
    }
}

struct Pending {
    seq: u64,
    target: Setting,
    confirmed: bool,
}

impl Media {
    fn detach(&mut self, name: &str) -> Option<String> {
        let old = self.peers.remove(name)?;
        if self.peers.values().any(|o| *o == old) {
            return None;
        }
        self.requests.remove(&old);
        self.pending.retain(|(owner, _), _| *owner != old);
        Some(old)
    }

    fn active(&self, track: &Track, owner: &str) -> bool {
        track.owner == owner
            && (track.playing || track.paused)
            && self.peers.values().any(|id| id == owner)
    }

    fn current(&self, track: &Track, button: usize) -> Option<Setting> {
        let reported = match button {
            0 => Setting::Shuffle(track.shuffle?),
            1 => Setting::Repeat(match track.repeat.as_str() {
                "None" => c"None",
                "Track" => c"Track",
                "Playlist" => c"Playlist",
                _ => return None,
            }),
            2 | 3 => Setting::Volume(track.volume?),
            _ => return None,
        };
        let pending = self.pending.get(&(track.owner.clone(), reported.name()));
        Some(pending.map_or(reported, |p| p.target))
    }

    fn adjust(&self, track: &Track, button: usize) -> Option<Setting> {
        let current = self.current(track, button)?;
        Some(match current {
            Setting::Shuffle(on) => Setting::Shuffle(!on),
            Setting::Repeat(mode) => Setting::Repeat(if mode == c"None" {
                c"Track"
            } else if mode == c"Track" {
                c"Playlist"
            } else {
                c"None"
            }),
            Setting::Volume(level) => {
                if (button == 3 && level >= 1.) || (button == 2 && level <= 0.) {
                    return None;
                }
                let next = level + if button == 2 { -0.05 } else { 0.05 };
                Setting::Volume((next.clamp(0., 1.) * 1e6).round() / 1e6)
            }
        })
    }

    fn volume(&self, track: &Track, fraction: f64) -> Option<Setting> {
        let Setting::Volume(current) = self.current(track, 2)? else {
            return None;
        };
        let level = fraction.clamp(0., 1.);
        (fraction.is_finite() && (level - current).abs() > f64::EPSILON)
            .then_some(Setting::Volume(level))
    }

    // One in-flight Set per owner and property. Coalesce wheel events into a
    // final target instead of replaying a backlog after switching players.
    fn queue(&mut self, owner: &str, target: Setting) -> Option<u64> {
        let key = (owner.to_owned(), target.name());
        if let Some(p) = self.pending.get_mut(&key) {
            if !p.confirmed {
                p.target = target;
                return None;
            }
        }
        self.generation += 1;
        let seq = self.generation;
        self.pending.insert(
            key,
            Pending {
                seq,
                target,
                confirmed: false,
            },
        );
        Some(seq)
    }

    // Ignore replies after owner loss, including a service registering again
    // on the same connection. Failed or superseded controls must not retry.
    fn complete(
        &mut self,
        owner: &str,
        sent: Setting,
        seq: u64,
        accepted: bool,
    ) -> Option<Setting> {
        let key = (owner.to_owned(), sent.name());
        let p = self.pending.get_mut(&key).filter(|p| p.seq == seq)?;
        if !accepted {
            self.pending.remove(&key);
            return Some(sent);
        }
        p.confirmed = true;
        Some(p.target)
    }
}

pub fn media_option(a: &mut App, button: usize) {
    let Some(t) = current_player(a, None) else {
        return;
    };
    if let Some(setting) = a.media.adjust(t, button) {
        write_setting(a, t.owner.clone(), setting);
    }
}

pub fn set_volume(a: &mut App, owner: &str, fraction: f64) {
    let Some(t) = current_player(a, Some(owner)) else {
        return;
    };
    if let Some(setting) = a.media.volume(t, fraction) {
        write_setting(a, owner.to_owned(), setting);
    }
}

fn write_setting(a: &mut App, owner: String, setting: Setting) {
    let Some(seq) = a.media.queue(&owner, setting) else {
        return;
    };
    call(
        a.conn,
        &string(&owner),
        PATH,
        PROPS,
        c"Set",
        setting.args(),
        move |res| {
            app::with(|a| {
                let active = current_player(a, Some(&owner)).is_some_and(|t| setting.supported(t));
                let accepted = active && res.is_some_and(|v| v.kind() == "()");
                let Some(next) = a.media.complete(&owner, setting, seq, accepted) else {
                    return;
                };
                if next != setting {
                    write_setting(a, owner, next);
                    return;
                }
                if active && !accepted {
                    a.tools.hub.flash = crate::i18n::tr("不可用").into();
                    a.wake();
                }
                refresh(a, owner, Refresh::Changed);
            })
        },
    );
}
