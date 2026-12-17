//! `carla_rust::client::FfiVehicle` (client/vehicle.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiActor = crate::ffi::types::FfiActor;
        type FfiVehicle = crate::ffi::types::FfiVehicle;
        type FfiTrafficLight = crate::ffi::types::FfiTrafficLight;
        type FfiTransformList = crate::ffi::types::FfiTransformList;
        #[namespace = "carla_rust::geom"]
        type FfiBoundingBox = crate::ffi::types::FfiBoundingBox;
        #[namespace = "carla_rust::rpc"]
        type FfiVehiclePhysicsControl = crate::ffi::types::FfiVehiclePhysicsControl;
        #[namespace = "carla_rust::rpc"]
        type FfiVehicleTelemetryData = crate::ffi::types::FfiVehicleTelemetryData;
        #[namespace = "carla::rpc"]
        type VehicleControl = crate::ffi::types::VehicleControl;
        #[namespace = "carla::rpc"]
        type VehicleAckermannControl = crate::ffi::types::VehicleAckermannControl;
        #[namespace = "carla::rpc"]
        type AckermannControllerSettings = crate::ffi::types::AckermannControllerSettings;
        #[namespace = "carla::rpc"]
        type VehicleDoor = crate::ffi::types::VehicleDoor;
        #[namespace = "carla::rpc"]
        type VehicleLightState_LightState = crate::ffi::types::VehicleLightState_LightState;
        #[namespace = "carla::rpc"]
        type VehicleWheelLocation = crate::ffi::types::VehicleWheelLocation;
        #[namespace = "carla::rpc"]
        type TrafficLightState = crate::ffi::types::TrafficLightState;
        #[namespace = "carla::rpc"]
        type VehicleFailureState = crate::ffi::types::VehicleFailureState;

        fn SetAutopilot(self: &FfiVehicle, enabled: bool, tm_port: u16, error: Pin<&mut FfiError>);
        fn ShowDebugTelemetry(self: &FfiVehicle, enabled: bool, error: Pin<&mut FfiError>);
        fn ApplyControl(self: &FfiVehicle, control: &VehicleControl, error: Pin<&mut FfiError>);
        fn ApplyAckermannControl(
            self: &FfiVehicle,
            control: &VehicleAckermannControl,
            error: Pin<&mut FfiError>,
        );
        fn ApplyPhysicsControl(
            self: &FfiVehicle,
            physics_control: &FfiVehiclePhysicsControl,
            error: Pin<&mut FfiError>,
        );
        fn GetAckermannControllerSettings(
            self: &FfiVehicle,
            error: Pin<&mut FfiError>,
        ) -> AckermannControllerSettings;
        fn ApplyAckermannControllerSettings(
            self: &FfiVehicle,
            settings: &AckermannControllerSettings,
            error: Pin<&mut FfiError>,
        );
        fn OpenDoor(self: &FfiVehicle, door_idx: VehicleDoor, error: Pin<&mut FfiError>);
        fn CloseDoor(self: &FfiVehicle, door_idx: VehicleDoor, error: Pin<&mut FfiError>);
        fn SetLightState(
            self: &FfiVehicle,
            light_state: &VehicleLightState_LightState,
            error: Pin<&mut FfiError>,
        );
        fn SetWheelSteerDirection(
            self: &FfiVehicle,
            wheel_location: VehicleWheelLocation,
            angle_in_deg: f32,
            error: Pin<&mut FfiError>,
        );
        fn GetWheelSteerAngle(
            self: &FfiVehicle,
            wheel_location: VehicleWheelLocation,
            error: Pin<&mut FfiError>,
        ) -> f32;
        fn GetControl(self: &FfiVehicle, error: Pin<&mut FfiError>) -> VehicleControl;
        fn GetPhysicsControl(
            self: &FfiVehicle,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiVehiclePhysicsControl>;
        fn GetLightState(
            self: &FfiVehicle,
            error: Pin<&mut FfiError>,
        ) -> VehicleLightState_LightState;
        fn GetSpeedLimit(self: &FfiVehicle, error: Pin<&mut FfiError>) -> f32;
        fn GetTrafficLightState(self: &FfiVehicle, error: Pin<&mut FfiError>) -> TrafficLightState;
        fn IsAtTrafficLight(self: &FfiVehicle, error: Pin<&mut FfiError>) -> bool;
        fn GetFailureState(self: &FfiVehicle, error: Pin<&mut FfiError>) -> VehicleFailureState;
        fn GetBoundingBox(
            self: &FfiVehicle,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiBoundingBox>;
        fn GetTrafficLight(
            self: &FfiVehicle,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiTrafficLight>;

        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetTelemetryData(
            self: &FfiVehicle,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiVehicleTelemetryData>;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn SetWheelPitchAngle(
            self: &FfiVehicle,
            wheel_location: VehicleWheelLocation,
            angle_in_deg: f32,
            error: Pin<&mut FfiError>,
        );
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetWheelPitchAngle(
            self: &FfiVehicle,
            wheel_location: VehicleWheelLocation,
            error: Pin<&mut FfiError>,
        ) -> f32;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetVehicleBoneWorldTransforms(
            self: &FfiVehicle,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiTransformList>;

        #[cfg(carla_version_0916)]
        fn RestorePhysXPhysics(self: &FfiVehicle, error: Pin<&mut FfiError>);

        fn EnableCarSim(self: &FfiVehicle, simfile_path: &CxxString, error: Pin<&mut FfiError>);
        fn UseCarSimRoad(self: &FfiVehicle, enabled: bool, error: Pin<&mut FfiError>);
        fn EnableChronoPhysics(
            self: &FfiVehicle,
            MaxSubsteps: u64,
            MaxSubstepDeltaTime: f32,
            VehicleJSON: &CxxString,
            PowertrainJSON: &CxxString,
            TireJSON: &CxxString,
            BaseJSONPath: &CxxString,
            error: Pin<&mut FfiError>,
        );

        fn to_actor(self: &FfiVehicle) -> SharedPtr<FfiActor>;
    }
}
