use std::time::{Duration, Instant};

use eframe::egui;

mod ghost_strategy;
mod pacman;
mod randomize_labyrinth;
mod sound;
mod sprites;

use ghost_strategy::{Ghost, GhostStrategy};
use pacman::Direction;
use randomize_labyrinth::Pellet;
use sound::SoundEngine;

const INITIAL_LIVES: u8 = 3;
const POWER_DURATION: Duration = Duration::from_secs(7);

struct PacmanApp {
    maze: Vec<Vec<i32>>,
    pellets: Vec<Vec<Pellet>>,
    remaining_pellets: usize,
    score: u32,
    lives: u8,
    coordinate: (usize, usize),
    current_dir: Option<Direction>,
    facing_dir: Direction,
    is_moving: bool,
    next_dir: Option<Direction>,
    last_move: Instant,
    move_interval: Duration,
    ghosts: Vec<Ghost>,
    last_ghost_move: Instant,
    ghost_interval: Duration,
    power_until: Option<Instant>,
    ghost_combo: u32,
    started_at: Instant,
    sound: SoundEngine,
    game_over: bool,
    victory: bool,
}

impl PacmanApp {
    fn create_ghosts(maze: &[Vec<i32>]) -> Vec<Ghost> {
        let spawns = randomize_labyrinth::ghost_spawns(maze);
        vec![
            Ghost::new((255, 30, 30), GhostStrategy::OnPacman, spawns[0], 0),
            Ghost::new((255, 160, 235), GhostStrategy::PredictTarget, spawns[1], 4),
            Ghost::new((255, 175, 65), GhostStrategy::RandomTarget, spawns[2], 8),
            Ghost::new((0, 235, 255), GhostStrategy::ScaredTarget, spawns[3], 12),
        ]
    }

    fn count_pellets(pellets: &[Vec<Pellet>]) -> usize {
        pellets
            .iter()
            .flat_map(|row| row.iter())
            .filter(|&&p| p != Pellet::None)
            .count()
    }

    fn new() -> Self {
        let maze = randomize_labyrinth::generate_maze(10, 10, None);
        let pellets = randomize_labyrinth::generate_pellets(&maze);
        let remaining_pellets = Self::count_pellets(&pellets);
        let spawn = randomize_labyrinth::pacman_spawn(&maze);
        let ghosts = Self::create_ghosts(&maze);
        let now = Instant::now();
        Self {
            maze,
            pellets,
            remaining_pellets,
            score: 0,
            lives: INITIAL_LIVES,
            coordinate: spawn,
            current_dir: None,
            facing_dir: Direction::Right,
            is_moving: false,
            next_dir: None,
            last_move: now,
            move_interval: Duration::from_millis(140),
            ghosts,
            last_ghost_move: now,
            ghost_interval: Duration::from_millis(200),
            power_until: None,
            ghost_combo: 0,
            started_at: now,
            sound: SoundEngine::new(),
            game_over: false,
            victory: false,
        }
    }

    fn reset(&mut self) {
        self.maze = randomize_labyrinth::generate_maze(10, 10, None);
        self.pellets = randomize_labyrinth::generate_pellets(&self.maze);
        self.remaining_pellets = Self::count_pellets(&self.pellets);
        self.score = 0;
        self.lives = INITIAL_LIVES;
        self.coordinate = randomize_labyrinth::pacman_spawn(&self.maze);
        self.ghosts = Self::create_ghosts(&self.maze);
        self.current_dir = None;
        self.facing_dir = Direction::Right;
        self.is_moving = false;
        self.next_dir = None;
        self.power_until = None;
        self.ghost_combo = 0;
        let now = Instant::now();
        self.last_move = now;
        self.last_ghost_move = now;
        self.game_over = false;
        self.victory = false;
    }

    fn respawn_after_hit(&mut self) {
        self.coordinate = randomize_labyrinth::pacman_spawn(&self.maze);
        self.ghosts = Self::create_ghosts(&self.maze);
        self.current_dir = None;
        self.facing_dir = Direction::Right;
        self.is_moving = false;
        self.next_dir = None;
        self.power_until = None;
        self.ghost_combo = 0;
        let now = Instant::now();
        self.last_move = now;
        self.last_ghost_move = now;
    }

    fn eat_pellet(&mut self) {
        let (x, y) = self.coordinate;
        match self.pellets[y][x] {
            Pellet::Small => {
                self.pellets[y][x] = Pellet::None;
                self.score += 10;
                self.remaining_pellets = self.remaining_pellets.saturating_sub(1);
                self.sound.play_waka();
            }
            Pellet::Big => {
                self.pellets[y][x] = Pellet::None;
                self.score += 50;
                self.remaining_pellets = self.remaining_pellets.saturating_sub(1);
                self.power_until = Some(Instant::now() + POWER_DURATION);
                self.ghost_combo = 0;
                for ghost in &mut self.ghosts {
                    ghost.frightened = true;
                    ghost.target = None;
                    ghost.retarget_ticks = 0;
                }
                self.sound.play_power_up();
            }
            Pellet::None => {}
        }

        if self.remaining_pellets == 0 {
            self.victory = true;
            self.is_moving = false;
            self.sound.play_victory();
        }
    }

    fn handle_collisions(&mut self) {
        let house_center = (self.maze[0].len() / 2, self.maze.len() / 2);
        let mut hit_by_danger_ghost = false;

        for ghost in &mut self.ghosts {
            if ghost.coordinate == self.coordinate {
                if ghost.frightened {
                    let bonus = 200u32 << self.ghost_combo.min(3);
                    self.score += bonus;
                    self.ghost_combo += 1;
                    ghost.respawn_in_house(house_center);
                    self.sound.play_eat_ghost();
                } else {
                    hit_by_danger_ghost = true;
                    break;
                }
            }
        }

        if hit_by_danger_ghost {
            self.sound.play_death();
            self.lives = self.lives.saturating_sub(1);
            if self.lives == 0 {
                self.game_over = true;
                self.is_moving = false;
            } else {
                self.respawn_after_hit();
            }
        }
    }
}

impl eframe::App for PacmanApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let (pressed_dir, pressed_restart) = ui.input(|i| {
            let dir = if i.key_pressed(egui::Key::ArrowUp) {
                Some(Direction::Up)
            } else if i.key_pressed(egui::Key::ArrowDown) {
                Some(Direction::Down)
            } else if i.key_pressed(egui::Key::ArrowLeft) {
                Some(Direction::Left)
            } else if i.key_pressed(egui::Key::ArrowRight) {
                Some(Direction::Right)
            } else {
                None
            };
            (dir, i.key_pressed(egui::Key::Space))
        });

        let finished = self.game_over || self.victory;
        if finished && pressed_restart {
            self.reset();
        }

        let now = Instant::now();
        if let Some(until) = self.power_until {
            if now >= until {
                self.power_until = None;
                for ghost in &mut self.ghosts {
                    ghost.frightened = false;
                }
            }
        }

        let power_remaining = self
            .power_until
            .map(|until| until.saturating_duration_since(now));
        let frightened_flashing = power_remaining
            .map(|d| d <= Duration::from_secs(2))
            .unwrap_or(false);

        if !self.game_over && !self.victory {
            if let Some(dir) = pressed_dir {
                self.next_dir = Some(dir);
            }

            if self.last_move.elapsed() >= self.move_interval {
                self.last_move = Instant::now();

                if let Some(next) = self.next_dir {
                    let candidate = pacman::pacman_move(next, self.coordinate, &self.maze);
                    if candidate != self.coordinate {
                        self.current_dir = Some(next);
                        self.facing_dir = next;
                        self.next_dir = None;
                    }
                }

                if let Some(dir) = self.current_dir {
                    let next_pos = pacman::pacman_move(dir, self.coordinate, &self.maze);
                    self.is_moving = next_pos != self.coordinate;
                    self.coordinate = next_pos;
                    self.facing_dir = dir;
                    if self.is_moving {
                        self.eat_pellet();
                    }
                } else {
                    self.is_moving = false;
                }

                if !self.victory {
                    self.handle_collisions();
                }
            }

            let effective_ghost_interval = if self.power_until.is_some() {
                Duration::from_millis(260)
            } else {
                self.ghost_interval
            };

            if !self.game_over
                && !self.victory
                && self.last_ghost_move.elapsed() >= effective_ghost_interval
            {
                self.last_ghost_move = Instant::now();

                for ghost in &mut self.ghosts {
                    ghost.step(self.coordinate, self.current_dir, &self.maze);
                }

                self.handle_collisions();
            }

            // ~60 FPS para animar suavemente a boca do Pac-Man, os pontos maiores e as perninhas
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }

        let anim_time = self.started_at.elapsed().as_secs_f32();

        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(format!("Pontos: {}", self.score));
                ui.separator();

                let hearts: String = (0..self.lives).map(|_| "●").collect::<Vec<_>>().join(" ");
                ui.label("Vidas:");
                ui.colored_label(
                    egui::Color32::from_rgb(255, 225, 0),
                    if hearts.is_empty() { "0" } else { &hearts },
                );
                ui.separator();

                if self.victory {
                    ui.colored_label(
                        egui::Color32::from_rgb(80, 235, 120),
                        "Vitória! Aperte Espaço ou clique em Novo labirinto",
                    );
                } else if self.game_over {
                    ui.colored_label(
                        egui::Color32::RED,
                        "Game Over! Aperte Espaço ou clique em Novo labirinto",
                    );
                } else if let Some(rem) = power_remaining {
                    ui.colored_label(
                        egui::Color32::from_rgb(90, 210, 255),
                        format!("SUPER PODER: {:.1}s", rem.as_secs_f32()),
                    );
                } else {
                    ui.label(format!("Restam: {} pontos", self.remaining_pellets));
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Novo labirinto").clicked() {
                        self.reset();
                    }
                });
            });

            ui.add_space(6.0);

            // Escala o labirinto dinamicamente para preencher e centralizar na janela
            let rows = self.maze.len() as f32;
            let cols = self.maze[0].len() as f32;
            let avail = ui.available_size();
            let cell_size = (avail.x / cols).min(avail.y / rows).floor().max(16.0);
            let board_size = egui::vec2(cols * cell_size, rows * cell_size);

            let (response, painter) = ui.allocate_painter(avail, egui::Sense::empty());
            let origin = egui::pos2(
                response.rect.min.x + ((avail.x - board_size.x) * 0.5).max(0.0),
                response.rect.min.y + ((avail.y - board_size.y) * 0.5).max(0.0),
            );

            sprites::draw_maze(&painter, origin, cell_size, &self.maze);
            sprites::draw_pellets(&painter, origin, cell_size, &self.pellets, anim_time);
            sprites::pacman_draw(
                &painter,
                origin,
                cell_size,
                self.coordinate,
                self.facing_dir,
                self.is_moving,
                anim_time,
            );
            for (idx, ghost) in self.ghosts.iter().enumerate() {
                sprites::draw_ghost(
                    &painter,
                    origin,
                    cell_size,
                    ghost.coordinate,
                    ghost.color,
                    ghost.direction,
                    ghost.frightened,
                    frightened_flashing,
                    anim_time,
                    idx as f32 * 1.4,
                );
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820.0, 860.0])
            .with_min_inner_size([520.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Pac-Man em Rust",
        options,
        Box::new(|_cc| Ok(Box::new(PacmanApp::new()))),
    )
}
