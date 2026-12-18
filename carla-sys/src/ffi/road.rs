//! `carla_rust::road::element::FfiLaneMarking` (road.hpp).

#[cxx::bridge(namespace = "carla_rust::road::element")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiLaneMarking = crate::ffi::types::FfiLaneMarking;
        #[namespace = "carla::road::element"]
        type LaneMarking_Type = crate::ffi::types::LaneMarking_Type;
        #[namespace = "carla::road::element"]
        type LaneMarking_Color = crate::ffi::types::LaneMarking_Color;
        #[namespace = "carla::road::element"]
        type LaneMarking_LaneChange = crate::ffi::types::LaneMarking_LaneChange;

        #[cxx_name = "type"]
        fn type_(self: &FfiLaneMarking) -> LaneMarking_Type;
        fn color(self: &FfiLaneMarking) -> LaneMarking_Color;
        fn lane_change(self: &FfiLaneMarking) -> LaneMarking_LaneChange;
        fn width(self: &FfiLaneMarking) -> f64;
        fn clone(self: &FfiLaneMarking) -> UniquePtr<FfiLaneMarking>;
    }
}
