//! `carla_rust::rpc::FfiVehicleTelemetryData` (rpc/vehicle_telemetry_data.hpp).
//!
//! Telemetry exists only on CARLA 0.9.16 and 1.0; on other versions the type is an
//! empty placeholder with no methods.

#[cxx::bridge(namespace = "carla_rust::rpc")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiVehicleTelemetryData = crate::ffi::types::FfiVehicleTelemetryData;
        #[namespace = "carla::rpc"]
        type WheelTelemetryData = crate::ffi::types::WheelTelemetryData;

        #[cfg(any(carla_version_0916, carla_version_10))]
        fn speed(self: &FfiVehicleTelemetryData) -> f32;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn steer(self: &FfiVehicleTelemetryData) -> f32;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn throttle(self: &FfiVehicleTelemetryData) -> f32;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn brake(self: &FfiVehicleTelemetryData) -> f32;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn engine_rpm(self: &FfiVehicleTelemetryData) -> f32;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn gear(self: &FfiVehicleTelemetryData) -> i32;
        #[cfg(carla_version_0916)]
        fn drag(self: &FfiVehicleTelemetryData) -> f32;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn wheels(self: &FfiVehicleTelemetryData) -> &CxxVector<WheelTelemetryData>;
    }
}
