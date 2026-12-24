use super::*;

#[test]
fn an_unlock_time_is_a_day() {
    let date = |time| Unlock { time }.date();
    assert_eq!(date(None), None);
    assert_eq!(date(Some(0)).unwrap(), "1970-01-01");
    assert_eq!(date(Some(1_582_934_400)).unwrap(), "2020-02-29");
    assert_eq!(date(Some(1_700_000_000)).unwrap(), "2023-11-14");
    assert_eq!(date(Some(1_798_761_599)).unwrap(), "2026-12-31");
    assert_eq!(date(Some(1_798_761_600)).unwrap(), "2027-01-01");
}

#[test]
fn only_a_locked_and_unprotected_one_can_be_unlocked() {
    let locked = Achievement::default();
    assert!(locked.can_unlock());
    let protected = Achievement {
        protected: true,
        ..locked.clone()
    };
    let unlocked = Achievement {
        unlocked: Some(Unlock { time: None }),
        ..locked
    };
    assert!(!protected.can_unlock() && !unlocked.can_unlock());
}
