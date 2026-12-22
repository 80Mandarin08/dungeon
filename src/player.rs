// ===== 3. ИГРОК И НАПРАВЛЕНИЯ =====
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Direction { North, East, South, West }

pub(crate) struct Player { pub(crate) x: usize, pub(crate) y: usize, pub(crate) direction: Direction }

impl Player {
    pub(crate) fn new(x: usize, y: usize) -> Self {
        Self { x, y, direction: Direction::East }
    }
    pub(crate) fn vectors(&self) -> ((isize, isize), (isize, isize)) {
        match self.direction {
            Direction::North => ((0, 1), (1, 0)),
            Direction::East => ((1, 0), (0, -1)),
            Direction::South => ((0, -1), (-1, 0)),
            Direction::West => ((-1, 0), (0, 1)),
        }
    }
    pub(crate) fn cell_at(&self, forward: isize, side: isize) -> (isize, isize) {
        let ((fx, fy), (rx, ry)) = self.vectors();
        (self.x as isize + fx * forward + rx * side,
         self.y as isize + fy * forward + ry * side)
    }
    pub(crate) fn turn_right(&mut self) {
        self.direction = match self.direction {
            Direction::North => Direction::East, Direction::East => Direction::South,
            Direction::South => Direction::West, Direction::West => Direction::North,
        };
    }
    pub(crate) fn turn_left(&mut self) {
        self.direction = match self.direction {
            Direction::North => Direction::West, Direction::West => Direction::South,
            Direction::South => Direction::East, Direction::East => Direction::North,
        };
    }
    pub(crate) fn direction_name(&self) -> &'static str {
        match self.direction {
            Direction::North => "СЕВЕР", Direction::East => "ВОСТОК",
            Direction::South => "ЮГ", Direction::West => "ЗАПАД",
        }
    }
}

