use macroquad::prelude::*;
mod render;
mod game;

#[macroquad::main("Chess")]
async fn main() {
    let board = game::new_game();
    
    loop {
        clear_background(BLACK);
        render::draw_board(board).await;
        next_frame().await;
    }
}