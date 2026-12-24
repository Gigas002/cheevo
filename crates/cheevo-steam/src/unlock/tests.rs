use super::*;
use gaki_steam_vent_proto::steammessages_clientserver_userstats::{
    CMsgClientGetUserStatsResponse, cmsg_client_get_user_stats_response as get,
    cmsg_client_store_user_stats_response::Stats_Failed_Validation,
};

/// One binary KeyValues entry: a table, a text or a number.
fn table(key: &str, entries: &[Vec<u8>]) -> Vec<u8> {
    [&[0][..], key.as_bytes(), &[0], &entries.concat(), &[8]].concat()
}
fn text(key: &str, value: &str) -> Vec<u8> {
    [&[1][..], key.as_bytes(), &[0], value.as_bytes(), &[0]].concat()
}
fn number(key: &str, value: i32) -> Vec<u8> {
    [&[2][..], key.as_bytes(), &[0], &value.to_le_bytes()].concat()
}

/// Stat 1 holds `A` (bit 0), `B` (1), `SERVER` (2, protected) and `TOP` (31), stat 2 `C` (0).
pub(crate) fn state(values: &[(u32, u32)], unlock_times: Vec<u32>) -> UserStats {
    let bit = |bit: &str, name: &str, permission| {
        let display = table("display", &[text("name", &format!("The {name}"))]);
        let name = text("name", name);
        table(bit, &[name, number("permission", permission), display])
    };
    let stats = [
        table(
            "1",
            &[table(
                "bits",
                &[
                    bit("0", "A", 0),
                    bit("1", "B", 0),
                    bit("2", "SERVER", 1),
                    bit("31", "TOP", 0),
                ],
            )],
        ),
        table("2", &[table("bits", &[bit("0", "C", 0)])]),
    ];
    let mut schema = table("480", &[table("stats", &stats)]);
    schema.push(8);
    let response = CMsgClientGetUserStatsResponse {
        eresult: Some(OK),
        crc_stats: Some(77),
        schema: Some(schema),
        stats: values
            .iter()
            .map(|(id, value)| get::Stats {
                stat_id: Some(*id),
                stat_value: Some(*value),
                ..Default::default()
            })
            .collect(),
        achievement_blocks: vec![get::Achievement_Blocks {
            achievement_id: Some(1),
            unlock_time: unlock_times,
            ..Default::default()
        }],
        ..Default::default()
    };
    gaki_steam_stats::read(480, &response).unwrap()
}

fn changed(stats: &UserStats, names: &[&str]) -> Vec<(u32, u32)> {
    let names: Vec<String> = names.iter().map(ToString::to_string).collect();
    changed_stats(stats, &names).unwrap().into_iter().collect()
}

#[test]
fn each_name_sets_its_bit_and_keeps_the_others() {
    let locked = state(&[], vec![]);
    assert_eq!(changed(&locked, &["A"]), [(1, 0b1)]);
    assert_eq!(
        changed(&locked, &["B", "C", "TOP"]),
        [(1, 1 << 31 | 0b10), (2, 0b1)]
    );
    let some = state(&[(1, 0b101), (2, 0)], vec![]);
    assert_eq!(changed(&some, &["B"]), [(1, 0b111)]);
}

/// Sending the stat without a bit clears it, so an unlock known only by its time must count.
#[test]
fn an_unlock_known_only_by_its_time_is_never_cleared() {
    let timed = state(&[], vec![1_700_000_000, 0]);
    assert_eq!(changed(&timed, &["B"]), [(1, 0b11)]);
}

#[test]
fn what_is_unlocked_already_sends_nothing() {
    let done = state(&[(1, 0b1)], vec![]);
    assert!(request(480, 7, &done, &["A".into()]).unwrap().is_none());
    let error = request(480, 7, &done, &["NOPE".into()]).unwrap_err();
    assert!(error.to_string().contains("NOPE"), "{error}");
}

#[test]
fn the_request_is_the_accounts_own_change_on_the_state_it_read() {
    let request = request(480, 7, &state(&[], vec![]), &["A".into()])
        .unwrap()
        .unwrap();
    assert_eq!(request.game_id(), 480);
    assert_eq!(
        (request.settor_steam_id(), request.settee_steam_id()),
        (7, 7)
    );
    assert_eq!(request.crc_stats(), 77);
    assert!(!request.explicit_reset(), "a reset would clear everything");
    assert_eq!(request.stats.len(), 1);
}

#[test]
fn only_a_full_success_is_one() {
    let ok = CMsgClientStoreUserStatsResponse {
        eresult: Some(OK),
        ..Default::default()
    };
    check(&ok).unwrap();
    let refused = CMsgClientStoreUserStatsResponse {
        eresult: Some(8),
        ..Default::default()
    };
    let outdated = CMsgClientStoreUserStatsResponse {
        stats_out_of_date: Some(true),
        ..ok.clone()
    };
    let reverted = CMsgClientStoreUserStatsResponse {
        stats_failed_validation: vec![Stats_Failed_Validation::default()],
        ..ok
    };
    for (response, reason) in [
        (refused, "8"),
        (outdated, "try again"),
        (reverted, "reverted"),
    ] {
        let error = check(&response).unwrap_err().to_string();
        assert!(error.contains(reason), "{error}");
    }
}
