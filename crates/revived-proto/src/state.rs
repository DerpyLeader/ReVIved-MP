//! `PlayerState`, the per-player snapshot from docs/protocol.md.
//!
//! Plain data only. The wire encoding (encode/decode, sizes, `PROTO`) lands with B90.

/// `PlayerState.flags` bits (docs/protocol.md).
pub mod flags {
    pub const IN_VEHICLE: u16 = 1 << 0;
    pub const PAUSED: u16 = 1 << 1;
    pub const AIMING: u16 = 1 << 2;
    pub const FIRING: u16 = 1 << 3;
    pub const DEAD: u16 = 1 << 4;
    pub const JUMPING: u16 = 1 << 5;
    pub const RAGDOLL: u16 = 1 << 6;
    pub const IN_INTERIOR: u16 = 1 << 7;
    /// B102, wire only: the vehicle part carries `colours` (4 bytes after `brake`). The encoder sets it
    /// from `VehicleState::colours` and the decoder clears it, so in memory it is always 0.
    pub const VEH_COLOURS: u16 = 1 << 8;
    /// B116 (A102): climbing or vaulting.
    pub const CLIMBING: u16 = 1 << 9;
    /// B116 (A102): crouching.
    pub const CROUCHING: u16 = 1 << 10;
}

/// `PlayerState.move` (docs/protocol.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MoveMode {
    #[default]
    Idle = 0,
    Walk = 1,
    Run = 2,
    Sprint = 3,
    Swim = 4,
    Climb = 5,
    Fall = 6,
}

impl MoveMode {
    /// Unknown values map to `None`, so a newer peer can't make us panic.
    pub fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::Idle,
            1 => Self::Walk,
            2 => Self::Run,
            3 => Self::Sprint,
            4 => Self::Swim,
            5 => Self::Climb,
            6 => Self::Fall,
            _ => return None,
        })
    }
}

/// The vehicle part of `PlayerState`, present when `flags::IN_VEHICLE` is set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VehicleState {
    /// Vehicle model hash (joaat).
    pub model: u32,
    pub veh_type: u8,
    pub seat: u8,
    /// World metres.
    pub pos: [f64; 3],
    /// Quaternion (x, y, z, w).
    pub rot: [f32; 4],
    /// m/s.
    pub vel: [f32; 3],
    /// rad/s.
    pub angvel: [f32; 3],
    pub steer: f32,
    pub throttle: u8,
    pub brake: u8,
    /// B102: the game's paint indices (primary, secondary, pearlescent, wheel); `None` = unknown,
    /// the receiver keeps the car's own colours.
    pub colours: Option<[u8; 4]>,
}

/// One player's state at one moment (docs/protocol.md "PlayerState").
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerState {
    /// `flags::*` bits. `IN_VEHICLE` is kept in step with `vehicle` by [`PlayerState::set_vehicle`].
    pub flags: u16,
    /// World metres.
    pub pos: [f64; 3],
    /// Radians.
    pub heading: f32,
    /// m/s.
    pub vel: [f32; 3],
    pub move_mode: MoveMode,
    /// Ped model hash (joaat), 0 = unknown/default.
    pub model: u32,
    pub health: u8,
    pub armor: u8,
    /// Weapon hash, 0 = none.
    pub weapon: u32,
    pub vehicle: Option<VehicleState>,
}

impl PlayerState {
    pub fn has(&self, flag: u16) -> bool {
        self.flags & flag != 0
    }

    pub fn set(&mut self, flag: u16, on: bool) {
        if on {
            self.flags |= flag;
        } else {
            self.flags &= !flag;
        }
    }

    /// Sets or clears the vehicle part and the `IN_VEHICLE` flag together.
    pub fn set_vehicle(&mut self, vehicle: Option<VehicleState>) {
        self.set(flags::IN_VEHICLE, vehicle.is_some());
        self.vehicle = vehicle;
    }

    pub fn in_vehicle(&self) -> bool {
        self.vehicle.is_some()
    }
}

use crate::codec::{Error, Reader, Result, Writer};

impl PlayerState {
    /// Bytes on the wire: 53 on foot, 129 in a vehicle, 133 in a vehicle with colours.
    pub fn encoded_len(&self) -> usize {
        53 + match &self.vehicle {
            None => 0,
            Some(v) => 76 + if v.colours.is_some() { 4 } else { 0 },
        }
    }

    pub fn encode(&self, w: &mut Writer) {
        let mut f = self.flags & !(flags::IN_VEHICLE | flags::VEH_COLOURS);
        if let Some(v) = &self.vehicle {
            f |= flags::IN_VEHICLE;
            if v.colours.is_some() {
                f |= flags::VEH_COLOURS;
            }
        }
        w.u16(f);
        w.f64s(&self.pos);
        w.f32(self.heading);
        w.f32s(&self.vel);
        w.u8(self.move_mode as u8);
        w.u32(self.model);
        w.u8(self.health);
        w.u8(self.armor);
        w.u32(self.weapon);
        if let Some(v) = &self.vehicle {
            w.u32(v.model);
            w.u8(v.veh_type);
            w.u8(v.seat);
            w.f64s(&v.pos);
            w.f32s(&v.rot);
            w.f32s(&v.vel);
            w.f32s(&v.angvel);
            w.f32(v.steer);
            w.u8(v.throttle);
            w.u8(v.brake);
            if let Some(c) = &v.colours {
                w.bytes(c);
            }
        }
    }

    pub fn decode(r: &mut Reader) -> Result<Self> {
        let flags = r.u16()?;
        let mut s = PlayerState {
            flags,
            pos: r.f64s()?,
            heading: r.f32()?,
            vel: r.f32s()?,
            move_mode: MoveMode::from_u8(r.u8()?).ok_or(Error::BadValue("move"))?,
            model: r.u32()?,
            health: r.u8()?,
            armor: r.u8()?,
            weapon: r.u32()?,
            vehicle: None,
        };
        if flags & flags::IN_VEHICLE != 0 {
            s.vehicle = Some(VehicleState {
                model: r.u32()?,
                veh_type: r.u8()?,
                seat: r.u8()?,
                pos: r.f64s()?,
                rot: r.f32s()?,
                vel: r.f32s()?,
                angvel: r.f32s()?,
                steer: r.f32()?,
                throttle: r.u8()?,
                brake: r.u8()?,
                colours: if flags & flags::VEH_COLOURS != 0 { Some(r.array()?) } else { None },
            });
        }
        s.flags &= !flags::VEH_COLOURS;
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_and_vehicle_stay_in_step() {
        let mut s = PlayerState::default();
        assert!(!s.has(flags::IN_VEHICLE));
        s.set_vehicle(Some(VehicleState { model: 7, ..Default::default() }));
        assert!(s.has(flags::IN_VEHICLE) && s.in_vehicle());
        s.set(flags::AIMING, true);
        s.set_vehicle(None);
        assert!(!s.has(flags::IN_VEHICLE) && s.has(flags::AIMING));
    }

    #[test]
    fn move_mode_round_trips_and_rejects_unknown() {
        for v in 0..=6u8 {
            assert_eq!(MoveMode::from_u8(v).unwrap() as u8, v);
        }
        assert_eq!(MoveMode::from_u8(7), None);
    }

    fn round_trip(s: &PlayerState) -> PlayerState {
        let mut w = Writer::default();
        s.encode(&mut w);
        assert_eq!(w.buf.len(), s.encoded_len());
        let mut r = Reader::new(&w.buf);
        let out = PlayerState::decode(&mut r).unwrap();
        assert_eq!(r.remaining(), 0);
        out
    }

    #[test]
    fn encode_round_trips_on_foot_and_in_vehicle() {
        let mut s = PlayerState {
            pos: [-1234.5, 6789.25, 31.0],
            heading: 1.5,
            vel: [1.0, -2.0, 0.5],
            move_mode: MoveMode::Run,
            model: 0xDEADBEEF,
            health: 200,
            armor: 50,
            weapon: 0x1234,
            ..Default::default()
        };
        s.set(flags::AIMING, true);
        assert_eq!(round_trip(&s), s);
        s.set_vehicle(Some(VehicleState {
            model: 42, veh_type: 1, seat: 0, pos: [1.0, 2.0, 3.0], rot: [0.0, 0.0, 0.0, 1.0],
            vel: [4.0, 5.0, 6.0], angvel: [0.1, 0.2, 0.3], steer: -0.5, throttle: 255, brake: 3,
            colours: None,
        }));
        assert_eq!(round_trip(&s), s);
        assert_eq!(s.encoded_len(), 129);
    }

    #[test]
    fn vehicle_colours_round_trip_and_the_flag_stays_off_the_struct() {
        let mut s = PlayerState::default();
        s.set_vehicle(Some(VehicleState { model: 9, colours: Some([12, 0, 111, 156]), ..Default::default() }));
        assert_eq!(s.encoded_len(), 133);
        let out = round_trip(&s);
        assert_eq!(out, s);
        assert!(!out.has(flags::VEH_COLOURS));
        // A stray in-memory bit never reaches the wire without colours, and on foot it means nothing.
        s.vehicle.as_mut().unwrap().colours = None;
        s.set(flags::VEH_COLOURS, true);
        let mut w = Writer::default();
        s.encode(&mut w);
        assert_eq!(w.buf.len(), 129);
        assert_eq!(u16::from_le_bytes([w.buf[0], w.buf[1]]) & flags::VEH_COLOURS, 0);
        let mut foot = PlayerState::default();
        foot.set(flags::VEH_COLOURS, true);
        let mut w = Writer::default();
        foot.encode(&mut w);
        assert_eq!(w.buf.len(), 53);
        // A decoder sees the bit on foot (a newer sender's bug): ignored, no bytes read.
        // Bit 8 lives in the high byte.
        w.buf[1] |= (flags::VEH_COLOURS >> 8) as u8;
        let mut r = Reader::new(&w.buf);
        assert!(!PlayerState::decode(&mut r).unwrap().has(flags::VEH_COLOURS));
        assert_eq!(r.remaining(), 0);
    }

    #[test]
    fn climbing_and_crouching_pass_through_on_foot_and_in_vehicle() {
        let mut s = PlayerState::default();
        s.set(flags::CLIMBING, true);
        s.set(flags::CROUCHING, true);
        assert_eq!(round_trip(&s), s);
        s.set_vehicle(Some(VehicleState { model: 3, colours: Some([1, 2, 3, 4]), ..Default::default() }));
        let out = round_trip(&s);
        assert!(out.has(flags::CLIMBING) && out.has(flags::CROUCHING) && !out.has(flags::VEH_COLOURS));
        assert_eq!(out, s);
    }

    #[test]
    fn decode_rejects_short_and_bad_move() {
        let mut w = Writer::default();
        PlayerState::default().encode(&mut w);
        assert_eq!(PlayerState::decode(&mut Reader::new(&w.buf[..20])), Err(Error::Short));
        w.buf[2 + 24 + 4 + 12] = 99;
        assert_eq!(PlayerState::decode(&mut Reader::new(&w.buf)), Err(Error::BadValue("move")));
    }
}
