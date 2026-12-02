fn fly_move_body(
    game: &mut crate::game::Game<'_>,
    entity_collisions: &[horizon_core::geometry::Aabb],
) {
    use crate::game::vape_current_support::PlayerMotionExt;
    let fly_before = crate::game::vape_current_support::vape_rs_take_fly_before();
    let safe_before = game
        .player
        .as_ref()
        .and_then(|player| player.vape_rs_take_safe_before());
    let Some((position, fall_distance, events)) = fly_before else {
        return;
    };
    let Some(player) = game.player.as_mut() else {
        return;
    };
    let mut replaced = false;
    if let Some(movement) = player.vape_rs_take_fly_move(player.velocity) {
        // Put back the vanilla travel's displacement, fall and motion events
        // for this tick, then apply the module's move through the same
        // collision path.
        player.position =
            horizon_core::geometry::Vec3::new(position[0], position[1], position[2]);
        player.fall_distance = fall_distance;
        player.events.truncate(events);
        let mut gate = horizon_world::move_gate::MoveGate::new();
        let _ = crate::motion::MotionWorld {
            entities: entity_collisions,
            player,
            scene: &mut game.world,
            assets: &game.pack.assets,
            collision_binding: game.collision,
            resources: game.motion,
            health: &game.health_resources,
            loop_context: &game.loop_context,
            damage_hooks: &game.damage_hooks,
            tag_items: None,
            block_registries: None,
        }
        .move_self(&mut gate, movement);
        replaced = true;
    }
    // SafeWalk: the signed SDK does not index the library's edge-backoff trait
    // method, so a grounded, non-jumping move that left its support is rolled
    // back to the last supported position. The sneak key and pose stay clear.
    let bounds = player.bounds();
    let supported = player.ground.on_ground
        && player.ground.supporting_block.is_some_and(|block| {
            bounds.max_position().x > f64::from(block.x)
                && bounds.min_position().x < f64::from(block.x + 1)
                && bounds.max_position().z > f64::from(block.z)
                && bounds.min_position().z < f64::from(block.z + 1)
        });
    let mut clamped = false;
    if let Some((safe_position, safe_fall, safe_ground)) = safe_before
        && player.vape_rs_safe_walk()
        && safe_ground.on_ground
        && !supported
        && !player.jumping
        && !player.was_jumping
        && !player.flying
        && !player.spectator
    {
        let dx = player.position.x - safe_position[0];
        let dz = player.position.z - safe_position[2];
        if dx * dx + dz * dz > 1.0e-8 {
            player.position = horizon_core::geometry::Vec3::new(
                safe_position[0],
                safe_position[1],
                safe_position[2],
            );
            player.velocity.x = 0.0;
            player.velocity.z = 0.0;
            player.fall_distance = safe_fall;
            player.ground = safe_ground;
            clamped = true;
        }
    }
    // The seats were placed from the vanilla path this hook discarded.
    if replaced || clamped {
        game.seat_own_stands();
    }
}
