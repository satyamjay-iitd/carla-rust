//! `carla_rust::client::FfiTrafficSign` (client/traffic_sign.hpp) and
//! `carla_rust::client::FfiTrafficLight` (client/traffic_light.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiActor = crate::ffi::types::FfiActor;
        type FfiTrafficSign = crate::ffi::types::FfiTrafficSign;
        type FfiTrafficLight = crate::ffi::types::FfiTrafficLight;
        type FfiTrafficLightList = crate::ffi::types::FfiTrafficLightList;
        type FfiWaypointList = crate::ffi::types::FfiWaypointList;
        type FfiBoundingBoxList = crate::ffi::types::FfiBoundingBoxList;
        #[namespace = "carla_rust::geom"]
        type FfiBoundingBox = crate::ffi::types::FfiBoundingBox;
        #[namespace = "carla::rpc"]
        type TrafficLightState = crate::ffi::types::TrafficLightState;

        // FfiTrafficSign
        fn GetTriggerVolume(self: &FfiTrafficSign, error: Pin<&mut FfiError>) -> FfiBoundingBox;
        fn GetSignId(self: &FfiTrafficSign, error: Pin<&mut FfiError>) -> UniquePtr<CxxString>;
        fn to_actor(self: &FfiTrafficSign) -> SharedPtr<FfiActor>;

        // FfiTrafficLight
        fn GetTriggerVolume(self: &FfiTrafficLight, error: Pin<&mut FfiError>) -> FfiBoundingBox;
        fn GetSignId(self: &FfiTrafficLight, error: Pin<&mut FfiError>) -> UniquePtr<CxxString>;
        fn SetState(self: &FfiTrafficLight, state: TrafficLightState, error: Pin<&mut FfiError>);
        fn GetState(self: &FfiTrafficLight, error: Pin<&mut FfiError>) -> TrafficLightState;
        fn SetGreenTime(self: &FfiTrafficLight, green_time: f32, error: Pin<&mut FfiError>);
        fn GetGreenTime(self: &FfiTrafficLight, error: Pin<&mut FfiError>) -> f32;
        fn SetYellowTime(self: &FfiTrafficLight, yellow_time: f32, error: Pin<&mut FfiError>);
        fn GetYellowTime(self: &FfiTrafficLight, error: Pin<&mut FfiError>) -> f32;
        fn SetRedTime(self: &FfiTrafficLight, red_time: f32, error: Pin<&mut FfiError>);
        fn GetRedTime(self: &FfiTrafficLight, error: Pin<&mut FfiError>) -> f32;
        fn GetElapsedTime(self: &FfiTrafficLight, error: Pin<&mut FfiError>) -> f32;
        fn Freeze(self: &FfiTrafficLight, freeze: bool, error: Pin<&mut FfiError>);
        fn IsFrozen(self: &FfiTrafficLight, error: Pin<&mut FfiError>) -> bool;
        fn GetPoleIndex(self: &FfiTrafficLight, error: Pin<&mut FfiError>) -> u32;
        fn GetGroupTrafficLights(
            self: &FfiTrafficLight,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiTrafficLightList>;
        fn ResetGroup(self: &FfiTrafficLight, error: Pin<&mut FfiError>);
        fn GetAffectedLaneWaypoints(
            self: &FfiTrafficLight,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWaypointList>;
        fn GetLightBoxes(
            self: &FfiTrafficLight,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiBoundingBoxList>;
        fn GetOpenDRIVEID(
            self: &FfiTrafficLight,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxString>;
        fn GetStopWaypoints(
            self: &FfiTrafficLight,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWaypointList>;
        fn to_actor(self: &FfiTrafficLight) -> SharedPtr<FfiActor>;
    }
}
