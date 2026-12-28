//! Settings colors are scoped to Snowcord, without changing Discord's theme.

use phoenix_themes::Color;
use crate::mana_theme::{
   color_to_hsla,
   sunbird_palette,
};

pub(super) const CONTENT_WIDTH: f32 = 860.0;

#[derive(Clone, Copy)]
pub(super) struct Theme {
   pub(super) text:     [f32; 4],
   pub(super) muted:    [f32; 4],
   pub(super) accent:   [f32; 4],
   pub(super) danger:   [f32; 4],
   pub(super) positive: [f32; 4],
   pub(super) border:   [f32; 4],
   pub(super) code:     [f32; 4],
   pub(super) surface:  [f32; 4],
   pub(super) canvas:   [f32; 4],
}

fn rgb(r: u8, g: u8, b: u8) -> [f32; 4] {
   color_to_hsla(Color::rgb(r, g, b), None)
}

impl Theme {
   pub(super) fn live() -> Self {
      let pal = sunbird_palette();
      Self {
         text:     color_to_hsla(pal.text, None),
         muted:    color_to_hsla(pal.text_muted, None),
         accent:   color_to_hsla(pal.accent, None),
         danger:   color_to_hsla(pal.danger, None),
         positive: color_to_hsla(pal.positive, None),
         border:   color_to_hsla(pal.border, None),
         code:     color_to_hsla(pal.bg_code, None),
         surface:  color_to_hsla(pal.bg_surface, None),
         canvas:   color_to_hsla(pal.bg_surface, None),
      }
   }

   /// Light themes keep native surfaces and use a darker blue for contrast.
   pub(super) fn settings(mut live: Self) -> Self {
      if live.text[2] < 0.5 {
         live.accent = rgb(0x15, 0x68, 0xA6);
         return live;
      }
      Self {
         text: rgb(0xF2, 0xF3, 0xF5),
         muted: rgb(0xAE, 0xB3, 0xBD),
         accent: rgb(0x8B, 0xC8, 0xFF),
         border: rgb(0x8B, 0xC8, 0xFF),
         code: rgb(0x1E, 0x1F, 0x22),
         surface: rgb(0x2B, 0x2D, 0x31),
         canvas: rgb(0x23, 0x24, 0x28),
         ..live
      }
   }

   #[must_use]
   pub(super) const fn alpha(color: [f32; 4], alpha: f32) -> [f32; 4] {
      [color[0], color[1], color[2], alpha]
   }
}
