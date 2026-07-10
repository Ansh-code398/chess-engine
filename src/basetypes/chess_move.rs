use crate::board::board::Board;


#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Move(u32);

/*
    Move -> 
        1. From Square (6 bits)
        2. To Square (6 bits)
        3. Promotion (3 bits) [0. No Promotion 1. Queen 2. Rook 3. Bishop 4. Knight]
        4. Flags (2 bits) [0. Normal move, 1. Enpassant, 2. Castling Kingside, 2. Castling Queenside]
*/

impl Move {
    pub fn from_square(&self) -> usize {
        (self.0 & ((1<<6) - 1))as usize
    }

    pub fn to_square(&self) -> usize{
        ((self.0>>6) & ((1<<6) - 1)) as usize
    }

    pub fn promotion(&self) -> usize{
        ((self.0>>12) & ((1<<3) - 1)) as usize
    }

    pub fn flags(&self) -> usize{
        ((self.0>>15) & ((1<<2) - 1)) as usize
    }

    pub fn new(from_square: usize, to_square: usize, promotion: usize, flags: usize) -> Self {
        if from_square > 63 || to_square > 63 || promotion > 4 || flags > 3 { 
            panic!("Invalid move.")
        } 
        Move((from_square) as u32 | ((to_square as u32) << 6) | ((promotion as u32) << 12) | ((flags as u32) << 15))
    }

    

}