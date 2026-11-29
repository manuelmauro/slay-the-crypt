//! The 5×5 board (combat FR-001).

use std::fmt;

/// Number of columns and rows on the board (combat FR-001).
pub const SIZE: i8 = 5;

/// One of the four orthogonal directions. Up is towards row 1 (combat FR-001).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    /// `(column, row)` change of one step in this direction.
    pub const fn delta(self) -> (i8, i8) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    /// The two directions perpendicular to this one.
    pub const fn perpendicular(self) -> [Dir; 2] {
        match self {
            Dir::Up | Dir::Down => [Dir::Left, Dir::Right],
            Dir::Left | Dir::Right => [Dir::Up, Dir::Down],
        }
    }
}

/// A tile on the board. Columns A–E are 0–4 and rows 1–5 are 0–4.
/// A `Pos` is always on the board: constructors reject anything else.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pos {
    col: i8,
    row: i8,
}

impl Pos {
    /// The tile named like the PRDs do, e.g. `Pos::at('C', 5)`.
    ///
    /// # Panics
    /// If the name is not on the board. Content is authored, so this is a
    /// content bug caught by the first test that builds the room.
    pub const fn at(column: char, row: u8) -> Pos {
        let col = column as i32 - 'A' as i32;
        let row = row as i32 - 1;
        assert!(col >= 0 && col < SIZE as i32 && row >= 0 && row < SIZE as i32);
        Pos {
            col: col as i8,
            row: row as i8,
        }
    }

    /// Zero-based `(column, row)`.
    pub const fn coords(self) -> (i8, i8) {
        (self.col, self.row)
    }

    /// The tile at zero-based `(column, row)`, if it is on the board.
    pub const fn from_coords(col: i8, row: i8) -> Option<Pos> {
        if col >= 0 && col < SIZE && row >= 0 && row < SIZE {
            Some(Pos { col, row })
        } else {
            None
        }
    }

    /// The neighbouring tile in `dir`, or `None` off the board.
    pub const fn step(self, dir: Dir) -> Option<Pos> {
        let (dc, dr) = dir.delta();
        Pos::from_coords(self.col + dc, self.row + dr)
    }

    /// Whether the two tiles share an edge; diagonals are not adjacent (combat FR-001).
    pub const fn is_adjacent(self, other: Pos) -> bool {
        (self.col - other.col).abs() + (self.row - other.row).abs() == 1
    }

    /// Every tile on the board, row by row.
    pub fn all() -> impl Iterator<Item = Pos> {
        (0..SIZE).flat_map(|row| (0..SIZE).map(move |col| Pos { col, row }))
    }
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", (b'A' + self.col as u8) as char, self.row + 1)
    }
}

impl fmt::Debug for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_match_the_prd_grid() {
        assert_eq!(Pos::at('A', 1).coords(), (0, 0));
        assert_eq!(Pos::at('E', 5).coords(), (4, 4));
        assert_eq!(Pos::at('C', 3).to_string(), "C3");
    }

    #[test]
    fn up_is_towards_row_one_and_edges_stop_steps() {
        assert_eq!(Pos::at('C', 3).step(Dir::Up), Some(Pos::at('C', 2)));
        assert_eq!(Pos::at('C', 3).step(Dir::Left), Some(Pos::at('B', 3)));
        assert_eq!(Pos::at('C', 1).step(Dir::Up), None);
        assert_eq!(Pos::at('E', 2).step(Dir::Right), None);
        assert_eq!(Pos::at('A', 5).step(Dir::Down), None);
        assert_eq!(Pos::at('A', 5).step(Dir::Left), None);
    }

    #[test]
    fn diagonals_are_not_adjacent() {
        let c3 = Pos::at('C', 3);
        assert!(c3.is_adjacent(Pos::at('C', 4)));
        assert!(c3.is_adjacent(Pos::at('B', 3)));
        assert!(!c3.is_adjacent(Pos::at('D', 4)));
        assert!(!c3.is_adjacent(Pos::at('C', 5)));
        assert!(!c3.is_adjacent(c3));
    }

    #[test]
    fn the_board_has_twenty_five_tiles() {
        assert_eq!(Pos::all().count(), 25);
    }

    #[test]
    fn debug_output_is_the_tile_name() {
        assert_eq!(format!("{:?}", Pos::at('B', 4)), "B4");
    }
}
