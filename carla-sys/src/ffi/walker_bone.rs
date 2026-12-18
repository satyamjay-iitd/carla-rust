//! `carla_rust::rpc::{FfiBoneTransformDataIn, FfiBoneTransformDataOut,
//! FfiWalkerBoneControlIn, FfiWalkerBoneControlOut}` (rpc/walker_bone_control.hpp).

#[cxx::bridge(namespace = "carla_rust::rpc")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiBoneTransformDataIn = crate::ffi::types::FfiBoneTransformDataIn;
        type FfiBoneTransformDataOut = crate::ffi::types::FfiBoneTransformDataOut;
        type FfiWalkerBoneControlIn = crate::ffi::types::FfiWalkerBoneControlIn;
        type FfiWalkerBoneControlOut = crate::ffi::types::FfiWalkerBoneControlOut;
        #[namespace = "carla_rust::geom"]
        type FfiTransform = crate::ffi::types::FfiTransform;

        // FfiBoneTransformDataIn
        #[Self = "FfiBoneTransformDataIn"]
        #[cxx_name = "make_unique"]
        fn new() -> UniquePtr<FfiBoneTransformDataIn>;

        // FfiBoneTransformDataOut
        #[Self = "FfiBoneTransformDataOut"]
        #[cxx_name = "make_unique"]
        fn new() -> UniquePtr<FfiBoneTransformDataOut>;
        fn bone_name(self: Pin<&mut FfiBoneTransformDataOut>) -> UniquePtr<CxxString>;
        fn world(self: Pin<&mut FfiBoneTransformDataOut>) -> FfiTransform;
        fn component(self: Pin<&mut FfiBoneTransformDataOut>) -> FfiTransform;
        fn relative_transform(self: Pin<&mut FfiBoneTransformDataOut>) -> FfiTransform;

        // FfiWalkerBoneControlIn
        #[Self = "FfiWalkerBoneControlIn"]
        #[cxx_name = "make_unique"]
        fn new() -> UniquePtr<FfiWalkerBoneControlIn>;
        fn AddBone(self: Pin<&mut FfiWalkerBoneControlIn>, bone: &FfiBoneTransformDataIn);

        // FfiWalkerBoneControlOut
        #[Self = "FfiWalkerBoneControlOut"]
        #[cxx_name = "make_unique"]
        fn new() -> UniquePtr<FfiWalkerBoneControlOut>;
        fn bone_count(self: Pin<&mut FfiWalkerBoneControlOut>) -> usize;
        fn bone_at(
            self: Pin<&mut FfiWalkerBoneControlOut>,
            index: usize,
        ) -> UniquePtr<FfiBoneTransformDataOut>;

        // Free functions
        fn FfiBoneTransformDataOut_bone_name(
            bone: Pin<&mut FfiBoneTransformDataOut>,
        ) -> UniquePtr<CxxString>;
        fn FfiBoneTransformDataOut_world(bone: Pin<&mut FfiBoneTransformDataOut>) -> FfiTransform;
        fn FfiBoneTransformDataOut_component(
            bone: Pin<&mut FfiBoneTransformDataOut>,
        ) -> FfiTransform;
        fn FfiBoneTransformDataOut_relative_transform(
            bone: Pin<&mut FfiBoneTransformDataOut>,
        ) -> FfiTransform;
        fn FfiWalkerBoneControlOut_bone_count(control: Pin<&mut FfiWalkerBoneControlOut>) -> usize;
        fn FfiWalkerBoneControlOut_bone_at(
            control: Pin<&mut FfiWalkerBoneControlOut>,
            index: usize,
        ) -> UniquePtr<FfiBoneTransformDataOut>;
        fn FfiWalkerBoneControlIn_add_bone(
            control: Pin<&mut FfiWalkerBoneControlIn>,
            name: &CxxString,
            transform: &FfiTransform,
        );
    }
}

pub use self::ffi::{
    FfiBoneTransformDataOut_bone_name, FfiBoneTransformDataOut_component,
    FfiBoneTransformDataOut_relative_transform, FfiBoneTransformDataOut_world,
    FfiWalkerBoneControlIn_add_bone, FfiWalkerBoneControlOut_bone_at,
    FfiWalkerBoneControlOut_bone_count,
};
