#pragma once

// Stub header for WheelTelemetryData in CARLA versions < 0.9.16
// The cxx bridges name this type on every version; this stub lets them compile where it
// doesn't exist.

#if !defined(CARLA_VERSION_0916) && !defined(CARLA_VERSION_10)

#include <cstdint>

namespace carla {
namespace rpc {

// Stub struct for WheelTelemetryData
// Never actually used at runtime.
struct WheelTelemetryData {
    float tire_friction;
    float lat_slip;
    float long_slip;
    float omega;
    float tire_load;
    float normalized_tire_load;
    float torque;
    float long_force;
    float lat_force;
    float normalized_long_force;
    float normalized_lat_force;
};

}  // namespace rpc
}  // namespace carla

#endif  // !CARLA_VERSION_0916
