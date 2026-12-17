//! `carla_rust::rpc::FfiEpisodeSettings` (rpc/episode_settings.hpp).

#[cxx::bridge(namespace = "carla_rust::rpc")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiEpisodeSettings = crate::ffi::types::FfiEpisodeSettings;

        /// Default settings.
        #[Self = "FfiEpisodeSettings"]
        #[cxx_name = "make_unique"]
        fn new() -> UniquePtr<FfiEpisodeSettings>;
        #[Self = "FfiEpisodeSettings"]
        #[cxx_name = "make_unique"]
        fn new2(
            synchronous_mode: bool,
            no_rendering_mode: bool,
            fixed_delta_seconds: f64,
            substepping: bool,
            max_substep_delta_time: f64,
            max_substeps: i32,
            max_culling_distance: f32,
            deterministic_ragdolls: bool,
            tile_stream_distance: f32,
            actor_active_distance: f32,
        ) -> UniquePtr<FfiEpisodeSettings>;

        fn synchronous_mode(self: &FfiEpisodeSettings) -> bool;
        fn no_rendering_mode(self: &FfiEpisodeSettings) -> bool;
        /// NaN when unset.
        fn fixed_delta_seconds(self: &FfiEpisodeSettings) -> f64;
        fn substepping(self: &FfiEpisodeSettings) -> bool;
        fn max_substep_delta_time(self: &FfiEpisodeSettings) -> f64;
        fn max_substeps(self: &FfiEpisodeSettings) -> i32;
        fn max_culling_distance(self: &FfiEpisodeSettings) -> f32;
        fn deterministic_ragdolls(self: &FfiEpisodeSettings) -> bool;
        fn tile_stream_distance(self: &FfiEpisodeSettings) -> f32;
        fn actor_active_distance(self: &FfiEpisodeSettings) -> f32;

        #[cfg(carla_version_0915_plus)]
        fn spectator_as_ego(self: &FfiEpisodeSettings) -> bool;
        #[cfg(carla_version_0915_plus)]
        fn set_spectator_as_ego(self: Pin<&mut FfiEpisodeSettings>, value: bool);

        #[cfg(carla_version_10)]
        fn adjust_signs_height_to_ground(self: &FfiEpisodeSettings) -> bool;
        #[cfg(carla_version_10)]
        fn set_adjust_signs_height_to_ground(self: Pin<&mut FfiEpisodeSettings>, value: bool);
        #[cfg(carla_version_10)]
        fn deterministic_collisions(self: &FfiEpisodeSettings) -> bool;
        #[cfg(carla_version_10)]
        fn set_deterministic_collisions(self: Pin<&mut FfiEpisodeSettings>, value: bool);
    }
}
