//! `carla_rust::client::FfiDebugHelper` and its `FfiDebugHelper_Draw*` free
//! functions (client/debug_helper.hpp).
//!
//! The class's own `Draw*` methods take native CARLA types (`carla::geom::Location`,
//! `carla::sensor::data::Color`, ...) that carla-sys doesn't declare; the free
//! functions take the plain-data `Ffi*` equivalents and are the ones bound.

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiDebugHelper = crate::ffi::types::FfiDebugHelper;
        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::ffi::types::FfiLocation;
        #[namespace = "carla_rust::geom"]
        type FfiBoundingBox = crate::ffi::types::FfiBoundingBox;
        #[namespace = "carla_rust::sensor::data"]
        type FfiColor = crate::ffi::types::FfiColor;
        #[namespace = "carla::geom"]
        type Rotation = crate::ffi::types::Rotation;

        fn FfiDebugHelper_DrawPoint(
            helper: &FfiDebugHelper,
            location: &FfiLocation,
            size: f32,
            color: &FfiColor,
            life_time: f32,
            persistent_lines: bool,
            error: Pin<&mut FfiError>,
        );
        fn FfiDebugHelper_DrawLine(
            helper: &FfiDebugHelper,
            begin: &FfiLocation,
            end: &FfiLocation,
            thickness: f32,
            color: &FfiColor,
            life_time: f32,
            persistent_lines: bool,
            error: Pin<&mut FfiError>,
        );
        fn FfiDebugHelper_DrawArrow(
            helper: &FfiDebugHelper,
            begin: &FfiLocation,
            end: &FfiLocation,
            thickness: f32,
            arrow_size: f32,
            color: &FfiColor,
            life_time: f32,
            persistent_lines: bool,
            error: Pin<&mut FfiError>,
        );
        fn FfiDebugHelper_DrawBox(
            helper: &FfiDebugHelper,
            box_: &FfiBoundingBox,
            rotation: &Rotation,
            thickness: f32,
            color: &FfiColor,
            life_time: f32,
            persistent_lines: bool,
            error: Pin<&mut FfiError>,
        );
        fn FfiDebugHelper_DrawString(
            helper: &FfiDebugHelper,
            location: &FfiLocation,
            text: &CxxString,
            draw_shadow: bool,
            color: &FfiColor,
            life_time: f32,
            persistent_lines: bool,
            error: Pin<&mut FfiError>,
        );
    }
}

pub use self::ffi::{
    FfiDebugHelper_DrawArrow, FfiDebugHelper_DrawBox, FfiDebugHelper_DrawLine,
    FfiDebugHelper_DrawPoint, FfiDebugHelper_DrawString,
};
