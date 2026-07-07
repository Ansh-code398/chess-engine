use std::{num::ParseIntError, u8};

use crate::{
    basetypes::{file::File, piece::Piece, rank::Rank, side::Side, square::{self, Square, Squares}}, board::board::Board,
};

impl Board {
    pub fn parse_fen(&mut self, code: String) {
        *self = Board::new();

        let mut rank: u8 = 7;
        let mut file: u8 = 0;

        let fen_splitted: Vec<&str> = code.split(" ").collect();

        for ch in fen_splitted[0].chars() {
            match ch.to_digit(10) {
                Some(num) => {
                    file += num as u8;
                }
                None => match ch {
                    '/' => {
                        rank -= 1;
                        file = 0;
                    }

                    _ => match Piece::from_char(ch) {
                        Some((piece, side)) => {
                            let square = file + rank * 8;
                            self.place_piece(square as usize, piece, side);
                            file += 1;
                        }
                        None => (),
                    },
                },
            }
        }

        match fen_splitted[1] {
            "w" => {
                self.set_turn(Side::White);
            }
            "b" => {
                self.set_turn(Side::Black);
            }
            _ => panic!("An error was encoutered while parsing FEN string. Turn must be either w or b.")
        }

        if fen_splitted[2].contains('k') ||  fen_splitted[2].contains('K') ||fen_splitted[2].contains('q') ||fen_splitted[2].contains('Q') {
            for ch in fen_splitted[2].chars() {
                self.set_castling_rights_from_char(ch);
            }
        } 
        else if fen_splitted[2] == "-" {}
        else {
            panic!("An error was encoutered while parsing FEN string. Invalid castling rights.");
        }

        match fen_splitted[3] {
            "-" => (),
            _ => {
                let file = fen_splitted[3].chars().nth(0);
                let rank = fen_splitted[3].chars().nth(1);
                



                let _square = Squares::convert_file_rank_to_square(
                    File::from_char(
                        file
                        .unwrap_or_else(|| panic!("An error was encoutered while parsing FEN string. Invalid en passant file.")))
                        .unwrap_or_else(|| panic!("An error was encoutered while parsing FEN string. Invalid en passant file.")
                    ), 
                    Rank::from_char(
                        rank
                        .unwrap_or_else(|| panic!("An error was encoutered while parsing FEN string. Invalid en passant rank.")))
                        .unwrap_or_else(|| panic!("An error was encoutered while parsing FEN string. Invalid en passant rank.")
                    )
                );
                
                self.set_en_passant_square(Some(_square));
            }
        }

        let _half_move_clock: Result<usize, ParseIntError> =  fen_splitted[4].parse();

        match _half_move_clock {
            Ok(moves) => {
                self.set_half_move_clock(moves);
            }
            Err(_) => {
                panic!("An error was encoutered while parsing FEN string. Invalid half move clock.")
            }
        }

        let _full_move_number: Result<usize, ParseIntError> =  fen_splitted[5].parse();

        match _full_move_number {
            Ok(moves) => {
                self.set_full_move_number(moves);
            }
            Err(_) => {
                panic!("An error was encoutered while parsing FEN string. Invalid full move number.")
            }
        }
    }
}
