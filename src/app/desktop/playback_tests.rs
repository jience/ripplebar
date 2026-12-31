use super::*;

#[test]
fn obsolete_cover_replies_cannot_replace_a_new_request_for_the_same_uri() {
    let (tasks, jobs) = mpsc::channel();
    let mut covers = Covers {
        tasks,
        pending: None,
        image: None,
        url: String::new(),
    };
    let mut previous = None;
    covers.request("file:///one.jpg");
    let first = jobs.try_recv().unwrap();
    covers.request("file:///two.jpg");
    let second = jobs.try_recv().unwrap();
    covers.request("file:///one.jpg");
    let latest = jobs.try_recv().unwrap();
    assert_eq!(first.uri, latest.uri);
    covers.request(&latest.uri);
    assert!(jobs.try_recv().is_err());
    assert!(first.reply.send(None).is_err());
    assert!(second.reply.send(Some(vec![1, 2, 3])).is_err());
    // A queued wake from an obsolete download may still reach the main loop.
    assert!(!covers.apply(&mut previous));
    assert!(covers.pending.is_some());
    latest
        .reply
        .send(Some(include_bytes!("../../sunset.jpg").to_vec()))
        .unwrap();
    assert!(covers.apply(&mut previous));
    assert!(covers.image.is_some() && covers.pending.is_none());
    assert!(!covers.apply(&mut previous));
    covers.request("file:///missing");
    jobs.try_recv().unwrap().reply.send(None).unwrap();
    assert!(covers.apply(&mut previous));
    assert!(covers.image.is_none() && previous.is_some());
    for replacement in ["demo", ""] {
        covers.request("file:///one.jpg");
        let cancelled = jobs.try_recv().unwrap();
        covers.request(replacement);
        assert!(cancelled.reply.send(None).is_err());
        assert!(covers.pending.is_none());
    }
    assert!(covers.image.is_none());
}

#[test]
fn local_lyrics_prefer_qualified_regular_files_and_reject_unsafe_paths() {
    let tmp =
        std::env::temp_dir().join(format!("ripplebar-lyrics-{}-{}", std::process::id(), now()));
    let dir = tmp.join("lyrics");
    fs::create_dir(&tmp).unwrap();
    fs::create_dir(&dir).unwrap();
    let mut track = Track {
        artist: "Artist".into(),
        title: "Morning".into(),
        ..Default::default()
    };
    fs::write(dir.join("Morning.lrc"), "[00:00]Shared").unwrap();
    let special = dir.join("Artist - Morning.lrc");
    fs::write(&special, "[00:00]Specific").unwrap();
    assert_eq!(read_lrc(&dir, &track).as_deref(), Some("[00:00]Specific"));
    track.artist = "New".into();
    assert_eq!(read_lrc(&dir, &track).as_deref(), Some("[00:00]Shared"));
    fs::write(tmp.join("outside.lrc"), "private").unwrap();
    track.title = "../outside".into();
    assert!(read_lrc(&dir, &track).is_none());
    std::os::unix::fs::symlink(tmp.join("outside.lrc"), dir.join("outside.lrc")).unwrap();
    track.title = "outside".into();
    assert!(read_lrc(&dir, &track).is_none());
    track.title = "large".into();
    fs::write(dir.join("large.lrc"), vec![b'a'; 256 * 1024 + 1]).unwrap();
    assert!(read_lrc(&dir, &track).is_none());
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn presses_are_scoped_to_the_captured_player_song_and_timeline() {
    let track = Track::demo();
    let mut press = Press {
        hit: Hit::Seek(0.8),
        track: Some(track.clone()),
        start: 1.,
        start_y: 1.,
    };
    let mut changed = track.clone();
    changed.position = 12.;
    changed.sampled = 4.;
    assert!(press.matches(&changed));
    changed.length = 120.;
    assert!(!press.matches(&changed));
    changed.length = track.length;
    changed.title = "New".into();
    assert!(!press.matches(&changed));
    for hit in [
        Hit::Volume(0.5),
        Hit::Tool(Action::Shuffle),
        Hit::Tool(Action::Row(0)),
        Hit::Next,
    ] {
        press.hit = hit;
        assert!(!press.matches(&changed));
        assert!(!press.matches(&Track {
            owner: "new".into(),
            ..track.clone()
        }));
        assert!(press.matches(&track));
    }
    press.hit = Hit::Toggle;
    assert!(!press.matches(&Track {
        playing: false,
        paused: true,
        ..track
    }));
}

#[test]
fn source_cycle_skips_stopped_players_and_aliases_without_starting_playback() {
    let mut players = Players::default();
    let mut peers = std::collections::BTreeMap::new();
    for (owner, name, playing, paused) in [
        (":1", "org.mpris.MediaPlayer2.Alpha", true, false),
        (":2", "org.mpris.MediaPlayer2.Beta.instance123", false, true),
        (":3", "org.mpris.MediaPlayer2.Charlie", false, false),
    ] {
        peers.insert(name.to_owned(), owner.to_owned());
        players.update(
            Track {
                owner: owner.into(),
                playing,
                paused,
                ..Track::demo()
            },
            1.,
        );
    }
    peers.insert(
        "org.mpris.MediaPlayer2.Beta.instance456".into(),
        ":2".into(),
    );
    assert_eq!(
        players
            .sources(&peers)
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>(),
        ["Alpha", "Beta"]
    );
    assert!(players.switch(&peers, Some(":1"), 1));
    let selected = players.current(2.).unwrap();
    assert_eq!(selected.owner, ":2");
    assert!(selected.paused && !selected.playing);
    assert!(players.get(":1").unwrap().playing);
    assert!(players.switch(&peers, Some(":2"), 1));
    assert_eq!(players.current(3.).unwrap().owner, ":1");
    assert!(players.switch(&peers, Some(":1"), -1));
    assert_eq!(players.current(3.).unwrap().owner, ":2");
    assert!(players.switch(&peers, Some(":2"), 0));
    assert_eq!(players.current(4.).unwrap().owner, ":1");
    players.remove(":2");
    assert!(!players.switch(&peers, Some(":1"), 1));
}
