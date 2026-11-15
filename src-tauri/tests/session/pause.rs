use super::*;

fn minutes(value: u32) -> Option<SessionLimit> {
    Some(SessionLimit {
        kind: LimitKind::PlayTime,
        value,
    })
}

/// Session started at 0 on "ds3" with a limit of 10 minutes of play.
fn started() -> (Config, Session) {
    let cfg = catalog_config(Language::Fr);
    let mut s = Session::default();
    s.set_limit(minutes(10), 0).unwrap();
    s.start(&cfg, &game_id("ds3"), 0).unwrap();
    (cfg, s)
}

#[test]
fn a_pause_stops_the_play_time_counted_against_the_limit_until_resumed() {
    let (_, mut s) = started();
    s.set_limit_paused(true, 120).unwrap();
    assert_eq!(s.limit_played(500), 120, "stopped while paused");
    assert_eq!(s.played(500), 500, "the session lasts its whole time");
    let view = s.view();
    assert!(view.limit_paused);
    assert_eq!(view.limit_counted_max, Some(120));

    s.set_limit_paused(false, 500).unwrap();
    assert_eq!(s.limit_played(560), 180, "resumed from where it stopped");
    assert!(!s.view().limit_paused);
    assert_eq!(s.view().limit_counted_max, Some(10 * 60));
}

#[test]
fn an_event_selected_during_the_pause_resumes_it_and_gives_its_set() {
    let (cfg, mut s) = started();
    s.set_limit_paused(true, 60).unwrap();
    let draw = s
        .draw(
            &cfg,
            &game_id("ds3"),
            &event_id("ds3", "Death"),
            300,
            &mut rng(),
        )
        .unwrap();
    assert!(!draw.items.is_empty());
    assert!(!s.view().limit_paused);
    assert_eq!(s.limit_played(360), 120);
}

#[test]
fn only_a_started_session_with_a_limit_in_play_time_can_be_paused() {
    let refused = AppError::new("pause_without_play_time_limit");
    let mut s = Session::default();
    s.set_limit(minutes(10), 0).unwrap();
    assert_eq!(s.set_limit_paused(true, 0).unwrap_err(), refused, "not started");

    let (_, mut s) = started();
    for limit in [
        None,
        Some(SessionLimit {
            kind: LimitKind::Exercises,
            value: 10,
        }),
    ] {
        s.set_limit(limit, 0).unwrap();
        assert_eq!(s.set_limit_paused(true, 0).unwrap_err(), refused);
        assert!(!s.view().limit_paused);
    }
}

#[test]
fn a_new_value_keeps_the_pause_and_another_kind_ends_it() {
    let (_, mut s) = started();
    s.set_limit_paused(true, 120).unwrap();
    s.set_limit(minutes(20), 200).unwrap();
    assert!(s.view().limit_paused, "kept by a higher value");
    s.set_limit(minutes(5), 250).unwrap();
    assert!(s.view().limit_paused, "kept by a lower value not reached");
    assert_eq!(s.limit_played(400), 120);

    s.set_limit(None, 400).unwrap();
    assert!(!s.view().limit_paused, "ended without a limit");
    assert_eq!(s.limit_played(460), 180, "counted from where it stopped");

    s.set_limit(minutes(10), 460).unwrap();
    s.set_limit_paused(true, 460).unwrap();
    s.set_limit(
        Some(SessionLimit {
            kind: LimitKind::TrainingTime,
            value: 10,
        }),
        500,
    )
    .unwrap();
    assert!(!s.view().limit_paused, "ended by another kind");
}

#[test]
fn a_pause_lasts_while_the_app_is_closed_and_reopened() {
    let (_, mut s) = started();
    s.set_limit_paused(true, 120).unwrap();
    s.resume(300, 5000);
    assert!(s.view().limit_paused);
    assert_eq!(s.limit_played(6000), 120);
}

#[test]
fn a_reached_limit_cannot_be_paused() {
    let (_, mut s) = started();
    assert_eq!(
        s.set_limit_paused(true, 10 * 60).unwrap_err(),
        AppError::new("pause_limit_reached")
    );
    assert!(!s.view().limit_paused);
    s.set_limit_paused(false, 10 * 60).unwrap();
}

#[test]
fn a_paused_limit_lowered_below_what_is_counted_ends_the_pause() {
    let (_, mut s) = started();
    s.set_limit_paused(true, 120).unwrap();
    s.set_limit(minutes(1), 200).unwrap();
    assert!(s.limit_reached(300));
    assert!(!s.view().limit_paused);
    assert_eq!(s.limit_played(600), 120, "stopped at what was counted");
}
