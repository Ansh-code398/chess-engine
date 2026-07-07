use super::number_of::NumberOf;
use super::side::Side;

// NOTE: Index order matters, used for array indexing
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    King = 0,
    Queen = 1,
    Rook = 2,
    Bishop = 3,
    Knight = 4,
    Pawn = 5,
    None = 6
}

impl Piece {
    pub fn all() -> [Piece; NumberOf::PIECE_TYPES] {
        [Piece::King, Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight, Piece::Pawn]
    }

    pub fn to_char(self, side : Side) -> char {
        match side {
            Side::White => {
                match self {
                    Self::King => 'K',
                    Self::Queen => 'Q',
                    Self::Rook =>  'R',
                    Self::Bishop => 'B',
                    Self::Knight => 'N',
                    Self::Pawn => 'P',
                    Self::None => ' '
                }
            },
            Side::Black => {
                match self {
                    Self::King =>  'k',
                    Self::Queen => 'q',
                    Self::Rook => 'r',
                    Self::Bishop => 'b',
                    Self::Knight => 'n',
                    Self::Pawn =>  'p',
                    Self::None => ' '
                }
            }

        }
    }

    pub fn from_char(ch: char) -> Option<(Piece, Side)> {
        match ch {
            'K' => Some((Piece::King, Side::White)),
            'Q' => Some((Piece::Queen, Side::White)),
            'R' => Some((Piece::Rook, Side::White)),
            'B' => Some((Piece::Bishop, Side::White)),
            'N' => Some((Piece::Knight, Side::White)),
            'P' => Some((Piece::Pawn, Side::White)),
            'k' => Some((Piece::King, Side::Black)),
            'q' => Some((Piece::Queen, Side::Black)),
            'r' => Some((Piece::Rook, Side::Black)),
            'b' => Some((Piece::Bishop, Side::Black)),
            'n' => Some((Piece::Knight, Side::Black)),
            'p' => Some((Piece::Pawn, Side::Black)),
            _ => None,
        }
    }
}