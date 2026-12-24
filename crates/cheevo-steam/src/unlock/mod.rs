//! Unlocking over the network, as the Steam client itself reports it.
//!
//! Steam keeps achievements as the bits of 32-bit stats and takes whole stats, so the bits
//! that are set already must be sent along, or they would be cleared.

use std::collections::BTreeMap;

use cheevo_app::Error;
use gaki_steam_stats::UserStats;
use gaki_steam_vent::{Connection, ConnectionTrait};
use gaki_steam_vent_proto::steammessages_clientserver_userstats::{
    CMsgClientStoreUserStats2, CMsgClientStoreUserStatsResponse, cmsg_client_store_user_stats2,
};

use crate::convert;

#[cfg(test)]
pub(crate) mod tests;

/// Steam's `k_EResultOK`.
const OK: i32 = 1;

/// Unlocks `names` in `app_id` on the connection's account. Reads the state right before, as
/// a change must be based on the latest one.
pub async fn over_network(
    connection: Connection,
    app_id: u32,
    names: &[String],
) -> Result<(), Error> {
    let stats = gaki_steam_stats::fetch(&connection, app_id)
        .await
        .map_err(|e| convert::failed("reading the achievements", &e))?;
    let steam_id = u64::from(connection.steam_id());
    let Some(request) = request(app_id, steam_id, &stats, names)? else {
        return Ok(());
    };
    let response: CMsgClientStoreUserStatsResponse = connection
        .job(request)
        .await
        .map_err(|e| convert::failed("unlocking", &e))?;
    check(&response)
}

/// The change that unlocks `names`; `None` when they all are unlocked.
fn request(
    app_id: u32,
    steam_id: u64,
    stats: &UserStats,
    names: &[String],
) -> Result<Option<CMsgClientStoreUserStats2>, Error> {
    let changed = changed_stats(stats, names)?;
    if changed.is_empty() {
        return Ok(None);
    }
    Ok(Some(CMsgClientStoreUserStats2 {
        game_id: Some(u64::from(app_id)),
        settor_steam_id: Some(steam_id),
        settee_steam_id: Some(steam_id),
        crc_stats: Some(stats.crc),
        explicit_reset: Some(false),
        stats: changed
            .into_iter()
            .map(|(id, value)| cmsg_client_store_user_stats2::Stats {
                stat_id: Some(id),
                stat_value: Some(value),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }))
}

/// The new values of the stats that hold `names`, by stat ID; only those that change.
fn changed_stats(stats: &UserStats, names: &[String]) -> Result<BTreeMap<u32, u32>, Error> {
    let mut changed = BTreeMap::new();
    for name in names {
        let achievement = stats
            .schema
            .achievements
            .iter()
            .find(|a| a.api_name == *name)
            .ok_or_else(|| Error::Steam(format!("the game has no achievement {name}")))?;
        if stats.unlock(achievement).is_none() {
            let value = changed
                .entry(achievement.stat_id)
                .or_insert_with(|| current_bits(stats, achievement.stat_id));
            *value |= 1 << achievement.bit;
        }
    }
    Ok(changed)
}

/// The bits of `stat_id` that are set: its value, and every achievement in it that has an
/// unlock time, in case the value lags behind.
fn current_bits(stats: &UserStats, stat_id: u32) -> u32 {
    stats
        .schema
        .achievements
        .iter()
        .filter(|a| a.stat_id == stat_id && stats.unlock(a).is_some())
        .fold(stats.raw(stat_id).unwrap_or(0), |bits, a| {
            bits | (1 << a.bit)
        })
}

fn check(response: &CMsgClientStoreUserStatsResponse) -> Result<(), Error> {
    let refused = |why: String| Err(Error::Steam(format!("Steam refused to unlock: {why}")));
    if response.eresult() != OK {
        return refused(format!("result {}", response.eresult()));
    }
    if response.stats_out_of_date() {
        return refused("the achievements changed meanwhile; try again".into());
    }
    if !response.stats_failed_validation.is_empty() {
        return refused("it reverted the change".into());
    }
    Ok(())
}
