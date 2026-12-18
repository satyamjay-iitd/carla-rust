//! `carla_rust::client::FfiWorldSnapshot` (client/world_snapshot.hpp),
//! `carla_rust::client::FfiActorSnapshot` (client/actor_snapshot.hpp) and
//! `carla_rust::client::FfiActorSnapshotList` (client/actor_snapshot_list.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiWorldSnapshot = crate::ffi::types::FfiWorldSnapshot;
        type FfiActorSnapshot = crate::ffi::types::FfiActorSnapshot;
        type FfiActorSnapshotList = crate::ffi::types::FfiActorSnapshotList;
        #[namespace = "carla::client"]
        type Timestamp = crate::ffi::types::Timestamp;
        #[namespace = "carla_rust::geom"]
        type FfiTransform = crate::ffi::types::FfiTransform;
        #[namespace = "carla::geom"]
        type Vector3D = crate::ffi::types::Vector3D;

        // FfiWorldSnapshot
        fn GetId(self: &FfiWorldSnapshot) -> u64;
        fn GetFrame(self: &FfiWorldSnapshot) -> usize;
        fn GetTimestamp(self: &FfiWorldSnapshot) -> &Timestamp;
        fn Contains(self: &FfiWorldSnapshot, actor_id: u32) -> bool;
        /// Null if no actor with `actor_id` is in the snapshot.
        fn Find(self: &FfiWorldSnapshot, actor_id: u32) -> UniquePtr<FfiActorSnapshot>;
        fn GetActorSnapshots(self: &FfiWorldSnapshot) -> UniquePtr<FfiActorSnapshotList>;
        fn size(self: &FfiWorldSnapshot) -> usize;

        // FfiActorSnapshot
        fn GetId(self: &FfiActorSnapshot) -> u32;
        fn GetTransform(self: &FfiActorSnapshot) -> FfiTransform;
        fn GetVelocity(self: &FfiActorSnapshot) -> Vector3D;
        fn GetAngularVelocity(self: &FfiActorSnapshot) -> Vector3D;
        fn GetAcceleration(self: &FfiActorSnapshot) -> Vector3D;

        // FfiActorSnapshotList
        fn size(self: &FfiActorSnapshotList) -> usize;
        /// Null if `index` is out of bounds.
        fn get(self: &FfiActorSnapshotList, index: usize) -> UniquePtr<FfiActorSnapshot>;
    }
}
