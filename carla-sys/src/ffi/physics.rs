//! `carla_rust::rpc::FfiVehiclePhysicsControl` (rpc/vehicle_physics_control.hpp) and
//! `carla_rust::rpc::FfiWheelPhysicsControl` (rpc/wheel_physics_control.hpp).
//!
//! This file binds the CARLA 0.10.0+ shape, where both wrappers store the fields
//! themselves and expose getters and setters. The 0.9.x shape is in
//! `physics_legacy.rs` (cxx rejects two declarations of one method in one bridge,
//! even under mutually exclusive cfgs).

#[cxx::bridge(namespace = "carla_rust::rpc")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiVehiclePhysicsControl = crate::ffi::types::FfiVehiclePhysicsControl;
        type FfiWheelPhysicsControl = crate::ffi::types::FfiWheelPhysicsControl;
        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::ffi::types::FfiLocation;
        #[namespace = "carla_rust::geom"]
        type FfiVector3D = crate::ffi::types::FfiVector3D;
        #[namespace = "carla::geom"]
        type Vector2D = crate::ffi::types::Vector2D;

        // FfiVehiclePhysicsControl, 0.10.0+ layout
        #[cfg(carla_version_0100_plus)]
        #[Self = "FfiVehiclePhysicsControl"]
        #[cxx_name = "make_unique"]
        fn new() -> UniquePtr<FfiVehiclePhysicsControl>;
        #[cfg(carla_version_0100_plus)]
        fn torque_curve(self: &FfiVehiclePhysicsControl) -> &CxxVector<Vector2D>;
        #[cfg(carla_version_0100_plus)]
        fn max_torque(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn max_rpm(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn idle_rpm(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn brake_effect(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn rev_up_moi(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn rev_down_rate(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn front_rear_split(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn gear_change_time(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn final_ratio(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn change_up_rpm(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn change_down_rpm(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn transmission_efficiency(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn mass(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn drag_coefficient(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn chassis_width(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn chassis_height(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn downforce_coefficient(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn drag_area(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn sleep_threshold(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn sleep_slope_limit(self: &FfiVehiclePhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn differential_type(self: &FfiVehiclePhysicsControl) -> u8;
        #[cfg(carla_version_0100_plus)]
        fn use_automatic_gears(self: &FfiVehiclePhysicsControl) -> bool;
        #[cfg(carla_version_0100_plus)]
        fn forward_gear_ratios(self: &FfiVehiclePhysicsControl) -> &CxxVector<f32>;
        #[cfg(carla_version_0100_plus)]
        fn reverse_gear_ratios(self: &FfiVehiclePhysicsControl) -> &CxxVector<f32>;
        #[cfg(carla_version_0100_plus)]
        fn center_of_mass(self: &FfiVehiclePhysicsControl) -> FfiLocation;
        #[cfg(carla_version_0100_plus)]
        fn inertia_tensor_scale(self: &FfiVehiclePhysicsControl) -> FfiVector3D;
        #[cfg(carla_version_0100_plus)]
        fn steering_curve(self: &FfiVehiclePhysicsControl) -> &CxxVector<Vector2D>;
        #[cfg(carla_version_0100_plus)]
        fn wheels_size(self: &FfiVehiclePhysicsControl) -> usize;
        #[cfg(carla_version_0100_plus)]
        fn use_sweep_wheel_collision(self: &FfiVehiclePhysicsControl) -> bool;
        #[cfg(carla_version_0100_plus)]
        fn wheel_at(
            self: &FfiVehiclePhysicsControl,
            index: usize,
        ) -> UniquePtr<FfiWheelPhysicsControl>;
        #[cfg(carla_version_0100_plus)]
        fn set_torque_curve(self: Pin<&mut FfiVehiclePhysicsControl>, v: &CxxVector<Vector2D>);
        #[cfg(carla_version_0100_plus)]
        fn set_max_torque(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_max_rpm(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_idle_rpm(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_brake_effect(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_rev_up_moi(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_rev_down_rate(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_front_rear_split(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_gear_change_time(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_final_ratio(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_change_up_rpm(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_change_down_rpm(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_transmission_efficiency(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_mass(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_drag_coefficient(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_chassis_width(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_chassis_height(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_downforce_coefficient(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_drag_area(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_sleep_threshold(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_sleep_slope_limit(self: Pin<&mut FfiVehiclePhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_differential_type(self: Pin<&mut FfiVehiclePhysicsControl>, v: u8);
        #[cfg(carla_version_0100_plus)]
        fn set_use_automatic_gears(self: Pin<&mut FfiVehiclePhysicsControl>, v: bool);
        #[cfg(carla_version_0100_plus)]
        fn set_forward_gear_ratios(self: Pin<&mut FfiVehiclePhysicsControl>, v: &CxxVector<f32>);
        #[cfg(carla_version_0100_plus)]
        fn set_reverse_gear_ratios(self: Pin<&mut FfiVehiclePhysicsControl>, v: &CxxVector<f32>);
        #[cfg(carla_version_0100_plus)]
        fn set_center_of_mass(self: Pin<&mut FfiVehiclePhysicsControl>, v: &FfiLocation);
        #[cfg(carla_version_0100_plus)]
        fn set_inertia_tensor_scale(self: Pin<&mut FfiVehiclePhysicsControl>, v: &FfiVector3D);
        #[cfg(carla_version_0100_plus)]
        fn set_steering_curve(self: Pin<&mut FfiVehiclePhysicsControl>, v: &CxxVector<Vector2D>);
        #[cfg(carla_version_0100_plus)]
        fn set_use_sweep_wheel_collision(self: Pin<&mut FfiVehiclePhysicsControl>, v: bool);
        #[cfg(carla_version_0100_plus)]
        fn clear_wheels(self: Pin<&mut FfiVehiclePhysicsControl>);
        #[cfg(carla_version_0100_plus)]
        fn push_wheel(self: Pin<&mut FfiVehiclePhysicsControl>, w: &FfiWheelPhysicsControl);

        // FfiWheelPhysicsControl (0.10.0+; on 0.9.x it is an empty placeholder)
        #[cfg(carla_version_0100_plus)]
        #[Self = "FfiWheelPhysicsControl"]
        #[cxx_name = "make_unique"]
        fn new() -> UniquePtr<FfiWheelPhysicsControl>;
        #[cfg(carla_version_0100_plus)]
        fn get_axle_type(self: &FfiWheelPhysicsControl) -> u8;
        #[cfg(carla_version_0100_plus)]
        fn get_external_torque_combine_method(self: &FfiWheelPhysicsControl) -> u8;
        #[cfg(carla_version_0100_plus)]
        fn get_sweep_shape(self: &FfiWheelPhysicsControl) -> u8;
        #[cfg(carla_version_0100_plus)]
        fn get_sweep_type(self: &FfiWheelPhysicsControl) -> u8;
        #[cfg(carla_version_0100_plus)]
        fn get_wheel_radius(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_wheel_width(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_wheel_mass(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_cornering_stiffness(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_friction_force_multiplier(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_side_slip_modifier(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_slip_threshold(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_skid_threshold(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_max_steer_angle(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_max_wheelspin_rotation(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_suspension_max_raise(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_suspension_max_drop(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_suspension_damping_ratio(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_wheel_load_ratio(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_spring_rate(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_spring_preload(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_rollbar_scaling(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_max_brake_torque(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_max_hand_brake_torque(self: &FfiWheelPhysicsControl) -> f32;
        #[cfg(carla_version_0100_plus)]
        fn get_affected_by_steering(self: &FfiWheelPhysicsControl) -> bool;
        #[cfg(carla_version_0100_plus)]
        fn get_affected_by_brake(self: &FfiWheelPhysicsControl) -> bool;
        #[cfg(carla_version_0100_plus)]
        fn get_affected_by_handbrake(self: &FfiWheelPhysicsControl) -> bool;
        #[cfg(carla_version_0100_plus)]
        fn get_affected_by_engine(self: &FfiWheelPhysicsControl) -> bool;
        #[cfg(carla_version_0100_plus)]
        fn get_abs_enabled(self: &FfiWheelPhysicsControl) -> bool;
        #[cfg(carla_version_0100_plus)]
        fn get_traction_control_enabled(self: &FfiWheelPhysicsControl) -> bool;
        #[cfg(carla_version_0100_plus)]
        fn get_suspension_smoothing(self: &FfiWheelPhysicsControl) -> i32;
        #[cfg(carla_version_0100_plus)]
        fn get_wheel_index(self: &FfiWheelPhysicsControl) -> i32;
        #[cfg(carla_version_0100_plus)]
        fn get_offset(self: &FfiWheelPhysicsControl) -> FfiVector3D;
        #[cfg(carla_version_0100_plus)]
        fn get_suspension_axis(self: &FfiWheelPhysicsControl) -> FfiVector3D;
        #[cfg(carla_version_0100_plus)]
        fn get_suspension_force_offset(self: &FfiWheelPhysicsControl) -> FfiVector3D;
        #[cfg(carla_version_0100_plus)]
        fn get_location(self: &FfiWheelPhysicsControl) -> FfiLocation;
        #[cfg(carla_version_0100_plus)]
        fn get_old_location(self: &FfiWheelPhysicsControl) -> FfiLocation;
        #[cfg(carla_version_0100_plus)]
        fn get_velocity(self: &FfiWheelPhysicsControl) -> FfiLocation;
        #[cfg(carla_version_0100_plus)]
        fn get_lateral_slip_graph(self: &FfiWheelPhysicsControl) -> &CxxVector<Vector2D>;
        #[cfg(carla_version_0100_plus)]
        fn set_axle_type(self: Pin<&mut FfiWheelPhysicsControl>, v: u8);
        #[cfg(carla_version_0100_plus)]
        fn set_external_torque_combine_method(self: Pin<&mut FfiWheelPhysicsControl>, v: u8);
        #[cfg(carla_version_0100_plus)]
        fn set_sweep_shape(self: Pin<&mut FfiWheelPhysicsControl>, v: u8);
        #[cfg(carla_version_0100_plus)]
        fn set_sweep_type(self: Pin<&mut FfiWheelPhysicsControl>, v: u8);
        #[cfg(carla_version_0100_plus)]
        fn set_wheel_radius(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_wheel_width(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_wheel_mass(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_cornering_stiffness(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_friction_force_multiplier(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_side_slip_modifier(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_slip_threshold(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_skid_threshold(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_max_steer_angle(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_max_wheelspin_rotation(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_suspension_max_raise(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_suspension_max_drop(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_suspension_damping_ratio(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_wheel_load_ratio(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_spring_rate(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_spring_preload(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_rollbar_scaling(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_max_brake_torque(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_max_hand_brake_torque(self: Pin<&mut FfiWheelPhysicsControl>, v: f32);
        #[cfg(carla_version_0100_plus)]
        fn set_affected_by_steering(self: Pin<&mut FfiWheelPhysicsControl>, v: bool);
        #[cfg(carla_version_0100_plus)]
        fn set_affected_by_brake(self: Pin<&mut FfiWheelPhysicsControl>, v: bool);
        #[cfg(carla_version_0100_plus)]
        fn set_affected_by_handbrake(self: Pin<&mut FfiWheelPhysicsControl>, v: bool);
        #[cfg(carla_version_0100_plus)]
        fn set_affected_by_engine(self: Pin<&mut FfiWheelPhysicsControl>, v: bool);
        #[cfg(carla_version_0100_plus)]
        fn set_abs_enabled(self: Pin<&mut FfiWheelPhysicsControl>, v: bool);
        #[cfg(carla_version_0100_plus)]
        fn set_traction_control_enabled(self: Pin<&mut FfiWheelPhysicsControl>, v: bool);
        #[cfg(carla_version_0100_plus)]
        fn set_suspension_smoothing(self: Pin<&mut FfiWheelPhysicsControl>, v: i32);
        #[cfg(carla_version_0100_plus)]
        fn set_wheel_index(self: Pin<&mut FfiWheelPhysicsControl>, v: i32);
        #[cfg(carla_version_0100_plus)]
        fn set_offset(self: Pin<&mut FfiWheelPhysicsControl>, v: &FfiVector3D);
        #[cfg(carla_version_0100_plus)]
        fn set_suspension_axis(self: Pin<&mut FfiWheelPhysicsControl>, v: &FfiVector3D);
        #[cfg(carla_version_0100_plus)]
        fn set_suspension_force_offset(self: Pin<&mut FfiWheelPhysicsControl>, v: &FfiVector3D);
        #[cfg(carla_version_0100_plus)]
        fn set_location(self: Pin<&mut FfiWheelPhysicsControl>, v: &FfiLocation);
        #[cfg(carla_version_0100_plus)]
        fn set_old_location(self: Pin<&mut FfiWheelPhysicsControl>, v: &FfiLocation);
        #[cfg(carla_version_0100_plus)]
        fn set_velocity(self: Pin<&mut FfiWheelPhysicsControl>, v: &FfiLocation);
        #[cfg(carla_version_0100_plus)]
        fn set_lateral_slip_graph(self: Pin<&mut FfiWheelPhysicsControl>, v: &CxxVector<Vector2D>);
    }
}
