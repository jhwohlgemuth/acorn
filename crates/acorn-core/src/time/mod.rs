//! Portable, unit-safe temporal values
use alloc::string::String;
use core::{iter::Sum, num::TryFromIntError, ops::Add, time::Duration};
use derive_more::Display;
use jiff::{civil::Date, SignedDuration};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Common behavior for non-negative time quantities backed by `u64`.
pub trait UnitOfTime: Copy {
    /// Construct a time quantity from its underlying unit count.
    fn new(value: u64) -> Self;
    /// Return the underlying unit count.
    fn get(self) -> u64;
    /// Return whether this time quantity is zero.
    fn is_zero(self) -> bool {
        self.get() == 0
    }
}
/// A short report date with either a day and month or a whole month.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Day {
    /// A specific day of a month.
    Date {
        /// One-based day of the month.
        day: u8,
        /// Month containing the day.
        month: Month,
    },
    /// A whole month.
    Month(Month),
}
/// A calendar month parsed from a three-letter abbreviation.
#[derive(Clone, Copy, Debug, Display, Eq, PartialEq)]
pub enum Month {
    /// January.
    #[display("JAN")]
    Jan,
    /// February.
    #[display("FEB")]
    Feb,
    /// March.
    #[display("MAR")]
    Mar,
    /// April.
    #[display("APR")]
    Apr,
    /// May.
    #[display("MAY")]
    May,
    /// June.
    #[display("JUN")]
    Jun,
    /// July.
    #[display("JUL")]
    Jul,
    /// August.
    #[display("AUG")]
    Aug,
    /// September.
    #[display("SEP")]
    Sep,
    /// October.
    #[display("OCT")]
    Oct,
    /// November.
    #[display("NOV")]
    Nov,
    /// December.
    #[display("DEC")]
    Dec,
    /// Unrecognized abbreviation.
    #[display("UNKNOWN")]
    Unknown,
}
/// Non-negative, finite hour quantity that may be fractional, such as a 90-minute work estimate.
///
/// Construct values with [`Hours::new`] or [`Hours::parse`]; both reject negative, infinite, and NaN values.
#[derive(Clone, Copy, Debug, Default, Deserialize, Display, JsonSchema, PartialEq, PartialOrd, Serialize)]
#[display("{_0}")]
#[serde(transparent)]
pub struct Hours(f64);
/// Non-negative millisecond quantity used at serialized duration and timestamp boundaries.
#[derive(Clone, Copy, Debug, Default, Deserialize, Display, Eq, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[display("{_0}")]
#[serde(transparent)]
pub struct Milliseconds(u64);
/// Non-negative microsecond quantity used at serialized duration boundaries.
#[derive(Clone, Copy, Debug, Default, Deserialize, Display, Eq, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[display("{_0}")]
#[serde(transparent)]
pub struct Microseconds(u64);
/// Non-negative nanosecond quantity used at serialized duration boundaries.
#[derive(Clone, Copy, Debug, Default, Deserialize, Display, Eq, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[display("{_0}")]
#[serde(transparent)]
pub struct Nanoseconds(u64);
/// Non-negative minute quantity.
#[derive(Clone, Copy, Debug, Default, Deserialize, Display, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[display("{_0}")]
#[serde(transparent)]
pub struct Minutes(u64);
/// Non-negative second quantity used at serialized duration boundaries.
#[derive(Clone, Copy, Debug, Default, Deserialize, Display, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[display("{_0}")]
#[serde(transparent)]
pub struct Seconds(u64);
impl Day {
    /// Parse a case-insensitive `DDMMM` day or `MMM` month abbreviation.
    pub fn parse(value: &str) -> Option<Self> {
        match value.as_bytes() {
            | [_, _, _] => {
                let month = Month::from(value);
                u8::try_from(month).ok().map(|_| Self::Month(month))
            }
            | [day_tens, day_ones, _, _, _] if day_tens.is_ascii_digit() && day_ones.is_ascii_digit() => {
                let day = value.get(0..2).and_then(|value| value.parse::<u8>().ok());
                day.zip(value.get(2..5).map(Month::from))
                    .filter(|(_, month)| u8::try_from(*month).is_ok())
                    .map(|(day, month)| Self::Date { day, month })
            }
            | _ => None,
        }
    }
    /// Resolve the dates used for a short report's lower and upper bounds.
    pub fn bounds(self, year: i16) -> Option<(Date, Date)> {
        let (day, month) = match self {
            | Self::Date { day, month } => (day, month),
            | Self::Month(month) => (1, month),
        };
        u8::try_from(month).ok().and_then(|month| {
            Date::new(year, month as i8, day as i8).ok().and_then(|start| {
                let end = match self {
                    | Self::Date { .. } => Some(start),
                    | Self::Month(_) if month == 12 => year.checked_add(1).and_then(|year| Date::new(year, 1, 1).ok()),
                    | Self::Month(_) => month.checked_add(1).and_then(|next_month| Date::new(year, next_month as i8, 1).ok()),
                };
                end.map(|end| (start, end))
            })
        })
    }
}
impl From<&str> for Month {
    fn from(value: &str) -> Self {
        match value {
            | value if value.eq_ignore_ascii_case("JAN") => Self::Jan,
            | value if value.eq_ignore_ascii_case("FEB") => Self::Feb,
            | value if value.eq_ignore_ascii_case("MAR") => Self::Mar,
            | value if value.eq_ignore_ascii_case("APR") => Self::Apr,
            | value if value.eq_ignore_ascii_case("MAY") => Self::May,
            | value if value.eq_ignore_ascii_case("JUN") => Self::Jun,
            | value if value.eq_ignore_ascii_case("JUL") => Self::Jul,
            | value if value.eq_ignore_ascii_case("AUG") => Self::Aug,
            | value if value.eq_ignore_ascii_case("SEP") => Self::Sep,
            | value if value.eq_ignore_ascii_case("OCT") => Self::Oct,
            | value if value.eq_ignore_ascii_case("NOV") => Self::Nov,
            | value if value.eq_ignore_ascii_case("DEC") => Self::Dec,
            | _ => Self::Unknown,
        }
    }
}
impl TryFrom<u8> for Month {
    type Error = &'static str;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            | 1 => Ok(Self::Jan),
            | 2 => Ok(Self::Feb),
            | 3 => Ok(Self::Mar),
            | 4 => Ok(Self::Apr),
            | 5 => Ok(Self::May),
            | 6 => Ok(Self::Jun),
            | 7 => Ok(Self::Jul),
            | 8 => Ok(Self::Aug),
            | 9 => Ok(Self::Sep),
            | 10 => Ok(Self::Oct),
            | 11 => Ok(Self::Nov),
            | 12 => Ok(Self::Dec),
            | _ => Err("month number must be between 1 and 12"),
        }
    }
}
impl From<Milliseconds> for Duration {
    fn from(value: Milliseconds) -> Self {
        Self::from_millis(value.get())
    }
}
impl From<Microseconds> for Duration {
    fn from(value: Microseconds) -> Self {
        Self::from_micros(value.get())
    }
}
impl From<Nanoseconds> for Duration {
    fn from(value: Nanoseconds) -> Self {
        Self::from_nanos(value.get())
    }
}
impl From<Seconds> for Duration {
    fn from(value: Seconds) -> Self {
        Self::from_secs(value.get())
    }
}
impl From<Seconds> for Milliseconds {
    fn from(value: Seconds) -> Self {
        Self::new(value.get().saturating_mul(1_000))
    }
}
impl From<Milliseconds> for Microseconds {
    fn from(value: Milliseconds) -> Self {
        Self::new(value.get().saturating_mul(1_000))
    }
}
impl From<Microseconds> for Milliseconds {
    fn from(value: Microseconds) -> Self {
        Self::new(value.get() / 1_000)
    }
}
impl From<Microseconds> for Nanoseconds {
    fn from(value: Microseconds) -> Self {
        Self::new(value.get().saturating_mul(1_000))
    }
}
impl From<Nanoseconds> for Microseconds {
    fn from(value: Nanoseconds) -> Self {
        Self::new(value.get() / 1_000)
    }
}
impl From<u64> for Milliseconds {
    fn from(value: u64) -> Self {
        Self::new(value)
    }
}
impl TryFrom<SignedDuration> for Milliseconds {
    type Error = TryFromIntError;
    fn try_from(value: SignedDuration) -> Result<Self, Self::Error> {
        u64::try_from(value.as_millis()).map(Self)
    }
}
impl UnitOfTime for Milliseconds {
    fn new(value: u64) -> Self {
        Self(value)
    }
    fn get(self) -> u64 {
        self.0
    }
}
impl From<u64> for Microseconds {
    fn from(value: u64) -> Self {
        Self::new(value)
    }
}
impl UnitOfTime for Microseconds {
    fn new(value: u64) -> Self {
        Self(value)
    }
    fn get(self) -> u64 {
        self.0
    }
}
impl From<u64> for Nanoseconds {
    fn from(value: u64) -> Self {
        Self::new(value)
    }
}
impl UnitOfTime for Nanoseconds {
    fn new(value: u64) -> Self {
        Self(value)
    }
    fn get(self) -> u64 {
        self.0
    }
}
impl Add for Hours {
    type Output = Self;
    /// Saturating addition; see [`Hours::saturating_add`].
    fn add(self, other: Self) -> Self {
        self.saturating_add(other)
    }
}
impl From<Minutes> for Hours {
    fn from(value: Minutes) -> Self {
        Self::saturating(value.get() as f64 / 60.0)
    }
}
impl Hours {
    /// Return the hour count.
    pub const fn get(self) -> f64 {
        self.0
    }
    /// Whether this quantity is a usable positive budget.
    pub fn is_positive(self) -> bool {
        self.0 > 0.0
    }
    /// Construct a non-negative, finite hour quantity.
    /// ### Example
    /// ```rust
    /// use acorn_core::time::Hours;
    ///
    /// assert_eq!(Hours::new(1.5).map(Hours::get), Some(1.5));
    /// assert_eq!(Hours::new(-1.0), None);
    /// assert_eq!(Hours::new(f64::NAN), None);
    /// ```
    pub fn new(value: f64) -> Option<Self> {
        (value.is_finite() && value >= 0.0).then_some(Self(value))
    }
    /// Parse a written duration such as `5 hours`, `up to 5 active hours`, `3-4 hrs`, `~2h`, or `90 minutes`.
    ///
    /// A range resolves to its upper bound and values too large to represent saturate at [`f64::MAX`] hours.
    /// Bare numbers without a unit are rejected.
    /// ### Example
    /// ```rust
    /// use acorn_core::time::Hours;
    ///
    /// assert_eq!(Hours::parse("5 active hours maximum").map(Hours::get), Some(5.0));
    /// assert_eq!(Hours::parse("3-4 hours").map(Hours::get), Some(4.0));
    /// assert_eq!(Hours::parse("90 minutes").map(Hours::get), Some(1.5));
    /// assert_eq!(Hours::parse("5"), None);
    /// ```
    pub fn parse(value: &str) -> Option<Self> {
        let lowered = value.trim().to_lowercase();
        let unprefixed = ["up to ", "at most ", "maximum ", "max. ", "max ", "~", "≤"]
            .iter()
            .find_map(|prefix| lowered.strip_prefix(prefix))
            .unwrap_or(&lowered)
            .trim_start();
        let (lower, rest) = leading_number(unprefixed);
        let ranged = rest.trim_start().strip_prefix(['-', '–']).map(|upper| leading_number(upper.trim_start()));
        let (upper, tail) = match ranged {
            | Some((Some(upper), tail)) => (Some(upper), tail),
            | Some((None, _)) | None => (lower, rest),
        };
        let qualified = tail.trim_start();
        let unqualified = ["active ", "agent "]
            .iter()
            .find_map(|word| qualified.strip_prefix(word))
            .unwrap_or(qualified);
        let unit: String = unqualified.chars().take_while(char::is_ascii_alphabetic).collect();
        let divisor = match unit.as_str() {
            | "h" | "hr" | "hrs" | "hour" | "hours" => Some(1.0),
            | "m" | "min" | "mins" | "minute" | "minutes" => Some(60.0),
            | _ => None,
        };
        lower
            .zip(upper)
            .zip(divisor)
            .map(|((lower, upper), divisor)| Self::saturating(lower.max(upper) / divisor))
    }
    /// Clamp to `0.0..=f64::MAX`, mapping NaN to zero.
    fn saturating(value: f64) -> Self {
        match value.is_nan() {
            | true => Self(0.0),
            | false => Self(value.clamp(0.0, f64::MAX)),
        }
    }
    /// Round to a tenth of an hour, which is how estimates are shown.
    /// ### Example
    /// ```rust
    /// use acorn_core::time::Hours;
    ///
    /// assert_eq!(Hours::new(2.0 / 3.0).map(|hours| hours.rounded().to_string()).as_deref(), Some("0.7"));
    /// assert_eq!(Hours::new(5.0).map(|hours| hours.rounded().to_string()).as_deref(), Some("5"));
    /// ```
    pub fn rounded(self) -> Self {
        let tenths = (self.0 * 10.0).round();
        if tenths.is_finite() {
            Self(tenths / 10.0)
        } else {
            self
        }
    }
    /// Add two quantities, saturating at [`f64::MAX`] hours instead of overflowing to infinity.
    /// ### Example
    /// ```rust
    /// use acorn_core::time::Hours;
    ///
    /// let most = Hours::new(f64::MAX).unwrap_or_default();
    /// assert_eq!(most.saturating_add(most).get(), f64::MAX);
    /// ```
    pub fn saturating_add(self, other: Self) -> Self {
        Self::saturating(self.0 + other.0)
    }
}
impl Sum for Hours {
    fn sum<I: Iterator<Item = Self>>(values: I) -> Self {
        values.fold(Self::default(), Add::add)
    }
}
impl From<Milliseconds> for Seconds {
    fn from(value: Milliseconds) -> Self {
        Self::new(value.get() / 1_000)
    }
}
impl From<Minutes> for Seconds {
    fn from(value: Minutes) -> Self {
        Self::new(value.get().saturating_mul(60))
    }
}
impl From<u64> for Seconds {
    fn from(value: u64) -> Self {
        Self::new(value)
    }
}
impl TryFrom<SignedDuration> for Seconds {
    type Error = TryFromIntError;
    fn try_from(value: SignedDuration) -> Result<Self, Self::Error> {
        u64::try_from(if value.is_negative() { -1 } else { value.as_secs() }).map(Self)
    }
}
impl From<Minutes> for Duration {
    fn from(value: Minutes) -> Self {
        Duration::from_secs(Seconds::from(value).get())
    }
}
impl From<u64> for Minutes {
    fn from(value: u64) -> Self {
        Self::new(value)
    }
}
impl UnitOfTime for Minutes {
    fn new(value: u64) -> Self {
        Self(value)
    }
    fn get(self) -> u64 {
        self.0
    }
}
impl UnitOfTime for Seconds {
    fn new(value: u64) -> Self {
        Self(value)
    }
    fn get(self) -> u64 {
        self.0
    }
}
impl From<Milliseconds> for u64 {
    fn from(value: Milliseconds) -> Self {
        value.get()
    }
}
impl From<Microseconds> for u64 {
    fn from(value: Microseconds) -> Self {
        value.get()
    }
}
impl From<Nanoseconds> for u64 {
    fn from(value: Nanoseconds) -> Self {
        value.get()
    }
}
impl From<Minutes> for u64 {
    fn from(value: Minutes) -> Self {
        value.get()
    }
}
impl From<Seconds> for u64 {
    fn from(value: Seconds) -> Self {
        value.get()
    }
}
impl TryFrom<Month> for u8 {
    type Error = &'static str;
    fn try_from(value: Month) -> Result<Self, Self::Error> {
        match value {
            | Month::Jan => Ok(1),
            | Month::Feb => Ok(2),
            | Month::Mar => Ok(3),
            | Month::Apr => Ok(4),
            | Month::May => Ok(5),
            | Month::Jun => Ok(6),
            | Month::Jul => Ok(7),
            | Month::Aug => Ok(8),
            | Month::Sep => Ok(9),
            | Month::Oct => Ok(10),
            | Month::Nov => Ok(11),
            | Month::Dec => Ok(12),
            | Month::Unknown => Err("unrecognized month"),
        }
    }
}
fn leading_number(text: &str) -> (Option<f64>, &str) {
    let length = text
        .chars()
        .take_while(|character| character.is_ascii_digit() || *character == '.')
        .count();
    let digits = text.get(..length).unwrap_or_default();
    (digits.parse::<f64>().ok(), text.get(length..).unwrap_or_default())
}

#[cfg(test)]
mod tests;
