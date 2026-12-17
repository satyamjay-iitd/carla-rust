// Method names mirror the C++ wrappers (`len` without `is_empty`, `clone`).
#![allow(clippy::len_without_is_empty, clippy::should_implement_trait)]

//! The cxx bridges. Every file in this directory except this one is a bridge that
//! build.rs hands to cxx-build; `types.rs` declares the types, the others the
//! functions and methods of one area of the C++ wrapper layer (`csrc/carla_rust`).
//!
//! A bridge's `ffi` module is private. Free functions a bridge declares are
//! re-exported from the file's top level (`pub use self::ffi::{...};`) and from
//! there into the C++-namespace modules of `lib.rs`; methods need no re-export.

pub mod types;

pub mod actor;
pub mod actor_list;
pub mod blueprint;
pub mod client;
pub mod command_batch;
pub mod debug_helper;
pub mod episode_settings;
pub mod error;
pub mod geom;
pub mod landmark;
pub mod light;
pub mod lists;
pub mod map;
pub mod physics;
pub mod physics_legacy;
pub mod road;
pub mod sensor;
pub mod sensor_data;
pub mod snapshot;
pub mod telemetry;
pub mod texture;
pub mod traffic_light;
pub mod traffic_manager;
pub mod utils;
pub mod vehicle;
pub mod vehicle_light_state;
pub mod walker;
pub mod walker_bone;
pub mod waypoint;
pub mod world;
