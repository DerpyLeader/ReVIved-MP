//! B99/A80: ambient world sync, the server half. One player (the **host**) reports the traffic and
//! pedestrians its game runs near it; the server keeps the newest report of each entity and, at
//! [`RELAY_EVERY_US`], sends every other player the ones within [`AMBIENT_RADIUS_M`] of them, nearest
//! first, at most [`MAX_PER_PLAYER`]. Off unless `ambient = true` in revived-server.toml.
//!
//! Host choice: players say they can host with `AmbientOffer { on }`. The host stays while it offers;
//! when it stops or leaves, the lowest id still offering takes over, and everyone hears `AmbientHost`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use revived_net::proto::{ambient_flags, AmbientEntity, AMBIENT_RADIUS_M};

/// Relay rate to the other players (5 Hz).
pub const RELAY_EVERY_US: u64 = 100_000;
/// An entity not reported for this long is gone (the receivers drop it when it stops arriving).
pub const ENTITY_TTL_US: u64 = 1_000_000;
/// Most entities a player gets per relay (3 messages of 12, ~11 KB/s at 5 Hz).
pub const MAX_PER_PLAYER: usize = 60;
/// B117: parked cars (`ambient_flags::PARKED`) a player gets per relay on top of [`MAX_PER_PLAYER`], so they
/// never push moving traffic out (2 more messages, ~7 KB/s at 5 Hz).
pub const MAX_PARKED_PER_PLAYER: usize = 24;
/// B117: a parked car lives this long without a report, so the host can send its parked list round-robin at
/// a low rate instead of every scan.
pub const PARKED_TTL_US: u64 = 5_000_000;
/// Most entities the server keeps from the host at once.
pub const MAX_STORED: usize = 512;
/// B111: most ped outfits kept for the current host (the oldest goes first).
pub const MAX_OUTFITS_STORED: usize = 256;
/// B111: most ped outfits a joiner gets at once (only peds the server still holds).
pub const MAX_OUTFITS_ON_JOIN: usize = 64;
/// B118: a stored entity whose sample arrived longer ago than this takes any report, even one stamped older by
/// the host's clock (a host that restarted under its old id starts its clock again).
pub const REORDER_WINDOW_US: u64 = 250_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AmbientStats {
    /// Ambient messages taken from the host, and the entities in them.
    pub reports: u64,
    pub entities_in: u64,
    /// Ambient messages from a player who isn't the host (or with ambient off), dropped.
    pub not_host: u64,
    /// Entities refused: not finite, or the store was full.
    pub bad_entities: u64,
    /// B118: entity samples older (by the host's `time_us`) than the one stored, from a report that arrived late.
    pub stale_entities: u64,
    /// Entities sent out, summed over players.
    pub entities_out: u64,
    pub host_changes: u64,
    /// B111: ped outfits taken from the host, and dropped ones (not from the host, or ambient off).
    pub outfits_in: u64,
    pub outfits_not_host: u64,
}

#[derive(Default)]
pub struct Ambient {
    host: u8,
    offers: BTreeSet<u8>,
    /// key -> (server time it arrived, entity, the host's `time_us` of its report).
    entities: HashMap<u16, (u64, AmbientEntity, u64)>,
    last_relay_us: Option<u64>,
    /// B111: key -> (order it arrived in, outfit items), for the current host.
    outfits: BTreeMap<u16, (u64, Vec<[u32; 2]>)>,
    outfit_seq: u64,
    pub stats: AmbientStats,
}

impl Ambient {
    /// The current host, 0 = nobody.
    pub fn host(&self) -> u8 {
        self.host
    }

    /// Player `id` offers (or stops offering) to host. Returns the new host if it changed.
    pub fn offer(&mut self, id: u8, on: bool) -> Option<u8> {
        if on {
            self.offers.insert(id);
        } else {
            self.offers.remove(&id);
        }
        self.elect()
    }

    /// Player `id` left. Returns the new host if it changed.
    pub fn remove(&mut self, id: u8) -> Option<u8> {
        self.offers.remove(&id);
        self.elect()
    }

    fn elect(&mut self) -> Option<u8> {
        if self.host != 0 && self.offers.contains(&self.host) {
            return None;
        }
        let next = self.offers.iter().next().copied().unwrap_or(0);
        if next == self.host {
            return None;
        }
        self.host = next;
        // The old host's entities mean nothing to the new one (its keys are its own).
        self.entities.clear();
        self.outfits.clear();
        self.stats.host_changes += 1;
        Some(next)
    }

    /// An Ambient message from player `from` at server time `now_us`, stamped `host_time_us` by its sender.
    /// Only the host's are kept. B118: per entity, a sample from a report older than the stored one (reports
    /// cross on the way) is dropped, while the other entities in that report still count.
    pub fn report(&mut self, from: u8, entities: &[AmbientEntity], host_time_us: u64, now_us: u64) -> bool {
        if from == 0 || from != self.host {
            self.stats.not_host += 1;
            return false;
        }
        self.stats.reports += 1;
        for e in entities {
            self.stats.entities_in += 1;
            if !e.is_finite() || (self.entities.len() >= MAX_STORED && !self.entities.contains_key(&e.key)) {
                self.stats.bad_entities += 1;
                continue;
            }
            if let Some((arrived, _, t)) = self.entities.get(&e.key) {
                if host_time_us < *t && now_us.saturating_sub(*arrived) <= REORDER_WINDOW_US {
                    self.stats.stale_entities += 1;
                    continue;
                }
            }
            self.entities.insert(e.key, (now_us, *e, host_time_us));
        }
        true
    }

    /// True once per [`RELAY_EVERY_US`]; also drops entities older than [`ENTITY_TTL_US`] ([`PARKED_TTL_US`]
    /// for parked cars).
    pub fn relay_due(&mut self, now_us: u64) -> bool {
        if self.host == 0 || self.last_relay_us.is_some_and(|t| now_us.saturating_sub(t) < RELAY_EVERY_US) {
            return false;
        }
        self.last_relay_us = Some(now_us);
        self.entities.retain(|_, (t, e, _)| now_us.saturating_sub(*t) <= if is_parked(e) { PARKED_TTL_US } else { ENTITY_TTL_US });
        true
    }

    /// The entities a player at `pos` should get: within [`AMBIENT_RADIUS_M`], nearest first, at most
    /// [`MAX_PER_PLAYER`] moving ones, then at most [`MAX_PARKED_PER_PLAYER`] parked cars.
    pub fn near(&mut self, pos: [f64; 3]) -> Vec<AmbientEntity> {
        let r2 = AMBIENT_RADIUS_M * AMBIENT_RADIUS_M;
        let mut v: Vec<(f64, AmbientEntity)> = self
            .entities
            .values()
            .map(|(_, e, _)| {
                let d = [e.pos[0] - pos[0], e.pos[1] - pos[1], e.pos[2] - pos[2]];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2], *e)
            })
            .filter(|(d2, _)| *d2 <= r2)
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.key.cmp(&b.1.key)));
        let (parked, moving): (Vec<_>, Vec<_>) = v.into_iter().map(|(_, e)| e).partition(is_parked);
        let out: Vec<AmbientEntity> =
            moving.into_iter().take(MAX_PER_PLAYER).chain(parked.into_iter().take(MAX_PARKED_PER_PLAYER)).collect();
        self.stats.entities_out += out.len() as u64;
        out
    }

    pub fn stored(&self) -> usize {
        self.entities.len()
    }

    /// B111: the host's outfit for its ped `key`. Returns true if it's from the host (relay it to the others).
    pub fn outfit(&mut self, from: u8, key: u16, items: &[[u32; 2]]) -> bool {
        if from == 0 || from != self.host {
            self.stats.outfits_not_host += 1;
            return false;
        }
        self.stats.outfits_in += 1;
        self.outfit_seq += 1;
        self.outfits.insert(key, (self.outfit_seq, items.to_vec()));
        if self.outfits.len() > MAX_OUTFITS_STORED {
            if let Some(oldest) = self.outfits.iter().min_by_key(|(_, (n, _))| *n).map(|(k, _)| *k) {
                self.outfits.remove(&oldest);
            }
        }
        true
    }

    /// B111: outfits for a joiner: only of entities still held, newest first, at most [`MAX_OUTFITS_ON_JOIN`].
    pub fn outfits_for_joiner(&self) -> Vec<(u16, Vec<[u32; 2]>)> {
        let mut v: Vec<_> = self.outfits.iter().filter(|(k, _)| self.entities.contains_key(k)).collect();
        v.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
        v.into_iter().take(MAX_OUTFITS_ON_JOIN).map(|(k, (_, items))| (*k, items.clone())).collect()
    }

    pub fn outfits_stored(&self) -> usize {
        self.outfits.len()
    }
}

fn is_parked(e: &AmbientEntity) -> bool {
    e.flags & ambient_flags::PARKED != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(key: u16, x: f64) -> AmbientEntity {
        AmbientEntity { key, model: 1, pos: [x, 0.0, 0.0], rot: [0.0, 0.0, 0.0, 1.0], ..Default::default() }
    }

    #[test]
    fn host_is_sticky_then_lowest_offer_takes_over() {
        let mut a = Ambient::default();
        assert_eq!(a.host(), 0);
        assert_eq!(a.offer(3, true), Some(3));
        assert_eq!(a.offer(2, true), None, "3 stays host although 2 is lower");
        assert_eq!(a.offer(5, true), None);
        assert_eq!(a.remove(3), Some(2), "host left: lowest offer");
        assert_eq!(a.offer(2, false), Some(5), "host switched off");
        assert_eq!(a.remove(5), Some(0), "nobody left");
        assert_eq!(a.stats.host_changes, 4);
    }

    #[test]
    fn only_the_host_reports_and_a_new_host_starts_empty() {
        let mut a = Ambient::default();
        a.offer(1, true);
        a.offer(2, true);
        assert!(!a.report(2, &[car(1, 0.0)], 0, 0));
        assert!(a.report(1, &[car(1, 0.0), car(2, 5.0)], 0, 0));
        let mut nan = car(3, 0.0);
        nan.vel[0] = f32::NAN;
        a.report(1, &[nan], 0, 0);
        assert_eq!((a.stored(), a.stats.not_host, a.stats.bad_entities), (2, 1, 1));
        a.remove(1);
        assert_eq!((a.host(), a.stored()), (2, 0));
    }

    #[test]
    fn relays_at_10_hz_drops_stale_and_picks_the_nearest_in_range() {
        let mut a = Ambient::default();
        a.offer(1, true);
        // 50 cars 10 m apart along x, plus one far away.
        let cars: Vec<_> = (0..50).map(|i| car(i, i as f64 * 10.0)).chain([car(999, 5000.0)]).collect();
        a.report(1, &cars, 1_000_000, 1_000_000);
        assert!(a.relay_due(1_000_000));
        assert!(!a.relay_due(1_050_000), "50 ms later: not yet");
        let near = a.near([0.0, 0.0, 0.0]);
        assert_eq!(near.len(), 16, "0..150 m: 16 cars, under the cap");
        assert_eq!(near[0].key, 0);
        let mid = a.near([250.0, 0.0, 0.0]);
        assert_eq!(mid.len(), 31, "100..400 m");
        assert_eq!(mid[0].key, 25, "nearest first");
        // The host keeps reporting only car 0; the rest go stale after 1 s.
        a.report(1, &[car(0, 0.0)], 2_100_000, 2_100_000);
        assert!(a.relay_due(2_200_000));
        assert_eq!(a.stored(), 1);
        // The cap.
        let crowd: Vec<_> = (0..100).map(|i| car(1000 + i, 1.0)).collect();
        a.report(1, &crowd, 2_300_000, 2_300_000);
        assert_eq!(a.near([0.0, 0.0, 0.0]).len(), MAX_PER_PLAYER);
    }

    #[test]
    fn parked_cars_have_their_own_cap_and_live_longer() {
        let mut a = Ambient::default();
        a.offer(1, true);
        let parked = |key: u16, x: f64| AmbientEntity { flags: ambient_flags::PARKED, ..car(key, x) };
        // 70 moving cars and 40 parked ones, the parked ones nearer.
        let mut all: Vec<_> = (0..70).map(|i| car(i, 50.0 + i as f64)).collect();
        all.extend((0..40).map(|i| parked(100 + i, i as f64)));
        a.report(1, &all, 1_000_000, 1_000_000);
        assert!(a.relay_due(1_000_000));
        let near = a.near([0.0, 0.0, 0.0]);
        assert_eq!(near.len(), MAX_PER_PLAYER + MAX_PARKED_PER_PLAYER);
        assert_eq!(near.iter().filter(|e| is_parked(e)).count(), MAX_PARKED_PER_PLAYER);
        assert_eq!(near[0].key, 0, "moving traffic first, not pushed out by nearer parked cars");
        assert_eq!(near[MAX_PER_PLAYER].key, 100, "then the nearest parked car");
        // 3 s without a report: traffic is gone, parked cars stay; after 5 s they go too.
        assert!(a.relay_due(4_000_000));
        assert_eq!(a.stored(), 40);
        assert!(a.relay_due(6_100_000));
        assert_eq!(a.stored(), 0);
    }

    #[test]
    fn a_late_older_report_loses_per_entity_but_its_other_entities_count() {
        let mut a = Ambient::default();
        a.offer(1, true);
        // Report 2 (host time 2) arrives first, then report 1 (host time 1).
        a.report(1, &[car(1, 20.0)], 2, 1_000_000);
        a.report(1, &[car(1, 10.0), car(2, 50.0)], 1, 1_000_100);
        let x = |a: &mut Ambient, k: u16| a.near([0.0, 0.0, 0.0]).iter().find(|e| e.key == k).map(|e| e.pos[0]);
        assert_eq!(x(&mut a, 1), Some(20.0));
        assert_eq!(x(&mut a, 2), Some(50.0));
        assert_eq!(a.stats.stale_entities, 1);
        // Same host time (one scan split into messages): the later one counts.
        a.report(1, &[car(1, 21.0)], 2, 1_000_200);
        assert_eq!(x(&mut a, 1), Some(21.0));
        // The host restarted its clock: after the reorder window its reports count again.
        a.report(1, &[car(1, 30.0)], 0, 1_000_200 + REORDER_WINDOW_US + 1);
        assert_eq!(x(&mut a, 1), Some(30.0));
    }
}
