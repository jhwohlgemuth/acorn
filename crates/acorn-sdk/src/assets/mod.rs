//! Images that ACORN's reports, presentations, browser and documentation share.
//!
//! The MIT license of this crate covers its code and the [`ACORN`] drawing. It does not cover the use of [`LEAF`],
//! [`ORNL_LOGO`], [`DOE_LOGO`] and [`DOE_LOGO_SMALL`], which belong to Oak Ridge National Laboratory and the U.S.
//! Department of Energy. Ask the owner before you show one, and do not suggest an endorsement.
use acorn_core::util::{MimeType, StringExt};
use alloc::{format, string::String};
use core::fmt;

/// The ACORN acorn.
pub const ACORN: Drawing = Drawing {
    alt: "ACORN acorn",
    fill: "#80350E",
    svg: include_str!("../../assets/acorn.svg"),
};
/// White logo of the U.S. Department of Energy, 1350 by 387 pixels, for print.
pub const DOE_LOGO: Raster = Raster {
    alt: "U.S. Department of Energy",
    bytes: include_bytes!("../../assets/doe.png"),
    mime: MimeType::Png,
};
/// [`DOE_LOGO`] at 335 by 96 pixels, for files that must stay small.
pub const DOE_LOGO_SMALL: Raster = Raster {
    alt: DOE_LOGO.alt,
    bytes: include_bytes!("../../assets/doe-small.png"),
    mime: MimeType::Png,
};
/// Leaf of Oak Ridge National Laboratory.
pub const LEAF: Drawing = Drawing {
    alt: "Oak Ridge National Laboratory leaf",
    fill: "#80350e",
    svg: include_str!("../../assets/leaf.svg"),
};
/// Two-line logo of Oak Ridge National Laboratory, stored in white.
pub const ORNL_LOGO: Drawing = Drawing {
    alt: "Oak Ridge National Laboratory",
    fill: "#FFFFFF",
    svg: include_str!("../../assets/ornl.svg"),
};
/// An opaque color, written as `#RRGGBB`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Color {
    red: u8,
    green: u8,
    blue: u8,
}
/// A drawing in one color, stored as SVG.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Drawing {
    alt: &'static str,
    fill: &'static str,
    svg: &'static str,
}
/// An image made of pixels.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Raster {
    alt: &'static str,
    bytes: &'static [u8],
    mime: MimeType,
}
impl Color {
    /// White.
    pub const WHITE: Self = Self::new(0xFF, 0xFF, 0xFF);
    /// Creates a color from its red, green and blue parts.
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }
}
impl fmt::Display for Color {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "#{:02X}{:02X}{:02X}", self.red, self.green, self.blue)
    }
}
impl Drawing {
    /// Text that describes the drawing to people who cannot see it.
    #[must_use]
    pub const fn alt(&self) -> &'static str {
        self.alt
    }
    /// The drawing as it is stored.
    #[must_use]
    pub const fn as_svg(&self) -> &'static str {
        self.svg
    }
    /// The bytes of the drawing as it is stored.
    #[must_use]
    pub const fn bytes(&self) -> &'static [u8] {
        self.svg.as_bytes()
    }
    /// File type of the drawing.
    #[must_use]
    pub const fn mime(&self) -> MimeType {
        MimeType::Svg
    }
    /// Writes the drawing in another color, with a label that screen readers announce.
    ///
    /// The label is escaped, so it can hold any text.
    ///
    /// # Examples
    /// ```rust
    /// use acorn_sdk::assets::{Color, ORNL_LOGO};
    ///
    /// let logo = ORNL_LOGO.to_svg(Color::new(0x00, 0x78, 0x33), "ORNL & partners");
    /// assert!(logo.contains("fill=\"#007833\"") && !logo.contains("#FFFFFF"));
    /// assert!(logo.contains("aria-label=\"ORNL &amp; partners\""));
    /// ```
    #[must_use]
    pub fn to_svg(&self, fill: Color, label: &str) -> String {
        let label = label.escape_html();
        self.svg
            .replace(&format!("fill=\"{}\"", self.fill), &format!("fill=\"{fill}\""))
            .replace(&format!("aria-label=\"{}\"", self.alt), &format!("aria-label=\"{label}\""))
            .replace(&format!("<title>{}</title>", self.alt), &format!("<title>{label}</title>"))
    }
}
impl Raster {
    /// Text that describes the image to people who cannot see it.
    #[must_use]
    pub const fn alt(&self) -> &'static str {
        self.alt
    }
    /// The bytes of the image file.
    #[must_use]
    pub const fn bytes(&self) -> &'static [u8] {
        self.bytes
    }
    /// File type of the image.
    #[must_use]
    pub fn mime(&self) -> MimeType {
        self.mime.clone()
    }
}

#[cfg(test)]
mod tests;
