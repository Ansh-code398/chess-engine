use crate::{
    basetypes::{chess_move::Move, square::Squares},
    board::board::Board,
};

mod basetypes;
mod board;

fn main() {
    println!("Castling white Kingside");
    let mut board = Board::new();
    board.parse_fen(String::from("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1"));
    board.print();
    board.make_move(Move::new(Squares::E1, Squares::G1, 0, 2));
    board.print();

    // println!("Castling black Queenside");

    // let mut board = Board::new();
    // board.parse_fen(String::from("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1"));
    // board.print();
    // board.make_move(Move::new(Squares::E8, Squares::C8, 0, 3));
    // board.print();

//     println!("Enpassant Capture");
//     let mut board = Board::new();
// board.starting_position();
// board.print();
// board.make_move(Move::new(Squares::E2, Squares::E4, 0, 0)); // White pushes
// board.print();
// board.make_move(Move::new(Squares::A7, Squares::A6, 0, 0)); // Black plays something unrelated
// board.print();
// board.make_move(Move::new(Squares::E4, Squares::E5, 0, 0)); // White pushes again, now adjacent to where Black's D-pawn will land
// board.print();
// board.make_move(Move::new(Squares::D7, Squares::D5, 0, 0)); // Black double-pushes, now capturable en passant
// board.print();
// board.make_move(Move::new(Squares::E5, Squares::D6, 0, 1)); // Enpassant
// board.print();

    println!("Promotion");
    let mut board = Board::new();
    board.parse_fen(String::from("8/4P3/8/8/8/8/8/4k2K w - - 0 1"));
    board.print();
    board.make_move(Move::new(Squares::E7, Squares::E8, 1, 0)); // promote to Queen
    board.print();

    // let mut board = Board::new();
    // board.parse_fen(String::from("rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2"));

    // board.print();
    // board.parse_fen(String::from("rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3"));

    // board.print();
    // board.parse_fen(String::from("r3k2r/8/8/8/8/8/8/R3K2R w Kq - 0 1"));

    // board.print();
    // board.parse_fen(String::from("8/8/4k3/8/8/4K3/8/8 w - - 0 1"));

    // board.print();
    // board.parse_fen(String::from("8/1P4k1/8/8/8/8/1p4K1/8 w - - 0 1"));

    // board.print();
}

