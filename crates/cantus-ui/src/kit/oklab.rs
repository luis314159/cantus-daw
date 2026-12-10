//! OKLab and OKLCH (Björn Ottosson's), both ways: a colour's lightness as the eye sees it,
//! for what must look equally strong in every hue — the mixer's heads (round 45, ADR 0177)
//! and the desk's tints (round 48, ADR 0184). `f32` maths on [`Color32`], no allocation.

use egui::Color32;

/// OKLab of an sRGB colour (its alpha ignored).
pub fn oklab(c: Color32) -> [f32; 3] {
    let lin = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (lin(c.r()), lin(c.g()), lin(c.b()));
    let l = 0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b;
    let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
    let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;
    let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// Linear sRGB of an OKLab colour (may fall outside 0…1).
pub fn linear_of(lab: [f32; 3]) -> [f32; 3] {
    let [ll, a, b] = lab;
    let l = ll + 0.396_337_78 * a + 0.215_803_76 * b;
    let m = ll - 0.105_561_346 * a - 0.063_854_17 * b;
    let s = ll - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l, m, s) = (l * l * l, m * m * m, s * s * s);
    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

/// The sRGB colour of linear sRGB, each channel held in range.
pub fn srgb_of(lin: [f32; 3]) -> Color32 {
    let enc = |v: f32| {
        let v = v.clamp(0.0, 1.0);
        let e = if v <= 0.003_130_8 {
            v * 12.92
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (e * 255.0).round().clamp(0.0, 255.0) as u8
    };
    super::color::of_rgb([enc(lin[0]), enc(lin[1]), enc(lin[2])])
}

/// Whether the screen can show a linear sRGB colour.
pub fn shows(lin: [f32; 3]) -> bool {
    lin.iter().all(|v| (-0.0005..=1.0005).contains(v))
}

/// OKLCH (lightness, chroma, hue in radians) of an sRGB colour.
pub fn oklch(c: Color32) -> [f32; 3] {
    let [l, a, b] = oklab(c);
    [l, a.hypot(b), b.atan2(a)]
}

/// The sRGB colour of OKLCH `(l, c, h)`, its chroma taken down in small steps until the
/// screen can show it (lightness and hue kept): what the desk's tokens are made with, as
/// `docs/round48/design/scripts/oklab.py` makes them.
pub fn fit(l: f32, c: f32, h: f32) -> Color32 {
    let (sin, cos) = h.sin_cos();
    let mut c = c.max(0.0);
    loop {
        let lin = linear_of([l, c * cos, c * sin]);
        if shows(lin) || c <= 0.0 {
            return srgb_of(lin);
        }
        c = (c - 0.0005).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_comes_back_the_same() {
        for rgb in [
            [0x2e, 0x38, 0x47],
            [0xeb, 0xb6, 0x4d],
            [0xff, 0xff, 0xff],
            [0, 0, 0],
            [0x24, 0x43, 0xa8],
            [0x7c, 0x50, 0x00],
        ] {
            let c = super::super::color::of_rgb(rgb);
            let [l, ch, h] = oklch(c);
            let back = fit(l, ch, h);
            for (a, b) in [(c.r(), back.r()), (c.g(), back.g()), (c.b(), back.b())] {
                assert!(a.abs_diff(b) <= 1, "{c:?} came back as {back:?}");
            }
        }
    }
}
