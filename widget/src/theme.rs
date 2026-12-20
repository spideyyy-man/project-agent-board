use rune::{Color, HelpLook, TextStyle};

/// Converts an 8-bit sRGB channel (CSS hex byte) into linear light for `rune::Color`.
/// Uses the exact IEC 61966-2-1 sRGB transfer table at compile time (zero runtime cost).
const fn srgb_u8(v: u8) -> f32 {
    let c = v as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        // Exact ((c + 0.055)/1.055)^2.4 = x^2 * x^0.4.
        // Solve y^5 = x^2 with Newton-Raphson starting from y = 1.0 (monotone convergence for all x in (0, 1]).
        let x = (c + 0.055) / 1.055;
        let x2 = x * x;
        let mut y = 1.0_f32;
        let mut i = 0;
        while i < 12 {
            let y4 = y * y * y * y;
            y = (4.0 * y + x2 / y4) * 0.2;
            i += 1;
        }
        x2 * y
    }
}

pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
    rgba(r, g, b, 1.0)
}

pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color {
        r: srgb_u8(r),
        g: srgb_u8(g),
        b: srgb_u8(b),
        a,
    }
}

// Exact 2026 graphite + cool-blue palette aligned with frontend/src/styles.css (decoded to linear sRGB).
pub const BG: Color = rgba(0x09, 0x0b, 0x10, 0.985);
pub const SURFACE: Color = rgb(0x11, 0x17, 0x21);
pub const CARD: Color = rgb(0x14, 0x19, 0x23);
pub const CARD_SOFT: Color = rgb(0x18, 0x20, 0x2d);
pub const INPUT_BG: Color = rgb(0x0c, 0x10, 0x17);

pub const BORDER: Color = rgb(0x25, 0x2f, 0x3d);
pub const BORDER_STRONG: Color = rgb(0x34, 0x40, 0x52);

pub const ACCENT: Color = rgb(0x7a, 0xa7, 0xff);
pub const ACCENT_LIGHT: Color = rgb(0x9a, 0xba, 0xff);
pub const BTN_PRIMARY: Color = rgb(0x91, 0xb5, 0xff);
pub const BRAND_TOP: Color = rgb(0x63, 0x95, 0xff);
pub const BRAND_BOT: Color = rgb(0x35, 0x67, 0xd8);

pub const GREEN: Color = rgb(0x61, 0xd6, 0xae);
pub const AMBER: Color = rgb(0xe8, 0xbd, 0x72);
pub const SKY: Color = rgb(0x81, 0xc9, 0xf5);
pub const RED: Color = rgb(0xf1, 0x8b, 0x91);

pub const TEXT: Color = rgb(0xf3, 0xf6, 0xfb);
pub const TEXT_SEC: Color = rgb(0xaa, 0xb5, 0xc5);
pub const MUTED: Color = rgb(0x74, 0x81, 0x96);
pub const INK: Color = rgb(0x07, 0x10, 0x1e);

pub fn alpha(color: Color, a: f32) -> Color {
    Color {
        r: color.r,
        g: color.g,
        b: color.b,
        a,
    }
}

pub fn white(a: f32) -> Color {
    Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a,
    }
}

pub fn title_style() -> TextStyle {
    TextStyle::new(14.5, 700.0)
}
pub fn sub_style() -> TextStyle {
    TextStyle::new(10.5, 500.0)
}
pub fn section_style() -> TextStyle {
    TextStyle::new(9.5, 750.0)
}
pub fn row_style() -> TextStyle {
    TextStyle::new(12.5, 600.0)
}
pub fn agent_style() -> TextStyle {
    TextStyle::new(11.5, 580.0)
}
pub fn small_style() -> TextStyle {
    TextStyle::new(10.5, 500.0)
}
pub fn chip_style() -> TextStyle {
    TextStyle::new(10.0, 620.0)
}
pub fn btn_style() -> TextStyle {
    TextStyle::new(11.5, 680.0)
}
pub fn input_style() -> TextStyle {
    TextStyle::new(12.5, 450.0)
}
pub fn badge_style() -> TextStyle {
    TextStyle::new(15.0, 800.0)
}
pub fn timer_style() -> TextStyle {
    TextStyle::new(11.5, 720.0)
}

pub fn tooltip_look() -> HelpLook {
    HelpLook::system(true)
        .fill(CARD_SOFT)
        .ink(TEXT)
        .ring(1.0, BORDER_STRONG)
        .radius(7.0)
        .padding(7.0, 4.0)
        .font(small_style())
        .delay(0.35)
}

#[cfg(test)]
mod tests {
    use super::srgb_u8;

    #[test]
    fn srgb_decode_matches_iec_formula() {
        for v in 0u8..=255u8 {
            let c = v as f32 / 255.0;
            let expected = if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            };
            assert!(
                (srgb_u8(v) - expected).abs() < 1e-6,
                "mismatch for {}: got {}, expected {}",
                v,
                srgb_u8(v),
                expected
            );
        }
    }
}
