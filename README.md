# Pacman in Rust

A Pac-Man game built in Rust (`eframe`/`egui`) combining **manual work and AI assistance** with the goal of learning Rust through practical development.

## Objective

This is a personal project created to learn Rust by building a real game from scratch.

I'm a Python developer challenging myself to learn a lower-level programming language. Instead of passively following tutorials, I'm building a Pac-Man clone while designing the game logic, maze layout, and ghost strategies, and using AI as a learning and development partner along the way.

### How I use AI in this project

This project combines hands-on coding with AI support:

- **Manual work:** designing the game mechanics, maze structure (warp tunnels, ghost house, spawn bar), ghost AI strategies, and prototyping algorithms (often starting from Python intuition).
- **AI assistance:** explaining Rust concepts (`Vec` vs arrays, `Option`, `usize`/`isize`, traits, borrow checker, `egui`/`eframe`), helping translate ideas into idiomatic Rust, and speeding up implementation when stuck on compiler errors or crate documentation.

The goal isn't just to finish a Pac-Man clone, but to build real intuition for Rust during the process.

### A note about the code

Rust is not my main programming language, so you may still see patterns influenced by my background in Python. Feedback and suggestions are always welcome!

## Features

Implemented so far:
- Procedural maze generation (DFS backtracker) with side warp tunnels, a central ghost house, and a spawn lane for Pac-Man.
- Continuous arcade-style Pac-Man movement with turn buffering, wall collision, and left/right tunnel wrap-around.
- Collectible white dots across the map and power pellets placed exclusively in dead-ends.
- Power mode: ghosts turn frightened blue (flashing before expiring), flee from Pac-Man, and can be eaten for bonus combo points.
- 3 lives system, score tracking, victory, and game over states.
- Synthesized retro arcade sound effects using `rodio` (waka-waka, power-up, eat ghost, death, victory).
- Animated Pac-Man (mouth opening/closing while moving), 4 ghosts with animated wavy legs and distinct AI strategies (`on_pacman`, `predict_target`, `random_target`, `scared_target`), and responsive `egui` window scaling.

Planned improvements:
- Levels / progressive difficulty.
- High score persistence.
- Additional classic gameplay mechanics (bonus fruits, etc.).

## How to run

```bash
cargo run
```

Use the **arrow keys** to move Pac-Man and **Space** (or the **Novo labirinto** button) to restart after Game Over or Victory.

## Tools and technologies

- **Rust:** Main programming language.
- **eframe / egui:** Framework for native windowing and 2D rendering.
- **rand:** Randomness for maze generation, dead-end power-up placement, and ghost behaviors.
- **rodio:** Procedural retro sound synthesis and audio playback.
- **Antigravity:** Development environment and AI assistant used for learning and implementation support.

## Architecture

Inside `src/`:
- `main.rs` — `eframe::App` loop, keyboard input, movement timers, lives/score/power-mode state, collision handling, and responsive scaling.
- `randomize_labyrinth.rs` — procedural maze generator with ghost house, spawn bar, side warp tunnels, and pellet/dead-end power-up placement.
- `pacman.rs` — `Direction` enum and grid movement with wall checks and left/right tunnel wrap-around.
- `ghost_strategy.rs` — `Ghost` struct, BFS shortest-path navigation, frightened behavior, and the 4 ghost AI strategies.
- `sprites.rs` — `egui::Painter` rendering for the maze, pellets, animated Pac-Man, and animated ghosts.
- `sound.rs` — procedural retro arcade sound effects built with `rodio`.
