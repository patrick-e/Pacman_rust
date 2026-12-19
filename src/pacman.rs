use crate::randomize_labyrinth::PATH;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

pub fn pacman_move(
    direction: Direction,
    coordinate: (usize, usize),
    maze: &[Vec<i32>],
) -> (usize, usize) {
    let (x, y) = coordinate;
    let width = maze[y].len();

    let (dx, dy): (isize, isize) = match direction {
        Direction::Up => (0, -1),
        Direction::Down => (0, 1),
        Direction::Left => (-1, 0),
        Direction::Right => (1, 0),
    };

    let next_x = x as isize + dx;
    let next_y = y as isize + dy;

    // Teleporte pelos buracos laterais (esquerda <-> direita)
    if next_y == y as isize {
        if next_x < 0 && maze[y][width - 1] == PATH {
            return (width - 1, y);
        }
        if next_x >= width as isize && maze[y][0] == PATH {
            return (0, y);
        }
    }

    if next_y >= 0
        && (next_y as usize) < maze.len()
        && next_x >= 0
        && (next_x as usize) < width
    {
        let (nx, ny) = (next_x as usize, next_y as usize);
        if maze[ny][nx] == PATH {
            return (nx, ny);
        }
    }

    coordinate
}
