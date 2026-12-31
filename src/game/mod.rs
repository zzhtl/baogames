use bevy::audio::{AudioSink, AudioSinkPlayback};
use bevy::prelude::*;
use bevy::window::WindowResolution;

mod board;
pub mod bomb_maze;
mod bubble_shooter;
pub mod contra;
#[cfg(feature = "devtools")]
mod devtools;
mod hud;
mod islands;
pub mod linkup;
pub mod maze;
pub mod memory_match;
mod menu;
mod model;
mod overlay;
mod pointer;
pub mod puzzle;
mod rush;
pub mod schulte;
pub mod simon;
pub mod sliding;
pub mod sokoban;
pub mod spotdiff;
pub mod storybook;
pub mod stroop;
pub mod sudoku;
mod super_mario;
mod surprise;
pub mod tank;
mod training;

use crate::common::audio::{AudioMix, MusicEntity, MusicKind, PlayMusic, PlaySfx, SfxKind};
use crate::common::constants::{WINDOW_H, WINDOW_W, Z_HUD_LAYER};
use crate::common::input::{ActionInputPlugin, ActionInputSet, ActionState};
use crate::common::pixel_canvas::{InGameCamera, PixelCanvasConfig, PixelCanvasPlugin};
use crate::common::render::UiFont;
use crate::common::settings::{InputAction, InputBindings, PlayerSlot};
use model::*;
use overlay::OverlayEntity;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum MarioFixedSet {
    World,
    FinishAndHud,
}

pub fn run() {
    let save = SaveData::load();
    let bindings = InputBindings::from(&save.settings);
    let audio_mix = AudioMix {
        music_volume: save.settings.music_volume,
        sfx_volume: save.settings.sfx_volume,
    };
    let canvas_config = PixelCanvasConfig {
        display_mode: save.settings.display_mode,
        crt_enabled: save.settings.crt_enabled,
        shake_enabled: save.settings.screen_shake,
    };
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "BaoGames".into(),
                    resolution: WindowResolution::new(WINDOW_W, WINDOW_H),
                    resizable: false,
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest()),
    )
    .add_plugins(crate::common::audio::SfxPlugin)
    .add_plugins(ActionInputPlugin)
    .add_plugins(PixelCanvasPlugin)
    .insert_resource(audio_mix)
    .insert_resource(ClearColor(Color::srgb(0.08, 0.09, 0.11)))
    .insert_resource(SelectedGame(GameKind::Tank))
    .insert_resource(bindings)
    .insert_resource(canvas_config)
    .insert_resource(save)
    .insert_resource(Time::<Fixed>::from_hz(60.0))
    .init_resource::<UiFont>()
    .init_resource::<menu::MenuUiState>()
    .init_resource::<storybook::StoryArt>()
    .init_resource::<menu::MenuArt>()
    .init_resource::<menu::MenuPointer>()
    .init_resource::<board::BoardArt>()
    .init_resource::<bubble_shooter::BubbleAssets>()
    .init_resource::<super_mario::MarioControls>()
    .init_state::<AppState>()
    .configure_sets(
        FixedUpdate,
        (MarioFixedSet::World, MarioFixedSet::FinishAndHud).chain(),
    )
    .add_systems(
        OnEnter(AppState::Menu),
        (reset_camera, menu::setup_menu).chain(),
    )
    .add_systems(
        Update,
        (menu::menu_pointer, menu::menu_input)
            .chain()
            .run_if(in_state(AppState::Menu)),
    )
    .add_systems(
        OnExit(AppState::Menu),
        (
            cleanup::<MenuEntity>,
            cleanup::<menu::MenuCamera>,
            menu::reset_cursor,
        ),
    )
    .add_systems(
        OnEnter(AppState::Playing),
        (reset_camera, setup_game).chain(),
    )
    .add_systems(
        PreUpdate,
        pointer::sample
            .after(ActionInputSet)
            .run_if(in_state(AppState::Playing)),
    )
    .add_systems(
        PreUpdate,
        islands::sample
            .after(pointer::sample)
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<islands::Stage>),
    )
    .add_systems(
        FixedUpdate,
        islands::step
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<islands::Stage>),
    )
    .add_systems(
        Update,
        islands::render
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<islands::Stage>),
    )
    .add_systems(
        PreUpdate,
        rush::sample
            .after(pointer::sample)
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<rush::RushStage>),
    )
    .add_systems(
        FixedUpdate,
        rush::step
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<rush::RushStage>),
    )
    .add_systems(
        Update,
        (rush::render, rush::hud)
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<rush::RushStage>),
    )
    .add_systems(
        PreUpdate,
        super_mario::mario_sample_input
            .after(pointer::sample)
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<super_mario::MarioStage>),
    )
    .add_systems(
        PreUpdate,
        contra::contra_sample_input
            .after(pointer::sample)
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<contra::ContraStage>),
    )
    .add_systems(
        PreUpdate,
        tank::tank_sample_input
            .after(pointer::sample)
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<tank::TankStage>),
    )
    .add_systems(
        PreUpdate,
        bomb_maze::bm_sample_input
            .after(pointer::sample)
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<bomb_maze::BMStage>),
    )
    .add_systems(
        PreUpdate,
        bubble_shooter::bubble_sample_input
            .after(pointer::sample)
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<bubble_shooter::BubbleStage>),
    )
    .add_systems(
        PreUpdate,
        puzzle::puzzle_sample_input
            .after(pointer::sample)
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<puzzle::PuzzleControls>),
    )
    .add_systems(
        Update,
        (
            progression_on_session_edge,
            pause_and_result_input,
            sfx_on_session_edge,
            overlay::overlay_sync,
            overlay::animate_awards,
        )
            .chain()
            .run_if(in_state(AppState::Playing)),
    )
    .add_systems(
        Update,
        tank::tank_mode_select
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<tank::TankStage>),
    )
    .add_systems(
        FixedUpdate,
        (
            tank::tank_player_input,
            tank::tank_enemy_ai,
            tank::tank_movement,
            tank::tank_bullet_update,
            tank::tank_bullet_clash,
            tank::tank_powerup_pickup,
            tank::tank_freeze_tick,
            tank::tank_enemy_spawner,
            tank::tank_spawn_effect,
            tank::tank_player_respawn,
            tank::tank_lifetime_tick,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<tank::TankStage>)
            .run_if(tank::tank_playing),
    )
    .add_systems(
        Update,
        (
            tank::tank_motion_visual_update,
            tank::tank_shield_visual_update,
            tank::tank_hud_update,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<tank::TankStage>)
            .run_if(tank::tank_playing),
    )
    .add_systems(
        FixedUpdate,
        (
            bomb_maze::bm_player_input,
            bomb_maze::bm_enemy_ai,
            bomb_maze::bm_bomb_tick,
            bomb_maze::bm_flame_tick,
            bomb_maze::bm_flame_damage,
            bomb_maze::bm_flame_burn_powerups,
            bomb_maze::bm_enemy_touch,
            bomb_maze::bm_powerup_pickup,
            bomb_maze::bm_exit_and_respawn,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<bomb_maze::BMStage>),
    )
    .add_systems(
        Update,
        (
            bomb_maze::bm_player_blink,
            bomb_maze::bm_actor_visual_update,
            bomb_maze::bm_bomb_visual_update,
            bomb_maze::bm_item_visual_update,
            bomb_maze::bm_hud_update,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<bomb_maze::BMStage>),
    )
    .add_systems(
        FixedUpdate,
        (
            super_mario::mario_player_input,
            // 平台先动、物理再解算：反过来的话 last_dx/last_dy 是上一帧的位移，
            // 玩家会先被平台压进去、再被地形解算横向弹开
            super_mario::mario_platform_update,
            super_mario::mario_physics,
            super_mario::mario_checkpoint_update,
            super_mario::mario_player_animation,
            super_mario::mario_block_anim,
            super_mario::mario_collect_coins,
            super_mario::mario_coin_popup,
            super_mario::mario_goomba_ai,
            super_mario::mario_player_vs_goomba,
            super_mario::mario_koopa_ai,
            super_mario::mario_player_vs_koopa,
            super_mario::mario_shell_kills,
            super_mario::mario_lava_check,
            super_mario::mario_powerup_update,
            super_mario::mario_player_vs_powerup,
            super_mario::mario_throw,
            super_mario::mario_projectile_update,
            super_mario::mario_shard_update,
        )
            .chain()
            .in_set(MarioFixedSet::World)
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<super_mario::MarioStage>),
    )
    .add_systems(
        FixedUpdate,
        (
            super_mario::mario_bowser_ai,
            super_mario::mario_projectile_vs_bowser,
            super_mario::mario_bowser_cleanup,
            super_mario::mario_bowser_fireball_update,
            super_mario::mario_axe_check,
            super_mario::mario_flag_check,
            super_mario::mario_flag_anim,
            super_mario::mario_finish_seq,
            super_mario::mario_respawn,
            super_mario::mario_time_check,
            super_mario::mario_player_blink,
            super_mario::mario_camera_follow,
            super_mario::mario_hud_update,
        )
            .chain()
            .in_set(MarioFixedSet::FinishAndHud)
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<super_mario::MarioStage>),
    )
    .add_systems(
        FixedUpdate,
        (
            contra::contra_player_input,
            contra::contra_physics,
            contra::contra_enemy_ai,
            contra::contra_falcon_update,
            contra::contra_pickup_update,
            contra::contra_spawner,
            contra::contra_boss_update,
            contra::contra_bullets_update,
            contra::contra_player_vs_enemy,
            contra::contra_player_respawn,
            contra::contra_player_pose_sync,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<contra::ContraStage>),
    )
    .add_systems(
        Update,
        (
            contra::contra_explosion_update,
            contra::contra_muzzle_flash_update,
            contra::contra_boss_flash_update,
            contra::contra_turret_flash_update,
            contra::contra_offscreen_cleanup,
            contra::contra_player_animation,
            contra::contra_camera_follow,
            contra::contra_hud_update,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<contra::ContraStage>),
    )
    .add_systems(
        FixedUpdate,
        (
            bubble_shooter::bubble_player_input,
            bubble_shooter::bubble_shot_update,
            bubble_shooter::bubble_pop_anim,
            bubble_shooter::bubble_fall_anim,
            bubble_shooter::bubble_settle_anim,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<bubble_shooter::BubbleStage>),
    )
    .add_systems(
        Update,
        (
            bubble_shooter::bubble_aim_dots_update,
            bubble_shooter::bubble_field_feedback,
            bubble_shooter::bubble_next_preview_update,
            bubble_shooter::bubble_hud_update,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<bubble_shooter::BubbleStage>),
    )
    .add_systems(
        FixedUpdate,
        (
            memory_match::memory_input,
            memory_match::memory_check_finish,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<memory_match::MemoryStage>),
    )
    .add_systems(
        Update,
        (
            memory_match::memory_card_flip_update,
            memory_match::memory_render_sync,
            memory_match::memory_cursor_follow,
            memory_match::memory_hud_update,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<memory_match::MemoryStage>),
    )
    .add_systems(
        FixedUpdate,
        (sokoban::sokoban_input, sokoban::sokoban_check_finish)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<sokoban::SokobanStage>),
    )
    .add_systems(
        Update,
        (sokoban::sokoban_render_sync, sokoban::sokoban_hud_update)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<sokoban::SokobanStage>),
    )
    .add_systems(
        FixedUpdate,
        (schulte::schulte_input, schulte::schulte_check_finish)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<schulte::SchulteStage>),
    )
    .add_systems(
        Update,
        (
            schulte::schulte_render_sync,
            schulte::schulte_cursor_follow,
            schulte::schulte_hud_update,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<schulte::SchulteStage>),
    )
    .add_systems(
        FixedUpdate,
        (stroop::stroop_input, stroop::stroop_check_finish)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<stroop::StroopStage>),
    )
    .add_systems(
        Update,
        (stroop::stroop_render_sync, stroop::stroop_hud_update)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<stroop::StroopStage>),
    )
    .add_systems(
        FixedUpdate,
        (sudoku::sudoku_input, sudoku::sudoku_check_finish)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<sudoku::SudokuStage>),
    )
    .add_systems(
        Update,
        (
            sudoku::sudoku_render_sync,
            sudoku::sudoku_cursor_follow,
            sudoku::sudoku_hud_update,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<sudoku::SudokuStage>),
    )
    .add_systems(
        FixedUpdate,
        (sliding::sliding_input, sliding::sliding_check_finish)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<sliding::SlidingStage>),
    )
    .add_systems(
        Update,
        (sliding::sliding_render_sync, sliding::sliding_hud_update)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<sliding::SlidingStage>),
    )
    .add_systems(
        FixedUpdate,
        (maze::maze_input, maze::maze_check_finish)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<maze::MazeStage>),
    )
    .add_systems(
        Update,
        (
            maze::maze_render_sync,
            maze::maze_marker_sync,
            maze::maze_fog_sync,
            maze::maze_hud_update,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<maze::MazeStage>),
    )
    .add_systems(
        FixedUpdate,
        (linkup::linkup_input, linkup::linkup_check_finish)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<linkup::LinkupStage>),
    )
    .add_systems(
        Update,
        (
            linkup::linkup_render_sync,
            linkup::linkup_cursor_follow,
            linkup::linkup_hud_update,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<linkup::LinkupStage>),
    )
    .add_systems(
        FixedUpdate,
        (simon::simon_update, simon::simon_check_finish)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<simon::SimonStage>),
    )
    .add_systems(
        Update,
        (simon::simon_render_sync, simon::simon_hud_update)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<simon::SimonStage>),
    )
    .add_systems(
        FixedUpdate,
        (spotdiff::spotdiff_input, spotdiff::spotdiff_check_finish)
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<spotdiff::SpotDiffStage>),
    )
    .add_systems(
        Update,
        (
            spotdiff::spotdiff_render_sync,
            spotdiff::spotdiff_cursor_follow,
            spotdiff::spotdiff_hud_update,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<spotdiff::SpotDiffStage>),
    )
    .add_systems(
        Update,
        (
            training::input.after(pause_and_result_input),
            training::render,
            training::animate_shells,
            training::animate_blocks,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<training::TrainingStage>),
    )
    .add_systems(
        Update,
        (
            board::input.after(pause_and_result_input),
            board::speak,
            board::render,
            board::pulse,
        )
            .chain()
            .run_if(in_state(AppState::Playing))
            .run_if(resource_exists::<board::BoardStage>),
    )
    .add_systems(
        PostUpdate,
        (surprise::trigger, surprise::animate)
            .chain()
            .before(TransformSystems::Propagate)
            .run_if(in_state(AppState::Playing)),
    )
    .add_systems(
        OnExit(AppState::Playing),
        (
            cleanup::<GameEntity>,
            cleanup::<OverlayEntity>,
            cleanup_stage_resources,
        ),
    );

    #[cfg(feature = "devtools")]
    if let Some((scene, out)) = devtools::requested_scene() {
        app.add_plugins(devtools::CapturePlugin { scene, out });
    }

    app.run();
}

/// 相机是常驻实体，魂斗罗/超级玛丽会横向平移它；
/// 进菜单/进游戏（含重开）时必须复位，否则画面停留在上一局的偏移处。
fn reset_camera(mut cam_q: Query<&mut Transform, With<InGameCamera>>) {
    for mut t in &mut cam_q {
        t.translation.x = 0.0;
        t.translation.y = 0.0;
    }
}

#[allow(clippy::too_many_arguments)]
fn setup_game(
    mut commands: Commands,
    menu: Res<menu::MenuUiState>,
    art: Res<storybook::StoryArt>,
    selected: Res<SelectedGame>,
    save: Res<SaveData>,
    font: Res<UiFont>,
    canvas: Res<PixelCanvasConfig>,
    bubble_assets: Res<bubble_shooter::BubbleAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    camera_q: Query<Entity, With<InGameCamera>>,
    mut music: MessageWriter<PlayMusic>,
) {
    let index = selected.0.index();
    let level = save.selected_levels[index]
        .clamp(1, save.unlocked_levels[index].min(selected.0.max_level()));
    commands.insert_resource(GameSession {
        kind: selected.0,
        level,
        score: 0,
        lives: 3,
        paused: false,
        finished: false,
        won: false,
        status: selected.0.goal_text().to_string(),
    });
    music.write(PlayMusic(match selected.0 {
        GameKind::Tank => MusicKind::Tank,
        GameKind::BombMaze => MusicKind::BombMaze,
        GameKind::Escort | GameKind::Rally | GameKind::Brawl => MusicKind::SpaceShooter,
        GameKind::SuperMario | GameKind::Mine => MusicKind::SuperMario,
        GameKind::Contra => MusicKind::Contra,
        GameKind::BubbleBobble | GameKind::Paint | GameKind::Dive => MusicKind::BubbleShooter,
        GameKind::MemoryMatch => MusicKind::MemoryMatch,
        GameKind::Sokoban | GameKind::Ninja => MusicKind::Sokoban,
        GameKind::Schulte => MusicKind::Schulte,
        GameKind::Stroop => MusicKind::Stroop,
        GameKind::Sudoku | GameKind::Mage | GameKind::Journey => MusicKind::Sudoku,
        GameKind::Sliding => MusicKind::Sliding,
        GameKind::MazeRun | GameKind::Ruins | GameKind::Glide => MusicKind::MazeRun,
        GameKind::LinkUp | GameKind::Spirits | GameKind::Knight => MusicKind::LinkUp,
        GameKind::Simon | GameKind::Dragon => MusicKind::Simon,
        GameKind::SpotDiff => MusicKind::SpotDiff,
        GameKind::Pattern | GameKind::Mirror | GameKind::Balance | GameKind::Rotation => MusicKind::Sudoku,
        GameKind::FlashGrid | GameKind::Shells | GameKind::Shadows => MusicKind::MemoryMatch,
        GameKind::GoNoGo | GameKind::Detective | GameKind::FishFocus => MusicKind::Schulte,
        GameKind::StarTrail => MusicKind::MazeRun,
        GameKind::Pipes | GameKind::FruitSort => MusicKind::LinkUp,
        GameKind::Hanoi | GameKind::LightsOut | GameKind::Coding | GameKind::Blocks => {
            MusicKind::Sokoban
        }
        GameKind::Xiangqi
        | GameKind::Go
        | GameKind::Junqi
        | GameKind::Chess
        | GameKind::ChineseCheckers
        | GameKind::Reversi => MusicKind::Sudoku,
    }));

    // HUD 根：挂相机下，滚屏游戏的 HUD 自动跟随（见 hud.rs 模块说明）
    let hud_root = commands
        .spawn((
            Transform::from_xyz(0.0, 0.0, Z_HUD_LAYER),
            Visibility::default(),
            GameEntity,
        ))
        .id();
    if let Ok(camera) = camera_q.single() {
        commands.entity(hud_root).insert(ChildOf(camera));
    }

    if !selected.0.is_adventure()
        && !matches!(
            selected.0,
            GameKind::SuperMario | GameKind::Contra | GameKind::Rally
        )
    {
        art.backdrop(&mut commands, selected.0, canvas.display_mode.world_width());
    }

    commands.insert_resource(pointer::GamePointer::default());
    pointer::navigation(&mut commands, &art, &font, hud_root, selected.0);
    if selected.0 != GameKind::Tank
        && !(selected.0.category() == GameCategory::Board && save.board_mode == BoardMode::Local)
    {
        commands.insert_resource(crate::common::input::ArrowShortcuts);
    }

    match selected.0 {
        GameKind::Tank => tank::setup_stage(
            &mut commands,
            &font,
            &art,
            hud_root,
            level,
            &save.settings.bindings[0],
        ),
        GameKind::BombMaze => bomb_maze::setup_stage(&mut commands, &font, &art, hud_root, level),
        GameKind::SuperMario => super_mario::setup_stage(
            &mut commands,
            &font,
            &art,
            hud_root,
            level,
            &save.settings.bindings[0],
        ),
        GameKind::Contra => contra::setup_stage(
            &mut commands,
            &font,
            &art,
            hud_root,
            level,
            save.high_scores[GameKind::Contra.index()],
        ),
        GameKind::BubbleBobble => {
            bubble_shooter::setup_stage(&mut commands, &bubble_assets, &font, &art, hud_root, level)
        }
        GameKind::MemoryMatch => {
            memory_match::setup_stage(&mut commands, &font, &art, hud_root, level)
        }
        GameKind::Sokoban => sokoban::setup_stage(&mut commands, &font, &art, hud_root, level),
        kind if kind.is_adventure() => islands::setup_stage(
            &mut commands,
            &font,
            &art,
            kind,
            level,
            canvas.display_mode.world_width(),
        ),
        GameKind::Rally => rush::setup_stage(
            &mut commands,
            &font,
            &art,
            hud_root,
            level,
            &save.settings.bindings[0],
            canvas.display_mode.world_width(),
            &mut meshes,
            &mut materials,
        ),
        // 益智八款多收一个年龄档：决定起始网格、限时与干扰强度。
        GameKind::Schulte => {
            schulte::setup_stage(&mut commands, &font, &art, hud_root, level, save.age_tier)
        }
        GameKind::Stroop => {
            stroop::setup_stage(&mut commands, &font, &art, hud_root, level, save.age_tier)
        }
        GameKind::Sudoku => {
            sudoku::setup_stage(&mut commands, &font, &art, hud_root, level, save.age_tier)
        }
        GameKind::Sliding => {
            sliding::setup_stage(&mut commands, &font, &art, hud_root, level, save.age_tier)
        }
        GameKind::MazeRun => {
            maze::setup_stage(&mut commands, &font, &art, hud_root, level, save.age_tier)
        }
        GameKind::LinkUp => {
            linkup::setup_stage(&mut commands, &font, &art, hud_root, level, save.age_tier)
        }
        GameKind::Simon => {
            simon::setup_stage(&mut commands, &font, &art, hud_root, level, save.age_tier)
        }
        GameKind::SpotDiff => {
            spotdiff::setup_stage(&mut commands, &font, &art, hud_root, level, save.age_tier)
        }
        kind if kind.category() == GameCategory::Board => {
            board::setup(&mut commands, kind, &save, menu.go_size)
        }
        kind => training::setup_stage(&mut commands, kind, level, save.age_tier),
    }
}

fn pause_and_result_input(
    (keys, pointer, actions): (
        Res<ButtonInput<KeyCode>>,
        Res<pointer::GamePointer>,
        Res<ActionState>,
    ),
    mut session: ResMut<GameSession>,
    mut next_state: ResMut<NextState<AppState>>,
    overlay: Query<(), With<OverlayEntity>>,
    mut save: ResMut<SaveData>,
    music_q: Query<&AudioSink, With<MusicEntity>>,
) {
    let player = PlayerSlot::One;
    let pressed = |action| actions.just_pressed(player, action) || pointer.action == Some(action);
    if keys.just_pressed(KeyCode::Escape) || pressed(InputAction::Back) {
        next_state.set(AppState::Menu);
        return;
    }
    if session.finished {
        // 固定步可能刚用这次确认答完最后一题。等结算画面出现后再响应下一次按键。
        let visible = !overlay.is_empty() || session.kind.category() == GameCategory::Board;
        if visible && session.kind.has_challenges() && pressed(InputAction::Reset) {
            save.selected_levels[session.kind.index()] = session.level;
            save.store();
            next_state.set(AppState::Playing);
        } else if visible && (pressed(InputAction::Start) || pressed(InputAction::Primary)) {
            next_state.set(AppState::Playing);
        }
        return;
    }
    if pressed(InputAction::Start) {
        session.paused = !session.paused;
        session.status = if session.paused {
            "已暂停 · Esc 回大厅".to_string()
        } else {
            session.kind.goal_text().to_string()
        };
        for sink in &music_q {
            if session.paused {
                sink.pause();
            } else {
                sink.play();
            }
        }
    }
}

/// 对局结束后把自由选关游标推进到下一关；失败时保留当前关，方便立即重试。
fn selected_level_after_result(kind: GameKind, level: u8, won: bool, unlocked: u8) -> u8 {
    let level = level.clamp(1, kind.max_level());
    let unlocked = unlocked.clamp(1, kind.max_level());
    if won {
        (level + 1).min(kind.max_level())
    } else {
        level
    }
    .min(unlocked)
}

fn progression_on_session_edge(
    session: Option<Res<GameSession>>,
    mut save: ResMut<SaveData>,
    mut handled: Local<Option<(GameKind, u8, bool)>>,
) {
    let Some(session) = session else {
        *handled = None;
        return;
    };
    if !session.finished {
        *handled = None;
        return;
    }
    let result = (session.kind, session.level, session.won);
    if *handled == Some(result) {
        return;
    }
    *handled = Some(result);

    let index = session.kind.index();
    let selected_level = selected_level_after_result(
        session.kind,
        session.level,
        session.won,
        save.unlocked_levels[index],
    );
    if save.selected_levels[index] != selected_level {
        save.selected_levels[index] = selected_level;
        save.store();
    }
}

/// 监听对局状态的沿变化，全局播放胜利 / 失败 / 暂停音效——8 个游戏免接入。
fn sfx_on_session_edge(
    session: Option<Res<GameSession>>,
    board: Option<Res<board::BoardStage>>,
    mut prev: Local<(bool, bool)>,
    mut sfx: MessageWriter<PlaySfx>,
    music_q: Query<&AudioSink, With<MusicEntity>>,
) {
    let Some(session) = session else { return };
    // 新对局的 GameSession 刚插入时复位基线，避免 Local 残留上一局的状态吞掉边沿
    if session.is_added() {
        *prev = (false, false);
    }
    let (was_finished, was_paused) = *prev;
    if session.finished && !was_finished {
        for sink in &music_q {
            sink.pause();
        }
        sfx.write(PlaySfx(
            if board.as_deref().is_some_and(board::BoardStage::drawn) {
                SfxKind::Match
            } else if session.won {
                SfxKind::Win
            } else {
                SfxKind::Lose
            },
        ));
    }
    if session.paused && !was_paused {
        sfx.write(PlaySfx(SfxKind::Pause));
    }
    *prev = (session.finished, session.paused);
}

fn cleanup<T: Component>(mut commands: Commands, entities: Query<Entity, With<T>>) {
    for entity in &entities {
        // try_despawn：父实体先被 despawn 时其子实体已随层级递归销毁，
        // 快照里的子实体命令会落空，despawn() 会对每个落空刷一条警告。
        commands.entity(entity).try_despawn();
    }
}

fn cleanup_stage_resources(mut commands: Commands) {
    commands.remove_resource::<tank::TankStage>();
    commands.remove_resource::<bomb_maze::BMStage>();
    commands.remove_resource::<super_mario::MarioStage>();
    commands.remove_resource::<contra::ContraStage>();
    commands.remove_resource::<bubble_shooter::BubbleStage>();
    commands.remove_resource::<memory_match::MemoryStage>();
    commands.remove_resource::<sokoban::SokobanStage>();
    commands.remove_resource::<schulte::SchulteStage>();
    commands.remove_resource::<stroop::StroopStage>();
    commands.remove_resource::<sudoku::SudokuStage>();
    commands.remove_resource::<sliding::SlidingStage>();
    commands.remove_resource::<maze::MazeStage>();
    commands.remove_resource::<linkup::LinkupStage>();
    commands.remove_resource::<simon::SimonStage>();
    commands.remove_resource::<spotdiff::SpotDiffStage>();
    commands.remove_resource::<training::TrainingStage>();
    commands.remove_resource::<rush::RushStage>();
    commands.remove_resource::<islands::Stage>();
    commands.remove_resource::<board::BoardStage>();
    commands.remove_resource::<pointer::GamePointer>();
    commands.remove_resource::<crate::common::input::ArrowShortcuts>();
    commands.remove_resource::<puzzle::PuzzleControls>();
}

#[cfg(test)]
mod progression_tests {
    use super::*;

    fn input_app(paused: bool, finished: bool) -> App {
        let mut app = App::new();
        app.add_plugins(ActionInputPlugin)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<pointer::GamePointer>()
            .init_resource::<SaveData>()
            .init_resource::<NextState<AppState>>()
            .insert_resource(GameSession {
                kind: GameKind::Schulte,
                level: 1,
                score: 0,
                lives: 3,
                paused,
                finished,
                won: finished,
                status: String::new(),
            })
            .add_systems(Update, pause_and_result_input);
        app
    }

    #[test]
    fn escape_goes_straight_to_the_lobby() {
        for (paused, finished) in [(false, false), (true, false), (false, true)] {
            let mut app = input_app(paused, finished);
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::Escape);
            app.update();
            assert!(matches!(
                app.world().resource::<NextState<AppState>>(),
                NextState::Pending(AppState::Menu)
            ));
        }
    }

    #[test]
    fn final_answer_does_not_also_skip_the_result_screen() {
        let mut app = input_app(false, true);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyJ);
        app.update();
        assert!(matches!(
            app.world().resource::<NextState<AppState>>(),
            NextState::Unchanged
        ));
        app.world_mut().spawn(OverlayEntity);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyJ);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyJ);
        app.update();
        assert!(matches!(
            app.world().resource::<NextState<AppState>>(),
            NextState::Pending(AppState::Playing)
        ));
    }

    #[test]
    fn victory_selects_unlocked_next_level() {
        assert_eq!(selected_level_after_result(GameKind::SuperMario, 2, true, 3), 3);
    }

    #[test]
    fn final_level_and_failure_stay_on_current_level() {
        assert_eq!(selected_level_after_result(GameKind::SuperMario, 4, true, 4), 4);
        assert_eq!(selected_level_after_result(GameKind::Tank, 6, false, 8), 6);
    }

    #[test]
    fn result_never_selects_a_locked_level() {
        assert_eq!(selected_level_after_result(GameKind::Tank, 5, true, 5), 5);
    }
}
