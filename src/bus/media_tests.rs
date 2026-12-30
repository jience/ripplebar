//! Offline MPRIS fixtures. No session bus or media files are needed.
use super::*;
use Setting::{Repeat, Shuffle, Volume};

fn variant(fields: &str) -> Value {
    let text = string(fields);
    let raw = unsafe { tests::g_variant_parse(NIL, text.as_ptr(), NIL, NIL, NIL) };
    assert!(!raw.is_null(), "{fields}");
    Value(raw)
}

fn props(fields: &str) -> Value {
    variant(&format!("{{{fields}}}"))
}

fn player(fields: &str) -> Track {
    decode(&props(fields), ":1.4".into(), None, 0.)
}

fn report(players: &mut Players, request: &mut PlayerRequest, owner: &str, playing: bool, at: f64) {
    let track = Track {
        owner: owner.into(),
        playing,
        paused: !playing,
        ..Track::default()
    };
    players.update_ordered(track, at, request.received(playing));
}

#[test]
fn playback_start_order_survives_reversed_replies_and_metadata_refreshes() {
    let mut players = Players::default();
    let mut a = PlayerRequest::default();
    let mut b = PlayerRequest::default();
    let play = Refresh::properties(&props("'PlaybackStatus': <'Playing'>"));
    let pause = Refresh::properties(&props("'PlaybackStatus': <'Paused'>"));
    let volume = Refresh::properties(&props("'Volume': <0.72>"));
    a.begin(1, Refresh::Startup);
    b.begin(2, Refresh::Startup);
    report(&mut players, &mut a, ":1.1", false, 1.);
    report(&mut players, &mut b, ":1.2", false, 1.);
    assert!(players.current(1.).is_none());

    // A starts first. A later volume notification supersedes A's first GetAll
    // without changing its start order, and B's GetAll completes first.
    a.begin(3, play);
    b.begin(4, play);
    a.begin(5, volume);
    report(&mut players, &mut b, ":1.2", true, 2.);
    report(&mut players, &mut a, ":1.1", true, 2.3);
    assert_eq!(players.current(2.3).unwrap().owner, ":1.2");
    a.begin(6, play);
    report(&mut players, &mut a, ":1.1", true, 2.4);
    assert_eq!(players.current(2.4).unwrap().owner, ":1.2");

    // A's pause and resume occur before either reply. The observed transition
    // still counts even though both accepted snapshots say Playing.
    players.chosen = Some(":1.2".into());
    a.begin(7, pause);
    a.begin(8, play);
    report(&mut players, &mut a, ":1.1", true, 3.);
    assert_eq!(players.current(3.).unwrap().owner, ":1.2");
    players.chosen = None;
    assert_eq!(players.current(3.).unwrap().owner, ":1.1");
}

#[test]
fn late_startup_discovery_does_not_displace_a_new_playback_event() {
    let mut players = Players::default();
    let mut current = PlayerRequest::default();
    let mut existing = PlayerRequest::default();
    current.begin(1, Refresh::Status(true));
    report(&mut players, &mut current, ":1.1", true, 1.);
    existing.begin(2, Refresh::Startup);
    existing.begin(3, Refresh::Changed);
    report(&mut players, &mut existing, ":1.2", true, 2.);
    assert_eq!(players.current(2.).unwrap().owner, ":1.1");
    current.begin(4, Refresh::Status(false));
    report(&mut players, &mut current, ":1.1", false, 3.);
    assert_eq!(players.current(3.).unwrap().owner, ":1.2");
    // The player invalidates PlaybackStatus without sending its replacement.
    current.begin(5, Refresh::Changed);
    report(&mut players, &mut current, ":1.1", true, 4.);
    assert_eq!(players.current(4.).unwrap().owner, ":1.1");
}

#[test]
fn raise_requires_a_positive_root_interface_capability() {
    assert!(can_raise(&variant("(<true>,)")));
    for reply in ["(<false>,)", "(<'true'>,)", "(true,)", "()"] {
        assert!(!can_raise(&variant(reply)));
    }
}

#[test]
fn invalid_properties_and_read_only_players_do_not_enable_writes() {
    let media = Media::default();
    for fields in [
        "'PlaybackStatus': <'Playing'>, 'CanControl': <false>, 'Volume': <0.5>, 'Shuffle': <true>, 'LoopStatus': <'Track'>, 'CanGoNext': <true>, 'CanPause': <true>",
        "'PlaybackStatus': <'Stopped'>, 'CanControl': <true>, 'Volume': <1.0>, 'Shuffle': <true>, 'CanPlay': <true>",
        "'PlaybackStatus': <'Playing'>, 'CanControl': <true>, 'Volume': <'0.5'>, 'Shuffle': <int32 1>, 'LoopStatus': <'Unknown'>, 'CanGoNext': <'yes'>",
        "'PlaybackStatus': <'Paused'>, 'CanControl': <true>, 'Volume': <-0.1>, 'LoopStatus': <''>, 'CanPause': <true>",
        "'PlaybackStatus': <'Playing'>, 'CanControl': <true>, 'Volume': <nan>, 'Rate': <0.0>",
    ] {
        let track = player(fields);
        assert_eq!(track.rate, 1.);
        for index in 0..4 {
            assert_eq!(media.adjust(&track, index), None);
        }
        assert_eq!(media.volume(&track, 0.5), None);
        for command in [Hit::Toggle, Hit::Previous, Hit::Next, Hit::Seek(0.5)] {
            assert!(transport(&track, "", 0., command).is_none());
        }
    }
}

#[test]
fn play_and_pause_respect_the_current_status_and_directional_capabilities() {
    let paused = player(
        "'PlaybackStatus': <'Paused'>, 'CanControl': <true>, 'CanPlay': <true>, 'CanPause': <false>, 'CanGoPrevious': <true>",
    );
    let playing = player(
        "'PlaybackStatus': <'Playing'>, 'CanControl': <true>, 'CanPause': <true>, 'CanGoNext': <true>",
    );
    assert_eq!(
        transport(&paused, "", 0., Hit::Toggle),
        Some((c"Play", None))
    );
    assert_eq!(
        transport(&playing, "", 0., Hit::Toggle),
        Some((c"Pause", None))
    );
    assert_eq!(
        transport(&paused, "", 0., Hit::Previous),
        Some((c"Previous", None))
    );
    assert_eq!(
        transport(&playing, "", 0., Hit::Next),
        Some((c"Next", None))
    );
    assert_eq!(transport(&paused, "", 0., Hit::Next), None);
    assert_eq!(transport(&playing, "", 0., Hit::Previous), None);
    assert_eq!(transport(&playing, "/stale", 0., Hit::Next), None);
}

#[test]
fn seek_commits_only_to_the_original_track_in_microseconds() {
    let untyped = player(
        "'PlaybackStatus': <'Playing'>, 'CanControl': <true>, 'CanSeek': <true>,
        'Metadata': <{'mpris:length': <int64 5000000>, 'mpris:trackid': <'/track/7'>}>",
    );
    assert!(!untyped.seekable());
    assert_eq!(transport(&untyped, "", 5., Hit::Seek(0.3)), None);
    let mut track = player(
        "'PlaybackStatus': <'Playing'>, 'CanControl': <true>, 'CanSeek': <true>,
        'Metadata': <{'mpris:length': <int64 10000001>, 'mpris:trackid': <objectpath '/track/7'>}>",
    );
    assert!(transport(&track, &track.id, track.length, Hit::Volume(0.5)).is_none());
    for (fraction, expected) in [(-0.3, 0), (0.6, 6_000_001), (1.2, 10_000_001)] {
        assert_eq!(
            transport(&track, &track.id, track.length, Hit::Seek(fraction)),
            Some((c"SetPosition", Some(expected)))
        );
    }
    for (id, length, fraction) in [
        ("", track.length, 0.5),
        ("/track/8", track.length, 0.5),
        ("/track/7", 34., 0.5),
        ("/track/7", track.length, f64::NAN),
    ] {
        assert_eq!(transport(&track, id, length, Hit::Seek(fraction)), None);
    }
    track.id = "/org/mpris/MediaPlayer2/TrackList/NoTrack".into();
    assert_eq!(
        transport(&track, &track.id, track.length, Hit::Seek(0.2)),
        None
    );
}

#[test]
fn missing_position_uses_only_the_matching_owners_seek_or_pause() {
    let initial = player("'PlaybackStatus': <'Playing'>, 'Position': <int64 1000000>");
    assert!(seeked(&initial, -1, 3.).is_none());
    let new = seeked(&initial, 7_000_000, 3.).unwrap();
    let paused = props("'PlaybackStatus': <'Paused'>");
    let same = decode(&paused, initial.owner.clone(), Some(&new), 4.);
    assert_eq!(same.elapsed(20.), 8.);
    assert_eq!(decode(&paused, ":1.9".into(), Some(&new), 4.).position, 0.);
    let stopped = player("'PlaybackStatus': <'Stopped'>, 'Position': <int64 8000000>");
    let resumed = decode(
        &props("'PlaybackStatus': <'Playing'>"),
        stopped.owner.clone(),
        Some(&stopped),
        5.,
    );
    assert_eq!(resumed.elapsed(6.), 1.);
}

#[test]
fn rapid_volume_changes_coalesce_per_owner_and_never_exceed_unity() {
    let mut media = Media::default();
    let mut track = player(
        "'PlaybackStatus': <'Playing'>, 'CanControl': <true>, 'Volume': <0.8>, 'Shuffle': <false>",
    );
    let owner = track.owner.clone();
    media.peers.insert("first".into(), owner.clone());
    media.peers.insert("second".into(), ":1.9".into());
    assert!(media.active(&track, &owner));
    assert!(!media.active(&track, ":1.9"));
    let first = media.adjust(&track, 3).unwrap();
    assert_eq!(first, Volume(0.85));
    let seq = media.queue(&owner, first).unwrap();
    for expected in [0.9, 0.95, 1.] {
        let next = media.adjust(&track, 3).unwrap();
        assert_eq!(next, Volume(expected));
        assert!(media.queue(&owner, next).is_none());
    }
    assert!(media.adjust(&track, 3).is_none());
    assert_eq!(media.adjust(&track, 0), Some(Shuffle(true)));
    assert!(media.volume(&track, f64::INFINITY).is_none());
    assert_eq!(media.volume(&track, -1.), Some(Volume(0.)));
    let other = Track {
        owner: ":1.9".into(),
        ..track.clone()
    };
    assert_eq!(media.adjust(&other, 2), Some(Volume(0.75)));
    assert_eq!(media.complete(&owner, first, seq, true), Some(Volume(1.)));
    let last = media.queue(&owner, Volume(1.)).unwrap();
    assert_eq!(media.complete(&owner, first, seq, true), None);
    assert_eq!(
        media.complete(&owner, Volume(1.), last, true),
        Some(Volume(1.))
    );
    assert_eq!(media.adjust(&track, 2), Some(Volume(0.95)));
    media.detach("first");
    assert!(!media.active(&track, &owner));
    assert!(media.pending.is_empty());
    track.volume = Some(0.02);
    assert_eq!(media.adjust(&track, 2), Some(Volume(0.)));
    track.volume = Some(1.25);
    assert_eq!(media.adjust(&track, 3), None);
    assert_eq!(media.adjust(&track, 2), Some(Volume(1.)));
}

#[test]
fn pending_repeat_and_shuffle_are_independent_and_cancel_on_source_loss() {
    let mut media = Media::default();
    let track = player(
        "'PlaybackStatus': <'Paused'>, 'CanControl': <true>, 'LoopStatus': <'None'>, 'Shuffle': <false>",
    );
    let owner = &track.owner;
    media.peers.insert("first".into(), owner.clone());
    media.peers.insert("alias".into(), owner.clone());
    let shuffle = media.adjust(&track, 0).unwrap();
    let seq = media.queue(owner, shuffle).unwrap();
    assert_eq!(media.adjust(&track, 0), Some(Shuffle(false)));
    for mode in [c"Track", c"Playlist", c"None"] {
        let next = media.adjust(&track, 1).unwrap();
        assert_eq!(next, Repeat(mode));
        media.queue(owner, next);
    }
    assert_eq!(media.detach("first"), None);
    assert_eq!(media.complete(owner, shuffle, seq, false), Some(shuffle));
    assert_eq!(media.adjust(&track, 0), Some(Shuffle(true)));
    let old = media.queue(owner, shuffle).unwrap();
    assert_eq!(media.detach("alias"), Some(owner.clone()));
    media.peers.insert("first".into(), owner.clone());
    let new = media.queue(owner, shuffle).unwrap();
    assert_eq!(media.complete(owner, shuffle, old, true), None);
    assert_eq!(media.complete(owner, shuffle, new, true), Some(shuffle));
}

#[test]
fn property_writes_encode_mpris_types() {
    for (setting, key, kind) in [
        (Shuffle(true), "Shuffle", "b"),
        (Repeat(c"Playlist"), "LoopStatus", "s"),
        (Volume(0.4), "Volume", "d"),
    ] {
        let args = Value(setting.args());
        assert_eq!(args.kind(), "(ssv)");
        assert_eq!(args.child(0).str(), "org.mpris.MediaPlayer2.Player");
        assert_eq!(args.child(1).str(), key);
        let v = Value(unsafe { g_variant_get_variant(args.child(2).0) });
        assert_eq!(v.kind(), kind);
    }
}
