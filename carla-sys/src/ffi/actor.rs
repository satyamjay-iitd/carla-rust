//! `carla_rust::client::FfiActor` (client/actor.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiActor = crate::ffi::types::FfiActor;
        type FfiVehicle = crate::ffi::types::FfiVehicle;
        type FfiSensor = crate::ffi::types::FfiSensor;
        type FfiTrafficSign = crate::ffi::types::FfiTrafficSign;
        type FfiTrafficLight = crate::ffi::types::FfiTrafficLight;
        type FfiWorld = crate::ffi::types::FfiWorld;
        type FfiActorAttributeValueList = crate::ffi::types::FfiActorAttributeValueList;
        type FfiTransformList = crate::ffi::types::FfiTransformList;
        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::ffi::types::FfiLocation;
        #[namespace = "carla_rust::geom"]
        type FfiTransform = crate::ffi::types::FfiTransform;
        #[namespace = "carla_rust::geom"]
        type FfiBoundingBox = crate::ffi::types::FfiBoundingBox;
        #[namespace = "carla::geom"]
        type Vector3D = crate::ffi::types::Vector3D;
        #[namespace = "carla_rust::rpc"]
        type FfiTextureColor = crate::ffi::types::FfiTextureColor;
        #[namespace = "carla_rust::rpc"]
        type FfiTextureFloatColor = crate::ffi::types::FfiTextureFloatColor;

        fn GetLocation(self: &FfiActor, error: Pin<&mut FfiError>) -> FfiLocation;
        fn GetTransform(self: &FfiActor, error: Pin<&mut FfiError>) -> FfiTransform;
        fn GetId(self: &FfiActor) -> u32;
        fn GetTypeId(self: &FfiActor) -> &CxxString;
        fn GetDisplayId(self: &FfiActor) -> &CxxString;
        fn GetParentId(self: &FfiActor) -> u32;
        fn GetSemanticTags(self: &FfiActor) -> &CxxVector<u8>;
        fn GetParent(self: &FfiActor, error: Pin<&mut FfiError>) -> SharedPtr<FfiActor>;
        fn GetWorld(self: &FfiActor, error: Pin<&mut FfiError>) -> UniquePtr<FfiWorld>;
        fn GetAttributes(
            self: &FfiActor,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiActorAttributeValueList>;
        fn GetVelocity(self: &FfiActor, error: Pin<&mut FfiError>) -> Vector3D;
        fn GetAngularVelocity(self: &FfiActor, error: Pin<&mut FfiError>) -> Vector3D;
        fn GetAcceleration(self: &FfiActor, error: Pin<&mut FfiError>) -> Vector3D;

        fn SetLocation(self: &FfiActor, location: &FfiLocation, error: Pin<&mut FfiError>);
        fn SetTransform(self: &FfiActor, transform: &FfiTransform, error: Pin<&mut FfiError>);
        fn SetTargetVelocity(self: &FfiActor, vector: &Vector3D, error: Pin<&mut FfiError>);
        fn SetTargetAngularVelocity(self: &FfiActor, vector: &Vector3D, error: Pin<&mut FfiError>);
        fn EnableConstantVelocity(self: &FfiActor, vector: &Vector3D, error: Pin<&mut FfiError>);
        fn DisableConstantVelocity(self: &FfiActor, error: Pin<&mut FfiError>);
        fn AddImpulse1(self: &FfiActor, vector: &Vector3D, error: Pin<&mut FfiError>);
        fn AddImpulse2(
            self: &FfiActor,
            impulse: &Vector3D,
            location: &Vector3D,
            error: Pin<&mut FfiError>,
        );
        fn AddForce1(self: &FfiActor, force: &Vector3D, error: Pin<&mut FfiError>);
        fn AddForce2(
            self: &FfiActor,
            force: &Vector3D,
            location: &Vector3D,
            error: Pin<&mut FfiError>,
        );
        fn AddAngularImpulse(self: &FfiActor, vector: &Vector3D, error: Pin<&mut FfiError>);
        fn AddTorque(self: &FfiActor, vector: &Vector3D, error: Pin<&mut FfiError>);
        fn SetSimulatePhysics(self: &FfiActor, enabled: bool, error: Pin<&mut FfiError>);
        fn SetEnableGravity(self: &FfiActor, enabled: bool, error: Pin<&mut FfiError>);

        fn GetBoundingBox(self: &FfiActor) -> FfiBoundingBox;

        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetComponentWorldTransform(
            self: &FfiActor,
            component_name: &CxxString,
            error: Pin<&mut FfiError>,
        ) -> FfiTransform;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetComponentRelativeTransform(
            self: &FfiActor,
            component_name: &CxxString,
            error: Pin<&mut FfiError>,
        ) -> FfiTransform;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetBoneWorldTransforms(
            self: &FfiActor,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiTransformList>;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetBoneRelativeTransforms(
            self: &FfiActor,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiTransformList>;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetComponentNames(
            self: &FfiActor,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<CxxString>>;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetBoneNames(
            self: &FfiActor,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<CxxString>>;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetSocketWorldTransforms(
            self: &FfiActor,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiTransformList>;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetSocketRelativeTransforms(
            self: &FfiActor,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiTransformList>;
        #[cfg(any(carla_version_0916, carla_version_10))]
        fn GetSocketNames(
            self: &FfiActor,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<CxxString>>;

        #[cfg(carla_version_0915_plus)]
        fn SetCollisions(self: &FfiActor, enabled: bool, error: Pin<&mut FfiError>);
        #[cfg(carla_version_0915_plus)]
        fn SetActorDead(self: &FfiActor, error: Pin<&mut FfiError>);

        fn IsAlive(self: &FfiActor, error: Pin<&mut FfiError>) -> bool;
        fn IsDormant(self: &FfiActor, error: Pin<&mut FfiError>) -> bool;
        fn IsActive(self: &FfiActor, error: Pin<&mut FfiError>) -> bool;
        fn GetActorState(self: &FfiActor, error: Pin<&mut FfiError>) -> u8;

        #[cfg(carla_version_0100_plus)]
        fn GetActorName(self: &FfiActor, error: Pin<&mut FfiError>) -> UniquePtr<CxxString>;
        #[cfg(carla_version_0100_plus)]
        fn GetActorClassName(self: &FfiActor, error: Pin<&mut FfiError>) -> UniquePtr<CxxString>;
        #[cfg(carla_version_0100_plus)]
        fn ApplyColorTexture(
            self: &FfiActor,
            parameter: u8,
            texture: &FfiTextureColor,
            error: Pin<&mut FfiError>,
        );
        #[cfg(carla_version_0100_plus)]
        fn ApplyFloatColorTexture(
            self: &FfiActor,
            parameter: u8,
            texture: &FfiTextureFloatColor,
            error: Pin<&mut FfiError>,
        );

        fn Destroy(self: &FfiActor, error: Pin<&mut FfiError>) -> bool;

        fn to_vehicle(self: &FfiActor) -> SharedPtr<FfiVehicle>;
        fn to_sensor(self: &FfiActor) -> SharedPtr<FfiSensor>;
        fn to_traffic_sign(self: &FfiActor) -> SharedPtr<FfiTrafficSign>;
        fn to_traffic_light(self: &FfiActor) -> SharedPtr<FfiTrafficLight>;
    }
}
