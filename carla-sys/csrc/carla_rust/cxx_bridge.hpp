#pragma once

// The one header every cxx bridge in carla-sys/src/ffi includes.
//
// It pulls in all the C++ wrappers plus the native CARLA headers whose types the
// bridges name directly, and gives nested native enums flat names: cxx can only
// name a type as `namespace::Name`, so `LaneMarking::Type` is bound through the
// alias `LaneMarking_Type`.

#include <array>
#include <cstddef>
#include <memory>
#include <string>

#include "rust/cxx.h"

#include "carla_rust.hpp"

#include "carla/client/Timestamp.h"
#include "carla/geom/GeoLocation.h"
#include "carla/geom/Rotation.h"
#include "carla/geom/Vector2D.h"
#include "carla/geom/Vector3D.h"
#include "carla/road/Lane.h"
#include "carla/road/Signal.h"
#include "carla/road/element/LaneMarking.h"
#include "carla/rpc/ActorAttributeType.h"
#include "carla/rpc/AttachmentType.h"
#include "carla/rpc/ObjectLabel.h"
#include "carla/rpc/TrafficLightState.h"
#include "carla/rpc/VehicleAckermannControl.h"
#include "carla/rpc/VehicleControl.h"
#include "carla/rpc/VehicleDoor.h"
#include "carla/rpc/VehicleFailureState.h"
#include "carla/rpc/VehicleLightState.h"
#include "carla/rpc/VehicleWheels.h"
#include "carla/rpc/WalkerControl.h"
#include "carla/rpc/WeatherParameters.h"
#include "carla/sensor/data/RadarData.h"
#include "carla/trafficmanager/SimpleWaypoint.h"

namespace carla {
namespace road {
using Lane_LaneType = Lane::LaneType;
namespace element {
using LaneMarking_Type = LaneMarking::Type;
using LaneMarking_Color = LaneMarking::Color;
using LaneMarking_LaneChange = LaneMarking::LaneChange;
}  // namespace element
}  // namespace road
namespace rpc {
using VehicleLightState_LightState = VehicleLightState::LightState;
}  // namespace rpc
}  // namespace carla

// carla-sys/src/pod.rs mirrors these two enums as integer constants, whose values
// differ by version, so cxx can't check them as it does the shared enums.
#define CARLA_RUST_ENUM_VALUE(E, V, N) \
    static_assert(static_cast<int>(E::V) == (N), #E "::" #V " changed; update src/pod.rs");
#ifdef CARLA_VERSION_0916
CARLA_RUST_ENUM_VALUE(carla::rpc::ActorAttributeType, Bool, 1)
CARLA_RUST_ENUM_VALUE(carla::rpc::ActorAttributeType, RGBColor, 5)
#else
CARLA_RUST_ENUM_VALUE(carla::rpc::ActorAttributeType, Bool, 0)
CARLA_RUST_ENUM_VALUE(carla::rpc::ActorAttributeType, Int, 1)
CARLA_RUST_ENUM_VALUE(carla::rpc::ActorAttributeType, Float, 2)
CARLA_RUST_ENUM_VALUE(carla::rpc::ActorAttributeType, String, 3)
CARLA_RUST_ENUM_VALUE(carla::rpc::ActorAttributeType, RGBColor, 4)
#endif
#ifdef CARLA_VERSION_0100_PLUS
CARLA_RUST_ENUM_VALUE(carla::rpc::ActorAttributeType, Vector, 5)
#endif
CARLA_RUST_ENUM_VALUE(carla::rpc::CityObjectLabel, Car, 14)
CARLA_RUST_ENUM_VALUE(carla::rpc::CityObjectLabel, GuardRail, 28)
CARLA_RUST_ENUM_VALUE(carla::rpc::CityObjectLabel, Any, 255)
#ifdef CARLA_VERSION_10
CARLA_RUST_ENUM_VALUE(carla::rpc::CityObjectLabel, Rock, 29)
#endif
#undef CARLA_RUST_ENUM_VALUE

namespace carla_rust {
namespace utils {

/// A `std::string` holding a copy of a Rust `&str`, for passing to wrapper
/// parameters of type `const std::string&`.
inline std::unique_ptr<std::string> make_string(rust::Str s) {
    return std::make_unique<std::string>(s);
}

}  // namespace utils
}  // namespace carla_rust

namespace carla_rust {
namespace layout {

// Size and alignment of the plain-data types carla-sys mirrors in Rust
// (src/pod.rs), for carla-sys's layout unit test. Returns {0, 0} for an unknown name.
inline std::array<std::size_t, 2> pod_layout_of(rust::Str name) {
    const std::string n(name);
#define CARLA_RUST_POD(T)                \
    if (n == #T) {                       \
        return {sizeof(T), alignof(T)};  \
    }
    CARLA_RUST_POD(carla_rust::geom::FfiLocation)
    CARLA_RUST_POD(carla_rust::geom::FfiRotation)
    CARLA_RUST_POD(carla_rust::geom::FfiTransform)
    CARLA_RUST_POD(carla_rust::geom::FfiVector3D)
    CARLA_RUST_POD(carla_rust::geom::FfiVector2D)
    CARLA_RUST_POD(carla_rust::geom::FfiGeoLocation)
    CARLA_RUST_POD(carla_rust::geom::FfiBoundingBox)
    CARLA_RUST_POD(carla_rust::sensor::data::FfiColor)
    CARLA_RUST_POD(carla_rust::sensor::data::FfiLidarDetection)
    CARLA_RUST_POD(carla_rust::sensor::data::FfiSemanticLidarDetection)
    CARLA_RUST_POD(carla_rust::sensor::data::FfiOpticalFlowPixel)
    CARLA_RUST_POD(carla_rust::rpc::FfiRpcColor)
    CARLA_RUST_POD(carla_rust::rpc::FfiRpcLightState)
    CARLA_RUST_POD(carla_rust::client::FfiClientLightState)
    CARLA_RUST_POD(carla_rust::rpc::FfiLabelledPoint)
    CARLA_RUST_POD(carla::geom::Vector2D)
    CARLA_RUST_POD(carla::geom::Vector3D)
    CARLA_RUST_POD(carla::geom::Rotation)
    CARLA_RUST_POD(carla::geom::GeoLocation)
    CARLA_RUST_POD(carla::rpc::VehicleControl)
    CARLA_RUST_POD(carla::rpc::VehicleAckermannControl)
    CARLA_RUST_POD(carla::rpc::AckermannControllerSettings)
    CARLA_RUST_POD(carla::rpc::WalkerControl)
    CARLA_RUST_POD(carla::rpc::GearPhysicsControl)
    CARLA_RUST_POD(carla::rpc::WeatherParameters)
    CARLA_RUST_POD(carla::rpc::WheelTelemetryData)
#ifndef CARLA_VERSION_0100_PLUS
    CARLA_RUST_POD(carla::rpc::WheelPhysicsControl)
#endif
    CARLA_RUST_POD(carla::client::Timestamp)
    CARLA_RUST_POD(carla::sensor::data::RadarDetection)
#undef CARLA_RUST_POD
    return {0, 0};
}

inline std::size_t pod_size(rust::Str name) {
    return pod_layout_of(name)[0];
}
inline std::size_t pod_align(rust::Str name) {
    return pod_layout_of(name)[1];
}

}  // namespace layout
}  // namespace carla_rust
