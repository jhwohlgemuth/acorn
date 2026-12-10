//! Lossless, portable CZML 1.0 data types for authored time-dynamic scenes.
//!
//! This module represents source packets and values. It does not merge packets, interpolate samples, resolve references, fetch assets, or render a scene.
//! CesiumJS 1.146 requires the first packet to have `id: "document"` and a `version` whose major number is 1.
//! Validation enforces that rule.
//!
//! The public standard surface is [`Standard::Czml`](super::Standard::Czml), serialized as `czml`.
//! [`Standard::detect_value`](super::Standard::detect_value) classifies a JSON array whose first packet has `id: "document"` as CZML.
//! Only schema checks, JSON Schema export, and semantic diff are supported; crosswalks and formatting are not.
//! Field shapes follow czml-writer's schema at [`SCHEMA_REVISION`].
//!
//! # AGI extension graphics
//!
//! The six vendor graphics in czml-writer's `Schema/Extensions/AGI/` (`agi_conicSensor`, `agi_customPatternSensor`, `agi_rectangularSensor`,
//! `agi_groundElevationVolume`, `agi_fan`, and `agi_vector`) are intentionally not typed; open-source CesiumJS does not render them.
//! They decode into [`Packet`]'s extension map as untyped JSON and re-encode unchanged, so documents that use them round-trip losslessly,
//! but their contents are not validated. Type them only when a consumer needs them checked, and give each new [`Packet`] field
//! `#[serde(default)]` so absent properties are not reported as missing fields.
mod custom;
mod enums;
mod graphics;
mod macros;
mod material;
mod packet;
mod property;
mod reference;
mod time;
mod validate;
mod values;

pub use custom::CustomProperties;
pub use enums::{
    ArcTypeValue, ClassificationTypeValue, ClockRange, ClockStep, ColorBlendModeValue, CornerTypeValue, ExtrapolationType, HeightReferenceValue,
    HorizontalOriginValue, InterpolationAlgorithm, LabelStyleValue, PathModeValue, ReferenceFrame, ShadowModeValue, StripeOrientationValue,
    VerticalOriginValue,
};
pub use graphics::{
    Articulations, Billboard, Box, Corridor, Cylinder, Ellipse, Ellipsoid, Label, Model, NodeTransformation, NodeTransformations, OrderedMap, Path,
    Point, Polygon, Polyline, PolylineVolume, Rectangle, Tileset, Wall,
};
pub use material::{
    CheckerboardMaterial, GridMaterial, ImageMaterial, Material, PolylineArrowMaterial, PolylineDashMaterial, PolylineGlowMaterial, PolylineMaterial,
    PolylineOutlineMaterial, SolidColorMaterial, StripeMaterial,
};
pub use packet::{Clock, Document, Packet};
pub use property::{
    AlignedAxis, ArcType, Articulation, BackgroundPadding, Boolean, BoundingRectangle, BoxDimensions, ClassificationType, Color, ColorBlendMode,
    CornerType, CustomProperty, DistanceDisplayCondition, Double, DoubleList, EllipsoidRadii, EyeOffset, Font, HeightReference, HorizontalOrigin,
    Integer, LabelStyle, LineCount, LineOffset, LineThickness, NearFarScalar, Orientation, PathMode, PixelOffset, Position, PositionList,
    PositionListOfLists, PrimitiveValue, Property, PropertyForm, RectangleCoordinates, Repeat, Rotation, Scale, ShadowMode, Shape, String,
    StripeOrientation, Translation, Uri, VerticalOrigin, ViewFrom,
};
pub use reference::{Reference, VelocityReference};
pub use time::{SampleTime, Time, TimeInterval, TimeIntervalCollection};
pub use values::{
    BooleanValue, BoundingRectangleValue, Cartesian2ListValue, Cartesian2Value, Cartesian3ListOfListsValue, Cartesian3ListValue, Cartesian3Value,
    Cartesian3VelocityValue, CartographicDegreesListOfListsValue, CartographicDegreesListValue, CartographicDegreesValue,
    CartographicRadiansListOfListsValue, CartographicRadiansListValue, CartographicRadiansValue, CartographicRectangleDegreesValue,
    CartographicRectangleRadiansValue, DistanceDisplayConditionValue, DoubleListValue, DoubleValue, FixedValue, FlatList, FontValue,
    IntegerArrayValue, IntegerValue, ListOfLists, NearFarScalarValue, ReferenceListOfListsValue, ReferenceListValue, ReferenceValue, RgbaValue,
    RgbafValue, ScalarValue, SphericalListValue, SphericalValue, StringValue, UnitCartesian3ListValue, UnitCartesian3Value, UnitQuaternionValue,
    UnitSphericalListValue, UnitSphericalValue, UriValue,
};

/// CZML version modeled by this module.
pub const CZML_VERSION: &str = "1.0";
/// Pinned czml-writer prose revision used for interval and sample rules.
pub const PROSE_REVISION: &str = "017e7dc1616ae9c893d0b5d160b9f27146f6115c";
/// Pinned czml-writer schema revision used for field shapes.
pub const SCHEMA_REVISION: &str = "61cd1d5a890ad955da081250849b99c5fd238921";

#[cfg(test)]
mod tests;
