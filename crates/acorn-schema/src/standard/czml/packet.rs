//! CZML packets, simulation clocks, and ordered documents.
use super::graphics::OrderedMap;
use super::{ClockRange, ClockStep, CustomProperties, Property, Time, TimeInterval, TimeIntervalCollection};
use acorn_core::prelude::alloc::{Box, String, Vec};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

/// Initial simulation clock settings on a document packet.
#[serde_with::skip_serializing_none]
#[derive(bon::Builder, Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Clock {
    /// Time interval spanned by the simulation clock.
    pub interval: Option<TimeInterval>,
    /// Current simulation time.
    pub current_time: Option<Time>,
    /// Rate of clock advancement.
    pub multiplier: Option<f64>,
    /// Behavior at the interval boundaries.
    pub range: Option<ClockRange>,
    /// Clock advancement mode.
    pub step: Option<ClockStep>,
}
/// A complete CZML JSON array in packet order.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Document(pub Vec<Packet>);
/// One CZML packet describing or updating an entity.
#[serde_with::skip_serializing_none]
#[derive(bon::Builder, Clone, Debug, eserde::Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Packet {
    /// availability field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub availability: Option<TimeIntervalCollection>,
    /// billboard field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub billboard: Option<Box<super::Billboard>>,
    /// box field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub r#box: Option<Box<super::Box>>,
    /// clock field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub clock: Option<Clock>,
    /// corridor field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub corridor: Option<Box<super::Corridor>>,
    /// cylinder field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub cylinder: Option<Box<super::Cylinder>>,
    /// delete field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub delete: Option<bool>,
    /// description field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub description: Option<Property<super::String>>,
    /// ellipse field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub ellipse: Option<Box<super::Ellipse>>,
    /// ellipsoid field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub ellipsoid: Option<Box<super::Ellipsoid>>,
    /// id field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub id: Option<String>,
    /// label field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub label: Option<Box<super::Label>>,
    /// model field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub model: Option<Box<super::Model>>,
    /// name field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub name: Option<String>,
    /// orientation field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub orientation: Option<Property<super::Orientation>>,
    /// parent field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub parent: Option<String>,
    /// path field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub path: Option<Box<super::Path>>,
    /// point field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub point: Option<Box<super::Point>>,
    /// polygon field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub polygon: Option<Box<super::Polygon>>,
    /// polyline field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub polyline: Option<Box<super::Polyline>>,
    /// polylineVolume field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub polyline_volume: Option<Box<super::PolylineVolume>>,
    /// position field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub position: Option<Property<super::Position>>,
    /// properties field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub properties: Option<CustomProperties>,
    /// rectangle field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub rectangle: Option<Box<super::Rectangle>>,
    /// tileset field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub tileset: Option<Box<super::Tileset>>,
    /// version field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub version: Option<String>,
    /// viewFrom field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub view_from: Option<Property<super::ViewFrom>>,
    /// wall field of this packet.
    #[serde(default)]
    #[eserde(compat)]
    pub wall: Option<Box<super::Wall>>,
    /// Unknown top-level properties retained in source order.
    #[serde(default, flatten)]
    #[eserde(compat)]
    pub extensions: OrderedMap<serde_json::Value>,
}
impl<'de> eserde::EDeserialize<'de> for Document {
    fn deserialize_for_errors<D: Deserializer<'de>>(deserializer: D) -> Result<(), ()> {
        <Vec<Packet> as eserde::EDeserialize>::deserialize_for_errors(deserializer)
    }
}
