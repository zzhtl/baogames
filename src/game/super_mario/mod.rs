mod components;
mod constants;
mod geometry;
mod levels;
mod palette;
mod resources;
mod setup;
mod setup_actors;
mod setup_terrain;
mod systems;

#[cfg(feature = "devtools")]
pub(super) use components::MarioPlayer;
pub(super) use resources::{MarioControls, MarioStage};
pub(super) use setup::setup_stage;
pub(super) use systems::{
    mario_axe_check, mario_block_anim, mario_bowser_ai, mario_bowser_cleanup,
    mario_bowser_fireball_update, mario_camera_follow, mario_checkpoint_update, mario_coin_popup,
    mario_collect_coins, mario_finish_seq, mario_flag_anim, mario_flag_check, mario_goomba_ai,
    mario_hud_update, mario_koopa_ai, mario_lava_check, mario_physics, mario_platform_update,
    mario_player_animation, mario_player_blink, mario_player_input, mario_player_vs_goomba,
    mario_player_vs_koopa, mario_player_vs_powerup, mario_powerup_update, mario_projectile_update,
    mario_projectile_vs_bowser, mario_respawn, mario_sample_input, mario_shard_update,
    mario_shell_kills, mario_throw, mario_time_check,
};

#[cfg(test)]
mod tests;
