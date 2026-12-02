fn inv_walk_keys(
    game: &crate::game::Game<'_>,
    keys: crate::sprint::Keys,
) -> crate::sprint::Keys {
    // InvWalk: the movement keys physically held behind a screen join the
    // final screen-gated keys of this local tick. The game crate cannot write
    // the library's MotionWorld state, so the call's own keys are merged.
    match crate::game::remote::vape_world_actions::inv_walk_keys(game) {
        Some(held) => crate::sprint::Keys {
            forward: keys.forward || held.forward,
            backward: keys.backward || held.backward,
            left: keys.left || held.left,
            right: keys.right || held.right,
            jump: keys.jump || held.jump,
            shift: keys.shift || held.shift,
            ..keys
        },
        None => keys,
    }
}
