use chess::{Board, Piece, Square};
use chess::Color as ChessColor;
use macroquad::prelude::*;

pub async fn draw_board(board: Board) {
    let (spritesheet, piece_size) = load_assets().await;

    let board_size = screen_width().min(screen_height());
    let square_size = board_size / 8.0;
    let offset_x = (screen_width() - board_size) / 2.0;
    let offset_y = (screen_height() - board_size) / 2.0;

    for rank in 0..8 {
        for file in 0..8 {
            let x = offset_x + file as f32 * square_size;
            let y = offset_y + rank as f32 * square_size;

            let square_color = if (rank + file) % 2 == 0 {
                color_u8!(240, 217, 181, 255)
            } else {
                color_u8!(181, 136, 99, 255)
            };

            draw_rectangle(x, y, square_size, square_size, square_color);
        }
    }

    for piece in chess::ALL_PIECES {
        for chess_color in chess::ALL_COLORS {
            let pieces = *board.pieces(piece) & *board.color_combined(chess_color);
            for square in pieces {
                let sprite_coords = get_coords_for_square(square, offset_x, offset_y, square_size);
                let sprite_index = get_sprite_index_for_piece(piece, chess_color);

                render_sprite(&spritesheet, sprite_coords.0, sprite_coords.1, sprite_index.0, sprite_index.1, square_size);
            }
        }
    }
}

fn get_sprite_index_for_piece(piece: Piece, color: ChessColor) -> (u8, u8) {
    let x = match piece {
        Piece::Pawn => 0,
        Piece::Knight => 1,
        Piece::Bishop => 2,
        Piece::Rook => 3,
        Piece::Queen => 4,
        Piece::King => 5
    };

    let y = match color {
        ChessColor::Black => 0,
        ChessColor::White => 1
    };

    (x,y)
}

fn get_coords_for_square(square: Square, offset_x: f32, offset_y: f32, square_size: f32) -> (f32, f32) {
    let sprite_x = offset_x + square.get_file().to_index() as f32 * square_size;
    let sprite_y = offset_y + square.get_rank().to_index() as f32 * square_size;

    (sprite_x, sprite_y)
}

async fn load_assets() -> (Texture2D, f32) {
    let texture = load_texture("assets/spritesheet.png").await.unwrap();
    texture.set_filter(FilterMode::Nearest);

    let piece_size = texture.height() / 2.0;

    (texture, piece_size)
}

fn render_sprite(spritesheet: &Texture2D, x: f32, y: f32, sprite_x: u8, sprite_y: u8, scale: f32) {
    let sprite_width = 128.0;
    let sprite_height = 128.0;

    draw_texture_ex(
        &spritesheet,
        x, // screen x position
        y, // screen y position
        WHITE,
        DrawTextureParams {
            source: Some(Rect::new(
                sprite_x as f32 * sprite_width,
                sprite_y as f32 * sprite_height,
                sprite_width,
                sprite_height,
            )),
            dest_size: Some(vec2(scale, scale)), // optional: scale the output
            ..Default::default()
        },
    );
}
