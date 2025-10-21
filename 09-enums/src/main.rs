#[derive(Debug, Copy, Clone)]
enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    fn opposite(self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East  => Direction::West,
            Direction::West  => Direction::East,
        }
    }
}

fn main() {
    let dirs = [Direction::North, Direction::South, Direction::East, Direction::West];

    for d in dirs {
        println!("{:?} → {:?}", d, d.opposite());
    }
}
