//! `carla_rust::client::FfiBlueprintLibrary` (client/blueprint_library.hpp), the
//! native `carla::client::ActorBlueprint` and `copy_actor_blueprint`
//! (client/actor_blueprint.hpp), `carla_rust::client::FfiActorAttributeValue`
//! (client/actor_attribute.hpp) and `carla_rust::client::FfiActorAttributeValueList`
//! (client/actor_attribute_value_list.hpp).
//!
//! The `ActorBlueprint` methods cxx can't bind directly (`GetTags`, `SetAttribute`,
//! `MakeActorDescription`) go through `ActorBlueprint_*` wrapper functions and are
//! given back their method form by the `impl ActorBlueprint` below.

use cxx::{CxxString, CxxVector, UniquePtr};
use std::pin::Pin;

use crate::ffi::types::{ActorBlueprint, ActorDescription};

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiBlueprintLibrary = crate::ffi::types::FfiBlueprintLibrary;
        type FfiActorAttributeValue = crate::ffi::types::FfiActorAttributeValue;
        type FfiActorAttributeValueList = crate::ffi::types::FfiActorAttributeValueList;
        #[namespace = "carla::client"]
        type ActorBlueprint = crate::ffi::types::ActorBlueprint;
        #[namespace = "carla::rpc"]
        type ActorDescription = crate::ffi::types::ActorDescription;
        #[namespace = "carla::rpc"]
        type ActorAttributeType = crate::ffi::types::ActorAttributeType;
        #[namespace = "carla_rust::sensor::data"]
        type FfiColor = crate::ffi::types::FfiColor;

        // FfiBlueprintLibrary
        fn filter(
            self: &FfiBlueprintLibrary,
            pattern: &CxxString,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiBlueprintLibrary>;
        #[cfg(carla_version_0915_plus)]
        fn filter_by_attribute(
            self: &FfiBlueprintLibrary,
            name: &CxxString,
            value: &CxxString,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiBlueprintLibrary>;
        /// Null if not found; points into the library.
        fn find(
            self: &FfiBlueprintLibrary,
            key: &CxxString,
            error: Pin<&mut FfiError>,
        ) -> *const ActorBlueprint;
        /// Null if `pos` is out of range; points into the library.
        fn at(
            self: &FfiBlueprintLibrary,
            pos: usize,
            error: Pin<&mut FfiError>,
        ) -> *const ActorBlueprint;
        fn is_empty(self: &FfiBlueprintLibrary) -> bool;
        fn size(self: &FfiBlueprintLibrary) -> usize;

        // carla::client::ActorBlueprint (native)
        fn GetId(self: &ActorBlueprint) -> &CxxString;
        fn ContainsTag(self: &ActorBlueprint, tag: &CxxString) -> bool;
        fn MatchTags(self: &ActorBlueprint, wildcard_pattern: &CxxString) -> bool;
        fn ContainsAttribute(self: &ActorBlueprint, id: &CxxString) -> bool;
        fn size(self: &ActorBlueprint) -> usize;

        fn copy_actor_blueprint(ref_: &ActorBlueprint) -> UniquePtr<ActorBlueprint>;
        fn ActorBlueprint_GetTags(blueprint: &ActorBlueprint) -> UniquePtr<CxxVector<CxxString>>;
        fn ActorBlueprint_SetAttribute(
            blueprint: Pin<&mut ActorBlueprint>,
            id: &CxxString,
            value: &CxxString,
        );
        fn ActorBlueprint_MakeActorDescription(
            blueprint: &ActorBlueprint,
        ) -> UniquePtr<ActorDescription>;

        // FfiActorAttributeValue
        fn GetId(self: &FfiActorAttributeValue) -> &CxxString;
        fn GetType(self: &FfiActorAttributeValue) -> ActorAttributeType;
        fn GetValue(self: &FfiActorAttributeValue) -> &CxxString;
        fn to_bool(self: &FfiActorAttributeValue) -> bool;
        fn to_int(self: &FfiActorAttributeValue) -> i32;
        fn to_float(self: &FfiActorAttributeValue) -> f32;
        fn to_string(self: &FfiActorAttributeValue) -> UniquePtr<CxxString>;
        fn to_color(self: &FfiActorAttributeValue) -> FfiColor;

        // FfiActorAttributeValueList
        fn len(self: &FfiActorAttributeValueList) -> usize;
        /// Points to `len()` contiguous `FfiActorAttributeValue`s.
        fn data(self: &FfiActorAttributeValueList) -> *const FfiActorAttributeValue;
    }
}

pub use self::ffi::copy_actor_blueprint;

impl ActorBlueprint {
    pub fn GetTags(&self) -> UniquePtr<CxxVector<CxxString>> {
        ffi::ActorBlueprint_GetTags(self)
    }

    /// Aborts if `id` is not an attribute of the blueprint, is not modifiable, or
    /// `value` doesn't fit its type (C++ throws).
    pub fn SetAttribute(self: Pin<&mut Self>, id: &CxxString, value: &CxxString) {
        ffi::ActorBlueprint_SetAttribute(self, id, value)
    }

    pub fn MakeActorDescription(&self) -> UniquePtr<ActorDescription> {
        ffi::ActorBlueprint_MakeActorDescription(self)
    }
}
