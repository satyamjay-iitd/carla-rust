//! Methods of the plain-data `carla_rust::geom` types (geom.hpp).

#[cxx::bridge(namespace = "carla_rust::geom")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiLocation = crate::ffi::types::FfiLocation;
        type FfiRotation = crate::ffi::types::FfiRotation;
        type FfiTransform = crate::ffi::types::FfiTransform;
        type FfiBoundingBox = crate::ffi::types::FfiBoundingBox;
        #[namespace = "carla::geom"]
        type Vector3D = crate::ffi::types::Vector3D;

        // FfiRotation
        fn GetForwardVector(self: &FfiRotation) -> Vector3D;
        fn GetRightVector(self: &FfiRotation) -> Vector3D;
        fn GetUpVector(self: &FfiRotation) -> Vector3D;
        fn RotateVector(self: &FfiRotation, point: &Vector3D) -> Vector3D;
        fn InverseRotateVector(self: &FfiRotation, point: &Vector3D) -> Vector3D;

        // FfiBoundingBox
        fn Contains(
            self: &FfiBoundingBox,
            in_world_point: &FfiLocation,
            in_bbox_to_world_transform: &FfiTransform,
        ) -> bool;
        fn GetLocalVertices(self: &FfiBoundingBox) -> UniquePtr<CxxVector<FfiLocation>>;
        fn GetWorldVertices(
            self: &FfiBoundingBox,
            in_bbox_to_world_tr: &FfiTransform,
        ) -> UniquePtr<CxxVector<FfiLocation>>;
    }
}
