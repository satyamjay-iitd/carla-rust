//! `carla_rust::client::FfiActorList` (client/actor_list.hpp) and
//! `carla_rust::client::FfiActorVec` (client/actor_vec.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiActor = crate::ffi::types::FfiActor;
        type FfiActorList = crate::ffi::types::FfiActorList;
        type FfiActorVec = crate::ffi::types::FfiActorVec;

        // FfiActorList
        fn Find(
            self: &FfiActorList,
            actor_id: u32,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiActor>;
        fn Filter(
            self: &FfiActorList,
            wildcard_pattern: &CxxString,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiActorList>;
        fn at(self: &FfiActorList, pos: usize, error: Pin<&mut FfiError>) -> SharedPtr<FfiActor>;
        fn empty(self: &FfiActorList) -> bool;
        fn size(self: &FfiActorList) -> usize;

        // FfiActorVec
        fn len(self: &FfiActorVec) -> usize;
        fn get(self: &FfiActorVec, index: usize) -> SharedPtr<FfiActor>;
    }
}
