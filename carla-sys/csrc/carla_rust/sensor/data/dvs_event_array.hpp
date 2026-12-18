#pragma once

#include "carla/sensor/data/DVSEventArray.h"
#include "color.hpp"
#include <cstddef>
#include <cstdint>
#include <memory>
#include <vector>

namespace carla_rust {
namespace sensor {
namespace data {

using carla::SharedPtr;
using carla::sensor::data::DVSEvent;
using carla::sensor::data::DVSEventArray;

// carla-sys/src/pod.rs mirrors DVSEvent as a #[repr(C)] struct (bound as an opaque
// cxx type, as its user-defined copy/move constructors make it non-trivial); keep
// the two layouts equal (CARLA packs it: #pragma pack(push, 1)).
static_assert(offsetof(DVSEvent, x) == 0, "DVSEvent layout changed; update src/pod.rs");
static_assert(offsetof(DVSEvent, y) == 2, "DVSEvent layout changed; update src/pod.rs");
static_assert(offsetof(DVSEvent, t) == 4, "DVSEvent layout changed; update src/pod.rs");
static_assert(offsetof(DVSEvent, pol) == 12, "DVSEvent layout changed; update src/pod.rs");
static_assert(sizeof(DVSEvent) == 13 && alignof(DVSEvent) == 1,
              "DVSEvent layout changed; update src/pod.rs");

// FFI wrapper for DVSEventArray
class FfiDVSEventArray {
public:
    FfiDVSEventArray(SharedPtr<DVSEventArray>&& base) : inner_(std::move(base)) {}

    size_t GetWidth() const { return inner_->GetWidth(); }

    size_t GetHeight() const { return inner_->GetHeight(); }

    float GetFOVAngle() const { return inner_->GetFOVAngle(); }

    size_t size() const { return inner_->size(); }

    const DVSEvent* data() const { return inner_->data(); }

    const DVSEvent& at(size_t pos) const { return inner_->at(pos); }

    // Convert to image for visualization (blue for positive, red for negative)
    std::unique_ptr<std::vector<FfiColor>> ToImage() const {
        auto img = inner_->ToImage();
        // Convert Color to FfiColor (same memory layout)
        // Use move + reserve to avoid reinterpret_cast strict-aliasing issues
        std::vector<FfiColor> result;
        result.reserve(img.size());
        for (auto& color : img) {
            result.push_back(*reinterpret_cast<FfiColor*>(&color));
        }
        return std::make_unique<std::vector<FfiColor>>(std::move(result));
    }

private:
    SharedPtr<DVSEventArray> inner_;
};

}  // namespace data
}  // namespace sensor
}  // namespace carla_rust
