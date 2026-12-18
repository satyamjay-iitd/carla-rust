//! `carla_rust::client::FfiError`: the out-parameter C++ wrappers report exceptions through.

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;

        #[Self = "FfiError"]
        #[cxx_name = "make_unique"]
        fn new() -> UniquePtr<FfiError>;
        fn has_error(self: &FfiError) -> bool;
        fn kind(self: &FfiError) -> i32;
        fn message(self: &FfiError) -> UniquePtr<CxxString>;
        fn clear(self: Pin<&mut FfiError>);
    }
}
