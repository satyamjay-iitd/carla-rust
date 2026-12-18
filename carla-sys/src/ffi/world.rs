//! `carla_rust::client::FfiWorld` (client/world.hpp).
//!
//! `OnTick` takes three type-erased pointers, which client/on_tick_callback.hpp
//! casts back: `caller` is an
//! `extern "C" fn(ctx: *mut c_void, data: *mut FfiWorldSnapshot)` (the callee takes
//! ownership of the heap-allocated snapshot), `fn_` is the `ctx` handed to both
//! functions, and `delete_fn` is an `extern "C" fn(ctx: *mut c_void)` that the C++
//! side calls once when it drops the callback.

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiWorld = crate::ffi::types::FfiWorld;
        type FfiMap = crate::ffi::types::FfiMap;
        type FfiActor = crate::ffi::types::FfiActor;
        type FfiActorList = crate::ffi::types::FfiActorList;
        type FfiActorVec = crate::ffi::types::FfiActorVec;
        type FfiBlueprintLibrary = crate::ffi::types::FfiBlueprintLibrary;
        type FfiBoundingBoxList = crate::ffi::types::FfiBoundingBoxList;
        type FfiDebugHelper = crate::ffi::types::FfiDebugHelper;
        type FfiEnvironmentObjectList = crate::ffi::types::FfiEnvironmentObjectList;
        type FfiLabelledPointList = crate::ffi::types::FfiLabelledPointList;
        type FfiLandmark = crate::ffi::types::FfiLandmark;
        type FfiLightManager = crate::ffi::types::FfiLightManager;
        type FfiWaypoint = crate::ffi::types::FfiWaypoint;
        type FfiWorldSnapshot = crate::ffi::types::FfiWorldSnapshot;
        #[namespace = "carla_rust::rpc"]
        type FfiEpisodeSettings = crate::ffi::types::FfiEpisodeSettings;
        #[namespace = "carla_rust::rpc"]
        type FfiVehicleLightStateList = crate::ffi::types::FfiVehicleLightStateList;
        #[namespace = "carla_rust::rpc"]
        type FfiLabelledPoint = crate::ffi::types::FfiLabelledPoint;
        #[cfg(carla_version_0100_plus)]
        #[namespace = "carla_rust::rpc"]
        type FfiTextureColor = crate::ffi::types::FfiTextureColor;
        #[cfg(carla_version_0100_plus)]
        #[namespace = "carla_rust::rpc"]
        type FfiTextureFloatColor = crate::ffi::types::FfiTextureFloatColor;
        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::ffi::types::FfiLocation;
        #[namespace = "carla_rust::geom"]
        type FfiTransform = crate::ffi::types::FfiTransform;
        #[namespace = "carla::geom"]
        type Vector3D = crate::ffi::types::Vector3D;
        #[namespace = "carla::rpc"]
        type AttachmentType = crate::ffi::types::AttachmentType;
        #[namespace = "carla::rpc"]
        type WeatherParameters = crate::ffi::types::WeatherParameters;
        #[namespace = "carla::client"]
        type ActorBlueprint = crate::ffi::types::ActorBlueprint;
        #[namespace = "carla_rust"]
        type c_void = crate::ffi::types::c_void;

        fn GetId(self: &FfiWorld, error: Pin<&mut FfiError>) -> u64;
        fn GetMap(self: &FfiWorld, error: Pin<&mut FfiError>) -> SharedPtr<FfiMap>;
        fn LoadLevelLayer(self: &FfiWorld, map_layers: u16, error: Pin<&mut FfiError>);
        fn UnloadLevelLayer(self: &FfiWorld, map_layers: u16, error: Pin<&mut FfiError>);
        fn GetBlueprintLibrary(
            self: &FfiWorld,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiBlueprintLibrary>;
        fn GetVehiclesLightStates(
            self: &FfiWorld,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiVehicleLightStateList>;
        fn GetRandomLocationFromNavigation(
            self: &FfiWorld,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLocation>;
        fn GetSpectator(self: &FfiWorld, error: Pin<&mut FfiError>) -> SharedPtr<FfiActor>;

        /// `parent` may be null.
        #[cfg(not(carla_version_0916))]
        unsafe fn TrySpawnActor(
            self: Pin<&mut FfiWorld>,
            blueprint: &ActorBlueprint,
            transform: &FfiTransform,
            parent: *const FfiActor,
            attachment_type: AttachmentType,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiActor>;
        /// `parent` may be null. Called as `TrySpawnActor` (see the `impl FfiWorld`
        /// below): cxx rejects two declarations of one name even under exclusive cfgs.
        #[cfg(carla_version_0916)]
        #[cxx_name = "TrySpawnActor"]
        unsafe fn TrySpawnActorWithSocket(
            self: Pin<&mut FfiWorld>,
            blueprint: &ActorBlueprint,
            transform: &FfiTransform,
            parent: *const FfiActor,
            attachment_type: AttachmentType,
            socket_name: &CxxString,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiActor>;

        fn WaitForTick(
            self: &FfiWorld,
            millis: usize,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWorldSnapshot>;
        fn Tick(self: Pin<&mut FfiWorld>, millis: usize, error: Pin<&mut FfiError>) -> u64;
        fn SetPedestriansCrossFactor(
            self: Pin<&mut FfiWorld>,
            percentage: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetPedestriansSeed(self: Pin<&mut FfiWorld>, seed: u32, error: Pin<&mut FfiError>);
        fn GetTrafficSign(
            self: &FfiWorld,
            landmark: &FfiLandmark,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiActor>;
        fn GetTrafficLight(
            self: &FfiWorld,
            landmark: &FfiLandmark,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiActor>;
        fn GetTrafficLightFromOpenDRIVE(
            self: &FfiWorld,
            sign_id: &CxxString,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiActor>;
        fn ResetAllTrafficLights(self: Pin<&mut FfiWorld>, error: Pin<&mut FfiError>);
        fn GetLightManager(
            self: &FfiWorld,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiLightManager>;
        fn FreezeAllTrafficLights(
            self: Pin<&mut FfiWorld>,
            frozen: bool,
            error: Pin<&mut FfiError>,
        );
        fn GetLevelBBs(
            self: &FfiWorld,
            queried_tag: u8,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiBoundingBoxList>;
        fn GetTrafficLightsFromWaypoint(
            self: &FfiWorld,
            waypoint: &FfiWaypoint,
            distance: f64,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiActorVec>;
        fn GetTrafficLightsInJunction(
            self: &FfiWorld,
            junc_id: i32,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiActorVec>;

        #[cfg(carla_version_0100_plus)]
        fn ApplyColorTextureToObject(
            self: Pin<&mut FfiWorld>,
            actor_name: &CxxString,
            parameter: u8,
            texture: &FfiTextureColor,
            error: Pin<&mut FfiError>,
        );
        #[cfg(carla_version_0100_plus)]
        fn ApplyFloatColorTextureToObject(
            self: Pin<&mut FfiWorld>,
            actor_name: &CxxString,
            parameter: u8,
            texture: &FfiTextureFloatColor,
            error: Pin<&mut FfiError>,
        );
        #[cfg(carla_version_0100_plus)]
        fn ApplyTexturesToObject(
            self: Pin<&mut FfiWorld>,
            actor_name: &CxxString,
            diffuse: &FfiTextureColor,
            emissive: &FfiTextureFloatColor,
            normal: &FfiTextureFloatColor,
            ao_roughness: &FfiTextureFloatColor,
            error: Pin<&mut FfiError>,
        );

        fn GetSettings(self: &FfiWorld, error: Pin<&mut FfiError>)
        -> UniquePtr<FfiEpisodeSettings>;
        fn ApplySettings(
            self: Pin<&mut FfiWorld>,
            settings: &FfiEpisodeSettings,
            timeout_millis: usize,
            error: Pin<&mut FfiError>,
        ) -> u64;
        fn GetSnapshot(self: &FfiWorld, error: Pin<&mut FfiError>) -> UniquePtr<FfiWorldSnapshot>;
        fn GetNamesOfAllObjects(
            self: &FfiWorld,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<CxxString>>;
        fn GetActor(self: &FfiWorld, id: u32, error: Pin<&mut FfiError>) -> SharedPtr<FfiActor>;
        fn GetActors(self: &FfiWorld, error: Pin<&mut FfiError>) -> SharedPtr<FfiActorList>;
        fn GetActorsByIds(
            self: &FfiWorld,
            actor_ids: &CxxVector<u32>,
            error: Pin<&mut FfiError>,
        ) -> SharedPtr<FfiActorList>;
        fn GetWeather(self: &FfiWorld, error: Pin<&mut FfiError>) -> WeatherParameters;
        fn SetWeather(
            self: Pin<&mut FfiWorld>,
            weather: &WeatherParameters,
            error: Pin<&mut FfiError>,
        );
        #[cfg(carla_version_0100_plus)]
        fn IsWeatherEnabled(self: &FfiWorld, error: Pin<&mut FfiError>) -> bool;

        #[cfg(carla_version_0916)]
        fn GetIMUISensorGravity(self: &FfiWorld, error: Pin<&mut FfiError>) -> f32;
        #[cfg(carla_version_0916)]
        fn SetIMUISensorGravity(self: Pin<&mut FfiWorld>, gravity: f32, error: Pin<&mut FfiError>);
        #[cfg(carla_version_0916)]
        fn SetAnnotationsTraverseTranslucency(
            self: Pin<&mut FfiWorld>,
            enable: bool,
            error: Pin<&mut FfiError>,
        );

        unsafe fn OnTick(
            self: Pin<&mut FfiWorld>,
            caller: *mut c_void,
            fn_: *mut c_void,
            delete_fn: *mut c_void,
            error: Pin<&mut FfiError>,
        ) -> usize;
        fn RemoveOnTick(self: Pin<&mut FfiWorld>, callback_id: usize, error: Pin<&mut FfiError>);

        fn GetEnvironmentObjects(
            self: &FfiWorld,
            queried_tag: u8,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiEnvironmentObjectList>;
        /// `ids_ptr` must point to `ids_len` readable `u64`s.
        unsafe fn EnableEnvironmentObjects(
            self: &FfiWorld,
            ids_ptr: *const u64,
            ids_len: usize,
            enable: bool,
            error: Pin<&mut FfiError>,
        );
        fn ProjectPoint(
            self: &FfiWorld,
            location: FfiLocation,
            direction: Vector3D,
            search_distance: f32,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLabelledPoint>;
        fn GroundProjection(
            self: &FfiWorld,
            location: FfiLocation,
            search_distance: f32,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLabelledPoint>;
        fn CastRay(
            self: &FfiWorld,
            start_location: FfiLocation,
            end_location: FfiLocation,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLabelledPointList>;
        fn MakeDebugHelper(self: &FfiWorld, error: Pin<&mut FfiError>)
        -> UniquePtr<FfiDebugHelper>;
        fn clone(self: &FfiWorld, error: Pin<&mut FfiError>) -> UniquePtr<FfiWorld>;
    }
}

#[cfg(carla_version_0916)]
impl crate::ffi::types::FfiWorld {
    /// `parent` may be null.
    pub unsafe fn TrySpawnActor(
        self: std::pin::Pin<&mut Self>,
        blueprint: &crate::ffi::types::ActorBlueprint,
        transform: &crate::pod::FfiTransform,
        parent: *const crate::ffi::types::FfiActor,
        attachment_type: crate::ffi::types::AttachmentType,
        socket_name: &cxx::CxxString,
        error: std::pin::Pin<&mut crate::ffi::types::FfiError>,
    ) -> cxx::SharedPtr<crate::ffi::types::FfiActor> {
        unsafe {
            self.TrySpawnActorWithSocket(
                blueprint,
                transform,
                parent,
                attachment_type,
                socket_name,
                error,
            )
        }
    }
}
