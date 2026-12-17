//! `carla_rust::client::FfiClient` (client/client.hpp).

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiClient = crate::ffi::types::FfiClient;
        type FfiWorld = crate::ffi::types::FfiWorld;
        type FfiCommandBatch = crate::ffi::types::FfiCommandBatch;
        type FfiCommandResponse = crate::ffi::types::FfiCommandResponse;
        #[namespace = "carla_rust::traffic_manager"]
        type FfiTrafficManager = crate::ffi::types::FfiTrafficManager;
        #[namespace = "carla::rpc"]
        type OpendriveGenerationParameters = crate::ffi::types::OpendriveGenerationParameters;

        #[Self = "FfiClient"]
        fn Create(
            host: &CxxString,
            port: u16,
            worker_threads: usize,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiClient>;

        fn GetTimeout(self: Pin<&mut FfiClient>, error: Pin<&mut FfiError>) -> usize;
        fn SetTimeout(self: Pin<&mut FfiClient>, millis: usize, error: Pin<&mut FfiError>);
        fn GetClientVersion(self: &FfiClient, error: Pin<&mut FfiError>) -> UniquePtr<CxxString>;
        fn GetServerVersion(self: &FfiClient, error: Pin<&mut FfiError>) -> UniquePtr<CxxString>;
        fn GetAvailableMaps(
            self: &FfiClient,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<CxxString>>;
        fn ReloadWorld(
            self: &FfiClient,
            reset_settings: bool,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWorld>;
        fn LoadWorld(
            self: &FfiClient,
            map_name: &CxxString,
            reset_settings: bool,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWorld>;
        #[cfg(carla_version_0915_plus)]
        fn LoadWorldIfDifferent(
            self: &FfiClient,
            map_name: &CxxString,
            reset_settings: bool,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWorld>;
        fn GenerateOpenDriveWorld(
            self: &FfiClient,
            opendrive: &CxxString,
            params: &OpendriveGenerationParameters,
            reset_settings: bool,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiWorld>;
        fn GetWorld(self: &FfiClient, error: Pin<&mut FfiError>) -> UniquePtr<FfiWorld>;
        fn GetInstanceTM(
            self: &FfiClient,
            port: u16,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiTrafficManager>;

        fn SetFilesBaseFolder(
            self: Pin<&mut FfiClient>,
            path: &CxxString,
            error: Pin<&mut FfiError>,
        ) -> bool;
        fn GetRequiredFiles(
            self: &FfiClient,
            folder: &CxxString,
            download: bool,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<CxxString>>;
        fn RequestFile(self: &FfiClient, name: &CxxString, error: Pin<&mut FfiError>);

        fn StartRecorder(
            self: Pin<&mut FfiClient>,
            filename: &CxxString,
            additional_data: bool,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxString>;
        fn StopRecorder(self: Pin<&mut FfiClient>, error: Pin<&mut FfiError>);
        fn ShowRecorderFileInfo(
            self: Pin<&mut FfiClient>,
            filename: &CxxString,
            show_all: bool,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxString>;
        fn ShowRecorderCollisions(
            self: Pin<&mut FfiClient>,
            filename: &CxxString,
            type1: c_char,
            type2: c_char,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxString>;
        fn ShowRecorderActorsBlocked(
            self: Pin<&mut FfiClient>,
            filename: &CxxString,
            min_time: f64,
            min_distance: f64,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxString>;
        fn ReplayFile(
            self: Pin<&mut FfiClient>,
            filename: &CxxString,
            start_time: f64,
            duration: f64,
            follow_id: u32,
            replay_sensors: bool,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxString>;
        fn StopReplayer(self: Pin<&mut FfiClient>, keep_actors: bool, error: Pin<&mut FfiError>);
        fn SetReplayerTimeFactor(
            self: Pin<&mut FfiClient>,
            time_factor: f64,
            error: Pin<&mut FfiError>,
        );
        fn SetReplayerIgnoreHero(
            self: Pin<&mut FfiClient>,
            ignore_hero: bool,
            error: Pin<&mut FfiError>,
        );
        #[cfg(carla_version_0915_plus)]
        fn SetReplayerIgnoreSpectator(
            self: Pin<&mut FfiClient>,
            ignore_spectator: bool,
            error: Pin<&mut FfiError>,
        );

        fn ApplyBatch(
            self: Pin<&mut FfiClient>,
            batch: Pin<&mut FfiCommandBatch>,
            do_tick_cue: bool,
            error: Pin<&mut FfiError>,
        );
        fn ApplyBatchSync(
            self: Pin<&mut FfiClient>,
            batch: Pin<&mut FfiCommandBatch>,
            do_tick_cue: bool,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<FfiCommandResponse>>;
    }
}
