use crate::{
    basetypes::{
        chess_move::Move, file::File, piece::Piece, rank::Rank, side::Side, square::Squares,
    },
    board::board::Board,
};

impl Board {
    pub fn make_move(&mut self, _move: Move) {
        let current_side = self.square_to_side(_move.from_square()).unwrap();
        let current_piece = self.piece_at(_move.from_square());

        if current_piece == Piece::Pawn || self.piece_at(_move.to_square()) != Piece::None {
            self.set_half_move_clock(0);
        } else {
            self.increment_half_move_clock(1);
        }

        self.increment_full_move_number(current_side);
        let flags = _move.flags();
        self.relocate_piece(_move.from_square(), _move.to_square());
        if flags == 1 {
            // En passant
            if current_side == Side::White {
                self.remove_piece(_move.to_square() - 8);
            } else {
                self.remove_piece(_move.to_square() + 8);
            }
        } else if flags == 2 {
            // Castling Kingside
            if current_side == Side::White {
                self.relocate_piece(
                    Squares::convert_file_rank_to_square(File::H, Rank::One),
                    Squares::convert_file_rank_to_square(File::F, Rank::One),
                );
            } else {
                self.relocate_piece(
                    Squares::convert_file_rank_to_square(File::H, Rank::Eight),
                    Squares::convert_file_rank_to_square(File::F, Rank::Eight),
                );
            }
        } else if flags == 3 {
            // Castling Queenside
            if current_side == Side::White {
                self.relocate_piece(
                    Squares::convert_file_rank_to_square(File::A, Rank::One),
                    Squares::convert_file_rank_to_square(File::D, Rank::One),
                );
            } else {
                self.relocate_piece(
                    Squares::convert_file_rank_to_square(File::A, Rank::Eight),
                    Squares::convert_file_rank_to_square(File::D, Rank::Eight),
                );
            }
        }

        // Clear enpassant square
        self.set_en_passant_square(None);

        if current_piece == Piece::Pawn {
            // Check for promotion
            let (_, rank) = Squares::convert_to_file_rank(_move.to_square());

            if rank == Rank::One || rank == Rank::Eight {
                let promotion_piece = match _move.promotion() {
                    1 => Piece::Queen,
                    2 => Piece::Rook,
                    3 => Piece::Bishop,
                    4 => Piece::Knight,
                    _ => panic!("Invalid promotion piece."),
                };
                self.place_piece(_move.to_square(), promotion_piece, current_side);
            }

            // Set enpassant square
            if current_side == Side::Black && _move.to_square() == _move.from_square() - 16 {
                self.set_en_passant_square(Some(_move.to_square() + 8));
            }
            else if current_side == Side::White && _move.to_square() == _move.from_square() + 16 {
                self.set_en_passant_square(Some(_move.to_square() - 8));
            }
        }
        self.flip_turn();
    }
}
