//! `carla_rust::sensor::FfiSensorData` (sensor/sensor_data.hpp) and the concrete
//! measurement wrappers of sensor/data/.
//!
//! Accessors returning `const T*` into a measurement's buffer stay raw pointers
//! (`data()`); they are valid while the measurement is alive.

#[cxx::bridge(namespace = "carla_rust::sensor::data")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        #[namespace = "carla_rust::client"]
        type FfiError = crate::ffi::types::FfiError;
        #[namespace = "carla_rust::client"]
        type FfiActor = crate::ffi::types::FfiActor;
        #[namespace = "carla_rust::road::element"]
        type FfiLaneMarking = crate::ffi::types::FfiLaneMarking;
        #[namespace = "carla_rust::geom"]
        type FfiTransform = crate::ffi::types::FfiTransform;
        #[namespace = "carla::geom"]
        type Vector3D = crate::ffi::types::Vector3D;
        #[namespace = "carla::geom"]
        type GeoLocation = crate::ffi::types::GeoLocation;
        #[namespace = "carla::sensor::data"]
        type RadarDetection = crate::ffi::types::RadarDetection;
        #[namespace = "carla::sensor::data"]
        type DVSEvent = crate::ffi::types::DVSEvent;

        #[namespace = "carla_rust::sensor"]
        type FfiSensorData = crate::ffi::types::FfiSensorData;
        type FfiColor = crate::ffi::types::FfiColor;
        type FfiLidarDetection = crate::ffi::types::FfiLidarDetection;
        type FfiSemanticLidarDetection = crate::ffi::types::FfiSemanticLidarDetection;
        type FfiOpticalFlowPixel = crate::ffi::types::FfiOpticalFlowPixel;
        type FfiCollisionEvent = crate::ffi::types::FfiCollisionEvent;
        type FfiCustomV2XEvent = crate::ffi::types::FfiCustomV2XEvent;
        type FfiDVSEventArray = crate::ffi::types::FfiDVSEventArray;
        type FfiGnssMeasurement = crate::ffi::types::FfiGnssMeasurement;
        type FfiImage = crate::ffi::types::FfiImage;
        type FfiImuMeasurement = crate::ffi::types::FfiImuMeasurement;
        type FfiLaneInvasionEvent = crate::ffi::types::FfiLaneInvasionEvent;
        type FfiLidarMeasurement = crate::ffi::types::FfiLidarMeasurement;
        type FfiObstacleDetectionEvent = crate::ffi::types::FfiObstacleDetectionEvent;
        type FfiOpticalFlowImage = crate::ffi::types::FfiOpticalFlowImage;
        type FfiRadarMeasurement = crate::ffi::types::FfiRadarMeasurement;
        type FfiSemanticLidarMeasurement = crate::ffi::types::FfiSemanticLidarMeasurement;

        // FfiSensorData
        fn GetFrame(self: &FfiSensorData) -> usize;
        fn GetTimestamp(self: &FfiSensorData) -> f64;
        fn GetSensorTransform(self: &FfiSensorData) -> FfiTransform;
        // Downcasts; each returns null when the data is of another kind.
        fn to_image(self: &FfiSensorData) -> SharedPtr<FfiImage>;
        fn to_gnss_measurement(self: &FfiSensorData) -> SharedPtr<FfiGnssMeasurement>;
        fn to_imu_measurement(self: &FfiSensorData) -> SharedPtr<FfiImuMeasurement>;
        fn to_collision_event(self: &FfiSensorData) -> SharedPtr<FfiCollisionEvent>;
        fn to_obstacle_detection_event(
            self: &FfiSensorData,
        ) -> SharedPtr<FfiObstacleDetectionEvent>;
        fn to_lane_invasion_event(self: &FfiSensorData) -> SharedPtr<FfiLaneInvasionEvent>;
        fn to_lidar_measurement(self: &FfiSensorData) -> SharedPtr<FfiLidarMeasurement>;
        fn to_semantic_lidar_measurement(
            self: &FfiSensorData,
        ) -> SharedPtr<FfiSemanticLidarMeasurement>;
        fn to_radar_measurement(self: &FfiSensorData) -> SharedPtr<FfiRadarMeasurement>;
        fn to_dvs_event_array(self: &FfiSensorData) -> SharedPtr<FfiDVSEventArray>;
        /// Null before CARLA 0.9.16.
        fn to_custom_v2x_event(self: &FfiSensorData) -> SharedPtr<FfiCustomV2XEvent>;
        fn to_optical_flow_image(self: &FfiSensorData) -> SharedPtr<FfiOpticalFlowImage>;

        // FfiImage
        fn GetWidth(self: &FfiImage) -> usize;
        fn GetHeight(self: &FfiImage) -> usize;
        fn GetFOVAngle(self: &FfiImage) -> f32;
        fn size(self: &FfiImage) -> usize;
        fn data(self: &FfiImage) -> *const FfiColor;
        fn at(self: &FfiImage, pos: usize) -> &FfiColor;

        // FfiOpticalFlowImage
        fn GetWidth(self: &FfiOpticalFlowImage) -> usize;
        fn GetHeight(self: &FfiOpticalFlowImage) -> usize;
        fn GetFOVAngle(self: &FfiOpticalFlowImage) -> f32;
        fn size(self: &FfiOpticalFlowImage) -> usize;
        fn data(self: &FfiOpticalFlowImage) -> *const FfiOpticalFlowPixel;
        fn at(self: &FfiOpticalFlowImage, pos: usize) -> &FfiOpticalFlowPixel;

        // FfiDVSEventArray
        fn GetWidth(self: &FfiDVSEventArray) -> usize;
        fn GetHeight(self: &FfiDVSEventArray) -> usize;
        fn GetFOVAngle(self: &FfiDVSEventArray) -> f32;
        fn size(self: &FfiDVSEventArray) -> usize;
        fn data(self: &FfiDVSEventArray) -> *const DVSEvent;
        fn at(self: &FfiDVSEventArray, pos: usize) -> &DVSEvent;
        fn ToImage(self: &FfiDVSEventArray) -> UniquePtr<CxxVector<FfiColor>>;

        // FfiLidarMeasurement
        fn GetHorizontalAngle(self: &FfiLidarMeasurement) -> f32;
        fn GetChannelCount(self: &FfiLidarMeasurement) -> u32;
        fn GetPointCount(self: &FfiLidarMeasurement, channel: usize) -> u32;
        fn size(self: &FfiLidarMeasurement) -> usize;
        fn data(self: &FfiLidarMeasurement) -> *const FfiLidarDetection;
        fn at(self: &FfiLidarMeasurement, pos: usize) -> &FfiLidarDetection;

        // FfiSemanticLidarMeasurement
        fn GetHorizontalAngle(self: &FfiSemanticLidarMeasurement) -> f32;
        fn GetChannelCount(self: &FfiSemanticLidarMeasurement) -> u32;
        fn GetPointCount(self: &FfiSemanticLidarMeasurement, channel: usize) -> u32;
        fn size(self: &FfiSemanticLidarMeasurement) -> usize;
        fn data(self: &FfiSemanticLidarMeasurement) -> *const FfiSemanticLidarDetection;
        fn at(self: &FfiSemanticLidarMeasurement, pos: usize) -> &FfiSemanticLidarDetection;

        // FfiRadarMeasurement
        fn GetDetectionAmount(self: &FfiRadarMeasurement) -> usize;
        fn size(self: &FfiRadarMeasurement) -> usize;
        fn data(self: &FfiRadarMeasurement) -> *const RadarDetection;
        fn at(self: &FfiRadarMeasurement, pos: usize) -> &RadarDetection;

        // FfiImuMeasurement
        fn GetAccelerometer(self: &FfiImuMeasurement) -> Vector3D;
        fn GetGyroscope(self: &FfiImuMeasurement) -> Vector3D;
        fn GetCompass(self: &FfiImuMeasurement) -> f32;

        // FfiGnssMeasurement
        fn GetGeoLocation(self: &FfiGnssMeasurement) -> GeoLocation;
        fn GetLongitude(self: &FfiGnssMeasurement) -> f64;
        fn GetLatitude(self: &FfiGnssMeasurement) -> f64;
        fn GetAltitude(self: &FfiGnssMeasurement) -> f64;

        // FfiCollisionEvent
        fn GetActor(self: &FfiCollisionEvent, error: Pin<&mut FfiError>) -> SharedPtr<FfiActor>;
        /// Null when the other party is not an actor (e.g. static geometry).
        fn GetOtherActor(
            self: &FfiCollisionEvent,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiActor>;
        fn GetNormalImpulse(self: &FfiCollisionEvent) -> &Vector3D;

        // FfiLaneInvasionEvent
        fn GetActor(self: &FfiLaneInvasionEvent, error: Pin<&mut FfiError>) -> SharedPtr<FfiActor>;
        fn GetCrossedLaneMarkings(self: &FfiLaneInvasionEvent) -> &CxxVector<FfiLaneMarking>;

        // FfiObstacleDetectionEvent
        fn GetActor(
            self: &FfiObstacleDetectionEvent,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiActor>;
        fn GetOtherActor(
            self: &FfiObstacleDetectionEvent,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiActor>;
        fn GetDistance(self: &FfiObstacleDetectionEvent) -> f32;

        // FfiCustomV2XEvent (a stub that is never constructed before CARLA 0.9.16)
        fn size(self: &FfiCustomV2XEvent) -> usize;
        fn power_at(self: &FfiCustomV2XEvent, index: usize) -> f32;
        fn station_id_at(self: &FfiCustomV2XEvent, index: usize) -> i64;
        fn message_at(self: &FfiCustomV2XEvent, index: usize) -> UniquePtr<CxxString>;
    }
}
