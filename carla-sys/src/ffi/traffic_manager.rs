//! `carla_rust::traffic_manager::{FfiTrafficManager, FfiAction, FfiActionBuffer}`
//! (traffic_manager/traffic_manager.hpp).

#[cxx::bridge(namespace = "carla_rust::traffic_manager")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiTrafficManager = crate::ffi::types::FfiTrafficManager;
        type FfiAction = crate::ffi::types::FfiAction;
        type FfiActionBuffer = crate::ffi::types::FfiActionBuffer;
        #[namespace = "carla_rust::client"]
        type FfiError = crate::ffi::types::FfiError;
        #[namespace = "carla_rust::client"]
        type FfiActor = crate::ffi::types::FfiActor;
        #[namespace = "carla_rust::client"]
        type FfiWaypoint = crate::ffi::types::FfiWaypoint;
        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::ffi::types::FfiLocation;
        #[namespace = "carla::traffic_manager"]
        type RoadOption = crate::ffi::types::RoadOption;

        // FfiAction
        fn road_option(self: &FfiAction) -> RoadOption;
        fn waypoint(self: &FfiAction) -> SharedPtr<FfiWaypoint>;

        // FfiActionBuffer
        fn size(self: &FfiActionBuffer) -> usize;
        fn data(self: &FfiActionBuffer) -> *const FfiAction;

        // FfiTrafficManager
        fn Port(self: &FfiTrafficManager) -> u16;
        fn IsValidPort(self: &FfiTrafficManager) -> bool;
        fn SetOSMMode(
            self: Pin<&mut FfiTrafficManager>,
            mode_switch: bool,
            error: Pin<&mut FfiError>,
        );
        fn SetCustomPath(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            path: &CxxVector<FfiLocation>,
            empty_buffer: bool,
            error: Pin<&mut FfiError>,
        );
        fn RemoveUploadPath(
            self: Pin<&mut FfiTrafficManager>,
            actor_id: &u32,
            remove_path: bool,
            error: Pin<&mut FfiError>,
        );
        fn UpdateUploadPath(
            self: Pin<&mut FfiTrafficManager>,
            actor_id: &u32,
            path: &CxxVector<FfiLocation>,
            error: Pin<&mut FfiError>,
        );
        fn SetImportedRoute(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            route: &CxxVector<u8>,
            empty_buffer: bool,
            error: Pin<&mut FfiError>,
        );
        fn RemoveImportedRoute(
            self: Pin<&mut FfiTrafficManager>,
            actor_id: &u32,
            remove_path: bool,
            error: Pin<&mut FfiError>,
        );
        fn UpdateImportedRoute(
            self: Pin<&mut FfiTrafficManager>,
            actor_id: &u32,
            route: &CxxVector<u8>,
            error: Pin<&mut FfiError>,
        );
        #[cfg(not(carla_version_10))]
        fn SetRespawnDormantVehicles(
            self: Pin<&mut FfiTrafficManager>,
            mode_switch: bool,
            error: Pin<&mut FfiError>,
        );
        #[cfg(not(carla_version_10))]
        fn SetBoundariesRespawnDormantVehicles(
            self: Pin<&mut FfiTrafficManager>,
            lower_bound: f32,
            upper_bound: f32,
            error: Pin<&mut FfiError>,
        );
        #[cfg(not(carla_version_10))]
        fn SetMaxBoundaries(
            self: Pin<&mut FfiTrafficManager>,
            lower: f32,
            upper: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetHybridPhysicsMode(
            self: Pin<&mut FfiTrafficManager>,
            mode_switch: bool,
            error: Pin<&mut FfiError>,
        );
        fn SetHybridPhysicsRadius(
            self: Pin<&mut FfiTrafficManager>,
            radius: f32,
            error: Pin<&mut FfiError>,
        );
        /// `actor_ptr` must point to `size` consecutive `SharedPtr<FfiActor>`s.
        unsafe fn RegisterVehicles(
            self: Pin<&mut FfiTrafficManager>,
            actor_ptr: *const SharedPtr<FfiActor>,
            size: usize,
            error: Pin<&mut FfiError>,
        );
        /// `actor_ptr` must point to `size` consecutive `SharedPtr<FfiActor>`s.
        unsafe fn UnregisterVehicles(
            self: Pin<&mut FfiTrafficManager>,
            actor_ptr: *const SharedPtr<FfiActor>,
            size: usize,
            error: Pin<&mut FfiError>,
        );
        fn SetPercentageSpeedDifference(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            percentage: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetLaneOffset(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            offset: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetDesiredSpeed(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            value: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetGlobalPercentageSpeedDifference(
            self: Pin<&mut FfiTrafficManager>,
            percentage: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetGlobalLaneOffset(
            self: Pin<&mut FfiTrafficManager>,
            offset: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetUpdateVehicleLights(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            do_update: bool,
            error: Pin<&mut FfiError>,
        );
        fn SetCollisionDetection(
            self: Pin<&mut FfiTrafficManager>,
            reference_actor: &FfiActor,
            other_actor: &FfiActor,
            detect_collision: bool,
            error: Pin<&mut FfiError>,
        );
        fn SetForceLaneChange(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            direction: bool,
            error: Pin<&mut FfiError>,
        );
        fn SetAutoLaneChange(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            enable: bool,
            error: Pin<&mut FfiError>,
        );
        fn SetDistanceToLeadingVehicle(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            distance: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetPercentageIgnoreWalkers(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            perc: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetPercentageIgnoreVehicles(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            perc: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetPercentageRunningSign(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            perc: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetPercentageRunningLight(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            perc: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetSynchronousMode(
            self: Pin<&mut FfiTrafficManager>,
            mode: bool,
            error: Pin<&mut FfiError>,
        );
        fn SetSynchronousModeTimeOutInMiliSecond(
            self: Pin<&mut FfiTrafficManager>,
            time: f64,
            error: Pin<&mut FfiError>,
        );
        fn SynchronousTick(self: Pin<&mut FfiTrafficManager>, error: Pin<&mut FfiError>) -> bool;
        fn SetGlobalDistanceToLeadingVehicle(
            self: Pin<&mut FfiTrafficManager>,
            distance: f32,
            error: Pin<&mut FfiError>,
        );
        #[cfg(not(any(carla_version_0916, carla_version_10)))]
        fn SetKeepRightPercentage(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            percentage: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetRandomLeftLaneChangePercentage(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            percentage: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetRandomRightLaneChangePercentage(
            self: Pin<&mut FfiTrafficManager>,
            actor: &FfiActor,
            percentage: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetRandomDeviceSeed(
            self: Pin<&mut FfiTrafficManager>,
            seed: u64,
            error: Pin<&mut FfiError>,
        );
        fn ShutDown(self: Pin<&mut FfiTrafficManager>, error: Pin<&mut FfiError>);
        fn GetNextAction(
            self: Pin<&mut FfiTrafficManager>,
            actor_id: &u32,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiAction>;
        fn GetActionBuffer(
            self: Pin<&mut FfiTrafficManager>,
            actor_id: &u32,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiActionBuffer>;
    }
}
