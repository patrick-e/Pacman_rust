use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use rand::SeedableRng;

pub const PATH: i32 = 0;
pub const WALL: i32 = 1;
pub const GHOST_DOOR: i32 = 2;
pub const GHOST_HOUSE: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pellet {
    None,
    Small,
    Big,
}

pub fn generate_pellets(maze: &[Vec<i32>]) -> Vec<Vec<Pellet>> {
    let h = maze.len();
    let w = maze[0].len();
    let spawn = pacman_spawn(maze);
    let mid_x = w / 2;
    let mid_y = h / 2;

    let mut pellets = vec![vec![Pellet::None; w]; h];
    let mut quadrants: [Vec<(usize, usize)>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];

    for y in 0..h {
        for x in 0..w {
            if maze[y][x] != PATH || (x, y) == spawn {
                continue;
            }
            // Deixa as duas bordas externas do túnel limpas
            if x == 0 || x == w - 1 {
                continue;
            }

            pellets[y][x] = Pellet::Small;

            // Verifica se é caminho sem saída (exatamente 1 vizinho PATH)
            let mut open_neighbors = 0;
            for (dx, dy) in [(0isize, -1isize), (0, 1), (-1, 0), (1, 0)] {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx >= 0 && (nx as usize) < w && ny >= 0 && (ny as usize) < h {
                    if maze[ny as usize][nx as usize] == PATH {
                        open_neighbors += 1;
                    }
                }
            }

            if open_neighbors == 1 {
                let q = match (x < mid_x, y < mid_y) {
                    (true, true) => 0,
                    (false, true) => 1,
                    (true, false) => 2,
                    (false, false) => 3,
                };
                quadrants[q].push((x, y));
            }
        }
    }

    // Coloca até 4 super poderes (ponto branco maior) SOMENTE em caminhos sem saída,
    // priorizando 1 por quadrante para distribuir bem no mapa.
    let mut rng = rand::rng();
    let mut chosen = Vec::new();
    let mut leftovers = Vec::new();

    for q_list in &mut quadrants {
        if let Some(&pos) = q_list.choose(&mut rng) {
            chosen.push(pos);
            for &other in q_list.iter() {
                if other != pos {
                    leftovers.push(other);
                }
            }
        }
    }

    while chosen.len() < 4 && !leftovers.is_empty() {
        let idx = rand::random_range(0..leftovers.len());
        chosen.push(leftovers.swap_remove(idx));
    }

    for (x, y) in chosen {
        pellets[y][x] = Pellet::Big;
    }

    pellets
}

pub fn pacman_spawn(maze: &[Vec<i32>]) -> (usize, usize) {
    let h = maze.len();
    let w = maze[0].len();
    if h >= 13 && w >= 13 {
        (w / 2, h / 2 + 2)
    } else {
        (1, 1)
    }
}

pub fn ghost_spawns(maze: &[Vec<i32>]) -> [(usize, usize); 4] {
    let h = maze.len();
    let w = maze[0].len();
    if h >= 13 && w >= 13 {
        let mid_x = w / 2;
        let mid_y = h / 2;
        [
            (mid_x, mid_y - 2),     // Vermelho começa logo acima da porta
            (mid_x - 1, mid_y),     // Rosa dentro da casa
            (mid_x, mid_y),         // Laranja dentro da casa
            (mid_x + 1, mid_y),     // Ciano dentro da casa
        ]
    } else {
        [(1, 1), (1, 1), (1, 1), (1, 1)]
    }
}

pub fn generate_maze(rows: usize, cols: usize, seed: Option<u64>) -> Vec<Vec<i32>> {
    let mut rng = match seed {
        Some(s) => StdRng::seed_from_u64(s),
        None => rand::make_rng(),
    };

    let h = rows * 2 + 1;
    let w = cols * 2 + 1;
    let mut grid = vec![vec![WALL; w]; h];

    let mid_y = h / 2;
    let mid_x = w / 2;
    let has_center_structures = h >= 13 && w >= 13;

    // Reserva a área central (casa dos fantasmas + barra abaixo do spawn do Pac-Man)
    // antes do DFS para garantir que o labirinto contorne o centro sem ilhas isoladas.
    let is_reserved = |r: usize, c: usize| -> bool {
        has_center_structures
            && r >= mid_y - 1
            && r <= mid_y + 3
            && c >= mid_x - 2
            && c <= mid_x + 2
    };

    let (start_r, start_c) = (1, 1);
    grid[start_r][start_c] = PATH;
    let mut stack = vec![(start_r, start_c)];
    let dirs: [(isize, isize); 4] = [(-2, 0), (2, 0), (0, -2), (0, 2)];

    while let Some(&(r, c)) = stack.last() {
        let mut neighbors = Vec::new();

        for (dr, dc) in dirs {
            let nr = r as isize + dr;
            let nc = c as isize + dc;

            if nr >= 1 && nr < (h - 1) as isize && nc >= 1 && nc < (w - 1) as isize {
                let (nr, nc) = (nr as usize, nc as usize);
                if grid[nr][nc] == WALL && !is_reserved(nr, nc) {
                    let wr = (r as isize + dr / 2) as usize;
                    let wc = (c as isize + dc / 2) as usize;
                    neighbors.push((nr, nc, wr, wc));
                }
            }
        }

        if let Some(&(nr, nc, wr, wc)) = neighbors.choose(&mut rng) {
            grid[wr][wc] = PATH;
            grid[nr][nc] = PATH;
            stack.push((nr, nc));
        } else {
            stack.pop();
        }
    }

    if has_center_structures {
        // 1. Corredor aberto em volta do quadrado dos fantasmas + corredor de spawn do Pac-Man
        for c in (mid_x - 3)..=(mid_x + 3) {
            grid[mid_y - 2][c] = PATH;
            grid[mid_y + 2][c] = PATH;
        }
        for r in (mid_y - 2)..=(mid_y + 3) {
            grid[r][mid_x - 3] = PATH;
            grid[r][mid_x + 3] = PATH;
        }

        // 2. Quadrado no meio (casa dos fantasmas: 5x3) com porta no topo
        for r in (mid_y - 1)..=(mid_y + 1) {
            for c in (mid_x - 2)..=(mid_x + 2) {
                grid[r][c] = WALL;
            }
        }
        for c in (mid_x - 1)..=(mid_x + 1) {
            grid[mid_y][c] = GHOST_HOUSE;
        }
        grid[mid_y - 1][mid_x] = GHOST_DOOR;

        // 3. Barra horizontal logo abaixo do corredor onde o Pac-Man nasce
        for c in (mid_x - 2)..=(mid_x + 2) {
            grid[mid_y + 3][c] = WALL;
        }
    }

    // 4. Dois buracos laterais (túnel esquerda <-> direita) no meio da altura do mapa
    grid[mid_y][0] = PATH;
    grid[mid_y][1] = PATH;
    grid[mid_y][w - 1] = PATH;
    grid[mid_y][w - 2] = PATH;

    grid
}
