//! Keep a sampled digital KB/M tap visible to one current-reading request
//! for this pad. With an 8 ms poll, a short press and release can both
//! precede the next title frame. Never replay taps on a later device or
//! after a long stall; analog stick motion follows its own rules.
use super::PadState;

/// How long a press waits for a reader, in microseconds. At 100 ms, a frame of a heavy scene
/// (10 frames a second) lost the shorter presses. (Potato)
const KEPT_US: u64 = 300_000;

#[derive(Default)]
pub(super) struct Taps {
    previous: u16,
    pending: u16,
    expires: [u64; 16],
}

fn bits(p: PadState) -> u16 {
    (p.buttons & 0x3fff) as u16 | (u16::from(p.left_trigger > 0.5) << 14) | (u16::from(p.right_trigger > 0.5) << 15)
}

impl Taps {
    pub(super) fn poll(&mut self, mut keys: PadState, active: bool, now: u64) -> PadState {
        if !active {
            self.previous = 0;
            self.pending = 0;
            return keys;
        }
        let down = bits(keys);
        let rising = down & !std::mem::replace(&mut self.previous, down);
        self.pending |= rising;
        let mut check = self.pending;
        while check != 0 {
            let i = check.trailing_zeros() as usize;
            let bit = 1u16 << i;
            check &= !bit;
            if rising & bit != 0 {
                self.expires[i] = now.saturating_add(KEPT_US);
            } else if now >= self.expires[i] {
                self.pending &= !bit;
            }
        }
        keys.buttons |= u32::from(self.pending & 0x3fff);
        if self.pending & (1 << 14) != 0 { keys.left_trigger = 1.0; }
        if self.pending & (1 << 15) != 0 { keys.right_trigger = 1.0; }
        keys
    }

    pub(super) fn read(&mut self, pad: PadState) { self.pending &= !bits(pad); }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::gameinput::A;

    #[test]
    fn a_16ms_press_reaches_a_30fps_reader_once_on_its_own_device() {
        let neutral = PadState::default();
        let held = PadState { buttons: A, right_trigger: 1., ..neutral };
        let mut slots: [Taps; 2] = Default::default();
        for slot in &mut slots {
            slot.poll(held, true, 8_000);
            assert_eq!(slot.poll(neutral, true, 24_000), held);
        }
        slots[1].read(held);
        assert_eq!(slots[1].poll(neutral, true, 32_000), neutral);
        let read = slots[0].poll(neutral, true, 32_000);
        assert_eq!(read, held);
        slots[0].read(read);
        assert_eq!(slots[0].poll(neutral, true, 40_000), neutral);
    }

    #[test]
    fn unread_edges_expire_independently_and_capture_changes_discard_them() {
        let mut t = Taps::default();
        let rest = PadState::default();
        t.poll(PadState { left_trigger: 1., right_x: 0.8, ..rest }, true, 5);
        let second = PadState { buttons: A, ..rest };
        t.poll(second, true, 80_005);
        assert_eq!(t.poll(rest, true, KEPT_US + 5), second);
        assert_eq!(t.poll(rest, false, KEPT_US + 5_005), rest);
        assert_eq!(t.poll(rest, true, KEPT_US + 15_005), rest);
    }

    #[test]
    fn a_short_press_outlives_a_slow_frame_but_not_a_long_stall() {
        let rest = PadState::default();
        let press = PadState { buttons: A, ..rest };
        for (read_at, seen) in [(120_000, press), (250_000, press), (400_000, rest)] {
            let mut t = Taps::default();
            t.poll(press, true, 0);
            t.poll(rest, true, 47_000);
            assert_eq!(t.poll(rest, true, read_at), seen, "read after {read_at} us");
        }
    }
}
