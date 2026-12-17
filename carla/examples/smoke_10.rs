//! Smoke test against a CARLA 1.0 server: physics control, camera, telemetry, autopilot.
//! Exercises the paths that changed: physics control, telemetry, batched
//! commands (rpc::Command), camera images, and the Traffic Manager.
use carla::{
    client::{ActorBase, Client, Sensor, Vehicle},
    geom::{Location, Rotation, Transform},
    rpc::{AttachmentType, Command},
    sensor::data::Image,
};
use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = Client::connect("localhost", 2000, None)?;
    let mut world = client.world()?;
    println!("map: {}", world.map()?.name());

    let library = world.blueprint_library()?;
    let vehicle_bp = library
        .filter("vehicle.*")?
        .get(0)?
        .ok_or("no vehicle blueprint")?;
    let spawn_points = world.map()?.recommended_spawn_points()?;
    let spawn = spawn_points.get(0).ok_or("no spawn point")?;
    let vehicle =
        Vehicle::try_from(world.spawn_actor(&vehicle_bp, spawn)?).map_err(|_| "not a vehicle")?;
    println!("spawned {} as actor {}", vehicle_bp.id(), vehicle.id());

    // Physics control: read, change, write back, read again (VehiclePhysicsControl path).
    let mut physics = vehicle.physics_control()?;
    println!(
        "physics: mass {:.0} kg, max_rpm {:.0}, {} torque points, {} fwd gears, {} wheels",
        physics.mass,
        physics.max_rpm,
        physics.torque_curve.len(),
        physics.forward_gear_ratios.len(),
        physics.wheels.len()
    );
    if std::env::var_os("SKIP_APPLY_PHYSICS").is_none() {
        physics.mass += 100.0;
        vehicle.apply_physics_control(&physics)?;
        thread::sleep(Duration::from_millis(500));
        println!(
            "physics after +100 kg: mass {:.0} kg",
            vehicle.physics_control()?.mass
        );
    }

    // Batched commands (rpc::Command path), with the Traffic Manager's autopilot.
    let tm = client.instance_tm(None)?;
    let tm_port = tm.port();
    println!("traffic manager port {}", tm_port);
    if std::env::var_os("DIRECT_AUTOPILOT").is_some() {
        vehicle.set_autopilot(true)?;
        println!("direct set_autopilot done");
    }
    let responses = client.apply_batch_sync(
        vec![Command::set_autopilot(vehicle.id(), true, tm_port)],
        false,
    )?;
    for r in &responses {
        println!("batch set_autopilot: error = {:?}", r.error());
    }

    // A fixed camera looking down at the spawn point (traffic-camera style).
    let mut camera_bp = library
        .find("sensor.camera.rgb")?
        .ok_or("no camera blueprint")?;
    assert!(camera_bp.set_attribute("image_size_x", "1280"));
    assert!(camera_bp.set_attribute("image_size_y", "720"));
    let camera_tf = Transform {
        location: spawn.location + Location::new(0.0, 0.0, 12.0),
        rotation: Rotation::new(-35.0, spawn.rotation.yaw, 0.0),
    };
    let camera = Sensor::try_from(world.spawn_actor_opt(
        &camera_bp,
        &camera_tf,
        None::<&Vehicle>,
        AttachmentType::Rigid,
    )?)
    .map_err(|_| "not a sensor")?;

    let frames = Arc::new(Mutex::new(0u32));
    let frames_cb = Arc::clone(&frames);
    camera.listen(move |data| {
        if let Ok(image) = Image::try_from(data) {
            let mut n = frames_cb.lock().unwrap();
            *n += 1;
            if *n == 30 {
                let px = image.as_slice();
                let mean: f64 = px
                    .iter()
                    .map(|c| c.r as f64 + c.g as f64 + c.b as f64)
                    .sum::<f64>()
                    / (3.0 * px.len() as f64);
                println!(
                    "frame {}: {}x{}, mean brightness {:.1}",
                    *n,
                    image.width(),
                    image.height(),
                    mean
                );
                image.save_to_disk("smoke_10_frame.png").unwrap();
            }
        }
    })?;

    thread::sleep(Duration::from_secs(1));
    let start = vehicle.transform()?.location;
    thread::sleep(Duration::from_secs(5));
    let end = vehicle.transform()?.location;
    let moved = ((end.x - start.x).powi(2) + (end.y - start.y).powi(2)).sqrt();
    println!("frames received in 5 s: {}", *frames.lock().unwrap());
    println!("vehicle moved {:.1} m under autopilot", moved);

    let telemetry = vehicle.telemetry_data()?;
    println!(
        "telemetry: speed {:.1}, throttle {:.2}, {} wheels",
        telemetry.speed,
        telemetry.throttle,
        telemetry.wheels.len()
    );

    camera.stop()?;
    camera.destroy()?;
    vehicle.destroy()?;
    println!("cleaned up");
    Ok(())
}
