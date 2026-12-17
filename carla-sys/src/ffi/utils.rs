//! `carla_rust::utils` (utils.hpp): constructors for empty `std::vector`s, which
//! the `carla` crate fills from Rust. (`VectorRef` is unused and not bound.)

#[cfg(not(carla_version_0100_plus))]
pub use self::ffi::new_wheel_physics_control_vector;
pub use self::ffi::{
    make_string, new_ffi_location_vector, new_float_vector, new_gear_physics_control_vector,
    new_uint8_t_vector, new_uint32_t_vector, new_uint64_t_vector, new_vector_2d_vector,
};

#[cxx::bridge(namespace = "carla_rust::utils")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::ffi::types::FfiLocation;
        #[namespace = "carla::geom"]
        type Vector2D = crate::ffi::types::Vector2D;
        #[namespace = "carla::rpc"]
        type GearPhysicsControl = crate::ffi::types::GearPhysicsControl;
        #[cfg(not(carla_version_0100_plus))]
        #[namespace = "carla::rpc"]
        type WheelPhysicsControl = crate::ffi::types::WheelPhysicsControl;

        /// A C++ `std::string` copy of `s`, for parameters of type `&CxxString`:
        /// `self.inner.LoadWorld(&make_string(name), ...)`.
        fn make_string(s: &str) -> UniquePtr<CxxString>;
        fn new_uint8_t_vector() -> UniquePtr<CxxVector<u8>>;
        fn new_uint32_t_vector() -> UniquePtr<CxxVector<u32>>;
        fn new_uint64_t_vector() -> UniquePtr<CxxVector<u64>>;
        fn new_vector_2d_vector() -> UniquePtr<CxxVector<Vector2D>>;
        fn new_ffi_location_vector() -> UniquePtr<CxxVector<FfiLocation>>;
        fn new_gear_physics_control_vector() -> UniquePtr<CxxVector<GearPhysicsControl>>;
        #[cfg(not(carla_version_0100_plus))]
        fn new_wheel_physics_control_vector() -> UniquePtr<CxxVector<WheelPhysicsControl>>;
        fn new_float_vector() -> UniquePtr<CxxVector<f32>>;
    }
}
