//! 迷宫探险：前两关认路，随后找钥匙、踩色块开门，最后练习在雾中规划路线。
//! 低龄档限制棋盘大小且不开雾。

mod components;
mod constants;
pub mod generator;
pub mod palette;
mod resources;
mod setup;
mod systems;

#[cfg(feature = "devtools")]
pub(super) use components::{MazeExit, MazeFloor, MazeKey, MazeTile};
pub(super) use resources::MazeStage;
pub(super) use setup::setup_stage;
pub(super) use systems::{maze_check_finish, maze_fog_sync, maze_marker_sync, maze_hud_update, maze_input, maze_render_sync};

#[cfg(test)]
mod tests;
