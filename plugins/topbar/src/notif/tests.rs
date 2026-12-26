#[test]
fn only_an_exact_nonempty_app_id_can_route_a_toast() {
    assert!(super::same_app("Mail!App", "mail!app"));
    assert!(!super::same_app("", ""));
    assert!(!super::same_app("Mail", "Mail!App"));
}

#[test]
fn only_what_came_since_the_last_look_is_fresh() {
    let n = |id| super::Note { id, ..Default::default() };
    let ids = |v: Vec<super::Note>| v.iter().map(|n| n.id).collect::<Vec<_>>();
    let mut seen = None;
    assert!(super::fresh(&mut seen, &[n(1), n(2)]).is_empty()); // the bar just started
    assert_eq!(ids(super::fresh(&mut seen, &[n(3), n(2)])), [3]);
    assert!(super::fresh(&mut seen, &[n(2)]).is_empty());
}

#[test]
fn transient_empty_poll_and_reappearance_do_not_retoast() {
    let n = |id| super::Note { id, ..Default::default() };
    let ids = |v: Vec<super::Note>| v.iter().map(|n| n.id).collect::<Vec<_>>();
    let mut seen = None;
    assert!(super::fresh(&mut seen, &[n(1), n(2)]).is_empty());
    assert!(super::fresh(&mut seen, &[]).is_empty());
    assert!(super::fresh(&mut seen, &[n(1), n(2)]).is_empty());
    assert!(super::fresh(&mut seen, &[n(2)]).is_empty());
    assert_eq!(ids(super::fresh(&mut seen, &[n(1), n(3)])), [3]);
}

#[test]
fn dismiss_and_clear_record_ids_only_after_initial_poll() {
    let n = |id| super::Note { id, ..Default::default() };
    let mut seen = None;
    super::record_seen(&mut seen, &[10]);
    assert!(seen.is_none());
    assert!(super::fresh(&mut seen, &[n(1)]).is_empty());
    super::record_seen(&mut seen, &[10, 11]);
    assert!(super::fresh(&mut seen, &[n(1), n(10), n(11)]).is_empty());
}

#[test]
fn seen_history_is_bounded_and_preserves_live_ids() {
    let n = |id| super::Note { id, ..Default::default() };
    let mut seen = None;
    assert!(super::fresh(&mut seen, &[n(1)]).is_empty());
    // Long-lived id 1 stays live across > MAX_SEEN vanished notifications and a 1-poll gap.
    for id in 2..=super::MAX_SEEN as u32 + 50 {
        let _ = super::fresh(&mut seen, &[n(1), n(id)]);
    }
    let _ = super::fresh(&mut seen, &[n(9999)]);
    assert!(super::fresh(&mut seen, &[n(1)]).is_empty());
    // Dismissing at capacity never evicts a live id.
    super::record_seen(&mut seen, &[5000]);
    assert!(super::fresh(&mut seen, &[n(1), n(5000)]).is_empty());
    // Vanished history stays strictly bounded and coherent.
    let state = seen.as_ref().unwrap();
    assert!(state.recent.len() <= super::MAX_SEEN);
    assert_eq!(state.recent.len(), state.recent_set.len());
    assert!(state.recent.iter().all(|id| state.recent_set.contains(id) && !state.live.contains(id)));
    // More than MAX_SEEN simultaneous live IDs never evict each other or re-toast.
    let big: Vec<_> = (20_000..20_000 + super::MAX_SEEN as u32 + 20).map(n).collect();
    let _ = super::fresh(&mut seen, &big);
    assert!(super::fresh(&mut seen, &big).is_empty());
}

#[test]
fn idle_ticks_skip_enumeration_but_changes_and_reconciliation_refresh() {
    use super::*;
    let files = [Some((SystemTime::UNIX_EPOCH, 1)), None];
    let s = Snapshot { files, at: Instant::now(), delay: Duration::from_secs(4) };
    assert!(!s.due(files, Duration::from_secs(300)));
    assert!(!s.due([None; 2], Duration::from_secs(1)));
    assert!(s.due([None; 2], Duration::from_secs(4)));
    assert!(s.due(files, Duration::from_secs(600)));
}

#[test]
fn toast_lines_become_one() {
    assert_eq!(super::one_line(&["Title".into(), "two\r\n lines".into(), String::new()]), "Title two lines");
}

#[test]
fn timer_ticks_skip_while_any_job_is_in_flight() {
    static BUSY: super::Busy = super::Busy::new();
    let tick = BUSY.try_enter().unwrap();
    assert!(BUSY.try_enter().is_none()); // a second tick does not start another read
    let forced = BUSY.enter(); // opening or dismissing runs anyway
    assert!(BUSY.try_enter().is_none());
    drop(tick);
    assert!(BUSY.try_enter().is_none()); // the forced job is still in flight
    drop(forced);
    assert!(BUSY.try_enter().is_some()); // all finished: ticks run again
}

#[test]
fn busy_clears_only_when_the_last_forced_job_finishes() {
    static BUSY: super::Busy = super::Busy::new();
    let first = BUSY.enter();
    let second = BUSY.enter();
    drop(first);
    assert!(BUSY.try_enter().is_none());
    drop(second);
    assert!(BUSY.try_enter().is_some());
}

#[test]
fn a_worker_closed_before_it_starts_releases_busy() {
    static BUSY: super::Busy = super::Busy::new();
    let guard = BUSY.try_enter().unwrap();
    // shared::spawn drops the closure when Windows refuses the thread, and the guard with it.
    let worker = move || { let _busy = guard; };
    drop(worker);
    assert!(BUSY.try_enter().is_some());
}

#[test]
fn calendar_viewed_notifications_do_not_repop_after_closing() {
    let n = |id| super::Note { id, ..Default::default() };
    let ids = |v: Vec<super::Note>| v.iter().map(|n| n.id).collect::<Vec<_>>();
    // When SEEN is already initialized (normal poll happened before Calendar opened).
    let mut seen = None;
    assert!(super::fresh(&mut seen, &[n(1)]).is_empty());
    // A new notification arrives and is viewed in Calendar via opened()/refresh().
    super::remember_listed(&mut seen, &[n(2), n(1)]);
    // Poll after Calendar closes must not re-pop id 2, while a newer id 3 still pops.
    assert!(super::fresh(&mut seen, &[n(2), n(1)]).is_empty());
    assert_eq!(ids(super::fresh(&mut seen, &[n(3), n(2), n(1)])), [3]);

    // When SEEN was still None (Calendar opened before the first poll).
    let mut seen = None;
    super::remember_listed(&mut seen, &[n(10), n(11)]);
    assert!(super::fresh(&mut seen, &[n(10), n(11)]).is_empty());
    assert_eq!(ids(super::fresh(&mut seen, &[n(12), n(10), n(11)])), [12]);
}

#[test]
fn opened_notification_marked_seen_does_not_repop() {
    let n = |id| super::Note { id, ..Default::default() };
    let ids = |v: Vec<super::Note>| v.iter().map(|n| n.id).collect::<Vec<_>>();
    // When SEEN is initialized and a clicked notification was not in SEEN yet.
    let mut seen = None;
    assert!(super::fresh(&mut seen, &[n(1)]).is_empty());
    super::mark_seen_in(&mut seen, Some(&[n(2), n(1)]), 2);
    assert!(super::fresh(&mut seen, &[n(2), n(1)]).is_empty());
    assert_eq!(ids(super::fresh(&mut seen, &[n(3), n(2), n(1)])), [3]);

    // When SEEN is None and the user clicks a listed notification before the first poll.
    let mut seen = None;
    super::mark_seen_in(&mut seen, Some(&[n(5), n(4)]), 5);
    assert!(super::fresh(&mut seen, &[n(5), n(4)]).is_empty());
    assert_eq!(ids(super::fresh(&mut seen, &[n(6), n(5), n(4)])), [6]);

    // When SEEN is None and LIST is None, the clicked id itself is still suppressed.
    let mut seen = None;
    super::mark_seen_in(&mut seen, None, 7);
    assert!(super::fresh(&mut seen, &[n(7)]).is_empty());
    assert_eq!(ids(super::fresh(&mut seen, &[n(8), n(7)])), [8]);
}

#[test]
fn snapshot_backoff_is_bounded_and_resets_on_change() {
    use super::*;
    let mut snap = Snapshot { files: [None; 2], at: Instant::now(), delay: Duration::from_secs(4) };
    let mut delays = Vec::new();
    for _ in 0..5 {
        snap.delay = Snapshot::next_delay(Some(&snap), true);
        delays.push(snap.delay);
    }
    assert_eq!(
        delays,
        [Duration::from_secs(8), Duration::from_secs(16), Duration::from_secs(30), Duration::from_secs(30), Duration::from_secs(30)]
    );
    assert_eq!(Snapshot::next_delay(Some(&snap), false), Duration::from_secs(4));
    assert_eq!(Snapshot::next_delay(None, true), Duration::from_secs(4));
}
