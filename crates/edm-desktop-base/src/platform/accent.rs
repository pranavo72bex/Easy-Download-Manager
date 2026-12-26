// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! An accent colour's shades: three lighter and three darker, made from the one a person chose
//! in Options. Each colour is kept as plain red, green and blue.

use crate::contrast::Rgb;

/// The accent and the shades the accent brushes are drawn from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// The palest tint, three steps lighter than `base`.
    pub light3: Rgb,
    /// A tint two steps lighter than `base`.
    pub light2: Rgb,
    /// A tint one step lighter than `base`.
    pub light1: Rgb,
    /// The accent itself.
    pub base: Rgb,
    /// A shade one step darker than `base`.
    pub dark1: Rgb,
    /// A shade two steps darker than `base`.
    pub dark2: Rgb,
    /// The darkest shade, three steps darker than `base`.
    pub dark3: Rgb,
}

/// The shades of one accent, made as Windows makes them near enough: its
/// hue and saturation kept, its lightness stepped towards black and white.
/// For Windows' default blue this gives its own palette within a few
/// steps of each channel.
pub fn from_one(accent: Rgb) -> Palette {
    let (h, s, l) = hsl(accent);
    let darker = |f: f32| rgb(h, s, l * f);
    let lighter = |f: f32| rgb(h, s, l + (1.0 - l) * f);
    Palette {
        light3: lighter(0.66),
        light2: lighter(0.465),
        light1: lighter(0.25),
        base: accent,
        dark1: darker(0.87),
        dark2: darker(0.69),
        dark3: darker(0.5),
    }
}

fn hsl(c: Rgb) -> (f32, f32, f32) {
    let (r, g, b) = (
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
    );
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if max == min {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if max == r {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } / 6.0;
    (h, s, l)
}

fn rgb(h: f32, s: f32, l: f32) -> Rgb {
    let l = l.clamp(0.0, 1.0);
    if s == 0.0 {
        let v = (l * 255.0).round() as u8;
        return [v, v, v];
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let channel = |mut t: f32| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        let v = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    [channel(h + 1.0 / 3.0), channel(h), channel(h - 1.0 / 3.0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shades keep the accent's hue, lighter and darker in step.
    #[test]
    fn one_accent_makes_lighter_and_darker_shades() {
        let palette = from_one([0x00, 0x78, 0xd4]);
        let light = |c: Rgb| u32::from(c[0]) + u32::from(c[1]) + u32::from(c[2]);
        assert!(light(palette.light3) > light(palette.light1));
        assert!(light(palette.light1) > light(palette.base));
        assert!(light(palette.base) > light(palette.dark1));
        assert!(light(palette.dark1) > light(palette.dark3));
    }
}
