//! Widget color palette calculations (HSV to ARGB and opacity).
//!
//! Migrated from `WidgetPalette.kt`.

pub const DEFAULT_DEVICE_HUE: f32 = 190.0;
pub const DEFAULT_TASK_HUE: f32 = 42.0;

fn channel(value: f32) -> i32 {
    let raw = ((value * 255.0) + 0.5) as i32;
    raw.clamp(0, 255)
}

/// Mirrors `WidgetPalette.hsv`.
pub fn hsv(h: f32, s: f32, v: f32) -> i32 {
    let hue = ((h % 360.0) + 360.0) % 360.0;
    let c = v * s;
    let x = c * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let sector = (hue / 60.0) as i32;
    let (r, g, b) = match sector {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let argb: i32 = (0xFFu32 << 24 | (channel(r + m) as u32) << 16 | (channel(g + m) as u32) << 8
        | channel(b + m) as u32)
        as i32;
    argb
}

/// Mirrors `WidgetPalette.container`.
pub fn container(hue: f32, dark: bool) -> i32 {
    if dark {
        hsv(hue, 0.78, 0.38)
    } else {
        hsv(hue, 0.22, 0.98)
    }
}

/// Mirrors `WidgetPalette.onContainer`.
pub fn on_container(hue: f32, dark: bool) -> i32 {
    if dark {
        hsv(hue, 0.22, 0.98)
    } else {
        hsv(hue, 1.0, 0.25)
    }
}

/// Mirrors `WidgetPalette.withOpacity`.
pub fn with_opacity(color: i32, percent: i32) -> i32 {
    let clamped = percent.clamp(0, 100);
    (color & 0x00FF_FFFF) | ((clamped * 255 / 100) << 24)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_hits_primaries() {
        assert_eq!(0xFFFF0000u32 as i32, hsv(0.0, 1.0, 1.0));
        assert_eq!(0xFF00FF00u32 as i32, hsv(120.0, 1.0, 1.0));
        assert_eq!(0xFF0000FFu32 as i32, hsv(240.0, 1.0, 1.0));
        assert_eq!(0xFFFF0000u32 as i32, hsv(360.0, 1.0, 1.0));
        assert_eq!(0xFFFF0000u32 as i32, hsv(-360.0, 1.0, 1.0));
    }

    #[test]
    fn opacity_only_touches_alpha() {
        let red = 0xFFFF0000u32 as i32;
        assert_eq!(0x00FF0000, with_opacity(red, 0));
        assert_eq!(red, with_opacity(red, 100));
        assert_eq!(0x7FFF0000, with_opacity(red, 50));
        assert_eq!(red, with_opacity(red, 250));
        assert_eq!(0x00FF0000, with_opacity(red, -10));
    }

    fn luminance(color: i32) -> f64 {
        fn linear(color: i32, shift: i32) -> f64 {
            let c = ((color >> shift) & 0xFF) as f64 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linear(color, 16) + 0.7152 * linear(color, 8) + 0.0722 * linear(color, 0)
    }

    fn contrast(a: i32, b: i32) -> f64 {
        let la = luminance(a);
        let lb = luminance(b);
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    #[test]
    fn every_preset_keeps_readable_contrast() {
        for hue in [190.0, 42.0, 0.0, 25.0, 140.0, 215.0, 265.0, 330.0] {
            for dark in [false, true] {
                let ratio = contrast(container(hue, dark), on_container(hue, dark));
                assert!(
                    ratio >= 4.5,
                    "hue={hue} dark={dark} ratio={ratio}"
                );
            }
        }
    }
}
