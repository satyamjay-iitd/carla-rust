//! Every C++ type the bridges use, declared once.
//!
//! The other bridges in this directory alias these types
//! (`type FfiWorld = crate::ffi::types::FfiWorld;`) and declare only functions and
//! methods. cxx needs each `UniquePtr<T>`, `SharedPtr<T>` and `CxxVector<T>`
//! instantiation requested exactly once in the crate, so all of them are requested
//! here too: a bridge that needs a new one adds it to this file.
//!
//! Plain-data types are Rust structs in `crate::pod`; the native CARLA enums are
//! shared enums, which makes cxx check every variant's value against the C++ enum.

#[cxx::bridge]
pub mod ffi {
    // ---------------------------------------------------------------------
    // Native CARLA enums
    // ---------------------------------------------------------------------

    #[namespace = "carla::rpc"]
    #[repr(u8)]
    #[derive(Debug, Hash)]
    enum AttachmentType {
        Rigid = 0,
        SpringArm = 1,
        SpringArmGhost = 2,
        SIZE = 3,
        INVALID = 4,
    }

    #[namespace = "carla::rpc"]
    #[repr(u8)]
    #[derive(Hash)]
    enum TrafficLightState {
        Red = 0,
        Yellow = 1,
        Green = 2,
        Off = 3,
        Unknown = 4,
        SIZE = 5,
    }

    #[namespace = "carla::rpc"]
    #[repr(u8)]
    #[derive(Debug, Hash)]
    enum VehicleDoor {
        FL = 0,
        FR = 1,
        RL = 2,
        RR = 3,
        Hood = 4,
        Trunk = 5,
        All = 6,
    }

    #[namespace = "carla::rpc"]
    #[repr(u8)]
    #[derive(Debug, Hash)]
    enum VehicleWheelLocation {
        FL_Wheel = 0,
        FR_Wheel = 1,
        BL_Wheel = 2,
        BR_Wheel = 3,
    }

    #[namespace = "carla::rpc"]
    #[repr(u8)]
    #[derive(Hash)]
    enum VehicleFailureState {
        None = 0,
        Rollover = 1,
        Engine = 2,
        TirePuncture = 3,
    }

    #[namespace = "carla::rpc"]
    #[repr(u32)]
    #[derive(Debug, Hash)]
    enum VehicleLightState_LightState {
        None = 0,
        Position = 1,
        LowBeam = 2,
        HighBeam = 4,
        Brake = 8,
        RightBlinker = 16,
        LeftBlinker = 32,
        Reverse = 64,
        Fog = 128,
        Interior = 256,
        Special1 = 512,
        Special2 = 1024,
        All = 0xFFFF_FFFF,
    }

    #[namespace = "carla::road::element"]
    #[repr(i32)]
    #[derive(Debug, Hash)]
    enum LaneMarking_Type {
        Other = 0,
        Broken = 1,
        Solid = 2,
        SolidSolid = 3,
        SolidBroken = 4,
        BrokenSolid = 5,
        BrokenBroken = 6,
        BottsDots = 7,
        Grass = 8,
        Curb = 9,
        None = 10,
    }

    #[namespace = "carla::road::element"]
    #[repr(u8)]
    #[derive(Debug, Hash)]
    enum LaneMarking_Color {
        Standard = 0,
        Blue = 1,
        Green = 2,
        Red = 3,
        Yellow = 4,
        Other = 5,
    }

    #[namespace = "carla::road::element"]
    #[repr(u8)]
    #[derive(Debug, Hash)]
    enum LaneMarking_LaneChange {
        None = 0,
        Right = 1,
        Left = 2,
        Both = 3,
    }

    #[namespace = "carla::traffic_manager"]
    #[repr(u8)]
    #[derive(Debug, Hash)]
    enum RoadOption {
        Void = 0,
        Left = 1,
        Right = 2,
        Straight = 3,
        LaneFollow = 4,
        ChangeLaneLeft = 5,
        ChangeLaneRight = 6,
        RoadEnd = 7,
    }

    #[namespace = "carla_rust::rpc"]
    #[repr(u8)]
    #[derive(Debug, Hash)]
    enum FfiRpcLightGroup {
        None = 0,
        Vehicle = 1,
        Street = 2,
        Building = 3,
        Other = 4,
    }

    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        #[namespace = "carla::rpc"]
        type AttachmentType;
        #[namespace = "carla::rpc"]
        type TrafficLightState;
        #[namespace = "carla::rpc"]
        type VehicleDoor;
        #[namespace = "carla::rpc"]
        type VehicleWheelLocation;
        #[namespace = "carla::rpc"]
        type VehicleFailureState;
        #[namespace = "carla::rpc"]
        type VehicleLightState_LightState;
        #[namespace = "carla::road::element"]
        type LaneMarking_Type;
        #[namespace = "carla::road::element"]
        type LaneMarking_Color;
        #[namespace = "carla::road::element"]
        type LaneMarking_LaneChange;
        #[namespace = "carla::traffic_manager"]
        type RoadOption;
        #[namespace = "carla_rust::rpc"]
        type FfiRpcLightGroup;
    }

    // ---------------------------------------------------------------------
    // Plain-data types (defined in crate::pod)
    // ---------------------------------------------------------------------

    unsafe extern "C++" {
        #[namespace = "carla::rpc"]
        type ActorAttributeType = crate::pod::ActorAttributeType;
        #[namespace = "carla::rpc"]
        type CityObjectLabel = crate::pod::CityObjectLabel;
        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::pod::FfiLocation;
        #[namespace = "carla_rust::geom"]
        type FfiRotation = crate::pod::FfiRotation;
        #[namespace = "carla_rust::geom"]
        type FfiTransform = crate::pod::FfiTransform;
        #[namespace = "carla_rust::geom"]
        type FfiVector3D = crate::pod::FfiVector3D;
        #[namespace = "carla_rust::geom"]
        type FfiVector2D = crate::pod::FfiVector2D;
        #[namespace = "carla_rust::geom"]
        type FfiGeoLocation = crate::pod::FfiGeoLocation;
        #[namespace = "carla_rust::geom"]
        type FfiBoundingBox = crate::pod::FfiBoundingBox;

        #[namespace = "carla_rust::sensor::data"]
        type FfiColor = crate::pod::FfiColor;
        #[namespace = "carla_rust::sensor::data"]
        type FfiLidarDetection = crate::pod::FfiLidarDetection;
        #[namespace = "carla_rust::sensor::data"]
        type FfiSemanticLidarDetection = crate::pod::FfiSemanticLidarDetection;
        #[namespace = "carla_rust::sensor::data"]
        type FfiOpticalFlowPixel = crate::pod::FfiOpticalFlowPixel;

        #[namespace = "carla_rust::rpc"]
        type FfiRpcColor = crate::pod::FfiRpcColor;
        #[namespace = "carla_rust::rpc"]
        type FfiRpcLightState = crate::pod::FfiRpcLightState;
        #[namespace = "carla_rust::rpc"]
        type FfiLabelledPoint = crate::pod::FfiLabelledPoint;
        #[namespace = "carla_rust::client"]
        type FfiClientLightState = crate::pod::FfiClientLightState;

        #[namespace = "carla::geom"]
        type Vector2D = crate::pod::Vector2D;
        #[namespace = "carla::geom"]
        type Vector3D = crate::pod::Vector3D;
        #[namespace = "carla::geom"]
        type Rotation = crate::pod::Rotation;
        #[namespace = "carla::geom"]
        type GeoLocation = crate::pod::GeoLocation;

        #[namespace = "carla::rpc"]
        type VehicleControl = crate::pod::VehicleControl;
        #[namespace = "carla::rpc"]
        type VehicleAckermannControl = crate::pod::VehicleAckermannControl;
        #[namespace = "carla::rpc"]
        type AckermannControllerSettings = crate::pod::AckermannControllerSettings;
        #[namespace = "carla::rpc"]
        type WalkerControl = crate::pod::WalkerControl;
        #[namespace = "carla::rpc"]
        type GearPhysicsControl = crate::pod::GearPhysicsControl;
        #[cfg(not(carla_version_0100_plus))]
        #[namespace = "carla::rpc"]
        type WheelPhysicsControl = crate::pod::WheelPhysicsControl;
        #[namespace = "carla::rpc"]
        type WeatherParameters = crate::pod::WeatherParameters;
        #[namespace = "carla::rpc"]
        type WheelTelemetryData = crate::pod::WheelTelemetryData;

        #[namespace = "carla::client"]
        type Timestamp = crate::pod::Timestamp;
        #[namespace = "carla::sensor::data"]
        type RadarDetection = crate::pod::RadarDetection;
    }

    // ---------------------------------------------------------------------
    // Opaque types
    // ---------------------------------------------------------------------

    #[namespace = "carla_rust::client"]
    unsafe extern "C++" {
        type FfiError;
        type FfiClient;
        type FfiWorld;
        type FfiActor;
        type FfiVehicle;
        type FfiSensor;
        type FfiTrafficSign;
        type FfiTrafficLight;
        type FfiWalker;
        type FfiWalkerAIController;
        type FfiActorAttributeValue;
        type FfiActorAttributeValueList;
        type FfiActorList;
        type FfiActorSnapshot;
        type FfiActorSnapshotList;
        type FfiActorVec;
        type FfiBlueprintLibrary;
        type FfiBoundingBoxList;
        type FfiCommandBatch;
        type FfiCommandResponse;
        type FfiDebugHelper;
        type FfiEnvironmentObjectList;
        type FfiJunction;
        type FfiLabelledPointList;
        type FfiLandmark;
        type FfiLandmarkList;
        type FfiLightRef;
        type FfiLightList;
        type FfiLightManager;
        type FfiMap;
        type FfiTrafficLightList;
        type FfiTransformList;
        type FfiWaypoint;
        type FfiWaypointList;
        type FfiWaypointPair;
        type FfiWorldSnapshot;
    }

    #[namespace = "carla_rust::road::element"]
    unsafe extern "C++" {
        type FfiLaneMarking;
    }

    #[namespace = "carla_rust::rpc"]
    unsafe extern "C++" {
        type FfiEnvironmentObjectRef;
        type FfiEpisodeSettings;
        type FfiTextureColor;
        type FfiTextureFloatColor;
        type FfiVehicleLightStateElementRef;
        type FfiVehicleLightStateList;
        type FfiVehiclePhysicsControl;
        type FfiVehicleTelemetryData;
        type FfiBoneTransformDataIn;
        type FfiBoneTransformDataOut;
        type FfiWalkerBoneControlIn;
        type FfiWalkerBoneControlOut;
        type FfiWheelPhysicsControl;
    }

    #[namespace = "carla_rust::sensor"]
    unsafe extern "C++" {
        type FfiSensorData;
    }

    #[namespace = "carla_rust::sensor::data"]
    unsafe extern "C++" {
        type FfiCollisionEvent;
        type FfiCustomV2XEvent;
        type FfiDVSEventArray;
        type FfiGnssMeasurement;
        type FfiImage;
        type FfiImuMeasurement;
        type FfiLaneInvasionEvent;
        type FfiLidarMeasurement;
        type FfiObstacleDetectionEvent;
        type FfiOpticalFlowImage;
        type FfiRadarMeasurement;
        type FfiSemanticLidarMeasurement;
    }

    #[namespace = "carla_rust::traffic_manager"]
    unsafe extern "C++" {
        type FfiAction;
        type FfiActionBuffer;
        type FfiTrafficManager;
    }

    // Native CARLA classes the wrappers take or return as themselves.
    unsafe extern "C++" {
        #[namespace = "carla::client"]
        type ActorBlueprint;
        #[namespace = "carla::rpc"]
        type OpendriveGenerationParameters;
    }

    // Layout check helpers (see `layout_tests` below).
    #[namespace = "carla_rust::layout"]
    unsafe extern "C++" {
        fn pod_size(name: &str) -> usize;
        fn pod_align(name: &str) -> usize;
    }

    // ---------------------------------------------------------------------
    // Instantiations
    // ---------------------------------------------------------------------

    // UniquePtr<T>
    impl UniquePtr<FfiError> {}
    impl UniquePtr<FfiClient> {}
    impl UniquePtr<FfiWorld> {}
    impl UniquePtr<FfiActor> {}
    impl UniquePtr<FfiVehicle> {}
    impl UniquePtr<FfiSensor> {}
    impl UniquePtr<FfiTrafficSign> {}
    impl UniquePtr<FfiTrafficLight> {}
    impl UniquePtr<FfiWalker> {}
    impl UniquePtr<FfiWalkerAIController> {}
    impl UniquePtr<FfiActorAttributeValue> {}
    impl UniquePtr<FfiActorAttributeValueList> {}
    impl UniquePtr<FfiActorList> {}
    impl UniquePtr<FfiActorSnapshot> {}
    impl UniquePtr<FfiActorSnapshotList> {}
    impl UniquePtr<FfiActorVec> {}
    impl UniquePtr<FfiBlueprintLibrary> {}
    impl UniquePtr<FfiBoundingBoxList> {}
    impl UniquePtr<FfiCommandBatch> {}
    impl UniquePtr<FfiCommandResponse> {}
    impl UniquePtr<FfiDebugHelper> {}
    impl UniquePtr<FfiEnvironmentObjectList> {}
    impl UniquePtr<FfiJunction> {}
    impl UniquePtr<FfiLabelledPointList> {}
    impl UniquePtr<FfiLandmark> {}
    impl UniquePtr<FfiLandmarkList> {}
    impl UniquePtr<FfiLightRef> {}
    impl UniquePtr<FfiLightList> {}
    impl UniquePtr<FfiLightManager> {}
    impl UniquePtr<FfiMap> {}
    impl UniquePtr<FfiTrafficLightList> {}
    impl UniquePtr<FfiTransformList> {}
    impl UniquePtr<FfiWaypoint> {}
    impl UniquePtr<FfiWaypointList> {}
    impl UniquePtr<FfiWaypointPair> {}
    impl UniquePtr<FfiWorldSnapshot> {}
    impl UniquePtr<FfiLaneMarking> {}
    impl UniquePtr<FfiEnvironmentObjectRef> {}
    impl UniquePtr<FfiEpisodeSettings> {}
    impl UniquePtr<FfiTextureColor> {}
    impl UniquePtr<FfiTextureFloatColor> {}
    impl UniquePtr<FfiVehicleLightStateElementRef> {}
    impl UniquePtr<FfiVehicleLightStateList> {}
    impl UniquePtr<FfiVehiclePhysicsControl> {}
    impl UniquePtr<FfiVehicleTelemetryData> {}
    impl UniquePtr<FfiBoneTransformDataIn> {}
    impl UniquePtr<FfiBoneTransformDataOut> {}
    impl UniquePtr<FfiWalkerBoneControlIn> {}
    impl UniquePtr<FfiWalkerBoneControlOut> {}
    impl UniquePtr<FfiWheelPhysicsControl> {}
    impl UniquePtr<FfiSensorData> {}
    impl UniquePtr<FfiCollisionEvent> {}
    impl UniquePtr<FfiCustomV2XEvent> {}
    impl UniquePtr<FfiDVSEventArray> {}
    impl UniquePtr<FfiGnssMeasurement> {}
    impl UniquePtr<FfiImage> {}
    impl UniquePtr<FfiImuMeasurement> {}
    impl UniquePtr<FfiLaneInvasionEvent> {}
    impl UniquePtr<FfiLidarMeasurement> {}
    impl UniquePtr<FfiObstacleDetectionEvent> {}
    impl UniquePtr<FfiOpticalFlowImage> {}
    impl UniquePtr<FfiRadarMeasurement> {}
    impl UniquePtr<FfiSemanticLidarMeasurement> {}
    impl UniquePtr<FfiAction> {}
    impl UniquePtr<FfiActionBuffer> {}
    impl UniquePtr<FfiTrafficManager> {}
    impl UniquePtr<ActorBlueprint> {}
    impl UniquePtr<OpendriveGenerationParameters> {}
    impl UniquePtr<FfiLocation> {}
    impl UniquePtr<FfiBoundingBox> {}
    impl UniquePtr<FfiLabelledPoint> {}

    // SharedPtr<T>
    impl SharedPtr<FfiActor> {}
    impl SharedPtr<FfiVehicle> {}
    impl SharedPtr<FfiSensor> {}
    impl SharedPtr<FfiTrafficSign> {}
    impl SharedPtr<FfiTrafficLight> {}
    impl SharedPtr<FfiWalker> {}
    impl SharedPtr<FfiWalkerAIController> {}
    impl SharedPtr<FfiWaypoint> {}
    impl SharedPtr<FfiJunction> {}
    impl SharedPtr<FfiLandmark> {}
    impl SharedPtr<FfiBlueprintLibrary> {}
    impl SharedPtr<FfiActorList> {}
    impl SharedPtr<FfiMap> {}
    impl SharedPtr<FfiLightManager> {}
    impl SharedPtr<FfiSensorData> {}
    impl SharedPtr<FfiCollisionEvent> {}
    impl SharedPtr<FfiCustomV2XEvent> {}
    impl SharedPtr<FfiDVSEventArray> {}
    impl SharedPtr<FfiGnssMeasurement> {}
    impl SharedPtr<FfiImage> {}
    impl SharedPtr<FfiImuMeasurement> {}
    impl SharedPtr<FfiLaneInvasionEvent> {}
    impl SharedPtr<FfiLidarMeasurement> {}
    impl SharedPtr<FfiObstacleDetectionEvent> {}
    impl SharedPtr<FfiOpticalFlowImage> {}
    impl SharedPtr<FfiRadarMeasurement> {}
    impl SharedPtr<FfiSemanticLidarMeasurement> {}

    // CxxVector<T>
    impl CxxVector<FfiLocation> {}
    impl CxxVector<FfiColor> {}
    impl CxxVector<FfiClientLightState> {}
    impl CxxVector<Vector2D> {}
    impl CxxVector<GearPhysicsControl> {}
    impl CxxVector<WheelTelemetryData> {}
    impl CxxVector<FfiWaypointPair> {}
    impl CxxVector<FfiLaneMarking> {}
    impl CxxVector<FfiCommandResponse> {}
    impl CxxVector<FfiWheelPhysicsControl> {}
    impl CxxVector<FfiBoneTransformDataIn> {}
    impl CxxVector<FfiBoneTransformDataOut> {}

    // == Additions by module bridges go below, one section per bridge file. ==

    // == section: sensor.rs, sensor_data.rs, light.rs, texture.rs ==

    // `void`, for the `void*` callback parameters of `FfiSensor::Listen` and
    // `FfiSensor::ListenToGBuffer` (C++ alias `carla_rust::c_void` in
    // client/listen_callback.hpp): cxx has no built-in `void`.
    #[namespace = "carla_rust"]
    unsafe extern "C++" {
        type c_void;
    }

    // Plain-data layout, but not trivially movable in C++: opaque to cxx (see crate::pod).
    unsafe extern "C++" {
        #[namespace = "carla::sensor::data"]
        type DVSEvent = crate::pod::DVSEvent;
    }

    // == section: map.rs, waypoint.rs, landmark.rs, lists.rs, geom.rs, road.rs, utils.rs ==

    #[namespace = "carla::road"]
    #[repr(i32)]
    #[derive(Debug, Hash)]
    enum Lane_LaneType {
        None = 0x1,
        Driving = 0x2,
        Stop = 0x4,
        Shoulder = 0x8,
        Biking = 0x10,
        Sidewalk = 0x20,
        Border = 0x40,
        Restricted = 0x80,
        Parking = 0x100,
        Bidirectional = 0x200,
        Median = 0x400,
        Special1 = 0x800,
        Special2 = 0x1000,
        Special3 = 0x2000,
        RoadWorks = 0x4000,
        Tram = 0x8000,
        Rail = 0x10000,
        Entry = 0x20000,
        Exit = 0x40000,
        OffRamp = 0x80000,
        OnRamp = 0x100000,
        Any = -2,
    }

    #[namespace = "carla::road"]
    #[repr(u32)]
    #[derive(Debug, Hash)]
    enum SignalOrientation {
        Positive = 0,
        Negative = 1,
        Both = 2,
    }

    unsafe extern "C++" {
        #[namespace = "carla::road"]
        type Lane_LaneType;
        #[namespace = "carla::road"]
        type SignalOrientation;
    }

    #[cfg(not(carla_version_0100_plus))]
    impl CxxVector<WheelPhysicsControl> {}

    // == section: world.rs, snapshot.rs, debug_helper.rs, command_batch.rs, blueprint.rs, episode_settings.rs ==

    // What `ActorBlueprint::MakeActorDescription` returns and
    // `FfiCommandBatch::AddSpawnActor` consumes.
    #[namespace = "carla::rpc"]
    unsafe extern "C++" {
        type ActorDescription;
    }

    impl UniquePtr<ActorDescription> {}
}

pub use ffi::*;

#[cfg(test)]
mod layout_tests {
    use super::ffi::{pod_align, pod_size};
    use crate::pod::*;
    use std::mem::{align_of, size_of};

    macro_rules! check {
        ($($ty:ty => $cxx:literal),* $(,)?) => {{
            let mut bad = Vec::new();
            $(
                let cxx = (pod_size($cxx), pod_align($cxx));
                let rust = (size_of::<$ty>(), align_of::<$ty>());
                if cxx != rust {
                    bad.push(format!("{}: C++ (size, align) {:?}, Rust {:?}", $cxx, cxx, rust));
                }
            )*
            assert!(bad.is_empty(), "layout mismatches:\n{}", bad.join("\n"));
        }};
    }

    #[test]
    fn pod_layouts_match_cxx() {
        check! {
            FfiLocation => "carla_rust::geom::FfiLocation",
            FfiRotation => "carla_rust::geom::FfiRotation",
            FfiTransform => "carla_rust::geom::FfiTransform",
            FfiVector3D => "carla_rust::geom::FfiVector3D",
            FfiVector2D => "carla_rust::geom::FfiVector2D",
            FfiGeoLocation => "carla_rust::geom::FfiGeoLocation",
            FfiBoundingBox => "carla_rust::geom::FfiBoundingBox",
            FfiColor => "carla_rust::sensor::data::FfiColor",
            FfiLidarDetection => "carla_rust::sensor::data::FfiLidarDetection",
            FfiSemanticLidarDetection => "carla_rust::sensor::data::FfiSemanticLidarDetection",
            FfiOpticalFlowPixel => "carla_rust::sensor::data::FfiOpticalFlowPixel",
            FfiRpcColor => "carla_rust::rpc::FfiRpcColor",
            FfiRpcLightState => "carla_rust::rpc::FfiRpcLightState",
            FfiClientLightState => "carla_rust::client::FfiClientLightState",
            FfiLabelledPoint => "carla_rust::rpc::FfiLabelledPoint",
            Vector2D => "carla::geom::Vector2D",
            Vector3D => "carla::geom::Vector3D",
            Rotation => "carla::geom::Rotation",
            GeoLocation => "carla::geom::GeoLocation",
            VehicleControl => "carla::rpc::VehicleControl",
            VehicleAckermannControl => "carla::rpc::VehicleAckermannControl",
            AckermannControllerSettings => "carla::rpc::AckermannControllerSettings",
            WalkerControl => "carla::rpc::WalkerControl",
            GearPhysicsControl => "carla::rpc::GearPhysicsControl",
            WeatherParameters => "carla::rpc::WeatherParameters",
            WheelTelemetryData => "carla::rpc::WheelTelemetryData",
            Timestamp => "carla::client::Timestamp",
            RadarDetection => "carla::sensor::data::RadarDetection",
        }
        #[cfg(not(carla_version_0100_plus))]
        check! { WheelPhysicsControl => "carla::rpc::WheelPhysicsControl" }
    }
}
