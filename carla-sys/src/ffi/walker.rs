//! `carla_rust::client::FfiWalker` (client/walker.hpp) and
//! `carla_rust::client::FfiWalkerAIController` (client/walker_ai_controller.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiActor = crate::ffi::types::FfiActor;
        type FfiWalker = crate::ffi::types::FfiWalker;
        type FfiWalkerAIController = crate::ffi::types::FfiWalkerAIController;
        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::ffi::types::FfiLocation;
        #[namespace = "carla_rust::rpc"]
        type FfiWalkerBoneControlIn = crate::ffi::types::FfiWalkerBoneControlIn;
        #[namespace = "carla_rust::rpc"]
        type FfiWalkerBoneControlOut = crate::ffi::types::FfiWalkerBoneControlOut;
        #[namespace = "carla::rpc"]
        type WalkerControl = crate::ffi::types::WalkerControl;

        // FfiWalker
        fn ApplyControl(self: &FfiWalker, control: &WalkerControl, error: Pin<&mut FfiError>);
        fn GetWalkerControl(self: &FfiWalker, error: Pin<&mut FfiError>) -> WalkerControl;
        fn SetBonesTransformFfi(
            self: &FfiWalker,
            bones: &FfiWalkerBoneControlIn,
            error: Pin<&mut FfiError>,
        );
        fn GetBonesTransformFfi(
            self: &FfiWalker,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWalkerBoneControlOut>;
        fn BlendPose(self: &FfiWalker, blend: f32, error: Pin<&mut FfiError>);
        fn GetPoseFromAnimation(self: &FfiWalker, error: Pin<&mut FfiError>);
        fn to_actor(self: &FfiWalker) -> SharedPtr<FfiActor>;

        // FfiWalkerAIController
        fn Start(self: &FfiWalkerAIController, error: Pin<&mut FfiError>);
        fn Stop(self: &FfiWalkerAIController, error: Pin<&mut FfiError>);
        fn GetRandomLocation(
            self: &FfiWalkerAIController,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLocation>;
        fn GoToLocation(
            self: &FfiWalkerAIController,
            destination: &FfiLocation,
            error: Pin<&mut FfiError>,
        );
        fn SetMaxSpeed(self: &FfiWalkerAIController, max_speed: f32, error: Pin<&mut FfiError>);
        fn to_actor(self: &FfiWalkerAIController) -> SharedPtr<FfiActor>;
    }
}
