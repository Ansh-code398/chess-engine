use crate::basetypes::{bitboard::Bitboard, number_of::NumberOf, piece::Piece, side::Side, square::Square};

pub struct CastlingRights {
    white_kingside: bool,
    white_queenside: bool,
    black_kingside: bool,
    black_queenside: bool
}



impl CastlingRights {
    pub fn default() -> Self {
        CastlingRights { white_kingside: false, white_queenside: false, black_kingside: false, black_queenside: false }
    } 
    
    pub fn set_white_kingside(&mut self, value: bool) {
        self.white_kingside = value;
    }

    pub fn set_white_queenside(&mut self, value: bool) {
        self.white_queenside = value;
    }

    pub fn set_black_kingside(&mut self, value: bool) {
        self.black_kingside = value;
    }

    pub fn set_black_queenside(&mut self, value: bool) {
        self.black_queenside = value;
    }
}

pub struct Board {
    state: [[Bitboard; NumberOf::PIECE_TYPES]; NumberOf::SIDES],
    pieces: [Piece; NumberOf::SQUARES],
    turn: Side,
    en_passant_square: Option<Square>,
    castling_rights: CastlingRights,
    half_move_clock: usize,
    full_move_number: usize
}

impl Board {
    pub fn new() -> Self {
        Board { 
            state: [[Bitboard::empty(); NumberOf::PIECE_TYPES]; NumberOf::SIDES],
            pieces: [Piece::None; NumberOf::SQUARES],
            turn: Side::White,
            en_passant_square: None,
            castling_rights: CastlingRights::default(),
            half_move_clock: 0,
            full_move_number: 0
        }
    }

    pub fn place_piece(&mut self, square: Square, piece: Piece, side: Side) {
        self.pieces[square] = piece;
        self.state[side as usize][piece as usize] = self.state[side as usize][piece as usize] | Bitboard::from_square(square);
    }

    pub fn piece_at(&self, square: Square) -> Piece{
        self.pieces[square]
    }

    pub fn remove_piece(&mut self, square: Square) {

        match self.square_to_side(square) {
            Some(side) => {

                let piece = self.piece_at(square) as usize;
                
                self.state[side as usize][piece] = self.state[side as usize][piece] & !Bitboard::from_square(square);
                self.pieces[square] = Piece::None;
            }
            None => ()
        }
    }

    pub fn relocate_piece(&mut self, from: Square, to: Square) {
        self.remove_piece(to);
        
        match self.square_to_side(from) {
            Some(side) => self.place_piece(to, self.piece_at(from), side),
            None => panic!("Failed to relocate piece. No piece at the from square.")
        }
        self.remove_piece(from);
    }
    pub fn set_turn(&mut self, turn: Side) {
        self.turn = turn
    }

    pub fn flip_turn(&mut self) {
        self.set_turn(self.turn.other_side());
    }
    
    pub fn set_castling_rights_from_char(&mut self, right: char) {
        match right {
            'k' => self.castling_rights.set_black_kingside(true),
            'K' => self.castling_rights.set_white_kingside(true),
            'q' => self.castling_rights.set_black_queenside(true),
            'Q' => self.castling_rights.set_white_queenside(true),
            _ => panic!("Failed to set castling rights. Invalid right")
        }
    }

    pub fn set_en_passant_square(&mut self, square: Option<Square>) {
        self.en_passant_square = square
    }

    pub fn set_half_move_clock(&mut self, moves: usize) {
        self.half_move_clock = moves
    }

    pub fn increment_half_move_clock(&mut self, moves: usize) {
        self.half_move_clock += moves
    }

    pub fn set_full_move_number(&mut self, moves: usize) {
        self.full_move_number = moves
    }

    pub fn increment_full_move_number(&mut self, current_side: Side) {
        if current_side == Side::Black {
            self.full_move_number += 1
        }
    }

    pub fn starting_position(&mut self) {
        
        for rank in (0..8).rev() {
            for file in 0..8 {
                let square = file + rank * 8;
                match rank {
                    0 => {
                        if file == 0 || file == 7 {
                            self.place_piece(square, Piece::Rook, Side::White);
                        }
                        else if file == 1 || file == 6 {
                            self.place_piece(square, Piece::Knight, Side::White);
                        }
                        else if file == 2 || file == 5 {
                            self.place_piece(square, Piece::Bishop, Side::White);
                        }
                        else if file == 3 {
                            self.place_piece(square, Piece::Queen, Side::White);
                        }
                        else if file == 4 {
                            self.place_piece(square, Piece::King, Side::White);
                        }
                    }
                    1 => {
                        self.place_piece(square, Piece::Pawn, Side::White);
                    }
                    7 => {
                        if file == 0 || file == 7 {
                            self.place_piece(square, Piece::Rook, Side::Black);
                        }
                        else if file == 1 || file == 6 {
                            self.place_piece(square, Piece::Knight, Side::Black);
                        }
                        else if file == 2 || file == 5 {
                            self.place_piece(square, Piece::Bishop, Side::Black);
                        }
                        else if file == 3 {
                            self.place_piece(square, Piece::Queen, Side::Black);
                        }
                        else if file == 4 {
                            self.place_piece(square, Piece::King, Side::Black);
                        }
                    }
                    6 => {
                        self.place_piece(square, Piece::Pawn, Side::Black);
                    }

                    _ => ()
                    
                }
            }
        }
        
        self.castling_rights.set_black_kingside(true);
        self.castling_rights.set_black_queenside(true);
        self.castling_rights.set_white_kingside(true);
        self.castling_rights.set_white_queenside(true);
        self.full_move_number = 1

    }

    pub fn square_to_side(&self, square: Square) -> Option<Side> {
        let piece = self.pieces[square];

        if piece != Piece::None {
            if self.state[Side::White as usize][piece as usize].is_square_set(square) {
                return Some(Side::White);
            }
            else {
                return Some(Side::Black);
            }
        }
        return None

    }

        pub fn print(&self) {
        for rank in (0..8).rev() {
            for file in 0..8 {
                

                let square = file + rank * 8;
                let piece = self.pieces[square];
                if piece != Piece::None {
                    let side = self.square_to_side(square).unwrap();
                    print!("{} \t", piece.to_char(side));
                } else {
                    print!("☐ \t");
                }
            }
            println!("\n\n");
        }
    }
}