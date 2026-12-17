//! The traffic manager's constants (C++ namespace `carla::traffic_manager::constants`,
//! `carla/trafficmanager/Constants.h`), as plain Rust, re-exported as
//! `carla_sys::carla::traffic_manager::constants`.
//!
//! Generated from each prebuilt's Constants.h by evaluating every constant in C++
//! (so computed values match C++'s arithmetic exactly); `#[cfg]`s mark the
//! constants whose presence or value differs between CARLA versions. The values are
//! the same names and types autocxx exposed, except that the `std::vector<float>`
//! constants are `&[f32]` and `std::chrono::milliseconds` is a `Duration`. The
//! header's inline helper functions (1.0's `WorldInfoRefresh::IsRefreshDue` etc.)
//! are not constants and are not included.

#[allow(clippy::approx_constant)]
pub mod constants {
    pub mod Networking {
        pub const MIN_TRY_COUNT: u64 = 20;
        pub const TM_DEFAULT_PORT: u16 = 8000;
        pub const TM_TIMEOUT: i64 = 2000;
    }

    pub mod VehicleRemoval {
        pub const STOPPED_VELOCITY_THRESHOLD: f32 = 0.8;
        pub const BLOCKED_TIME_THRESHOLD: f64 = 90.0;
        pub const RED_TL_BLOCKED_TIME_THRESHOLD: f64 = 180.0;
        pub const DELTA_TIME_BETWEEN_DESTRUCTIONS: f64 = 10.0;
    }

    pub mod HybridMode {
        pub const HYBRID_MODE_DT_FL: f32 = 0.05;
        pub const HYBRID_MODE_DT: f64 = 0.05;
        pub const INV_HYBRID_DT: f64 = 20.0;
        pub const PHYSICS_RADIUS: f32 = 50.0;
    }

    #[cfg(carla_version_10)]
    pub mod WorldInfoRefresh {
        use std::time::Duration;

        pub const VEHICLE_LIGHT_STATES_REFRESH_PERIOD: f64 = 0.25;
        pub const WEATHER_REFRESH_PERIOD: f64 = 1.0;
        pub const MAX_UNWAITED_CONTROL_BATCHES: u64 = 4;
        pub const SNAPSHOT_POLL_PERIOD: Duration = Duration::from_millis(1);
    }

    pub mod SpeedThreshold {
        pub const HIGHWAY_SPEED: f32 = 16.666668;
        pub const AFTER_JUNCTION_MIN_SPEED: f32 = 1.388889;
        pub const INITIAL_PERCENTAGE_SPEED_DIFFERENCE: f32 = 0.0;
    }

    pub mod PathBufferUpdate {
        pub const MAX_START_DISTANCE: f32 = 20.0;
        pub const MINIMUM_HORIZON_LENGTH: f32 = 15.0;
        pub const HORIZON_RATE: f32 = 2.0;
        pub const HIGH_SPEED_HORIZON_RATE: f32 = 4.0;
    }

    pub mod WaypointSelection {
        #[cfg(any(carla_version_0914, carla_version_0915, carla_version_0916))]
        pub const TARGET_WAYPOINT_TIME_HORIZON: f32 = 0.3;
        #[cfg(carla_version_0100)]
        pub const TARGET_WAYPOINT_TIME_HORIZON: f32 = 0.5;
        #[cfg(carla_version_10)]
        pub const TARGET_WAYPOINT_TIME_HORIZON: f32 = 1.0;
        pub const MIN_TARGET_WAYPOINT_DISTANCE: f32 = 3.0;
        #[cfg(carla_version_10)]
        pub const MAX_TARGET_WAYPOINT_DISTANCE: f32 = 10.0;
        #[cfg(carla_version_10)]
        pub const MAX_PURSUIT_CHORD_SAGITTA: f32 = 0.2;
        pub const JUNCTION_LOOK_AHEAD: f32 = 5.0;
        pub const SAFE_DISTANCE_AFTER_JUNCTION: f32 = 4.0;
        pub const MIN_JUNCTION_LENGTH: f32 = 8.0;
        pub const MIN_SAFE_INTERVAL_LENGTH: f32 = 2.0;
        #[cfg(carla_version_10)]
        pub const LARGE_VEHICLES_JUNCTION_OFFSET: f32 = 1.5;
        #[cfg(carla_version_10)]
        pub const LARGE_VEHICLES_JUNCTION_POINT: f32 = 0.3;
        #[cfg(carla_version_10)]
        pub const LARGE_VEHICLES_JUNCTION_MAX_RADIUS: f32 = 20.0;
        #[cfg(carla_version_10)]
        pub const LARGE_VEHICLES_JUNCTION_INBOARD_SCALE: f32 = 0.25;
        #[cfg(carla_version_10)]
        pub const LARGE_VEHICLES_JUNCTION_REF_LENGTH: f32 = 6.0;
        #[cfg(carla_version_10)]
        pub const LARGE_VEHICLES_JUNCTION_OFFSET_GAIN: f32 = 0.25;
        #[cfg(carla_version_10)]
        pub const LARGE_VEHICLES_JUNCTION_CLEARANCE: f32 = 1.0;
        #[cfg(carla_version_10)]
        pub const LARGE_VEHICLES_JUNCTION_SIDE_MARGIN: f32 = 2.0;
    }

    pub mod LaneChange {
        pub const MINIMUM_LANE_CHANGE_DISTANCE: f32 = 20.0;
        pub const MAXIMUM_LANE_OBSTACLE_DISTANCE: f32 = 50.0;
        pub const MAXIMUM_LANE_OBSTACLE_CURVATURE: f32 = 0.6;
        pub const INTER_LANE_CHANGE_DISTANCE: f32 = 10.0;
        pub const MIN_WPT_DISTANCE: f32 = 5.0;
        pub const MAX_WPT_DISTANCE: f32 = 20.0;
        pub const MIN_LANE_CHANGE_SPEED: f32 = 5.0;
        pub const FIFTYPERC: f32 = 50.0;
    }

    pub mod Collision {
        pub const BOUNDARY_EXTENSION_MINIMUM: f32 = 2.5;
        pub const BOUNDARY_EXTENSION_RATE: f32 = 4.35;
        pub const COS_10_DEGREES: f32 = 0.9848;
        pub const OVERLAP_THRESHOLD: f32 = 0.1;
        pub const LOCKING_DISTANCE_PADDING: f32 = 4.0;
        pub const COLLISION_RADIUS_STOP: f32 = 8.0;
        pub const COLLISION_RADIUS_MIN: f32 = 20.0;
        pub const COLLISION_RADIUS_RATE: f32 = 2.65;
        pub const MAX_LOCKING_EXTENSION: f32 = 10.0;
        pub const WALKER_TIME_EXTENSION: f32 = 1.5;
        pub const SQUARE_ROOT_OF_TWO: f32 = 1.414;
        pub const VERTICAL_OVERLAP_THRESHOLD: f32 = 4.0;
        pub const EPSILON: f32 = 2.3841858e-07;
        pub const MIN_REFERENCE_DISTANCE: f32 = 0.5;
        pub const MIN_VELOCITY_COLL_RADIUS: f32 = 2.0;
        pub const VEL_EXT_FACTOR: f32 = 0.36;
    }

    pub mod FrameMemory {
        pub const INITIAL_SIZE: u64 = 50;
        pub const GROWTH_STEP_SIZE: u64 = 50;
        pub const INV_GROWTH_STEP_SIZE: f32 = 0.02;
    }

    pub mod Map {
        pub const INFINITE_DISTANCE: f32 = 3.4028235e+38;
        pub const MAX_GEODESIC_GRID_LENGTH: f32 = 20.0;
        pub const MAP_RESOLUTION: f32 = 5.0;
        pub const INV_MAP_RESOLUTION: f32 = 0.2;
        pub const MAX_WPT_DISTANCE: f64 = 27.5;
        pub const MAX_WPT_RADIANS: f32 = 0.087;
        pub const DELTA: f32 = 25.0;
        pub const Z_DELTA: f32 = 500.0;
        pub const STRAIGHT_DEG: f32 = 19.0;
        #[cfg(any(
            carla_version_0915,
            carla_version_0916,
            carla_version_0100,
            carla_version_10
        ))]
        pub const MIN_LANE_WIDTH: f64 = 1.0;
    }

    pub mod TrafficLight {
        pub const MINIMUM_STOP_TIME: f64 = 2.0;
        pub const EXIT_JUNCTION_THRESHOLD: f64 = 0.0;
    }

    pub mod MotionPlan {
        pub const RELATIVE_APPROACH_SPEED: f32 = 3.3333335;
        pub const MIN_FOLLOW_LEAD_DISTANCE: f32 = 2.0;
        pub const CRITICAL_BRAKING_MARGIN: f32 = 0.2;
        pub const EPSILON_RELATIVE_SPEED: f32 = 0.001;
        pub const MAX_JUNCTION_BLOCK_DISTANCE: f32 = 4.0;
        pub const TWO_KM: f32 = 2000.0;
        pub const LANDMARK_DETECTION_TIME: f32 = 3.5;
        pub const TL_TARGET_VELOCITY: f32 = 4.166667;
        pub const STOP_TARGET_VELOCITY: f32 = 2.777778;
        pub const YIELD_TARGET_VELOCITY: f32 = 2.777778;
        #[cfg(carla_version_10)]
        pub const LATERAL_COMFORT_ACCELERATION: f32 = 3.0;
        #[cfg(carla_version_10)]
        pub const TURN_BRAKING_DECELERATION: f32 = 2.0;
        #[cfg(carla_version_10)]
        pub const CURVATURE_SAMPLE_SPACING: f32 = 5.0;
        pub const PI: f32 = 3.1415927;
        pub const PERC_MAX_SLOWDOWN: f32 = 0.08;
        pub const FOLLOW_LEAD_FACTOR: f32 = 2.0;
        #[cfg(any(
            carla_version_0914,
            carla_version_0915,
            carla_version_0916,
            carla_version_0100
        ))]
        pub const ATTEMPTS_TO_TELEPORT: u16 = 5;
        #[cfg(any(
            carla_version_0914,
            carla_version_0915,
            carla_version_0916,
            carla_version_0100
        ))]
        pub const FRICTION: f32 = 0.6;
        #[cfg(any(
            carla_version_0914,
            carla_version_0915,
            carla_version_0916,
            carla_version_0100
        ))]
        pub const GRAVITY: f32 = 9.81;
    }

    pub mod VehicleLight {
        pub const SUN_ALTITUDE_DEGREES_BEFORE_DAWN: f32 = 15.0;
        pub const SUN_ALTITUDE_DEGREES_AFTER_SUNSET: f32 = 165.0;
        pub const SUN_ALTITUDE_DEGREES_JUST_AFTER_DAWN: f32 = 35.0;
        pub const SUN_ALTITUDE_DEGREES_JUST_BEFORE_SUNSET: f32 = 145.0;
        pub const HEAVY_PRECIPITATION_THRESHOLD: f32 = 80.0;
        pub const FOG_DENSITY_THRESHOLD: f32 = 20.0;
        pub const MAX_DISTANCE_LIGHT_CHECK: f32 = 225.0;
    }

    pub mod PID {
        pub const MAX_THROTTLE: f32 = 0.85;
        pub const MAX_BRAKE: f32 = 0.7;
        pub const MAX_STEERING: f32 = 0.8;
        pub const MAX_STEERING_DIFF: f32 = 0.15;
        #[cfg(carla_version_10)]
        pub const STEER_LIMIT_GAIN: f32 = 30.0;
        #[cfg(carla_version_10)]
        pub const REF_VEHICLE_LENGTH: f32 = 4.9;
        #[cfg(carla_version_10)]
        pub const REF_MAX_STEER_ANGLE: f32 = 70.0;
        #[cfg(carla_version_10)]
        pub const MAX_STEER_AUTHORITY_CORRECTION: f32 = 2.5;
        #[cfg(carla_version_10)]
        pub const MAX_LATERAL_GAIN_SCALE: f32 = 3.3333332;
        #[cfg(carla_version_10)]
        pub const WHEELBASE_FRACTION: f32 = 0.6;
        #[cfg(carla_version_10)]
        pub const PURSUIT_CURVATURE_MARGIN: f32 = 1.32;
        pub const DT: f32 = 0.05;
        pub const INV_DT: f32 = 20.0;
        #[cfg(carla_version_10)]
        pub const MIN_CONTROL_DT: f32 = 0.01;
        #[cfg(carla_version_10)]
        pub const MAX_CONTROL_DT: f32 = 0.2;
        #[cfg(carla_version_10)]
        pub const MAX_STEERING_RATE: f32 = 3.0;
        #[cfg(carla_version_10)]
        pub const MAX_DEVIATION_DELTA: f32 = 0.05;
        #[cfg(carla_version_10)]
        pub const MAX_DEVIATION_RATE: f32 = 1.0;
        #[cfg(carla_version_10)]
        pub const LAUNCH_RAMP_SPEED: f32 = 2.0;
        #[cfg(carla_version_10)]
        pub const MAX_LAUNCH_THROTTLE_RISE_RATE: f32 = 1.7;
        #[cfg(carla_version_10)]
        pub const THROTTLE_DEADBAND: f32 = 0.01;
        #[cfg(carla_version_10)]
        pub const BRAKE_DEADBAND: f32 = 0.01;
        #[cfg(carla_version_10)]
        pub const STEER_DEADBAND: f32 = 0.002;
        #[cfg(carla_version_10)]
        pub const STEER_DEADBAND_REF_SPEED: f32 = 8.0;
        #[cfg(carla_version_10)]
        pub const COMFORT_ACCELERATION: f32 = 2.0;
        #[cfg(carla_version_10)]
        pub const REFERENCE_LEAD_FRACTION: f32 = 0.15;
        pub const LONGITUDIAL_PARAM: &[f32] = &[12.0, 0.05, 0.02];
        pub const LONGITUDIAL_HIGHWAY_PARAM: &[f32] = &[20.0, 0.05, 0.01];
        #[cfg(any(carla_version_0914, carla_version_0915, carla_version_0916))]
        pub const LATERAL_PARAM: &[f32] = &[4.0, 0.02, 0.08];
        #[cfg(carla_version_0100)]
        pub const LATERAL_PARAM: &[f32] = &[8.0, 0.04, 0.16];
        #[cfg(carla_version_10)]
        pub const LATERAL_PARAM: &[f32] = &[2.0, 0.03, 0.24];
        #[cfg(any(carla_version_0914, carla_version_0915, carla_version_0916))]
        pub const LATERAL_HIGHWAY_PARAM: &[f32] = &[2.0, 0.02, 0.04];
        #[cfg(carla_version_0100)]
        pub const LATERAL_HIGHWAY_PARAM: &[f32] = &[4.0, 0.04, 0.08];
        #[cfg(carla_version_10)]
        pub const LATERAL_HIGHWAY_PARAM: &[f32] = &[2.0, 0.02, 0.24];
    }

    #[cfg(carla_version_10)]
    pub mod StuckRecovery {
        pub const STUCK_SPEED: f32 = 0.3;
        pub const STUCK_TIME: f64 = 3.0;
        pub const PHASE_DURATION: f64 = 1.5;
        pub const REVERSE_THROTTLE: f32 = 0.5;
        pub const FORWARD_THROTTLE: f32 = 0.3;
        pub const RECOVERY_STEER: f32 = 0.8;
        pub const ALIGN_ENTER_DEVIATION: f32 = 0.6;
        pub const ALIGN_EXIT_DEVIATION: f32 = 0.1;
        pub const MISALIGN_MAX_SPEED: f32 = 3.5;
    }

    pub mod TrackTraffic {
        pub const BUFFER_STEP_THROUGH: u64 = 5;
        pub const INV_BUFFER_STEP_THROUGH: f32 = 0.2;
    }
}
