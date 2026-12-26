use rusty_engine::prelude::*;

const SWORD_OFFSET_Y : f32 = 45.0;

#[derive(Resource)]
struct GameState{
// so we should have a grid based on the level u select
score:i64,
state:Vec<Vec<u8>>,
}



fn main(){
    let mut game= Game::new();
    
    let crab = game.add_sprite("Crab", "sprite/crab.png");
    crab.translation = Vec2::new(0.0,-260.0);
    crab.scale = 0.3;
    crab.layer = 1.0;
    let crab_pos = crab.translation;

    // sword lies flat across the crab's back, like a brick-breaker paddle
    let sword = game.add_sprite("sword","sprite/sword.png");
    sword.translation = Vec2::new(crab_pos.x, crab_pos.y + SWORD_OFFSET_Y);
    sword.rotation = -std::f32::consts::FRAC_PI_2;
    sword.scale = 0.4;
    sword.layer = 2.0;
    sword.collision = true;

    
    
    let gamestate = GameState{
        score:0,
        state:vec![
            vec![1,1,1,1],
            vec![1,1,1,1],
        ],
    };
    game.add_logic(game_logic);

    game.run(gamestate);

}

fn game_logic(engine: &mut Engine, game_state: &mut GameState) {
    let mut crab_pos = None;

    if let Some(crab) = engine.sprites.get_mut("Crab") {
        let speed = 450.0 * engine.delta_f32;
        if engine.keyboard_state.pressed_any(&[KeyCode::ArrowLeft, KeyCode::KeyA]) {
            crab.translation.x -= speed;
        }
        if engine.keyboard_state.pressed_any(&[KeyCode::ArrowRight, KeyCode::KeyD]) {
            crab.translation.x += speed;
        }
        crab_pos = Some(crab.translation);
    }

    if let (Some(pos), Some(sword)) = (crab_pos, engine.sprites.get_mut("sword")) {
        sword.translation = Vec2::new(pos.x, pos.y + SWORD_OFFSET_Y);
    }

    game_state.score += 1;
    println!("score: {}", game_state.score);
}

