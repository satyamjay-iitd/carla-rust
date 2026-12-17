//! `carla_rust::client::{FfiLandmark, FfiLandmarkList}` (client/landmark.hpp,
//! client/landmark_list.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiLandmark = crate::ffi::types::FfiLandmark;
        type FfiLandmarkList = crate::ffi::types::FfiLandmarkList;
        type FfiWaypoint = crate::ffi::types::FfiWaypoint;
        #[namespace = "carla_rust::geom"]
        type FfiTransform = crate::ffi::types::FfiTransform;
        #[namespace = "carla::road"]
        type SignalOrientation = crate::ffi::types::SignalOrientation;

        // FfiLandmark
        fn GetWaypoint(self: &FfiLandmark, error: Pin<&mut FfiError>) -> SharedPtr<FfiWaypoint>;
        fn GetTransform(self: &FfiLandmark) -> &FfiTransform;
        fn GetRoadId(self: &FfiLandmark) -> u32;
        fn GetDistance(self: &FfiLandmark) -> f64;
        fn GetS(self: &FfiLandmark) -> f64;
        fn GetT(self: &FfiLandmark) -> f64;
        fn GetId(self: &FfiLandmark) -> UniquePtr<CxxString>;
        fn GetName(self: &FfiLandmark) -> UniquePtr<CxxString>;
        fn IsDynamic(self: &FfiLandmark) -> bool;
        fn GetOrientation(self: &FfiLandmark) -> SignalOrientation;
        fn GetZOffset(self: &FfiLandmark) -> f64;
        fn GetCountry(self: &FfiLandmark) -> UniquePtr<CxxString>;
        fn GetType(self: &FfiLandmark) -> UniquePtr<CxxString>;
        fn GetSubType(self: &FfiLandmark) -> UniquePtr<CxxString>;
        fn GetValue(self: &FfiLandmark) -> f64;
        fn GetUnit(self: &FfiLandmark) -> UniquePtr<CxxString>;
        fn GetHeight(self: &FfiLandmark) -> f64;
        fn GetWidth(self: &FfiLandmark) -> f64;
        fn GetText(self: &FfiLandmark) -> UniquePtr<CxxString>;
        fn GethOffset(self: &FfiLandmark) -> f64;
        fn GetPitch(self: &FfiLandmark) -> f64;
        fn GetRoll(self: &FfiLandmark) -> f64;
        fn GetValiditiesCount(self: &FfiLandmark) -> usize;
        fn GetValidityFromLane(self: &FfiLandmark, index: usize, error: Pin<&mut FfiError>) -> i32;
        fn GetValidityToLane(self: &FfiLandmark, index: usize, error: Pin<&mut FfiError>) -> i32;

        // FfiLandmarkList
        fn len(self: &FfiLandmarkList) -> usize;
        fn get(self: &FfiLandmarkList, index: usize) -> SharedPtr<FfiLandmark>;
    }
}
