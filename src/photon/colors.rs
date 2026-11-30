#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RGB {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl From<RGBA> for RGB {
    #[inline]
    fn from(value: RGBA) -> Self {
        Self {
            r: value.r,
            g: value.g,
            b: value.b,
        }
    }
}

impl From<HSLA> for RGB {
    fn from(value: HSLA) -> Self {
        Into::<RGBA>::into(value).into()
    }
}

impl From<RGB> for lightningcss::values::color::RGB {
    fn from(value: RGB) -> Self {
        Self {
            r: value.r as f32,
            g: value.g as f32,
            b: value.b as f32,
            alpha: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RGBA {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

impl From<RGB> for RGBA {
    #[inline]
    fn from(value: RGB) -> Self {
        Self {
            r: value.r,
            g: value.g,
            b: value.b,
            a: 1.0,
        }
    }
}

impl From<HSLA> for RGBA {
    #[inline]
    fn from(value: HSLA) -> Self {
        let h = value.h.rem_euclid(360.0);
        let s = value.s / 100.0;
        let l = value.l / 100.0;

        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = l - c / 2.0;

        let (r, g, b) = match h {
            h if h < 60.0 => (c, x, 0.0),
            h if h < 120.0 => (x, c, 0.0),
            h if h < 180.0 => (0.0, c, x),
            h if h < 240.0 => (0.0, x, c),
            h if h < 300.0 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };

        Self {
            r: ((r + m) * 255.0).round() as u8,
            g: ((g + m) * 255.0).round() as u8,
            b: ((b + m) * 255.0).round() as u8,
            a: value.a,
        }
    }
}

impl From<RGBA> for lightningcss::values::color::RGBA {
    #[inline]
    fn from(value: RGBA) -> Self {
        Self::new(value.r, value.g, value.b, value.a)
    }
}

impl From<lightningcss::values::color::RGBA> for RGBA {
    fn from(value: lightningcss::values::color::RGBA) -> Self {
        Self {
            r: value.red,
            g: value.green,
            b: value.blue,
            a: value.alpha_f32(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct HSLA {
    pub h: f32,
    pub s: f32,
    pub l: f32,
    pub a: f32,
}

impl From<RGB> for HSLA {
    fn from(value: RGB) -> Self {
        Into::<RGBA>::into(value).into()
    }
}

impl From<RGBA> for HSLA {
    #[inline]
    fn from(value: RGBA) -> Self {
        let r = value.r as f32 / 255.0;
        let g = value.g as f32 / 255.0;
        let b = value.b as f32 / 255.0;

        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;

        let light = (max + min) / 2.0;
        let sat = if delta == 0.0 {
            0.0
        } else {
            delta / (1.0 - (2.0 * light).abs())
        };

        let hue = if delta == 0.0 {
            0.0
        } else if max == r {
            60.0 * (((g - b) / delta) % 6.0)
        } else if max == g {
            60.0 * (((b - r) / delta) + 2.0)
        } else {
            60.0 * (((r - g) / delta) + 4.0)
        };

        Self {
            h: hue,
            s: sat as f32 * 100.0,
            l: light as f32 * 100.0,
            a: value.a,
        }
    }
}

impl From<HSLA> for lightningcss::values::color::HSL {
    fn from(value: HSLA) -> Self {
        Self {
            h: value.h,
            s: value.s,
            l: value.l,
            alpha: value.a,
        }
    }
}

impl From<HSLA> for gpui::Hsla {
    fn from(value: HSLA) -> Self {
        Self {
            h: value.h,
            s: value.s,
            l: value.l,
            a: value.a,
        }
    }
}
