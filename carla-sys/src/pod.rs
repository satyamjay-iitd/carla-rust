//! Plain-data C++ types, mirrored as `#[repr(C)]` Rust structs.
//!
//! cxx passes these by value (`cxx::kind::Trivial`), so each struct here must
//! match its C++ type field for field. `layout_tests` in `ffi/types.rs` checks
//! size and alignment against the C++ compiler; field order is checked by the
//! C++ wrappers' own `static_assert(offsetof(...))`s for the `Ffi*` types.

use crate::ffi::types::FfiRpcLightGroup;
use cxx::{ExternType, kind::Trivial, type_id};

macro_rules! trivial {
    ($($ty:ident => $cxx:literal),* $(,)?) => {
        $(
            unsafe impl ExternType for $ty {
                type Id = type_id!($cxx);
                type Kind = Trivial;
            }
        )*
    };
}

/// A C++ enum whose variant values differ between CARLA versions, which cxx's
/// shared enums can't express: a transparent wrapper of the underlying integer
/// with one associated constant per variant, which is also how cxx represents
/// shared enums (so `CityObjectLabel::Car` and `match` on constants work alike).
macro_rules! versioned_enum {
    (
        $(#[$meta:meta])*
        $name:ident($repr:ty) => $cxx:literal {
            $($(#[$vmeta:meta])* $variant:ident = $value:expr,)*
        }
    ) => {
        $(#[$meta])*
        #[repr(transparent)]
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name {
            pub repr: $repr,
        }

        #[allow(non_upper_case_globals)]
        impl $name {
            $($(#[$vmeta])* pub const $variant: Self = Self { repr: $value };)*
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                $($(#[$vmeta])* if *self == Self::$variant {
                    return f.write_str(stringify!($variant));
                })*
                write!(f, "{}({})", stringify!($name), self.repr)
            }
        }

        trivial! { $name => $cxx }
    };
}

versioned_enum! {
    /// `carla::rpc::ActorAttributeType`.
    ActorAttributeType(u8) => "carla::rpc::ActorAttributeType" {
        #[cfg(not(carla_version_0916))] Bool = 0,
        #[cfg(not(carla_version_0916))] Int = 1,
        #[cfg(not(carla_version_0916))] Float = 2,
        #[cfg(not(carla_version_0916))] String = 3,
        #[cfg(not(carla_version_0916))] RGBColor = 4,
        #[cfg(carla_version_0100_plus)] Vector = 5,
        #[cfg(carla_version_0916)] Bool = 1,
        #[cfg(carla_version_0916)] Int = 2,
        #[cfg(carla_version_0916)] Float = 3,
        #[cfg(carla_version_0916)] String = 4,
        #[cfg(carla_version_0916)] RGBColor = 5,
    }
}

versioned_enum! {
    /// `carla::rpc::CityObjectLabel`, the semantic segmentation tags.
    CityObjectLabel(u8) => "carla::rpc::CityObjectLabel" {
        None = 0,
        Roads = 1,
        Sidewalks = 2,
        Buildings = 3,
        Walls = 4,
        Fences = 5,
        Poles = 6,
        TrafficLight = 7,
        TrafficSigns = 8,
        Vegetation = 9,
        Terrain = 10,
        Sky = 11,
        Pedestrians = 12,
        Rider = 13,
        Car = 14,
        Truck = 15,
        Bus = 16,
        Train = 17,
        Motorcycle = 18,
        Bicycle = 19,
        Static = 20,
        Dynamic = 21,
        Other = 22,
        Water = 23,
        RoadLines = 24,
        Ground = 25,
        Bridge = 26,
        RailTrack = 27,
        GuardRail = 28,
        #[cfg(carla_version_10)] Rock = 29,
        Any = 255,
    }
}

// ---------------------------------------------------------------------------
// carla_rust::geom
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FfiLocation {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FfiRotation {
    pub pitch: f32,
    pub yaw: f32,
    pub roll: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FfiTransform {
    pub location: FfiLocation,
    pub rotation: FfiRotation,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FfiVector3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FfiVector2D {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FfiGeoLocation {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FfiBoundingBox {
    pub location: FfiLocation,
    pub extent: FfiVector3D,
    pub rotation: FfiRotation,
    #[cfg(carla_version_0916)]
    pub actor_id: u32,
}

trivial! {
    FfiLocation => "carla_rust::geom::FfiLocation",
    FfiRotation => "carla_rust::geom::FfiRotation",
    FfiTransform => "carla_rust::geom::FfiTransform",
    FfiVector3D => "carla_rust::geom::FfiVector3D",
    FfiVector2D => "carla_rust::geom::FfiVector2D",
    FfiGeoLocation => "carla_rust::geom::FfiGeoLocation",
    FfiBoundingBox => "carla_rust::geom::FfiBoundingBox",
}

// ---------------------------------------------------------------------------
// carla_rust::sensor::data
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FfiColor {
    pub b: u8,
    pub g: u8,
    pub r: u8,
    pub a: u8,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FfiLidarDetection {
    pub point: FfiLocation,
    pub intensity: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FfiSemanticLidarDetection {
    pub point: FfiLocation,
    pub cos_inc_angle: f32,
    pub object_idx: u32,
    pub object_tag: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FfiOpticalFlowPixel {
    pub x: f32,
    pub y: f32,
}

trivial! {
    FfiColor => "carla_rust::sensor::data::FfiColor",
    FfiLidarDetection => "carla_rust::sensor::data::FfiLidarDetection",
    FfiSemanticLidarDetection => "carla_rust::sensor::data::FfiSemanticLidarDetection",
    FfiOpticalFlowPixel => "carla_rust::sensor::data::FfiOpticalFlowPixel",
}

// ---------------------------------------------------------------------------
// carla_rust::rpc / carla_rust::client
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FfiRpcColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FfiRpcLightState {
    pub location: FfiLocation,
    pub intensity: f32,
    pub id: u32,
    pub group: FfiRpcLightGroup,
    pub color: FfiRpcColor,
    pub active: bool,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FfiClientLightState {
    pub intensity: f32,
    pub color: FfiColor,
    pub group: FfiRpcLightGroup,
    pub active: bool,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FfiLabelledPoint {
    pub location: FfiLocation,
    pub label: CityObjectLabel,
}

trivial! {
    FfiRpcColor => "carla_rust::rpc::FfiRpcColor",
    FfiRpcLightState => "carla_rust::rpc::FfiRpcLightState",
    FfiClientLightState => "carla_rust::client::FfiClientLightState",
    FfiLabelledPoint => "carla_rust::rpc::FfiLabelledPoint",
}

// ---------------------------------------------------------------------------
// carla::geom
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector2D {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rotation {
    pub pitch: f32,
    pub yaw: f32,
    pub roll: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GeoLocation {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: f64,
}

trivial! {
    Vector2D => "carla::geom::Vector2D",
    Vector3D => "carla::geom::Vector3D",
    Rotation => "carla::geom::Rotation",
    GeoLocation => "carla::geom::GeoLocation",
}

// ---------------------------------------------------------------------------
// carla::rpc
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct VehicleControl {
    pub throttle: f32,
    pub steer: f32,
    pub brake: f32,
    pub hand_brake: bool,
    pub reverse: bool,
    pub manual_gear_shift: bool,
    pub gear: i32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct VehicleAckermannControl {
    pub steer: f32,
    pub steer_speed: f32,
    pub speed: f32,
    pub acceleration: f32,
    pub jerk: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AckermannControllerSettings {
    pub speed_kp: f32,
    pub speed_ki: f32,
    pub speed_kd: f32,
    pub accel_kp: f32,
    pub accel_ki: f32,
    pub accel_kd: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WalkerControl {
    pub direction: Vector3D,
    pub speed: f32,
    pub jump: bool,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GearPhysicsControl {
    pub ratio: f32,
    pub down_ratio: f32,
    pub up_ratio: f32,
}

/// CARLA 0.9.x only. From 0.10 the C++ type holds curves (`std::vector`s) and is
/// reached through `carla_rust::rpc::FfiWheelPhysicsControl` instead.
#[cfg(not(carla_version_0100_plus))]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WheelPhysicsControl {
    pub tire_friction: f32,
    pub damping_rate: f32,
    pub max_steer_angle: f32,
    pub radius: f32,
    pub max_brake_torque: f32,
    pub max_handbrake_torque: f32,
    pub lat_stiff_max_load: f32,
    pub lat_stiff_value: f32,
    pub long_stiff_value: f32,
    pub position: Vector3D,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WeatherParameters {
    pub cloudiness: f32,
    pub precipitation: f32,
    pub precipitation_deposits: f32,
    pub wind_intensity: f32,
    pub sun_azimuth_angle: f32,
    pub sun_altitude_angle: f32,
    pub fog_density: f32,
    pub fog_distance: f32,
    pub fog_falloff: f32,
    pub wetness: f32,
    pub scattering_intensity: f32,
    pub mie_scattering_scale: f32,
    pub rayleigh_scattering_scale: f32,
    pub dust_storm: f32,
}

/// CARLA 1.0 reports three values per wheel; earlier versions (real type on
/// 0.9.16, `wheel_telemetry_data_stub.hpp` elsewhere) eleven.
#[cfg(carla_version_10)]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WheelTelemetryData {
    pub lat_slip: f32,
    pub long_slip: f32,
    pub omega: f32,
}

#[cfg(not(carla_version_10))]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WheelTelemetryData {
    pub tire_friction: f32,
    pub lat_slip: f32,
    pub long_slip: f32,
    pub omega: f32,
    pub tire_load: f32,
    pub normalized_tire_load: f32,
    pub torque: f32,
    pub long_force: f32,
    pub lat_force: f32,
    pub normalized_long_force: f32,
    pub normalized_lat_force: f32,
}

trivial! {
    VehicleControl => "carla::rpc::VehicleControl",
    VehicleAckermannControl => "carla::rpc::VehicleAckermannControl",
    AckermannControllerSettings => "carla::rpc::AckermannControllerSettings",
    WalkerControl => "carla::rpc::WalkerControl",
    GearPhysicsControl => "carla::rpc::GearPhysicsControl",
    WeatherParameters => "carla::rpc::WeatherParameters",
    WheelTelemetryData => "carla::rpc::WheelTelemetryData",
}

#[cfg(not(carla_version_0100_plus))]
trivial! {
    WheelPhysicsControl => "carla::rpc::WheelPhysicsControl",
}

// ---------------------------------------------------------------------------
// carla::client / carla::sensor::data
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Timestamp {
    pub frame: usize,
    pub elapsed_seconds: f64,
    pub delta_seconds: f64,
    pub platform_timestamp: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RadarDetection {
    pub velocity: f32,
    pub azimuth: f32,
    pub altitude: f32,
    pub depth: f32,
}

trivial! {
    Timestamp => "carla::client::Timestamp",
    RadarDetection => "carla::sensor::data::RadarDetection",
}

// == section: sensor_data.rs ==

/// `carla::sensor::data::DVSEvent`: one brightness change at pixel `(x, y)` at
/// time `t`, with polarity `pol` (`true` = brighter).
///
/// The C++ type has user-defined copy/move constructors, so it is not trivially
/// movable and cxx can't pass it by value: it is an opaque cxx type the bridges
/// use only through `&DVSEvent` / `*const DVSEvent`. Its layout is still plain
/// data (packed: CARLA declares it under `#pragma pack(push, 1)`) and mirrored here (checked by `static_assert`s in
/// `csrc/carla_rust/sensor/data/dvs_event_array.hpp` and below), so Rust can read
/// the fields and view `FfiDVSEventArray::data()` as a slice.
#[repr(C, packed)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct DVSEvent {
    pub x: u16,
    pub y: u16,
    pub t: i64,
    pub pol: bool,
}

const _: () =
    assert!(std::mem::size_of::<DVSEvent>() == 13 && std::mem::align_of::<DVSEvent>() == 1);

unsafe impl ExternType for DVSEvent {
    type Id = type_id!("carla::sensor::data::DVSEvent");
    type Kind = cxx::kind::Opaque;
}
