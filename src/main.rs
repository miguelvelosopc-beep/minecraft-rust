use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;

const WORLD_RADIUS: i32 = 24;
const PLAYER_RADIUS: f32 = 0.28;
const PLAYER_HEIGHT: f32 = 1.75;
const WALK_SPEED: f32 = 5.0;
const GRAVITY: f32 = 19.0;
const JUMP_SPEED: f32 = 7.0;
const REACH: f32 = 6.0;
const SAVE_FILE: &str = "world.json";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct I3 { x: i32, y: i32, z: i32 }

impl I3 {
    fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
    fn center(self) -> Vec3 { vec3(self.x as f32 + 0.5, self.y as f32 + 0.5, self.z as f32 + 0.5) }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Block { p: I3, kind: u8 }

#[derive(Serialize, Deserialize)]
struct SaveData { blocks: Vec<Block>, player: [f32; 3] }

#[derive(Clone, Copy)]
struct BlockType { name: &'static str, color: Color }

const TYPES: [BlockType; 7] = [
    BlockType { name: "Grama", color: Color::from_rgba(99, 157, 77, 255) },
    BlockType { name: "Terra", color: Color::from_rgba(133, 91, 58, 255) },
    BlockType { name: "Pedra", color: Color::from_rgba(125, 130, 137, 255) },
    BlockType { name: "Areia", color: Color::from_rgba(213, 197, 137, 255) },
    BlockType { name: "Madeira", color: Color::from_rgba(126, 83, 48, 255) },
    BlockType { name: "Folhas", color: Color::from_rgba(57, 119, 62, 255) },
    BlockType { name: "Tijolo", color: Color::from_rgba(157, 75, 61, 255) },
];

fn hash2(x: i32, z: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(374_761_393)
        .wrapping_add((z as u32).wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

fn terrain_height(x: i32, z: i32) -> i32 {
    let broad = ((x as f32 * 0.19).sin() * 1.8 + (z as f32 * 0.16).cos() * 1.6) as i32;
    let noise = (hash2(x, z) % 3) as i32 - 1;
    (broad + noise).clamp(-1, 3)
}

fn generate_world() -> Vec<Block> {
    let mut blocks = Vec::new();
    for x in -WORLD_RADIUS..=WORLD_RADIUS {
        for z in -WORLD_RADIUS..=WORLD_RADIUS {
            let top = terrain_height(x, z);
            for y in -3..=top {
                let kind = if y == top {
                    if top <= -1 { 3 } else { 0 }
                } else if y >= top - 2 { 1 } else { 2 };
                blocks.push(Block { p: I3::new(x, y, z), kind });
            }
            let h = hash2(x + 901, z - 117);
            if h % 83 == 0 && top >= 0 {
                for dy in 1..=3 {
                    blocks.push(Block { p: I3::new(x, top + dy, z), kind: 4 });
                }
                for dx in -2_i32..=2 {
                    for dz in -2_i32..=2 {
                        for dy in 2_i32..=4 {
                            if dx.abs() + dz.abs() + (dy - 3).abs() <= 4
                                && !(dx == 0 && dz == 0 && dy <= 3) {
                                blocks.push(Block { p: I3::new(x + dx, top + dy, z + dz), kind: 5 });
                            }
                        }
                    }
                }
            }
        }
    }
    blocks
}

fn block_index(blocks: &[Block], p: I3) -> Option<usize> {
    blocks.iter().position(|b| b.p == p)
}

fn is_solid(blocks: &[Block], p: I3) -> bool { block_index(blocks, p).is_some() }

fn collides(blocks: &[Block], pos: Vec3) -> bool {
    let min_x = (pos.x - PLAYER_RADIUS).floor() as i32;
    let max_x = (pos.x + PLAYER_RADIUS).floor() as i32;
    let min_y = pos.y.floor() as i32;
    let max_y = (pos.y + PLAYER_HEIGHT).floor() as i32;
    let min_z = (pos.z - PLAYER_RADIUS).floor() as i32;
    let max_z = (pos.z + PLAYER_RADIUS).floor() as i32;
    for x in min_x..=max_x {
        for y in min_y..=max_y {
            for z in min_z..=max_z {
                if is_solid(blocks, I3::new(x, y, z)) { return true; }
            }
        }
    }
    false
}

fn raycast(blocks: &[Block], origin: Vec3, dir: Vec3) -> Option<(usize, I3)> {
    let mut previous = I3::new(
        origin.x.floor() as i32,
        origin.y.floor() as i32,
        origin.z.floor() as i32,
    );
    let mut t = 0.0;
    while t <= REACH {
        let p = origin + dir * t;
        let cell = I3::new(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        if let Some(i) = block_index(blocks, cell) { return Some((i, previous)); }
        previous = cell;
        t += 0.06;
    }
    None
}

fn look_dir(yaw: f32, pitch: f32) -> Vec3 {
    vec3(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos()).normalize()
}

fn draw_button(r: Rect, label: &str, down: bool, font_size: u16) {
    draw_rectangle(r.x, r.y, r.w, r.h,
        if down { Color::from_rgba(235, 235, 235, 205) } else { Color::from_rgba(15, 20, 25, 145) });
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::from_rgba(245, 245, 245, 210));
    let m = measure_text(label, None, font_size, 1.0);
    draw_text(label, r.x + (r.w - m.width) * 0.5,
        r.y + (r.h + m.height) * 0.5 - 2.0, font_size as f32, WHITE);
}

fn finger_in(r: Rect) -> bool {
    touches().iter().any(|t| {
        matches!(t.phase, TouchPhase::Started | TouchPhase::Moved | TouchPhase::Stationary)
            && r.contains(t.position)
    })
}
fn held(r: Rect, key: KeyCode) -> bool { is_key_down(key) || finger_in(r) }
fn pressed(r: Rect, mouse: MouseButton, key: KeyCode) -> bool {
    is_mouse_button_pressed(mouse) || is_key_pressed(key) ||
        touches().iter().any(|t| t.phase == TouchPhase::Started && r.contains(t.position))
}
fn tapped(r: Rect, key: KeyCode) -> bool {
    is_key_pressed(key) ||
        touches().iter().any(|t| t.phase == TouchPhase::Started && r.contains(t.position))
}

#[macroquad::main("Voxel Rust Mobile")]
async fn main() {
    // Touches are handled by the on-screen controls, not as synthetic mouse clicks.
    simulate_mouse_with_touch(false);

    let loaded = load_world();
    let mut blocks = loaded.as_ref().map(|d| d.blocks.clone()).unwrap_or_else(generate_world);
    let mut player = loaded.map(|d| vec3(d.player[0], d.player[1], d.player[2]))
        .unwrap_or(vec3(0.5, 5.0, -5.5));
    let mut velocity_y = 0.0;
    let mut yaw = 0.0_f32;
    let mut pitch = -0.08_f32;
    let mut selected = 0usize;
    let mut last_action = 0.0_f32;
    let mut save_flash = 0.0_f32;
    let mut look_last: Option<Vec2> = None;

    loop {
        let dt = get_frame_time().min(0.04);
        last_action = (last_action - dt).max(0.0);
        save_flash = (save_flash - dt).max(0.0);
        let sw = screen_width();
        let sh = screen_height();

        let unit = (sh / 8.0).clamp(44.0, 66.0);
        let pad_x = 18.0;
        let pad_y = sh - unit * 2.65;
        let up = Rect::new(pad_x + unit, pad_y, unit, unit);
        let down = Rect::new(pad_x + unit, pad_y + unit * 1.35, unit, unit);
        let left = Rect::new(pad_x, pad_y + unit * 0.68, unit, unit);
        let right = Rect::new(pad_x + unit * 2.0, pad_y + unit * 0.68, unit, unit);
        let jump = Rect::new(sw - unit * 1.25, sh - unit * 2.2, unit, unit);
        let mine = Rect::new(sw - unit * 2.45, sh - unit * 1.15, unit * 1.1, unit * 0.82);
        let place = Rect::new(sw - unit * 1.22, sh - unit * 1.15, unit * 1.1, unit * 0.82);
        let cycle = Rect::new(sw - unit * 2.45, sh - unit * 2.2, unit * 1.1, unit * 0.82);
        let save = Rect::new(sw - 116.0, 12.0, 104.0, 38.0);

        let forward_flat = vec3(yaw.sin(), 0.0, yaw.cos());
        let right_flat = vec3(forward_flat.z, 0.0, -forward_flat.x);
        let mut wish = Vec3::ZERO;
        if held(up, KeyCode::W) { wish += forward_flat; }
        if held(down, KeyCode::S) { wish -= forward_flat; }
        if held(left, KeyCode::A) { wish -= right_flat; }
        if held(right, KeyCode::D) { wish += right_flat; }
        if wish.length_squared() > 0.0 {
            let step = wish.normalize() * WALK_SPEED * dt;
            let next_x = vec3(player.x + step.x, player.y, player.z);
            if !collides(&blocks, next_x) { player.x = next_x.x; }
            let next_z = vec3(player.x, player.y, player.z + step.z);
            if !collides(&blocks, next_z) { player.z = next_z.z; }
        }

        let grounded = collides(&blocks, vec3(player.x, player.y - 0.06, player.z));
        if tapped(jump, KeyCode::Space) && grounded {
            velocity_y = JUMP_SPEED;
        }
        velocity_y -= GRAVITY * dt;
        let next_y = vec3(player.x, player.y + velocity_y * dt, player.z);
        if !collides(&blocks, next_y) {
            player.y = next_y.y;
        } else {
            if velocity_y < 0.0 { player.y = player.y.ceil(); }
            velocity_y = 0.0;
        }
        if player.y < -20.0 { player = vec3(0.5, 7.0, -5.5); velocity_y = 0.0; }

        if is_mouse_button_down(MouseButton::Right) {
            let d = mouse_delta_position();
            yaw -= d.x * 3.0;
            pitch = (pitch - d.y * 3.0).clamp(-1.45, 1.45);
        }
        let mut active_look = None;
        for t in touches() {
            if t.position.x > sw * 0.34 && t.position.y < sh - unit * 2.9
                && !save.contains(t.position)
                && matches!(t.phase, TouchPhase::Moved | TouchPhase::Stationary) {
                active_look = Some(t.position);
            }
        }
        if let Some(p) = active_look {
            if let Some(old) = look_last {
                let d = p - old;
                yaw -= d.x * 0.006;
                pitch = (pitch - d.y * 0.006).clamp(-1.45, 1.45);
            }
            look_last = Some(p);
        } else { look_last = None; }

        let direction = look_dir(yaw, pitch);
        let eye = player + vec3(0.0, 1.52, 0.0);
        let hit = raycast(&blocks, eye, direction);

        if last_action == 0.0 {
            if pressed(mine, MouseButton::Left, KeyCode::E) {
                if let Some((i, _)) = hit {
                    blocks.remove(i);
                    last_action = 0.18;
                }
            } else if tapped(place, KeyCode::F) {
                if let Some((_, place_pos)) = hit {
                    if !is_solid(&blocks, place_pos) {
                        let center = place_pos.center();
                        let overlaps_player = (center.x - player.x).abs() < PLAYER_RADIUS + 0.5
                            && (center.z - player.z).abs() < PLAYER_RADIUS + 0.5
                            && center.y + 0.5 > player.y
                            && center.y - 0.5 < player.y + PLAYER_HEIGHT;
                        if !overlaps_player {
                            blocks.push(Block { p: place_pos, kind: selected as u8 });
                        }
                    }
                    last_action = 0.18;
                }
            }
        }
        if pressed(cycle, MouseButton::Right, KeyCode::Q) {
            selected = (selected + 1) % TYPES.len();
            last_action = 0.12;
        }
        if pressed(save, MouseButton::Left, KeyCode::F5) {
            save_world(&blocks, player);
            save_flash = 1.5;
        }

        let camera = Camera3D {
            position: eye,
            target: eye + direction,
            up: vec3(0.0, 1.0, 0.0),
            fovy: 72.0,
            z_near: 0.05,
            z_far: 180.0,
            aspect: None,
            ..Default::default()
        };

        clear_background(Color::from_rgba(137, 190, 235, 255));
        set_camera(&camera);
        draw_grid(100, 1.0, Color::from_rgba(95, 105, 115, 80), Color::from_rgba(80, 90, 100, 90));
        for b in &blocks {
            let center = b.p.center();
            let color = TYPES[(b.kind as usize).min(TYPES.len() - 1)].color;
            draw_cube(center, vec3(1.0, 1.0, 1.0), None, color);
            draw_cube_wires(center, vec3(1.0, 1.0, 1.0), Color::from_rgba(25, 31, 27, 210));
        }
        if let Some((_, p)) = hit {
            draw_cube_wires(p.center(), vec3(1.015, 1.015, 1.015), YELLOW);
        }
        set_default_camera();

        draw_rectangle(10.0, 10.0, 220.0, 58.0, Color::from_rgba(0, 0, 0, 115));
        draw_text("VOXEL RUST", 20.0, 34.0, 22.0, WHITE);
        draw_text(&format!("{} blocos | {}", blocks.len(), TYPES[selected].name), 20.0, 57.0, 16.0, WHITE);
        draw_rectangle(save.x, save.y, save.w, save.h, Color::from_rgba(0, 0, 0, 130));
        draw_rectangle_lines(save.x, save.y, save.w, save.h, 1.5, WHITE);
        draw_text(if save_flash > 0.0 { "SALVO!" } else { "SALVAR" }, save.x + 15.0, save.y + 26.0, 18.0, WHITE);
        draw_line(sw * 0.5 - 9.0, sh * 0.5, sw * 0.5 + 9.0, sh * 0.5, 2.0, WHITE);
        draw_line(sw * 0.5, sh * 0.5 - 9.0, sw * 0.5, sh * 0.5 + 9.0, 2.0, WHITE);

        draw_button(up, "▲", finger_in(up), 25);
        draw_button(down, "▼", finger_in(down), 25);
        draw_button(left, "◀", finger_in(left), 25);
        draw_button(right, "▶", finger_in(right), 25);
        draw_button(jump, "PULAR", finger_in(jump), 17);
        draw_button(mine, "MINAR", finger_in(mine), 17);
        draw_button(place, "POR", finger_in(place), 17);
        draw_button(cycle, "BLOCO", finger_in(cycle), 16);

        let slot = 42.0_f32;
        let gap = 5.0_f32;
        let total = TYPES.len() as f32 * (slot + gap) - gap;
        let start = (sw - total) * 0.5;
        for i in 0..TYPES.len() {
            let r = Rect::new(start + i as f32 * (slot + gap), sh - slot - 9.0, slot, slot);
            draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(20, 24, 28, 175));
            draw_rectangle(r.x + 8.0, r.y + 8.0, r.w - 16.0, r.h - 16.0, TYPES[i].color);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, if i == selected { 3.0 } else { 1.0 },
                if i == selected { YELLOW } else { WHITE });
            if touches().iter().any(|t| t.phase == TouchPhase::Started && r.contains(t.position)) {
                selected = i;
            }
            if i == selected { draw_text(&format!("{}", i + 1), r.x + 4.0, r.y + 13.0, 12.0, WHITE); }
        }

        next_frame().await;
    }
}

fn save_world(blocks: &[Block], player: Vec3) {
    let data = SaveData { blocks: blocks.to_vec(), player: [player.x, player.y, player.z] };
    if let Ok(json) = serde_json::to_string(&data) { let _ = fs::write(SAVE_FILE, json); }
}
fn load_world() -> Option<SaveData> {
    let text = fs::read_to_string(SAVE_FILE).ok()?;
    serde_json::from_str(&text).ok()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_generation_is_deterministic() {
        assert_eq!(terrain_height(7, -12), terrain_height(7, -12));
        assert!((-1..=3).contains(&terrain_height(0, 0)));
    }

    #[test]
    fn block_lookup_finds_exact_coordinate() {
        let blocks = vec![Block { p: I3::new(2, 3, 4), kind: 1 }];
        assert_eq!(block_index(&blocks, I3::new(2, 3, 4)), Some(0));
        assert_eq!(block_index(&blocks, I3::new(2, 3, 5)), None);
    }

    #[test]
    fn raycast_hits_block_in_front_of_origin() {
        let blocks = vec![Block { p: I3::new(0, 1, 3), kind: 2 }];
        let hit = raycast(&blocks, vec3(0.5, 1.5, 0.5), vec3(0.0, 0.0, 1.0));
        assert!(hit.is_some());
        assert_eq!(hit.unwrap().0, 0);
    }
}
