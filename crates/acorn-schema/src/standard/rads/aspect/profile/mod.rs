//! Levels of an ASPECT profile, and the shapes of the rose chart that shows them.
//!
//! PDF and PowerPoint exports, presentations and the browser workspace all draw the chart from here, so it looks the same everywhere.
use super::{AspectFramework, Maturity, SoftwarePortability};
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use derive_more::Display;
use strum::EnumIter;

/// Attribute of an ASPECT profile that has levels, in the order of the rose chart: clockwise from the lower right quarter.
#[derive(Clone, Copy, Debug, Display, EnumIter, Eq, PartialEq)]
pub enum AspectAttribute {
    /// How people and machines share the work; see [`Autonomy`](super::Autonomy).
    #[display("Autonomy")]
    Autonomy,
    /// How the technology interacts with its environment; see [`Motivity`](super::Motivity).
    #[display("Motivity")]
    Motivity,
    /// Where the technology can run; see [`SoftwarePortability`].
    #[display("Portability")]
    Portability,
    /// How proven the technology is; see [`Maturity`].
    #[display("Maturity")]
    Maturity,
}
/// Level of one ASPECT attribute.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AspectLevel {
    /// What has the level.
    pub attribute: AspectAttribute,
    /// What the level says about the technology, in a sentence.
    pub meaning: &'static str,
    /// Name of the level, such as `Prototype`.
    pub name: String,
    /// Place on the scale from 0 to [`AspectAttribute::HIGHEST`].
    pub score: u8,
    /// Technology readiness level that a maturity comes from.
    pub trl: Option<u8>,
}
impl AspectAttribute {
    /// Color of the disc that the quarters lie on.
    pub const DISC_COLOR: &str = "#e4e5e4";
    /// Radius of the disc. It is a fifth larger than a quarter at the highest level, so every chart has the same margin.
    pub const DISC_RADIUS: u8 = 120;
    /// Highest level of an attribute; technology readiness levels are grouped into the same number of steps.
    pub const HIGHEST: u8 = 5;
    /// SVG `viewBox` around the disc, whose center is the origin.
    pub const VIEW_BOX: &str = "-120 -120 240 240";
    /// Color of the attribute.
    pub const fn color(self) -> &'static str {
        match self {
            | Self::Autonomy => "#00b38f",
            | Self::Maturity => "#7dba00",
            | Self::Motivity => "#006ba6",
            | Self::Portability => "#00662c",
        }
    }
    /// Where its quarter lies: `1` to the right and `-1` to the left, then `1` below and `-1` above.
    pub const fn direction(self) -> (i64, i64) {
        match self {
            | Self::Autonomy => (1, 1),
            | Self::Maturity => (1, -1),
            | Self::Motivity => (-1, 1),
            | Self::Portability => (-1, -1),
        }
    }
    /// What the attribute tells about a technology.
    pub const fn meaning(self) -> &'static str {
        match self {
            | Self::Autonomy => "How people and machines share the work",
            | Self::Maturity => "How proven the technology is",
            | Self::Motivity => "How the technology interacts with its environment",
            | Self::Portability => "Where the technology can run",
        }
    }
    /// SVG path of its quarter circle for a level in tenths, so that averages can be drawn.
    ///
    /// The radius grows evenly with the level, so level 0 has no quarter to draw.
    /// ### Example
    /// ```rust
    /// use acorn_schema::standard::rads::aspect::AspectAttribute;
    ///
    /// assert_eq!(AspectAttribute::Autonomy.quarter(50).as_deref(), Some("M2 2H102A100 100 0 0 1 2 102Z"));
    /// assert_eq!(AspectAttribute::Maturity.quarter(0), None);
    /// ```
    pub fn quarter(self, tenths: u64) -> Option<String> {
        let radius = i64::try_from(tenths.saturating_mul(2)).unwrap_or(i64::MAX).min(100);
        let (right, below) = self.direction();
        let edge = radius.saturating_add(2);
        let (inner_x, inner_y) = (right.saturating_mul(2), below.saturating_mul(2));
        let (outer_x, outer_y) = (right.saturating_mul(edge), below.saturating_mul(edge));
        let clockwise = u8::from(right == below);
        (radius > 0).then(|| format!("M{inner_x} {inner_y}H{outer_x}A{radius} {radius} 0 0 {clockwise} {inner_x} {outer_y}Z"))
    }
    /// SVG path of the quarter of the disc that it lies on, which can be pointed at whatever the level is.
    /// ### Example
    /// ```rust
    /// use acorn_schema::standard::rads::aspect::AspectAttribute;
    ///
    /// assert_eq!(AspectAttribute::Maturity.sector(), "M0 0H120A120 120 0 0 0 0 -120Z");
    /// ```
    pub fn sector(self) -> String {
        let radius = i64::from(Self::DISC_RADIUS);
        let (right, below) = self.direction();
        let (x, y) = (right.saturating_mul(radius), below.saturating_mul(radius));
        let clockwise = u8::from(right == below);
        format!("M0 0H{x}A{radius} {radius} 0 0 {clockwise} 0 {y}Z")
    }
}
impl AspectFramework {
    /// Levels in the order of [`AspectAttribute`], without the attributes that are not stated.
    /// ### Example
    /// ```rust
    /// use acorn_schema::standard::rads::aspect::{AspectFramework, Motivity};
    /// use acorn_schema::TechnologyReadinessLevel;
    ///
    /// let aspect = AspectFramework::init()
    ///     .motivity(Motivity::Reactive)
    ///     .maturity(TechnologyReadinessLevel::Operational)
    ///     .build();
    /// let levels: Vec<String> = aspect.levels().iter().map(|level| level.to_string()).collect();
    /// assert_eq!(levels, ["Reactive (4 of 5)", "Prototype (4 of 5, TRL 7)"]);
    /// ```
    pub fn levels(&self) -> Vec<AspectLevel> {
        let level = |attribute, name: String, score, meaning| AspectLevel {
            attribute,
            meaning,
            name,
            score,
            trl: None,
        };
        let autonomy = self.autonomy.clone();
        let maturity = self.maturity.clone();
        let motivity = self.motivity.clone();
        let portability = self.portability.clone();
        let levels = [
            autonomy.map(|value| {
                let meaning = value.meaning();
                level(AspectAttribute::Autonomy, value.to_string(), value as u8, meaning)
            }),
            motivity.map(|value| {
                let meaning = value.meaning();
                level(AspectAttribute::Motivity, value.to_string(), value as u8, meaning)
            }),
            portability.map(|value| {
                let name = match value {
                    | SoftwarePortability::AutomatedInstaller => "Automated installer".to_string(),
                    | _ => value.to_string(),
                };
                let meaning = value.meaning();
                level(AspectAttribute::Portability, name, value as u8, meaning)
            }),
            maturity.map(|readiness| {
                let trl = Some(readiness.clone() as u8);
                let value = Maturity::from(readiness);
                let meaning = value.meaning();
                AspectLevel {
                    trl,
                    ..level(AspectAttribute::Maturity, value.to_string(), value as u8, meaning)
                }
            }),
        ];
        levels.into_iter().flatten().collect()
    }
    /// This profile with the levels that `assessed` states. Its other levels, data and computation stay.
    /// ### Example
    /// ```rust
    /// use acorn_schema::standard::rads::aspect::{AspectFramework, Motivity};
    /// use acorn_schema::TechnologyReadinessLevel;
    ///
    /// let stated = AspectFramework::init().motivity(Motivity::Inert).maturity(TechnologyReadinessLevel::Operational).build();
    /// let assessed = AspectFramework::init().motivity(Motivity::Reactive).build();
    /// let names: Vec<String> = stated.with_levels(&assessed).levels().into_iter().map(|level| level.name).collect();
    /// assert_eq!(names, ["Reactive", "Prototype"]);
    /// ```
    #[must_use]
    pub fn with_levels(self, assessed: &Self) -> Self {
        Self {
            autonomy: assessed.autonomy.clone().or(self.autonomy),
            maturity: assessed.maturity.clone().or(self.maturity),
            motivity: assessed.motivity.clone().or(self.motivity),
            portability: assessed.portability.clone().or(self.portability),
            ..self
        }
    }
}
impl core::fmt::Display for AspectLevel {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let trl = self.trl.map(|level| format!(", TRL {level}")).unwrap_or_default();
        write!(formatter, "{} ({} of {}{trl})", self.name, self.score, AspectAttribute::HIGHEST)
    }
}

#[cfg(test)]
mod tests;
