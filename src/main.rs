use crate::board::board::Board;

mod board;
mod basetypes;

fn main() {
    let mut board = Board::new();
    board.parse_fen(String::from("rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2"));

    board.print();
    board.parse_fen(String::from("rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3"));

    board.print();
    board.parse_fen(String::from("r3k2r/8/8/8/8/8/8/R3K2R w Kq - 0 1"));

    board.print();
    board.parse_fen(String::from("8/8/4k3/8/8/4K3/8/8 w - - 0 1"));

    board.print();
    board.parse_fen(String::from("8/1P4k1/8/8/8/8/1p4K1/8 w - - 0 1"));

    board.print();
    
}
