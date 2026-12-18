//! `carla_rust::client::FfiSensor` (client/sensor.hpp).
//!
//! `Listen` / `ListenToGBuffer` take three type-erased pointers, which
//! client/listen_callback.hpp casts back: `caller` is an
//! `extern "C" fn(ctx: *mut c_void, data: *mut SharedPtr<FfiSensorData>)` (the
//! `std::shared_ptr<FfiSensorData>*` lives only for the call), `fn_` is the `ctx`
//! handed to both functions, and `delete_fn` is an `extern "C" fn(ctx: *mut c_void)`
//! that the C++ side calls once when it drops the callback.

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiSensor = crate::ffi::types::FfiSensor;
        type FfiActor = crate::ffi::types::FfiActor;
        #[namespace = "carla_rust"]
        type c_void = crate::ffi::types::c_void;

        unsafe fn Listen(
            self: &FfiSensor,
            caller: *mut c_void,
            fn_: *mut c_void,
            delete_fn: *mut c_void,
            error: Pin<&mut FfiError>,
        );
        fn Stop(self: &FfiSensor, error: Pin<&mut FfiError>);
        fn IsListening(self: &FfiSensor, error: Pin<&mut FfiError>) -> bool;

        fn IsListeningGBuffer(self: &FfiSensor, id: u32, error: Pin<&mut FfiError>) -> bool;
        unsafe fn ListenToGBuffer(
            self: &FfiSensor,
            id: u32,
            caller: *mut c_void,
            fn_: *mut c_void,
            delete_fn: *mut c_void,
            error: Pin<&mut FfiError>,
        );
        fn StopGBuffer(self: &FfiSensor, id: u32, error: Pin<&mut FfiError>);

        /// Broadcasts `message` from a `sensor.other.v2x_custom` (CARLA 0.9.16);
        /// returns false on any other sensor or CARLA version.
        fn Send(self: &FfiSensor, message: &CxxString, error: Pin<&mut FfiError>) -> bool;

        #[cfg(carla_version_0915_plus)]
        fn EnableForROS(self: &FfiSensor, error: Pin<&mut FfiError>);
        #[cfg(carla_version_0915_plus)]
        fn DisableForROS(self: &FfiSensor, error: Pin<&mut FfiError>);
        #[cfg(carla_version_0915_plus)]
        fn IsEnabledForROS(self: &FfiSensor, error: Pin<&mut FfiError>) -> bool;

        fn to_actor(self: &FfiSensor) -> SharedPtr<FfiActor>;
    }
}
