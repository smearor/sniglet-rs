//! The Sniglet typeface, embedded.
//!
//! [Sniglet](https://www.theleagueofmoveabletype.com/sniglet) by
//! Haley Fiege (The League of Moveable Type) ships as an
//! [`EmbeddedFont`] entry - a rounded, bubbly display face with a
//! playful-retro character. The font is licensed under the SIL
//! Open Font License 1.1 (`assets/FONT-LICENSE.txt`), upstream at
//! <https://github.com/theleagueof/sniglet>.

pub use smearor_commons_font::EmbeddedFont;
pub use smearor_commons_font::EmbeddedFonts;

/// `Sniglet-Regular.otf` - the single weight.
#[cfg(feature = "regular")]
pub const SNIGLET_REGULAR: EmbeddedFont = EmbeddedFont {
    name: "Sniglet-Regular.otf",
    bytes: include_bytes!("../assets/Sniglet-Regular.otf"),
};

/// The bundled Sniglet set - install with
/// `SNIGLET.install_app(app)`.
#[cfg(feature = "all")]
pub const SNIGLET: EmbeddedFonts = EmbeddedFonts::new(&[SNIGLET_REGULAR]);
