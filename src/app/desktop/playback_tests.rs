use super::*;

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
