//! `Send`/`Sync` for the opaque C++ types. cxx makes extern C++ types neither;
//! each impl below states why the C++ object is safe to move or share across threads.
//! (The plain-data types in `crate::pod` are `Send + Sync` automatically.)

// carla::client
// SAFETY: ActorBlueprint wraps a SharedPtr which provides thread-safe reference counting.
// The underlying C++ type is immutable after construction.
unsafe impl Send for crate::carla::client::ActorBlueprint {}
unsafe impl Sync for crate::carla::client::ActorBlueprint {}

// carla_rust::client
// SAFETY: All FfiClient operations are thread-safe. The underlying C++ client uses
// thread-safe SharedPtr for reference counting and synchronizes access to network operations.
unsafe impl Send for crate::carla_rust::client::FfiClient {}
unsafe impl Sync for crate::carla_rust::client::FfiClient {}

// SAFETY: FfiWorld is a thread-safe handle to the simulation world. Operations are
// synchronized by the CARLA server, and the SharedPtr provides thread-safe ownership.
unsafe impl Send for crate::carla_rust::client::FfiWorld {}
unsafe impl Sync for crate::carla_rust::client::FfiWorld {}

// SAFETY: FfiActor represents an immutable handle to an actor in the simulation.
// The underlying SharedPtr provides thread-safe reference counting.
unsafe impl Send for crate::carla_rust::client::FfiActor {}
unsafe impl Sync for crate::carla_rust::client::FfiActor {}

// SAFETY: FfiBlueprintLibrary is a read-only collection of actor blueprints.
// The underlying data is immutable and SharedPtr ensures thread-safe ownership.
unsafe impl Send for crate::carla_rust::client::FfiBlueprintLibrary {}
unsafe impl Sync for crate::carla_rust::client::FfiBlueprintLibrary {}

// SAFETY: FfiLandmark represents an immutable map landmark (traffic sign, light, etc.).
// The underlying SharedPtr provides thread-safe reference counting.
unsafe impl Send for crate::carla_rust::client::FfiLandmark {}
unsafe impl Sync for crate::carla_rust::client::FfiLandmark {}

// SAFETY: FfiMap is a read-only representation of the simulation map.
// The map data is immutable and SharedPtr ensures thread-safe ownership.
unsafe impl Send for crate::carla_rust::client::FfiMap {}
unsafe impl Sync for crate::carla_rust::client::FfiMap {}

// SAFETY: FfiSensor wraps a SharedPtr to a sensor actor. While sensors can be configured,
// the handle itself is thread-safe and sensor operations are synchronized by the server.
unsafe impl Send for crate::carla_rust::client::FfiSensor {}
unsafe impl Sync for crate::carla_rust::client::FfiSensor {}

// SAFETY: FfiVehicle wraps a SharedPtr to a vehicle actor. The handle is thread-safe
// and vehicle control operations are synchronized by the CARLA server.
unsafe impl Send for crate::carla_rust::client::FfiVehicle {}
unsafe impl Sync for crate::carla_rust::client::FfiVehicle {}

// SAFETY: FfiWalker wraps a SharedPtr to a walker (pedestrian) actor. The handle is thread-safe
// and walker control operations are synchronized by the CARLA server.
unsafe impl Send for crate::carla_rust::client::FfiWalker {}
unsafe impl Sync for crate::carla_rust::client::FfiWalker {}

// SAFETY: FfiTrafficSign wraps a SharedPtr to an immutable traffic sign actor.
// The underlying data is thread-safe.
unsafe impl Send for crate::carla_rust::client::FfiTrafficSign {}
unsafe impl Sync for crate::carla_rust::client::FfiTrafficSign {}

// SAFETY: FfiTrafficLight wraps a SharedPtr to a traffic light actor.
// Operations are synchronized by the CARLA server.
unsafe impl Send for crate::carla_rust::client::FfiTrafficLight {}
unsafe impl Sync for crate::carla_rust::client::FfiTrafficLight {}

// SAFETY: FfiWaypoint represents an immutable point on the road network.
// The waypoint data is read-only and SharedPtr ensures thread-safe ownership.
unsafe impl Send for crate::carla_rust::client::FfiWaypoint {}
unsafe impl Sync for crate::carla_rust::client::FfiWaypoint {}

// SAFETY: FfiActorList is a read-only container of actor SharedPtrs.
// The list itself is immutable and all contained actors are thread-safe.
unsafe impl Send for crate::carla_rust::client::FfiActorList {}
unsafe impl Sync for crate::carla_rust::client::FfiActorList {}

// SAFETY: FfiTransformList is a read-only container of transform data.
// All data is immutable POD types (position/rotation).
unsafe impl Send for crate::carla_rust::client::FfiTransformList {}
unsafe impl Sync for crate::carla_rust::client::FfiTransformList {}

// SAFETY: FfiLandmarkList is a read-only container of landmark SharedPtrs.
// The list and all landmarks are immutable.
unsafe impl Send for crate::carla_rust::client::FfiLandmarkList {}
unsafe impl Sync for crate::carla_rust::client::FfiLandmarkList {}

// SAFETY: FfiWorldSnapshot is an immutable snapshot of world state at a point in time.
// All data is read-only and can be safely shared across threads.
unsafe impl Send for crate::carla_rust::client::FfiWorldSnapshot {}
unsafe impl Sync for crate::carla_rust::client::FfiWorldSnapshot {}

// SAFETY: FfiActorSnapshot is an immutable snapshot of actor state at a point in time.
// All data is read-only and can be safely shared across threads.
unsafe impl Send for crate::carla_rust::client::FfiActorSnapshot {}
unsafe impl Sync for crate::carla_rust::client::FfiActorSnapshot {}

// SAFETY: FfiActorSnapshotList is an immutable list of actor snapshots.
// All data is read-only and can be safely shared across threads.
unsafe impl Send for crate::carla_rust::client::FfiActorSnapshotList {}
unsafe impl Sync for crate::carla_rust::client::FfiActorSnapshotList {}

// SAFETY: FfiWaypointList is a read-only container of waypoint pointers.
// All waypoints are immutable and the list itself is read-only.
unsafe impl Send for crate::carla_rust::client::FfiWaypointList {}
unsafe impl Sync for crate::carla_rust::client::FfiWaypointList {}

// SAFETY: FfiJunction represents an immutable junction in the road network.
// The junction data is read-only and SharedPtr ensures thread-safe ownership.
unsafe impl Send for crate::carla_rust::client::FfiJunction {}
unsafe impl Sync for crate::carla_rust::client::FfiJunction {}

// SAFETY: FfiTrafficLightList is a read-only container of traffic light pointers.
// All traffic lights are thread-safe and the list is immutable.
unsafe impl Send for crate::carla_rust::client::FfiTrafficLightList {}
unsafe impl Sync for crate::carla_rust::client::FfiTrafficLightList {}

// SAFETY: FfiBoundingBoxList is a read-only container of bounding box data.
// All data is POD types (geometry data) and the container is immutable.
unsafe impl Send for crate::carla_rust::client::FfiBoundingBoxList {}
unsafe impl Sync for crate::carla_rust::client::FfiBoundingBoxList {}

// SAFETY: FfiLabelledPointList is a read-only container of labelled point data.
// All data is POD types and the container is immutable.
unsafe impl Send for crate::carla_rust::client::FfiLabelledPointList {}
unsafe impl Sync for crate::carla_rust::client::FfiLabelledPointList {}

// SAFETY: FfiEnvironmentObjectList is a read-only container of environment object data.
// The container and all contained data are immutable.
unsafe impl Send for crate::carla_rust::client::FfiEnvironmentObjectList {}
unsafe impl Sync for crate::carla_rust::client::FfiEnvironmentObjectList {}

// SAFETY: FfiActorVec is a read-only vector of actor SharedPtrs.
// All actors are thread-safe and the vector is immutable.
unsafe impl Send for crate::carla_rust::client::FfiActorVec {}
unsafe impl Sync for crate::carla_rust::client::FfiActorVec {}

// SAFETY: FfiLightManager manages global light state and uses SharedPtr for thread-safe ownership.
// Light operations are synchronized by the CARLA server.
unsafe impl Send for crate::carla_rust::client::FfiLightManager {}
unsafe impl Sync for crate::carla_rust::client::FfiLightManager {}

// SAFETY: FfiLightList is a read-only container of light data.
// The container is immutable after creation.
unsafe impl Send for crate::carla_rust::client::FfiLightList {}
unsafe impl Sync for crate::carla_rust::client::FfiLightList {}

// carla_rust::road::element
// SAFETY: FfiLaneMarking is a read-only wrapper around lane marking data.
// All data is immutable and can be safely sent across threads.
unsafe impl Send for crate::carla_rust::road::element::FfiLaneMarking {}

// OpendriveGenerationParameters contains configuration data for map generation.
unsafe impl Send for crate::carla::rpc::OpendriveGenerationParameters {}
unsafe impl Sync for crate::carla::rpc::OpendriveGenerationParameters {}

// CityObjectLabel is a C-style enum for semantic segmentation labels.
unsafe impl Send for crate::carla::rpc::CityObjectLabel {}
unsafe impl Sync for crate::carla::rpc::CityObjectLabel {}

// SAFETY: FfiEpisodeSettings wraps carla::rpc::EpisodeSettings which is POD.
// It is safe to send and share across threads.
unsafe impl Send for crate::carla_rust::rpc::FfiEpisodeSettings {}
unsafe impl Sync for crate::carla_rust::rpc::FfiEpisodeSettings {}

// carla_rust::sensor
// SAFETY: FfiSensorData is a SharedPtr wrapper to sensor data.
// The underlying data is immutable after creation and SharedPtr ensures thread-safe ownership.
unsafe impl Send for crate::carla_rust::sensor::FfiSensorData {}
unsafe impl Sync for crate::carla_rust::sensor::FfiSensorData {}

// CollisionEvent contains immutable collision data (actor refs, impulse).
unsafe impl Send for crate::carla_rust::sensor::data::FfiCollisionEvent {}
unsafe impl Sync for crate::carla_rust::sensor::data::FfiCollisionEvent {}

// CustomV2XEvent holds the messages one V2X sensor received in one frame.
unsafe impl Send for crate::carla_rust::sensor::data::FfiCustomV2XEvent {}
unsafe impl Sync for crate::carla_rust::sensor::data::FfiCustomV2XEvent {}

// GnssMeasurement contains GPS coordinate data (latitude, longitude, altitude).
unsafe impl Send for crate::carla_rust::sensor::data::FfiGnssMeasurement {}
unsafe impl Sync for crate::carla_rust::sensor::data::FfiGnssMeasurement {}

// Image contains pixel data that is immutable after capture.
unsafe impl Send for crate::carla_rust::sensor::data::FfiImage {}
unsafe impl Sync for crate::carla_rust::sensor::data::FfiImage {}

// ImuMeasurement contains IMU sensor data (accelerometer, gyroscope, compass).
unsafe impl Send for crate::carla_rust::sensor::data::FfiImuMeasurement {}
unsafe impl Sync for crate::carla_rust::sensor::data::FfiImuMeasurement {}

// LaneInvasionEvent contains immutable lane invasion data.
unsafe impl Send for crate::carla_rust::sensor::data::FfiLaneInvasionEvent {}
unsafe impl Sync for crate::carla_rust::sensor::data::FfiLaneInvasionEvent {}

// LidarMeasurement contains immutable point cloud data.
unsafe impl Send for crate::carla_rust::sensor::data::FfiLidarMeasurement {}
unsafe impl Sync for crate::carla_rust::sensor::data::FfiLidarMeasurement {}

// ObstacleDetectionEvent contains immutable obstacle detection data.
unsafe impl Send for crate::carla_rust::sensor::data::FfiObstacleDetectionEvent {}
unsafe impl Sync for crate::carla_rust::sensor::data::FfiObstacleDetectionEvent {}

// RadarMeasurement contains immutable radar detection data.
unsafe impl Send for crate::carla_rust::sensor::data::FfiRadarMeasurement {}
unsafe impl Sync for crate::carla_rust::sensor::data::FfiRadarMeasurement {}

// SemanticLidarMeasurement contains immutable semantic point cloud data.
unsafe impl Send for crate::carla_rust::sensor::data::FfiSemanticLidarMeasurement {}
unsafe impl Sync for crate::carla_rust::sensor::data::FfiSemanticLidarMeasurement {}

// carla_rust::traffic_manager
// SAFETY: FfiTrafficManager is a thread-safe handle to the traffic manager.
// Operations are synchronized internally by the CARLA server.
unsafe impl Send for crate::carla_rust::traffic_manager::FfiTrafficManager {}
unsafe impl Sync for crate::carla_rust::traffic_manager::FfiTrafficManager {}

// SAFETY: FfiAction contains immutable traffic action data.
// It is safe to send and share across threads.
unsafe impl Send for crate::carla_rust::traffic_manager::FfiAction {}
unsafe impl Sync for crate::carla_rust::traffic_manager::FfiAction {}

// SAFETY: FfiActionBuffer is a read-only buffer of traffic actions.
// The buffer is immutable after creation and can be safely shared.
unsafe impl Send for crate::carla_rust::traffic_manager::FfiActionBuffer {}
unsafe impl Sync for crate::carla_rust::traffic_manager::FfiActionBuffer {}

/// `Debug` as `Type::Variant`, the format these two enums have always printed (the
/// other shared enums use cxx's derived `Debug`, which prints the bare variant).
macro_rules! debug_as_path {
    ($ty:ident: $($variant:ident),+ $(,)?) => {
        impl std::fmt::Debug for crate::ffi::types::$ty {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let name = match *self {
                    $(Self::$variant => stringify!($variant),)+
                    _ => return write!(f, "{}({})", stringify!($ty), self.repr),
                };
                write!(f, "{}::{}", stringify!($ty), name)
            }
        }
    };
}

debug_as_path!(TrafficLightState: Red, Yellow, Green, Off, Unknown, SIZE);
debug_as_path!(VehicleFailureState: None, Rollover, Engine, TirePuncture);
