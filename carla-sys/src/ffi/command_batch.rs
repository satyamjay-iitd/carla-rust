//! `carla_rust::client::FfiCommandBatch` and `carla_rust::client::FfiCommandResponse`
//! (client/command_batch.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiCommandBatch = crate::ffi::types::FfiCommandBatch;
        type FfiCommandResponse = crate::ffi::types::FfiCommandResponse;
        #[namespace = "carla_rust::geom"]
        type FfiTransform = crate::ffi::types::FfiTransform;
        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::ffi::types::FfiLocation;
        #[namespace = "carla_rust::rpc"]
        type FfiVehiclePhysicsControl = crate::ffi::types::FfiVehiclePhysicsControl;
        #[namespace = "carla::geom"]
        type Vector3D = crate::ffi::types::Vector3D;
        #[namespace = "carla::rpc"]
        type ActorDescription = crate::ffi::types::ActorDescription;
        #[namespace = "carla::rpc"]
        type VehicleControl = crate::ffi::types::VehicleControl;
        #[namespace = "carla::rpc"]
        type VehicleAckermannControl = crate::ffi::types::VehicleAckermannControl;
        #[namespace = "carla::rpc"]
        type WalkerControl = crate::ffi::types::WalkerControl;

        // FfiCommandBatch
        #[Self = "FfiCommandBatch"]
        #[cxx_name = "make_unique"]
        fn new() -> UniquePtr<FfiCommandBatch>;

        /// Consumes `description`; a null `description` adds nothing.
        fn AddSpawnActor(
            self: Pin<&mut FfiCommandBatch>,
            description: UniquePtr<ActorDescription>,
            transform: &FfiTransform,
            parent_id: u32,
        );
        fn AddDestroyActor(self: Pin<&mut FfiCommandBatch>, actor_id: u32);
        fn AddApplyVehicleControl(
            self: Pin<&mut FfiCommandBatch>,
            actor_id: u32,
            control: &VehicleControl,
        );
        fn AddApplyVehicleAckermannControl(
            self: Pin<&mut FfiCommandBatch>,
            actor_id: u32,
            control: &VehicleAckermannControl,
        );
        fn AddApplyWalkerControl(
            self: Pin<&mut FfiCommandBatch>,
            actor_id: u32,
            control: &WalkerControl,
        );
        fn AddApplyVehiclePhysicsControl(
            self: Pin<&mut FfiCommandBatch>,
            actor_id: u32,
            ffi_physics: &FfiVehiclePhysicsControl,
        );
        fn AddApplyTransform(
            self: Pin<&mut FfiCommandBatch>,
            actor_id: u32,
            transform: &FfiTransform,
        );
        fn AddApplyLocation(self: Pin<&mut FfiCommandBatch>, actor_id: u32, location: &FfiLocation);
        fn AddApplyWalkerState(
            self: Pin<&mut FfiCommandBatch>,
            actor_id: u32,
            transform: &FfiTransform,
            speed: f32,
        );
        fn AddApplyTargetVelocity(
            self: Pin<&mut FfiCommandBatch>,
            actor_id: u32,
            velocity: &Vector3D,
        );
        fn AddApplyTargetAngularVelocity(
            self: Pin<&mut FfiCommandBatch>,
            actor_id: u32,
            angular_velocity: &Vector3D,
        );
        fn AddApplyImpulse(self: Pin<&mut FfiCommandBatch>, actor_id: u32, impulse: &Vector3D);
        fn AddApplyForce(self: Pin<&mut FfiCommandBatch>, actor_id: u32, force: &Vector3D);
        fn AddApplyAngularImpulse(
            self: Pin<&mut FfiCommandBatch>,
            actor_id: u32,
            impulse: &Vector3D,
        );
        fn AddApplyTorque(self: Pin<&mut FfiCommandBatch>, actor_id: u32, torque: &Vector3D);
        fn AddSetSimulatePhysics(self: Pin<&mut FfiCommandBatch>, actor_id: u32, enabled: bool);
        fn AddSetEnableGravity(self: Pin<&mut FfiCommandBatch>, actor_id: u32, enabled: bool);
        fn AddSetAutopilot(
            self: Pin<&mut FfiCommandBatch>,
            actor_id: u32,
            enabled: bool,
            tm_port: u16,
        );
        fn AddShowDebugTelemetry(self: Pin<&mut FfiCommandBatch>, actor_id: u32, enabled: bool);
        fn AddSetVehicleLightState(
            self: Pin<&mut FfiCommandBatch>,
            actor_id: u32,
            light_state: u32,
        );
        fn AddConsoleCommand(self: Pin<&mut FfiCommandBatch>, cmd: &CxxString);
        fn AddSetTrafficLightState(self: Pin<&mut FfiCommandBatch>, actor_id: u32, state: u8);
        fn AttachDoAfterToLastSpawn(
            self: Pin<&mut FfiCommandBatch>,
            sub_batch: UniquePtr<FfiCommandBatch>,
        );
        fn Size(self: &FfiCommandBatch) -> usize;
        fn Clear(self: Pin<&mut FfiCommandBatch>);

        // FfiCommandResponse
        fn HasError(self: &FfiCommandResponse) -> bool;
        fn GetErrorMessage(self: &FfiCommandResponse) -> UniquePtr<CxxString>;
        fn GetActorId(self: &FfiCommandResponse) -> u32;
    }
}
