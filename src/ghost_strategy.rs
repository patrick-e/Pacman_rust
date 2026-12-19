use std::collections::VecDeque;

use rand::seq::IndexedRandom;

use crate::pacman::Direction;
use crate::randomize_labyrinth::{GHOST_DOOR, GHOST_HOUSE, PATH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GhostStrategy {
    OnPacman,
    RandomTarget,
    PredictTarget,
    ScaredTarget,
}

pub struct Ghost {
    pub color: (u8, u8, u8),
    pub strategy: GhostStrategy,
    pub coordinate: (usize, usize),
    pub direction: Direction,
    pub frightened: bool,
    pub target: Option<(usize, usize)>,
    pub retarget_ticks: usize,
    pub release_delay: usize,
}

impl Ghost {
    pub fn new(
        color: (u8, u8, u8),
        strategy: GhostStrategy,
        spawn: (usize, usize),
        release_delay: usize,
    ) -> Self {
        Self {
            color,
            strategy,
            coordinate: spawn,
            direction: Direction::Up,
            frightened: false,
            target: None,
            retarget_ticks: 0,
            release_delay,
        }
    }

    pub fn respawn_in_house(&mut self, house_center: (usize, usize)) {
        self.coordinate = house_center;
        self.direction = Direction::Up;
        self.frightened = false;
        self.target = None;
        self.retarget_ticks = 0;
        self.release_delay = 6;
    }

    pub fn step(
        &mut self,
        pacman_coordinate: (usize, usize),
        pacman_dir: Option<Direction>,
        maze: &[Vec<i32>],
    ) {
        if self.release_delay > 0 {
            self.release_delay -= 1;
            return;
        }

        let prev = self.coordinate;
        let next = if self.frightened {
            // Enquanto o Pac-Man está com super poder, todos os fantasmas fogem dele
            scared_target(
                self.coordinate,
                pacman_coordinate,
                pacman_dir,
                &mut self.target,
                &mut self.retarget_ticks,
                maze,
            )
        } else {
            match self.strategy {
                GhostStrategy::OnPacman => on_pacman(self.coordinate, pacman_coordinate, maze),
                GhostStrategy::RandomTarget => {
                    random_target(self.coordinate, &mut self.target, maze)
                }
                GhostStrategy::PredictTarget => {
                    predict_target(self.coordinate, pacman_coordinate, pacman_dir, maze)
                }
                GhostStrategy::ScaredTarget => scared_target(
                    self.coordinate,
                    pacman_coordinate,
                    pacman_dir,
                    &mut self.target,
                    &mut self.retarget_ticks,
                    maze,
                ),
            }
        };

        if next != prev {
            let dx = next.0 as isize - prev.0 as isize;
            let dy = next.1 as isize - prev.1 as isize;
            if dx.abs() > 1 {
                // Atravessou o túnel lateral
                self.direction = if dx > 0 {
                    Direction::Left
                } else {
                    Direction::Right
                };
            } else if dx > 0 {
                self.direction = Direction::Right;
            } else if dx < 0 {
                self.direction = Direction::Left;
            } else if dy > 0 {
                self.direction = Direction::Down;
            } else if dy < 0 {
                self.direction = Direction::Up;
            }
        }

        self.coordinate = next;
    }
}

fn can_enter(cell: i32, allow_house: bool) -> bool {
    cell == PATH || (allow_house && (cell == GHOST_DOOR || cell == GHOST_HOUSE))
}

fn neighbors_of(pos: (usize, usize), maze: &[Vec<i32>], allow_house: bool) -> Vec<(usize, usize)> {
    let (x, y) = pos;
    let h = maze.len();
    let w = maze[0].len();
    let mut result = Vec::with_capacity(4);

    // Túneis laterais
    if x == 0 && maze[y][w - 1] == PATH {
        result.push((w - 1, y));
    }
    if x + 1 == w && maze[y][0] == PATH {
        result.push((0, y));
    }

    let dirs: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];
    for (dx, dy) in dirs {
        let nx = x as isize + dx;
        let ny = y as isize + dy;
        if nx >= 0 && (nx as usize) < w && ny >= 0 && (ny as usize) < h {
            let (nx, ny) = (nx as usize, ny as usize);
            if can_enter(maze[ny][nx], allow_house) {
                result.push((nx, ny));
            }
        }
    }

    result
}

/// Retorna o próximo passo no caminho mais curto (BFS) de `start` até `goal`.
fn shortest_next_step(
    start: (usize, usize),
    goal: (usize, usize),
    maze: &[Vec<i32>],
) -> (usize, usize) {
    if start == goal {
        return start;
    }

    let h = maze.len();
    let w = maze[0].len();
    let start_in_house = matches!(maze[start.1][start.0], GHOST_HOUSE | GHOST_DOOR);

    let mut visited = vec![vec![false; w]; h];
    let mut parent: Vec<Vec<Option<(usize, usize)>>> = vec![vec![None; w]; h];
    let mut queue = VecDeque::new();

    visited[start.1][start.0] = true;
    queue.push_back(start);

    let mut found = false;
    while let Some(curr) = queue.pop_front() {
        if curr == goal {
            found = true;
            break;
        }

        let curr_in_house = matches!(maze[curr.1][curr.0], GHOST_HOUSE | GHOST_DOOR);
        let allow_house = start_in_house && curr_in_house;

        for next in neighbors_of(curr, maze, allow_house) {
            if !visited[next.1][next.0] {
                visited[next.1][next.0] = true;
                parent[next.1][next.0] = Some(curr);
                queue.push_back(next);
            }
        }
    }

    if !found {
        return neighbors_of(start, maze, start_in_house)
            .into_iter()
            .next()
            .unwrap_or(start);
    }

    // Volta pelo `parent` até achar o primeiro passo depois de `start`
    let mut step = goal;
    while let Some(prev) = parent[step.1][step.0] {
        if prev == start {
            return step;
        }
        step = prev;
    }

    start
}

fn nearest_path_cell(target_x: isize, target_y: isize, maze: &[Vec<i32>]) -> (usize, usize) {
    let mut best = (1, 1);
    let mut best_dist = isize::MAX;

    for (y, row) in maze.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == PATH {
                let dist = (x as isize - target_x).abs() + (y as isize - target_y).abs();
                if dist < best_dist {
                    best_dist = dist;
                    best = (x, y);
                }
            }
        }
    }

    best
}

fn random_path_cell(maze: &[Vec<i32>]) -> (usize, usize) {
    let mut paths = Vec::new();
    for (y, row) in maze.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == PATH {
                paths.push((x, y));
            }
        }
    }

    let mut rng = rand::rng();
    paths.choose(&mut rng).copied().unwrap_or((1, 1))
}

/// 1. Vai seguir diretamente o Pac-Man pelo caminho mais curto.
pub fn on_pacman(
    ghost_pos: (usize, usize),
    pacman_coordinate: (usize, usize),
    maze: &[Vec<i32>],
) -> (usize, usize) {
    shortest_next_step(ghost_pos, pacman_coordinate, maze)
}

/// 2. Vai seguir um alvo aleatório no mapa e sorteia outro quando chegar lá.
pub fn random_target(
    ghost_pos: (usize, usize),
    current_target: &mut Option<(usize, usize)>,
    maze: &[Vec<i32>],
) -> (usize, usize) {
    let target = match *current_target {
        Some(t) if t != ghost_pos => t,
        _ => {
            let new_target = random_path_cell(maze);
            *current_target = Some(new_target);
            new_target
        }
    };

    shortest_next_step(ghost_pos, target, maze)
}

/// 3. Prediz onde o Pac-Man está indo olhando apenas o eixo X ou apenas o eixo Y (não os dois juntos).
pub fn predict_target(
    ghost_pos: (usize, usize),
    pacman_coordinate: (usize, usize),
    pacman_dir: Option<Direction>,
    maze: &[Vec<i32>],
) -> (usize, usize) {
    let (px, py) = (pacman_coordinate.0 as isize, pacman_coordinate.1 as isize);
    let lookahead = 4;

    let (pred_x, pred_y) = match pacman_dir {
        Some(Direction::Left) => (px - lookahead, py),
        Some(Direction::Right) => (px + lookahead, py),
        Some(Direction::Up) => (px, py - lookahead),
        Some(Direction::Down) => (px, py + lookahead),
        None => {
            // Sem direção ainda: projeta em apenas um eixo aleatório (X ou Y)
            if rand::random_range(0..2) == 0 {
                let sign = if rand::random_range(0..2) == 0 { -1 } else { 1 };
                (px + sign * lookahead, py)
            } else {
                let sign = if rand::random_range(0..2) == 0 { -1 } else { 1 };
                (px, py + sign * lookahead)
            }
        }
    };

    let target = nearest_path_cell(pred_x, pred_y, maze);
    shortest_next_step(ghost_pos, target, maze)
}

/// 4. Vai para o lugar mais longe do Pac-Man pelo caminho mais curto,
/// recalculando em tempos aleatórios prevendo a movimentação em X e Y juntos.
pub fn scared_target(
    ghost_pos: (usize, usize),
    pacman_coordinate: (usize, usize),
    pacman_dir: Option<Direction>,
    cached_target: &mut Option<(usize, usize)>,
    retarget_ticks: &mut usize,
    maze: &[Vec<i32>],
) -> (usize, usize) {
    let need_retarget = *retarget_ticks == 0
        || cached_target.is_none()
        || *cached_target == Some(ghost_pos);

    if need_retarget {
        // Prevê a movimentação do Pac-Man nos dois eixos (X e Y)
        let (dx, dy): (i32, i32) = match pacman_dir {
            Some(Direction::Left) => (-3, rand::random_range(-2..=2)),
            Some(Direction::Right) => (3, rand::random_range(-2..=2)),
            Some(Direction::Up) => (rand::random_range(-2..=2), -3),
            Some(Direction::Down) => (rand::random_range(-2..=2), 3),
            None => (rand::random_range(-2..=2), rand::random_range(-2..=2)),
        };

        let predicted_pacman = nearest_path_cell(
            pacman_coordinate.0 as isize + dx as isize,
            pacman_coordinate.1 as isize + dy as isize,
            maze,
        );

        // BFS a partir da posição prevista do Pac-Man para achar o ponto mais longe
        let h = maze.len();
        let w = maze[0].len();
        let mut dist = vec![vec![None; w]; h];
        let mut queue = VecDeque::new();

        dist[predicted_pacman.1][predicted_pacman.0] = Some(0usize);
        queue.push_back(predicted_pacman);

        let mut farthest = predicted_pacman;
        let mut max_d = 0usize;

        while let Some(curr) = queue.pop_front() {
            let d = dist[curr.1][curr.0].unwrap();
            if d > max_d {
                max_d = d;
                farthest = curr;
            }
            for next in neighbors_of(curr, maze, false) {
                if dist[next.1][next.0].is_none() {
                    dist[next.1][next.0] = Some(d + 1);
                    queue.push_back(next);
                }
            }
        }

        *cached_target = Some(farthest);
        *retarget_ticks = rand::random_range(4..=10);
    } else {
        *retarget_ticks -= 1;
    }

    let target = cached_target.unwrap_or(ghost_pos);
    shortest_next_step(ghost_pos, target, maze)
}
