//! Low-level FFI bindings to the CARLA C++ client library.
//!
//! ⚠️ **Warning:** This crate provides unsafe, low-level FFI bindings.
//! Most users should use the [`carla`](https://docs.rs/carla) crate instead,
//! which provides safe, idiomatic Rust wrappers around these bindings.
//!
//! # Overview
//!
//! `carla-sys` exposes the C++ CARLA client library to Rust through hand-written
//! [cxx](https://docs.rs/cxx) bridges (`src/ffi/`) over a C++ wrapper layer (`csrc/`).
//! This crate handles:
//!
//! - Building and linking the CARLA C++ client library
//! - Compiling the C++ wrapper layer and the cxx bridges that bind it
//! - Providing minimal safe wrappers (e.g., `Send` and `Sync` implementations)
//!
//! # Safety
//!
//! **This crate is not intended for direct use.** The FFI bindings are largely
//! `unsafe` and require careful handling of:
//!
//! - Raw pointers and null pointer checks
//! - C++ object lifetimes and ownership
//! - Memory management across the FFI boundary
//! - Thread safety of C++ objects
//!
//! The [`carla`](https://docs.rs/carla) crate provides safe abstractions over
//! these unsafe operations.
//!
//! # Building
//!
//! This crate requires either:
//! 1. **Prebuilt binaries** - Downloaded automatically for supported platforms
//! 2. **Building from source** - Requires CARLA source and C++ build tools
//!
//! ## Environment Variables
//!
//! - `CARLA_DIR` - Path to CARLA installation or source directory
//! - `TARGET` - Rust target triple (set automatically by cargo)
//! - `OUT_DIR` - Build output directory (set automatically by cargo)
//!
//! ## Features
//!
//! - `build-prebuilt` - Build CARLA C++ library from source and save as prebuilt tarball with bindings for distribution
//! - `docs-only` - Generate documentation without C++ library (for docs.rs)
//!
//! # C++ Version Compatibility
//!
//! This crate is compatible with **CARLA 0.9.14**. Different CARLA versions
//! may have incompatible C++ APIs.
//!
//! # Thread Safety
//!
//! Most C++ types are wrapped with `unsafe impl Send` and `unsafe impl Sync`
//! in the `impls` module. See `carla-sys/src/impls.rs` for safety documentation
//! on each implementation.
//!
//! # Examples
//!
//! **Direct use of this crate is not recommended.** Use the [`carla`] crate instead.
//!
//! If you must use `carla-sys` directly (e.g., for custom bindings):
//!
//! ```ignore
//! use carla_sys::carla_rust::client::FfiClient;
//!
//! unsafe {
//!     // Create a client - requires manual memory management
//!     let client = FfiClient::new("localhost", 2000, 0);
//!     // ... use client (careful with lifetimes and ownership!)
//! }
//! ```
//!
//! # Links
//!
//! - [CARLA Simulator](https://carla.org/)
//! - [CARLA C++ Reference](https://carla.readthedocs.io/en/0.9.14/ref_cpp/)
//! - [`carla` crate](https://docs.rs/carla) - Safe Rust bindings
//! - [cxx](https://cxx.rs) - safe Rust/C++ interop
//!
//! # See Also
//!
//! - [`carla`] - Safe, high-level Rust bindings (use this instead!)

// The bridges keep C++'s names (`GetWorld`, `FfiError`), so the crate's API looks
// like the C++ wrapper layer it binds.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]
#![allow(clippy::missing_safety_doc, clippy::too_many_arguments)]

pub mod ffi;
pub mod pod;
mod tm_constants;

mod impls;

/// The C++ wrapper layer (`csrc/carla_rust`), by namespace.
pub mod carla_rust {
    /// `void`, for the `void*` callback parameters of `FfiSensor::Listen`.
    pub use crate::ffi::types::c_void;
    pub mod client {
        pub use crate::{
            ffi::{
                blueprint::*,
                debug_helper::*,
                types::{
                    FfiActor, FfiActorAttributeValue, FfiActorAttributeValueList, FfiActorList,
                    FfiActorSnapshot, FfiActorSnapshotList, FfiActorVec, FfiBlueprintLibrary,
                    FfiBoundingBoxList, FfiClient, FfiCommandBatch, FfiCommandResponse,
                    FfiDebugHelper, FfiEnvironmentObjectList, FfiError, FfiJunction,
                    FfiLabelledPointList, FfiLandmark, FfiLandmarkList, FfiLightList,
                    FfiLightManager, FfiLightRef, FfiMap, FfiSensor, FfiTrafficLight,
                    FfiTrafficLightList, FfiTrafficSign, FfiTransformList, FfiVehicle, FfiWalker,
                    FfiWalkerAIController, FfiWaypoint, FfiWaypointList, FfiWaypointPair, FfiWorld,
                    FfiWorldSnapshot,
                },
            },
            pod::FfiClientLightState,
        };
    }
    pub mod geom {
        pub use crate::pod::{
            FfiBoundingBox, FfiGeoLocation, FfiLocation, FfiRotation, FfiTransform, FfiVector2D,
            FfiVector3D,
        };
    }
    pub mod road {
        pub mod element {
            pub use crate::ffi::types::FfiLaneMarking;
        }
    }
    pub mod rpc {
        pub use crate::ffi::walker_bone::*;
        /// `carla_rust::rpc::FfiActorId` (rpc/actor_id.hpp), an alias of `uint32_t`.
        pub type FfiActorId = u32;
        pub use crate::{
            ffi::types::{
                FfiBoneTransformDataIn, FfiBoneTransformDataOut, FfiEnvironmentObjectRef,
                FfiEpisodeSettings, FfiRpcLightGroup, FfiTextureColor, FfiTextureFloatColor,
                FfiVehicleLightStateElementRef, FfiVehicleLightStateList, FfiVehiclePhysicsControl,
                FfiVehicleTelemetryData, FfiWalkerBoneControlIn, FfiWalkerBoneControlOut,
                FfiWheelPhysicsControl,
            },
            pod::{FfiLabelledPoint, FfiRpcColor, FfiRpcLightState},
        };
    }
    pub mod sensor {
        pub use crate::ffi::types::FfiSensorData;
        pub mod data {
            pub use crate::{
                ffi::types::{
                    FfiCollisionEvent, FfiCustomV2XEvent, FfiDVSEventArray, FfiGnssMeasurement,
                    FfiImage, FfiImuMeasurement, FfiLaneInvasionEvent, FfiLidarMeasurement,
                    FfiObstacleDetectionEvent, FfiOpticalFlowImage, FfiRadarMeasurement,
                    FfiSemanticLidarMeasurement,
                },
                pod::{
                    FfiColor, FfiLidarDetection, FfiOpticalFlowPixel, FfiSemanticLidarDetection,
                },
            };
        }
    }
    pub mod traffic_manager {
        pub use crate::ffi::types::{FfiAction, FfiActionBuffer, FfiTrafficManager};
    }
    pub mod utils {
        pub use crate::ffi::utils::*;
    }
}

/// Native CARLA types the bindings name directly, by namespace.
pub mod carla {
    pub mod client {
        pub use crate::{ffi::types::ActorBlueprint, pod::Timestamp};
    }
    pub mod geom {
        pub use crate::pod::{GeoLocation, Rotation, Vector2D, Vector3D};
    }
    pub mod road {
        pub use crate::ffi::types::{Lane_LaneType, SignalOrientation};
        pub mod element {
            pub use crate::ffi::types::{
                LaneMarking_Color, LaneMarking_LaneChange, LaneMarking_Type,
            };
        }
    }
    pub mod rpc {
        #[cfg(not(carla_version_0100_plus))]
        pub use crate::pod::WheelPhysicsControl;
        pub use crate::{
            ffi::types::{
                ActorAttributeType, ActorDescription, AttachmentType, CityObjectLabel,
                OpendriveGenerationParameters, TrafficLightState, VehicleDoor, VehicleFailureState,
                VehicleLightState_LightState, VehicleWheelLocation,
            },
            pod::{
                AckermannControllerSettings, GearPhysicsControl, VehicleAckermannControl,
                VehicleControl, WalkerControl, WeatherParameters, WheelTelemetryData,
            },
        };
    }
    pub mod sensor {
        pub mod data {
            pub use crate::pod::{DVSEvent, RadarDetection};
        }
    }
    pub mod traffic_manager {
        pub use crate::{ffi::types::RoadOption, tm_constants::constants};
    }
}
