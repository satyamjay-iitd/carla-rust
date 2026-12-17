//! `carla_rust::client::FfiMap` (client/map.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiMap = crate::ffi::types::FfiMap;
        type FfiWaypoint = crate::ffi::types::FfiWaypoint;
        type FfiWaypointList = crate::ffi::types::FfiWaypointList;
        type FfiWaypointPair = crate::ffi::types::FfiWaypointPair;
        type FfiJunction = crate::ffi::types::FfiJunction;
        type FfiLandmark = crate::ffi::types::FfiLandmark;
        type FfiLandmarkList = crate::ffi::types::FfiLandmarkList;
        type FfiTransformList = crate::ffi::types::FfiTransformList;
        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::ffi::types::FfiLocation;
        #[namespace = "carla_rust::geom"]
        type FfiGeoLocation = crate::ffi::types::FfiGeoLocation;

        fn GetName(self: &FfiMap) -> &CxxString;
        fn GetOpenDrive(self: &FfiMap) -> &CxxString;
        fn GetRecommendedSpawnPoints(
            self: &FfiMap,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiTransformList>;
        fn GetWaypoint(
            self: &FfiMap,
            location: &FfiLocation,
            project_to_road: bool,
            lane_type: i32,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiWaypoint>;
        fn GetWaypointXODR(
            self: &FfiMap,
            road_id: u32,
            lane_id: i32,
            s: f32,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiWaypoint>;
        fn GetTopology(
            self: &FfiMap,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<FfiWaypointPair>>;
        fn GenerateWaypoints(
            self: &FfiMap,
            distance: f64,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWaypointList>;
        fn GetGeoReference(self: &FfiMap, error: Pin<&mut FfiError>) -> FfiGeoLocation;
        fn TransformToGeolocation(
            self: &FfiMap,
            location: &FfiLocation,
            error: Pin<&mut FfiError>,
        ) -> FfiGeoLocation;
        fn GetAllCrosswalkZones(
            self: &FfiMap,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<FfiLocation>>;
        fn CookInMemoryMap(self: &FfiMap, path: &CxxString, error: Pin<&mut FfiError>);
        fn GetJunction(
            self: &FfiMap,
            waypoint: &FfiWaypoint,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiJunction>;
        fn GetAllLandmarks(self: &FfiMap, error: Pin<&mut FfiError>) -> UniquePtr<FfiLandmarkList>;
        fn GetLandmarksFromId(
            self: &FfiMap,
            id: &CxxString,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLandmarkList>;
        fn GetAllLandmarksOfType(
            self: &FfiMap,
            type_: &CxxString,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLandmarkList>;
        fn GetLandmarkGroup(
            self: &FfiMap,
            landmark: &FfiLandmark,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLandmarkList>;
    }
}
