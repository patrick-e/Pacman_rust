use std::f32::consts::{FRAC_PI_2, PI, TAU};

use eframe::egui;
use egui::epaint::Vertex;

use crate::pacman::Direction;
use crate::randomize_labyrinth::{GHOST_DOOR, GHOST_HOUSE, Pellet, WALL};

pub fn draw_maze(painter: &egui::Painter, origin: egui::Pos2, cell_size: f32, maze: &[Vec<i32>]) {
    let wall_color = egui::Color32::from_rgb(33, 33, 222);
    let path_color = egui::Color32::from_rgb(12, 12, 22);
    let house_color = egui::Color32::from_rgb(24, 16, 36);
    let door_color = egui::Color32::from_rgb(255, 184, 222);
    let wall_rounding = cell_size * 0.16;

    for (y, row) in maze.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            let min = egui::pos2(
                origin.x + x as f32 * cell_size,
                origin.y + y as f32 * cell_size,
            );
            let rect = egui::Rect::from_min_size(min, egui::vec2(cell_size, cell_size));

            match cell {
                WALL => {
                    painter.rect_filled(rect, 0.0, path_color);
                    painter.rect_filled(rect.shrink(0.5), wall_rounding, wall_color);
                }
                GHOST_HOUSE => {
                    painter.rect_filled(rect, 0.0, house_color);
                }
                GHOST_DOOR => {
                    painter.rect_filled(rect, 0.0, path_color);
                    let bar = egui::Rect::from_min_size(
                        egui::pos2(min.x, min.y + cell_size * 0.36),
                        egui::vec2(cell_size, cell_size * 0.28),
                    );
                    painter.rect_filled(bar, cell_size * 0.1, door_color);
                }
                _ => {
                    painter.rect_filled(rect, 0.0, path_color);
                }
            }
        }
    }
}

pub fn draw_pellets(
    painter: &egui::Painter,
    origin: egui::Pos2,
    cell_size: f32,
    pellets: &[Vec<Pellet>],
    time: f32,
) {
    let dot_color = egui::Color32::from_rgb(255, 245, 225);
    let small_radius = (cell_size * 0.12).max(2.0);
    // Super poder pulsa suavemente para chamar atenção nos caminhos sem saída
    let pulse = 1.0 + (time * 7.0).sin() * 0.14;
    let big_radius = (cell_size * 0.28 * pulse).max(4.5);

    for (y, row) in pellets.iter().enumerate() {
        for (x, &pellet) in row.iter().enumerate() {
            let center = egui::pos2(
                origin.x + (x as f32 + 0.5) * cell_size,
                origin.y + (y as f32 + 0.5) * cell_size,
            );
            match pellet {
                Pellet::Small => {
                    painter.circle_filled(center, small_radius, dot_color);
                }
                Pellet::Big => {
                    painter.circle_filled(
                        center,
                        big_radius * 1.25,
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 55),
                    );
                    painter.circle_filled(center, big_radius, egui::Color32::WHITE);
                }
                Pellet::None => {}
            }
        }
    }
}

pub fn pacman_draw(
    painter: &egui::Painter,
    origin: egui::Pos2,
    cell_size: f32,
    coordinate: (usize, usize),
    direction: Direction,
    is_moving: bool,
    time: f32,
) {
    let (x, y) = coordinate;
    let center = egui::pos2(
        origin.x + (x as f32 + 0.5) * cell_size,
        origin.y + (y as f32 + 0.5) * cell_size,
    );
    let radius = cell_size * 0.43;
    let color = egui::Color32::from_rgb(255, 225, 0);

    let base_angle = match direction {
        Direction::Right => 0.0,
        Direction::Down => FRAC_PI_2,
        Direction::Left => PI,
        Direction::Up => -FRAC_PI_2,
    };

    // Abre e fecha a boca suavemente enquanto se move
    let mouth_half_angle = if is_moving {
        (time * 16.0).sin().abs() * 0.72
    } else {
        0.18
    };

    if mouth_half_angle < 0.02 {
        painter.circle_filled(center, radius, color);
        return;
    }

    let segments = 28u32;
    let start_angle = base_angle + mouth_half_angle;
    let sweep = TAU - 2.0 * mouth_half_angle;

    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(Vertex::untextured(center, color));

    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let angle = start_angle + t * sweep;
        let pos = egui::pos2(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        );
        mesh.vertices.push(Vertex::untextured(pos, color));
    }

    for i in 1..=segments {
        mesh.indices.extend_from_slice(&[0, i, i + 1]);
    }

    painter.add(egui::Shape::mesh(mesh));
}

pub fn draw_ghost(
    painter: &egui::Painter,
    origin: egui::Pos2,
    cell_size: f32,
    coordinate: (usize, usize),
    color: (u8, u8, u8),
    direction: Direction,
    frightened: bool,
    frightened_flashing: bool,
    time: f32,
    phase_offset: f32,
) {
    let (x, y) = coordinate;
    let body_color = if frightened {
        let flash_white = frightened_flashing && ((time * 10.0) as u32 % 2 == 0);
        if flash_white {
            egui::Color32::from_rgb(235, 240, 255)
        } else {
            egui::Color32::from_rgb(35, 60, 235)
        }
    } else {
        egui::Color32::from_rgb(color.0, color.1, color.2)
    };

    let cx = origin.x + (x as f32 + 0.5) * cell_size;
    let cy = origin.y + (y as f32 + 0.5) * cell_size;
    let r = cell_size * 0.42;

    // Silhueta suave em malha única: cúpula arredondada + corpo levemente curvado + 3 perninhas onduladas
    let dome_center_y = cy - r * 0.14;
    let skirt_base_y = cy + r * 0.74;
    let leg_amp = r * 0.22;

    let mut perimeter: Vec<egui::Pos2> = Vec::with_capacity(56);

    // 1. Cúpula superior (arco da esquerda -> topo -> direita)
    let dome_steps = 20;
    for i in 0..=dome_steps {
        let t = i as f32 / dome_steps as f32;
        let angle = PI + t * PI;
        perimeter.push(egui::pos2(
            cx + r * angle.cos(),
            dome_center_y + r * 0.92 * angle.sin(),
        ));
    }

    // 2. Lateral direita descendo com leve curvatura
    let side_steps = 4;
    for i in 1..side_steps {
        let t = i as f32 / side_steps as f32;
        let py = dome_center_y + t * (skirt_base_y - dome_center_y);
        let flare = (t * PI).sin() * r * 0.06;
        perimeter.push(egui::pos2(cx + r + flare, py));
    }

    // 3. Base com 3 perninhas arredondadas ondulando (direita -> esquerda)
    let skirt_steps = 24;
    for i in (0..=skirt_steps).rev() {
        let t = i as f32 / skirt_steps as f32;
        let px = cx - r + t * 2.0 * r;
        let wave = (t * 4.0 * PI).cos();
        let wiggle = (time * 9.0 + phase_offset + t * TAU).sin() * r * 0.08;
        let py = skirt_base_y + wave * leg_amp + wiggle;
        perimeter.push(egui::pos2(px, py));
    }

    // 4. Lateral esquerda subindo de volta para a cúpula
    for i in (1..side_steps).rev() {
        let t = i as f32 / side_steps as f32;
        let py = dome_center_y + t * (skirt_base_y - dome_center_y);
        let flare = (t * PI).sin() * r * 0.06;
        perimeter.push(egui::pos2(cx - r - flare, py));
    }

    let fan_center = egui::pos2(cx, cy + r * 0.05);
    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(Vertex::untextured(fan_center, body_color));
    for p in &perimeter {
        mesh.vertices.push(Vertex::untextured(*p, body_color));
    }

    let n = perimeter.len() as u32;
    for i in 1..n {
        mesh.indices.extend_from_slice(&[0, i, i + 1]);
    }
    mesh.indices.extend_from_slice(&[0, n, 1]);

    painter.add(egui::Shape::mesh(mesh));

    if frightened {
        // Olhinhos assustados + boca ondulada clássica
        let face_color = if frightened_flashing && ((time * 10.0) as u32 % 2 == 0) {
            egui::Color32::from_rgb(220, 40, 40)
        } else {
            egui::Color32::from_rgb(255, 225, 195)
        };

        for side in [-1.0, 1.0] {
            let eye_pos = egui::pos2(cx + side * r * 0.34, dome_center_y + r * 0.05);
            painter.circle_filled(eye_pos, r * 0.14, face_color);
        }

        let mouth_y = cy + r * 0.34;
        let mut pts = Vec::with_capacity(7);
        for i in 0..=6 {
            let t = i as f32 / 6.0;
            let mx = cx - r * 0.55 + t * r * 1.1;
            let my = mouth_y + if i % 2 == 0 { r * 0.08 } else { -r * 0.08 };
            pts.push(egui::pos2(mx, my));
        }
        painter.add(egui::Shape::line(
            pts,
            egui::Stroke::new((r * 0.12).max(1.5), face_color),
        ));
        return;
    }

    // Olhos ovais acompanhando a direção do movimento do fantasma
    let (look_x, look_y) = match direction {
        Direction::Left => (-1.0, 0.0),
        Direction::Right => (1.0, 0.0),
        Direction::Up => (0.0, -1.0),
        Direction::Down => (0.0, 1.0),
    };

    let eye_offset_x = r * 0.36;
    let eye_y = dome_center_y + r * 0.05;
    let eye_w = r * 0.44;
    let eye_h = r * 0.58;
    let pupil_r = r * 0.14;

    for side in [-1.0, 1.0] {
        let eye_center = egui::pos2(
            cx + side * eye_offset_x + look_x * r * 0.08,
            eye_y + look_y * r * 0.08,
        );
        let eye_rect = egui::Rect::from_center_size(eye_center, egui::vec2(eye_w, eye_h));
        painter.rect_filled(eye_rect, eye_w * 0.5, egui::Color32::WHITE);

        let pupil_center = egui::pos2(
            eye_center.x + look_x * (eye_w * 0.22),
            eye_center.y + look_y * (eye_h * 0.22),
        );
        painter.circle_filled(pupil_center, pupil_r, egui::Color32::from_rgb(20, 40, 210));
    }
}
