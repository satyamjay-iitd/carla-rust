#pragma once

#include <memory>
#include <string>
#include <vector>
#include "carla/client/ActorBlueprint.h"
#include "carla/rpc/ActorDescription.h"

namespace carla_rust {
namespace client {
using carla::client::ActorBlueprint;
using carla::rpc::ActorDescription;

// functions
inline std::unique_ptr<ActorBlueprint> copy_actor_blueprint(const ActorBlueprint& ref) {
    return std::make_unique<ActorBlueprint>(ref);
}

// Wrappers for the native ActorBlueprint methods whose signatures cxx can't bind
// directly (by-value std::string / std::vector / class). carla-sys exposes them as
// methods of `carla::client::ActorBlueprint` (src/ffi/blueprint.rs).
inline std::unique_ptr<std::vector<std::string>> ActorBlueprint_GetTags(
    const ActorBlueprint& blueprint) {
    return std::make_unique<std::vector<std::string>>(blueprint.GetTags());
}

inline void ActorBlueprint_SetAttribute(ActorBlueprint& blueprint, const std::string& id,
                                        const std::string& value) {
    blueprint.SetAttribute(id, value);
}

inline std::unique_ptr<ActorDescription> ActorBlueprint_MakeActorDescription(
    const ActorBlueprint& blueprint) {
    return std::make_unique<ActorDescription>(blueprint.MakeActorDescription());
}
}  // namespace client
}  // namespace carla_rust
