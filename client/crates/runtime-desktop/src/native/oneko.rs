//! Oneko frames from adryd325/oneko.js. See assets/oneko/LICENSE and README.md.

pub(super) const SIDE: usize = 32;
const ROW: usize = SIDE * 4;
const SHEET: &[u8; 256 * 128 * 4] = include_bytes!(concat!(env!("OUT_DIR"), "/oneko.bgra"));
const IDLE: (usize, usize) = (3, 3);

pub(super) struct Cat {
   pub(super) frame: (usize, usize),
   idle: u32,
}

impl Default for Cat {
   fn default() -> Self {
      Self { frame: IDLE, idle: 0 }
   }
}

impl Cat {
   pub(super) fn step(&mut self, movement: (f32, f32), tick: u32) {
      let distance = movement.0.hypot(movement.1);
      if distance > 0.1 {
         self.idle = 0;
         let (x, y) = (movement.0 / distance, movement.1 / distance);
         let direction = (
            i8::from(x > 0.5) - i8::from(x < -0.5),
            i8::from(y > 0.5) - i8::from(y < -0.5),
         );
         let frames = match direction {
            (0, -1) => [(1, 2), (1, 3)],
            (1, -1) => [(0, 2), (0, 3)],
            (1, 0) => [(3, 0), (3, 1)],
            (1, 1) => [(5, 1), (5, 2)],
            (0, 1) => [(6, 3), (7, 2)],
            (-1, 1) => [(5, 3), (6, 1)],
            (-1, 0) => [(4, 2), (4, 3)],
            (-1, -1) => [(1, 0), (1, 1)],
            _ => [IDLE; 2],
         };
         self.frame = frames[(tick / 3 % 2) as usize];
         return;
      }
      self.idle = self.idle.saturating_add(1);
      self.frame = match self.idle {
         150..=179 => [(5, 0), (6, 0), (7, 0)][(tick / 3 % 3) as usize],
         300..=323 => (3, 2),
         324.. => [(2, 0), (2, 1)][(tick / 12 % 2) as usize],
         _ => IDLE,
      };
   }

   /// A top-down BGRA tile; transparent pixels use the overlay's color key.
   pub(super) fn pixels(&self) -> [u8; SIDE * ROW] {
      let mut pixels = [0; SIDE * ROW];
      let (x, y) = self.frame;
      for row in 0..SIDE {
         let start = ((y * SIDE + row) * 256 + x * SIDE) * 4;
         pixels[row * ROW..(row + 1) * ROW].copy_from_slice(&SHEET[start..start + ROW]);
      }
      pixels
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn movement_uses_both_frames_in_all_eight_directions() {
      for (movement, frames) in [
         ((0.0, -1.0), [(1, 2), (1, 3)]),
         ((1.0, -1.0), [(0, 2), (0, 3)]),
         ((1.0, 0.0), [(3, 0), (3, 1)]),
         ((1.0, 1.0), [(5, 1), (5, 2)]),
         ((0.0, 1.0), [(6, 3), (7, 2)]),
         ((-1.0, 1.0), [(5, 3), (6, 1)]),
         ((-1.0, 0.0), [(4, 2), (4, 3)]),
         ((-1.0, -1.0), [(1, 0), (1, 1)]),
      ] {
         let mut cat = Cat::default();
         cat.step(movement, 0);
         assert_eq!(cat.frame, frames[0]);
         let first = cat.pixels();
         cat.step(movement, 3);
         assert_eq!(cat.frame, frames[1]);
         assert_ne!(cat.pixels(), first);
      }
   }

   #[test]
   fn idle_grooms_and_sleeps_then_movement_wakes_it() {
      let mut cat = Cat::default();
      for tick in 0..149 { cat.step((0.0, 0.0), tick); }
      assert_eq!(cat.frame, IDLE);
      cat.step((0.0, 0.0), 149);
      assert!([(5, 0), (6, 0), (7, 0)].contains(&cat.frame));
      for tick in 150..324 { cat.step((0.0, 0.0), tick); }
      assert!([(2, 0), (2, 1)].contains(&cat.frame));
      cat.step((1.0, 0.0), 324);
      assert_eq!(cat.idle, 0);
      assert_eq!(cat.frame, (3, 0));
   }

   #[test]
   fn every_tile_has_visible_pixels_and_transparent_color_key() {
      for y in 0..4 {
         for x in 0..8 {
            let cat = Cat { frame: (x, y), idle: 0 };
            let pixels = cat.pixels();
            assert!(pixels.chunks_exact(4).any(|p| p[3] == 255));
            assert!(pixels.chunks_exact(4).any(|p| p == [1, 1, 1, 0]));
         }
      }
   }
}
