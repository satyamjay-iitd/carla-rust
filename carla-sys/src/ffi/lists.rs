//! The plain list wrappers of `carla_rust::client` (client/transform_list.hpp,
//! client/labelled_point_list.hpp, client/environment_object_list.hpp,
//! client/bounding_box_list.hpp, client/traffic_light_list.hpp) and
//! `carla_rust::rpc::FfiEnvironmentObjectRef` (rpc/environment_object.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiTransformList = crate::ffi::types::FfiTransformList;
        type FfiLabelledPointList = crate::ffi::types::FfiLabelledPointList;
        type FfiEnvironmentObjectList = crate::ffi::types::FfiEnvironmentObjectList;
        type FfiBoundingBoxList = crate::ffi::types::FfiBoundingBoxList;
        type FfiTrafficLightList = crate::ffi::types::FfiTrafficLightList;
        type FfiTrafficLight = crate::ffi::types::FfiTrafficLight;
        #[namespace = "carla_rust::rpc"]
        type FfiEnvironmentObjectRef = crate::ffi::types::FfiEnvironmentObjectRef;
        #[namespace = "carla_rust::rpc"]
        type FfiLabelledPoint = crate::ffi::types::FfiLabelledPoint;
        #[namespace = "carla_rust::geom"]
        type FfiTransform = crate::ffi::types::FfiTransform;
        #[namespace = "carla_rust::geom"]
        type FfiBoundingBox = crate::ffi::types::FfiBoundingBox;
        #[namespace = "carla::rpc"]
        type CityObjectLabel = crate::ffi::types::CityObjectLabel;

        // FfiTransformList
        fn len(self: &FfiTransformList) -> usize;
        fn data(self: &FfiTransformList) -> *const FfiTransform;

        // FfiLabelledPointList
        fn len(self: &FfiLabelledPointList) -> usize;
        fn data(self: &FfiLabelledPointList) -> *const FfiLabelledPoint;

        // FfiEnvironmentObjectList
        fn len(self: &FfiEnvironmentObjectList) -> usize;
        fn get(self: &FfiEnvironmentObjectList, index: usize)
        -> UniquePtr<FfiEnvironmentObjectRef>;

        // FfiBoundingBoxList
        fn len(self: &FfiBoundingBoxList) -> usize;
        fn data(self: &FfiBoundingBoxList) -> *const FfiBoundingBox;

        // FfiTrafficLightList
        fn len(self: &FfiTrafficLightList) -> usize;
        fn get(self: &FfiTrafficLightList, index: usize) -> SharedPtr<FfiTrafficLight>;

        // FfiEnvironmentObjectRef
        fn transform(self: &FfiEnvironmentObjectRef) -> FfiTransform;
        fn bounding_box(self: &FfiEnvironmentObjectRef) -> FfiBoundingBox;
        fn id(self: &FfiEnvironmentObjectRef) -> u64;
        fn name(self: &FfiEnvironmentObjectRef) -> &CxxString;
        #[cxx_name = "type"]
        fn type_(self: &FfiEnvironmentObjectRef) -> CityObjectLabel;
    }
}
