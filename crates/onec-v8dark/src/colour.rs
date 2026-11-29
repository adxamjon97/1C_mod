//! Colour model and the theme mapping: exact 1C colours first, then a lightness formula.

/// An sRGB colour with channels in `0.0..=1.0`, as cairo takes them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

/// Where a colour comes from: a drawing call, or a pixel of a bitmap.
#[derive(Clone, Copy, PartialEq)]
pub enum Source {
    Drawn,
    Bitmap,
}

impl Rgb {
    pub const fn new(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b }
    }

    pub fn from_hex(hex: u32) -> Self {
        let channel = |shift: u32| f64::from((hex >> shift) & 0xFF) / 255.0;
        Self::new(channel(16), channel(8), channel(0))
    }

    pub fn hex(self) -> u32 {
        let byte = |c: f64| (c.clamp(0.0, 1.0) * 255.0).round() as u32;
        byte(self.r) << 16 | byte(self.g) << 8 | byte(self.b)
    }

    fn max(self) -> f64 {
        self.r.max(self.g).max(self.b)
    }

    fn min(self) -> f64 {
        self.r.min(self.g).min(self.b)
    }

    /// The light yellow of Taxi: title bars and the default button.
    pub fn is_1c_yellow(self) -> bool {
        let Hsl { h, l, .. } = self.hsl();
        (45.0 / 360.0..62.0 / 360.0).contains(&h) && l > 0.6
    }

    /// Any shade of the default button's yellow: its gradient steps and its border.
    pub fn is_taxi_yellow_family(self) -> bool {
        let Hsl { h, s, l } = self.hsl();
        (40.0 / 360.0..64.0 / 360.0).contains(&h) && s > 0.4 && l > 0.3
    }

    /// Colourfulness that ignores lightness: pale beige has high HSL saturation but low chroma.
    pub fn chroma(self) -> f64 {
        self.max() - self.min()
    }

    /// Perceived brightness (Rec. 709 luma).
    pub fn luma(self) -> f64 {
        0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
    }

    pub fn hsl(self) -> Hsl {
        let (max, min) = (self.max(), self.min());
        let (l, d) = ((max + min) / 2.0, max - min);
        if d < 1e-9 {
            return Hsl { h: 0.0, s: 0.0, l };
        }
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let h = match max {
            m if m == self.r => (self.g - self.b) / d + if self.g < self.b { 6.0 } else { 0.0 },
            m if m == self.g => (self.b - self.r) / d + 2.0,
            _ => (self.r - self.g) / d + 4.0,
        };
        Hsl { h: h / 6.0, s, l }
    }
}

/// Hue, saturation, lightness, all in `0.0..=1.0`.
#[derive(Clone, Copy)]
pub struct Hsl {
    pub h: f64,
    pub s: f64,
    pub l: f64,
}

impl Hsl {
    pub fn rgb(self) -> Rgb {
        let Self { h, s, l } = self;
        if s < 1e-9 {
            return Rgb::new(l, l, l);
        }
        let q = if l < 0.5 {
            l * (1.0 + s)
        } else {
            l + s - l * s
        };
        let p = 2.0 * l - q;
        let channel = |t: f64| {
            let t = t.rem_euclid(1.0);
            match t {
                t if t < 1.0 / 6.0 => p + (q - p) * 6.0 * t,
                t if t < 0.5 => q,
                t if t < 2.0 / 3.0 => p + (q - p) * (2.0 / 3.0 - t) * 6.0,
                _ => p,
            }
        };
        Rgb::new(channel(h + 1.0 / 3.0), channel(h), channel(h - 1.0 / 3.0))
    }
}

/// A dark theme: exact replacements for known 1C colours plus the formula's parameters.
pub struct Theme {
    /// Hue (0..1) that greys and beiges are tinted with.
    pub hue: f64,
    pub grey_saturation: f64,
    /// Target lightness for white (`dark`) and for black (`light`).
    pub dark: f64,
    pub light: f64,
    pub exact: &'static [(u32, u32)],
}

/// Declares a theme: `theme!(NAME { hue: deg, grey_saturation: s, lightness: a..b, exact { from => to, ... } })`.
macro_rules! theme {
    ($name:ident {
        hue: $hue:expr,
        grey_saturation: $sat:expr,
        lightness: $dark:literal .. $light:literal,
        exact { $( $from:literal => $to:literal ),* $(,)? }
    }) => {
        pub const $name: Theme = Theme {
            hue: $hue / 360.0,
            grey_saturation: $sat,
            dark: $dark,
            light: $light,
            exact: &[ $( ($from, $to) ),* ],
        };
    };
}

// JetBrains New UI Dark. Exact colours were traced from the 8.5 Configurator and client.
theme!(JETBRAINS {
    hue: 225.0,
    grey_saturation: 0.06,
    lightness: 0.125 .. 0.84,
    exact {
        0xFFFFFF => 0x1E1F22, // editor and list background
        0xFAF9F3 => 0x2B2D30, // panels and menus
        0xF5F2DD => 0x2B2D30,
        0xF6F5F4 => 0x2B2D30,
        0xFCFAEB => 0x2B2D30,
        0xFAFBFC => 0x2B2D30,
        0xFDFDFD => 0x2B2D30,
        0xF8FAFC => 0x2B2D30,
        0x000000 => 0xCED0D6, // text
        0x413003 => 0xDFE1E5,
        0x594304 => 0xDFE1E5,
        0xC0C0C0 => 0x393B40, // borders
        0xCFCFCF => 0x393B40,
        0xCCCCCC => 0x393B40,
        0xBDB79B => 0x43454A,
        0xFF0000 => 0xCF8E6D, // BSL keywords and operators
        0x0000FF => 0x56A8F5, // identifiers
        0x963200 => 0xB3AE60, // preprocessor: #Область, #Если
        0x008000 => 0x7A7E85, // comments
        0x3E6178 => 0x2E436E, // selection
        0x51697A => 0x2E436E,
        0x6F92AA => 0x3574F0, // focus
        0xDEC000 => 0xD5B778,
    }
});

impl Theme {
    pub fn map(&self, c: Rgb, source: Source) -> Rgb {
        if let Some(&(_, to)) = self.exact.iter().find(|&&(from, _)| from == c.hex()) {
            return Rgb::from_hex(to);
        }
        let Hsl { h, s, l } = c.hsl();
        let inverted = self.dark + (1.0 - l) * (self.light - self.dark);
        let neutral = |l| Hsl {
            h: self.hue,
            s: self.grey_saturation,
            l,
        };
        let is_1c_yellow = c.is_1c_yellow();

        let out = match () {
            // greys and beiges: theme neutrals
            _ if c.chroma() < 0.25 => neutral(inverted),
            // bright fills inside bitmaps are decoration (Taxi's yellow title bar): plain panel
            _ if c.luma() > 0.6 && source == Source::Bitmap => neutral(0.17),
            // 1C's light yellow (Taxi title, default button): raised neutral, JetBrains has no yellow chrome
            _ if c.luma() > 0.6 && is_1c_yellow => neutral(0.24),
            // other bright fills (cyan banner, chart bars): a deep tone of the same hue, light text stays readable
            _ if c.luma() > 0.6 => Hsl {
                h,
                s: s.min(0.7),
                l: 0.32,
            },
            // accent text and lines: lighter, same hue
            _ => Hsl {
                h,
                s,
                l: inverted.max(0.66),
            },
        };
        out.rgb()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(hex: u32) -> u32 {
        JETBRAINS.map(Rgb::from_hex(hex), Source::Drawn).hex()
    }

    fn sum(hex: u32) -> u32 {
        (hex >> 16 & 0xFF) + (hex >> 8 & 0xFF) + (hex & 0xFF)
    }

    #[test]
    fn exact_table_wins() {
        assert_eq!(map(0xFFFFFF), 0x1E1F22);
        assert_eq!(map(0xFF0000), 0xCF8E6D);
        assert_eq!(map(0x0000FF), 0x56A8F5);
    }

    #[test]
    fn light_greys_and_beiges_become_dark() {
        for light in [0xD7D3BD, 0xEEEEEE, 0xE9E4CB] {
            assert!(
                sum(map(light)) < 3 * 0x50,
                "{light:06X} -> {:06X}",
                map(light)
            );
        }
    }

    #[test]
    fn dark_text_becomes_light() {
        for dark in [0x222222, 0x303030, 0x4C4C4C] {
            assert!(sum(map(dark)) > 3 * 0x90, "{dark:06X} -> {:06X}", map(dark));
        }
    }

    #[test]
    fn accents_keep_hue() {
        let red = map(0xE01010);
        assert!(red >> 16 & 0xFF > 0xC0 && (red >> 8 & 0xFF) < 0x80);
    }

    #[test]
    fn bitmap_bright_fill_is_neutral_and_orange_bar_keeps_hue() {
        let title = JETBRAINS.map(Rgb::from_hex(0xFFE680), Source::Bitmap).hex();
        assert!(sum(title) < 3 * 0x40);
        let bar = map(0xFFAA33);
        assert!(
            bar >> 16 & 0xFF > (bar & 0xFF) + 0x40,
            "orange stays orange: {bar:06X}"
        );
    }

    #[test]
    fn hsl_round_trip() {
        for hex in [0x123456, 0xABCDEF, 0x808080, 0xFF8000] {
            assert_eq!(Rgb::from_hex(hex).hsl().rgb().hex(), hex);
        }
    }
}
