fn animate(game: &mut Game<'_>, partial: f32) {
    crate::game::nea_poses::frame(game, partial);
}
