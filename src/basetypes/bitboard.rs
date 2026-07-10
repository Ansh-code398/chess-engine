use std::ops::{BitAnd, BitOr, Not};

use crate::basetypes::square::Square;


#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub struct Bitboard(u64);

impl Bitboard {
    pub fn empty() -> Self {
        Bitboard(0)
    }

    pub fn from_square(square: Square) -> Self {
        Bitboard(1 << square)
    }

    pub fn is_square_set(self, square: Square) -> bool {
        self & Bitboard::from_square(square) != Bitboard::empty()
    }



    pub fn print(self) {
        for rank in (0..8).rev() {
            for file in 0..8 {
                

                let square = file + rank * 8;

                if self.is_square_set(square) {
                    print!(".");
                } else {
                    print!("x");
                }
            }
            println!("");
        }
    }

}

impl BitOr for Bitboard {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Bitboard(self.0 | rhs.0)
    }
}

impl BitAnd for Bitboard {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Bitboard(self.0 & rhs.0)
    }
}

impl Not for Bitboard {
    type Output = Self;

    fn not(self) -> Self {
        Bitboard(!self.0)
    }
}