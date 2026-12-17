//! `carla_rust::rpc::FfiVehiclePhysicsControl` (rpc/vehicle_physics_control.hpp), in
//! its CARLA 0.9.x shape: it wraps CARLA's `VehiclePhysicsControl`, whose wheels are
//! the plain-data `carla::rpc::WheelPhysicsControl`. The 0.10.0+ shape is in
//! `physics.rs`.

#[cxx::bridge(namespace = "carla_rust::rpc")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiVehiclePhysicsControl = crate::ffi::types::FfiVehiclePhysicsControl;
        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::ffi::types::FfiLocation;
        #[namespace = "carla::geom"]
        type Vector2D = crate::ffi::types::Vector2D;
        #[namespace = "carla::rpc"]
        type GearPhysicsControl = crate::ffi::types::GearPhysicsControl;
        #[cfg(not(carla_version_0100_plus))]
        #[namespace = "carla::rpc"]
        type WheelPhysicsControl = crate::ffi::types::WheelPhysicsControl;

        // FfiVehiclePhysicsControl, 0.9.x layout
        #[cfg(not(carla_version_0100_plus))]
        #[Self = "FfiVehiclePhysicsControl"]
        #[cxx_name = "make_unique"]
        fn new() -> UniquePtr<FfiVehiclePhysicsControl>;
        #[cfg(not(carla_version_0100_plus))]
        #[Self = "FfiVehiclePhysicsControl"]
        #[cxx_name = "make_unique"]
        fn new1(
            in_torque_curve: &CxxVector<Vector2D>,
            in_max_rpm: f32,
            in_moi: f32,
            in_damping_rate_full_throttle: f32,
            in_damping_rate_zero_throttle_clutch_engaged: f32,
            in_damping_rate_zero_throttle_clutch_disengaged: f32,
            in_use_gear_autobox: bool,
            in_gear_switch_time: f32,
            in_clutch_strength: f32,
            in_final_ratio: f32,
            in_forward_gears: Pin<&mut CxxVector<GearPhysicsControl>>,
            in_mass: f32,
            in_drag_coefficient: f32,
            in_center_of_mass: &mut FfiLocation,
            in_steering_curve: &CxxVector<Vector2D>,
            in_wheels: Pin<&mut CxxVector<WheelPhysicsControl>>,
            in_use_sweep_wheel_collision: bool,
        ) -> UniquePtr<FfiVehiclePhysicsControl>;
        #[cfg(not(carla_version_0100_plus))]
        fn torque_curve(self: &FfiVehiclePhysicsControl) -> &CxxVector<Vector2D>;
        #[cfg(not(carla_version_0100_plus))]
        fn max_rpm(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(not(carla_version_0100_plus))]
        fn moi(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(not(carla_version_0100_plus))]
        fn damping_rate_full_throttle(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(not(carla_version_0100_plus))]
        fn damping_rate_zero_throttle_clutch_engaged(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(not(carla_version_0100_plus))]
        fn damping_rate_zero_throttle_clutch_disengaged(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(not(carla_version_0100_plus))]
        fn use_gear_autobox(self: &FfiVehiclePhysicsControl) -> bool;
        #[cfg(not(carla_version_0100_plus))]
        fn gear_switch_time(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(not(carla_version_0100_plus))]
        fn clutch_strength(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(not(carla_version_0100_plus))]
        fn final_ratio(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(not(carla_version_0100_plus))]
        fn forward_gears(self: &FfiVehiclePhysicsControl) -> &CxxVector<GearPhysicsControl>;
        #[cfg(not(carla_version_0100_plus))]
        fn mass(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(not(carla_version_0100_plus))]
        fn drag_coefficient(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(not(carla_version_0100_plus))]
        fn center_of_mass(self: &FfiVehiclePhysicsControl) -> FfiLocation;
        #[cfg(not(carla_version_0100_plus))]
        fn steering_curve(self: &FfiVehiclePhysicsControl) -> &CxxVector<Vector2D>;
        #[cfg(not(carla_version_0100_plus))]
        fn wheels(self: &FfiVehiclePhysicsControl) -> &CxxVector<WheelPhysicsControl>;
        #[cfg(not(carla_version_0100_plus))]
        fn use_sweep_wheel_collision(self: &FfiVehiclePhysicsControl) -> bool;

    }
}
