//! `carla_rust::rpc::{FfiVehicleLightStateList, FfiVehicleLightStateElementRef}`
//! (rpc/vehicle_light_state_list.hpp).

#[cxx::bridge(namespace = "carla_rust::rpc")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiVehicleLightStateList = crate::ffi::types::FfiVehicleLightStateList;
        type FfiVehicleLightStateElementRef = crate::ffi::types::FfiVehicleLightStateElementRef;
        #[namespace = "carla::rpc"]
        type VehicleLightState_LightState = crate::ffi::types::VehicleLightState_LightState;

        // FfiVehicleLightStateElementRef
        fn id(self: &FfiVehicleLightStateElementRef) -> u32;
        fn light_state(self: &FfiVehicleLightStateElementRef) -> VehicleLightState_LightState;

        // FfiVehicleLightStateList
        fn len(self: &FfiVehicleLightStateList) -> usize;
        /// The returned element refers into this list and must not outlive it.
        fn get(
            self: &FfiVehicleLightStateList,
            index: usize,
        ) -> UniquePtr<FfiVehicleLightStateElementRef>;
    }
}
