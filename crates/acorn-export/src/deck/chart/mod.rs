//! Charts: a few labelled amounts, written as the table that the chart plugin draws from and that stands in for it, or as
//! the rose of an ASPECT profile.
use super::Run;
use crate::util::constants::MAX_CHART_ROWS;
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::time::Hours;
use acorn_schema::standard::rads::aspect::AspectAttribute;
use alloc::collections::BTreeMap;
use core::cmp::Reverse;
use derive_more::Display;

/// How amounts are drawn; bars and columns have the name the chart plugin gives them.
#[derive(Clone, Copy, Debug, Display, Eq, PartialEq)]
pub enum ChartKind {
    /// Lying bars, for categories with long names.
    #[display("bar")]
    Bar,
    /// Standing columns, for categories that have an order.
    #[display("column")]
    Column,
    /// Quarter circles on a disc, for the levels of an ASPECT profile.
    #[display("rose")]
    Rose,
}
/// One amount of a chart.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Amount {
    /// Category.
    pub label: String,
    /// Tenths of the unit, so amounts compare exactly.
    pub tenths: u64,
}
/// Amounts of one measure by category.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Chart {
    /// Amounts in the order they are shown.
    pub amounts: Vec<Amount>,
    /// How they are drawn.
    pub kind: ChartKind,
    /// What is measured by what, such as `Projects by status`; read aloud with the chart.
    pub label: String,
}
/// What one row of a table says about the levels its rose draws.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Profile {
    /// Cells after the rose.
    pub cells: Vec<Vec<Run>>,
    /// Levels to draw.
    pub chart: Chart,
}
impl Amount {
    /// A number of things.
    pub fn count(label: impl Into<String>, count: usize) -> Self {
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        Self {
            label: label.into(),
            tenths: count.saturating_mul(10),
        }
    }
    /// Average of levels, to a tenth; zero when there are none.
    /// ### Example
    /// ```rust
    /// use acorn_export::deck::Amount;
    ///
    /// assert_eq!(Amount::average("Autonomy", &[1, 2, 2]).text(), "1.7");
    /// ```
    pub fn average(label: impl Into<String>, levels: &[u8]) -> Self {
        let count = u64::try_from(levels.len()).unwrap_or(u64::MAX).max(1);
        let sum: u64 = levels.iter().copied().map(u64::from).sum();
        Self {
            label: label.into(),
            tenths: sum.saturating_mul(10).saturating_add(count.div_euclid(2)).div_euclid(count),
        }
    }
    /// Working hours, to a tenth.
    pub fn hours(label: impl Into<String>, hours: Hours) -> Self {
        let text = format!("{:.1}", hours.get().max(0.0)).replace('.', "");
        Self {
            label: label.into(),
            tenths: text.parse().unwrap_or_default(),
        }
    }
    /// The amount as a number, without a needless fraction.
    /// ### Example
    /// ```rust
    /// use acorn_export::deck::Amount;
    ///
    /// assert_eq!(Amount { label: "A".to_string(), tenths: 125 }.text(), "12.5");
    /// assert_eq!(Amount::count("B", 7).text(), "7");
    /// ```
    pub fn text(&self) -> String {
        let whole = self.tenths.div_euclid(10);
        match self.tenths.rem_euclid(10) {
            | 0 => whole.to_string(),
            | tenth => format!("{whole}.{tenth}"),
        }
    }
}
impl Chart {
    /// A chart of amounts in the given order, when there are at least two to compare.
    pub fn new(kind: ChartKind, label: impl Into<String>, amounts: impl IntoIterator<Item = Amount>) -> Option<Self> {
        let amounts: Vec<Amount> = amounts.into_iter().filter(|amount| amount.tenths > 0).take(MAX_CHART_ROWS).collect();
        let label = label.into();
        (amounts.len() > 1).then_some(Self { amounts, kind, label })
    }
    /// Count how often each name occurs, the most frequent first; the rarest are left out when there are many.
    pub fn tally(label: impl Into<String>, names: impl IntoIterator<Item = String>) -> Option<Self> {
        let counts = names.into_iter().fold(BTreeMap::<String, usize>::new(), |mut counts, name| {
            let count = counts.entry(name).or_default();
            *count = count.saturating_add(1);
            counts
        });
        let mut amounts: Vec<Amount> = counts.into_iter().map(|(name, count)| Amount::count(name, count)).collect();
        amounts.sort_by_key(|amount| Reverse(amount.tenths));
        Self::new(ChartKind::Bar, label, amounts)
    }
    /// Levels of an ASPECT profile, when there are any; level 0 keeps its name and place, unlike a count of nothing, though its quarter is empty.
    pub fn rose(label: impl Into<String>, amounts: impl IntoIterator<Item = Amount>) -> Option<Self> {
        let amounts: Vec<Amount> = amounts.into_iter().take(MAX_CHART_ROWS).collect();
        let label = label.into();
        (!amounts.is_empty()).then_some(Self {
            amounts,
            kind: ChartKind::Rose,
            label,
        })
    }
    /// How large an amount is beside the largest, or beside the highest level of a rose, in percent.
    pub(super) fn share(&self, amount: &Amount) -> u64 {
        let largest = || self.amounts.iter().map(|amount| amount.tenths).max().unwrap_or(1).max(1);
        let most = match self.kind {
            | ChartKind::Rose => u64::from(AspectAttribute::HIGHEST).saturating_mul(10),
            | ChartKind::Bar | ChartKind::Column => largest(),
        };
        amount.tenths.saturating_mul(100).div_euclid(most)
    }
    /// The chart in words.
    pub fn text(&self) -> String {
        let amounts = self.amounts.iter().map(|amount| format!("{}: {}", amount.label, amount.text()));
        amounts.collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
mod tests;
