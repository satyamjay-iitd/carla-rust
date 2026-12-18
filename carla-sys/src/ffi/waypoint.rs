//! `carla_rust::client::{FfiWaypoint, FfiWaypointList, FfiWaypointPair, FfiJunction}`
//! (client/waypoint.hpp, client/waypoint_list.hpp, client/waypoint_pair.hpp,
//! client/junction.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiWaypoint = crate::ffi::types::FfiWaypoint;
        type FfiWaypointList = crate::ffi::types::FfiWaypointList;
        type FfiWaypointPair = crate::ffi::types::FfiWaypointPair;
        type FfiJunction = crate::ffi::types::FfiJunction;
        type FfiLandmarkList = crate::ffi::types::FfiLandmarkList;
        #[namespace = "carla_rust::road::element"]
        type FfiLaneMarking = crate::ffi::types::FfiLaneMarking;
        #[namespace = "carla_rust::geom"]
        type FfiTransform = crate::ffi::types::FfiTransform;
        #[namespace = "carla_rust::geom"]
        type FfiBoundingBox = crate::ffi::types::FfiBoundingBox;
        #[namespace = "carla::road"]
        type Lane_LaneType = crate::ffi::types::Lane_LaneType;
        #[namespace = "carla::road::element"]
        type LaneMarking_LaneChange = crate::ffi::types::LaneMarking_LaneChange;

        // FfiWaypoint
        fn GetId(self: &FfiWaypoint) -> u64;
        fn GetRoadId(self: &FfiWaypoint) -> u32;
        fn GetSectionId(self: &FfiWaypoint) -> u32;
        fn GetLaneId(self: &FfiWaypoint) -> i32;
        fn GetDistance(self: &FfiWaypoint) -> f64;
        fn GetTransform(self: &FfiWaypoint) -> FfiTransform;
        fn GetJunctionId(self: &FfiWaypoint) -> i32;
        fn IsJunction(self: &FfiWaypoint) -> bool;
        fn GetJunction(self: &FfiWaypoint, error: Pin<&mut FfiError>) -> SharedPtr<FfiJunction>;
        fn GetLaneWidth(self: &FfiWaypoint) -> f64;
        fn GetType(self: &FfiWaypoint) -> Lane_LaneType;
        fn GetNext(
            self: &FfiWaypoint,
            distance: f64,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWaypointList>;
        fn GetPrevious(
            self: &FfiWaypoint,
            distance: f64,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWaypointList>;
        fn GetNextUntilLaneEnd(
            self: &FfiWaypoint,
            distance: f64,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWaypointList>;
        fn GetPreviousUntilLaneStart(
            self: &FfiWaypoint,
            distance: f64,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWaypointList>;
        fn GetRight(self: &FfiWaypoint, error: Pin<&mut FfiError>) -> SharedPtr<FfiWaypoint>;
        fn GetLeft(self: &FfiWaypoint, error: Pin<&mut FfiError>) -> SharedPtr<FfiWaypoint>;
        fn GetRightLaneMarking(
            self: &FfiWaypoint,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLaneMarking>;
        fn GetLeftLaneMarking(
            self: &FfiWaypoint,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLaneMarking>;
        fn GetLaneChange(self: &FfiWaypoint) -> LaneMarking_LaneChange;
        fn GetAllLandmarksInDistance(
            self: &FfiWaypoint,
            distance: f64,
            stop_at_junction: bool,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLandmarkList>;
        fn GetLandmarksOfTypeInDistance(
            self: &FfiWaypoint,
            distance: f64,
            filter_type: &CxxString,
            stop_at_junction: bool,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLandmarkList>;

        // FfiWaypointList
        fn len(self: &FfiWaypointList) -> usize;
        fn get(self: &FfiWaypointList, index: usize) -> SharedPtr<FfiWaypoint>;

        // FfiWaypointPair
        fn first(self: &FfiWaypointPair) -> SharedPtr<FfiWaypoint>;
        fn second(self: &FfiWaypointPair) -> SharedPtr<FfiWaypoint>;

        // FfiJunction
        fn GetId(self: &FfiJunction) -> i32;
        fn GetWaypoints(
            self: &FfiJunction,
            type_: Lane_LaneType,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<FfiWaypointPair>>;
        fn GetBoundingBox(self: &FfiJunction, error: Pin<&mut FfiError>) -> FfiBoundingBox;
    }
}
