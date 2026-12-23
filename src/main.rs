use rusty_engine::prelude::*;

#[derive(Resource)]
struct GameState{

// so we should have a grid based on the level u select

score:i64,
state:Vec<Vec<u8>>,








}



fn main(){
    let mut game= Game::new();
    let crab = game.add_sprite("Crab", "../assests/sprite/crab.png");
    let gamestate = GameState{
        score:0,
        state:vec![
            vec![1,1,1,1],
            vec![1,1,1,1],
        ],
    };
    game.add_logic(game_logic);



}

fn game_logic(engine: &mut Engine,game_state: &mut GameState){

    game_state.score+=1;
    println!("score: {}",game_state.score);
}

