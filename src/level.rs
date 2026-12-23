use macroquad::prelude::*;
use macroquad::rand::{gen_range, srand};

pub const NAMES: [&str; 3] = ["Otopark", "Liman", "Gece Sehri"];
pub const TARGETS: [f32; 3] = [3000.0, 6000.0, 10000.0];

pub struct Block {
    pub pos: Vec3,
    pub size: Vec3,
    pub color: Color,
    pub solid: bool,
}

fn add(b: &mut Vec<Block>, pos: Vec3, size: Vec3, color: Color, solid: bool) {
    b.push(Block { pos, size, color, solid });
}

pub fn build(level: usize) -> Vec<Block> {
    srand(level as u64 * 17 + 3);
    let mut b = Vec::new();
    let line = if level == 2 { Color::new(0.0, 0.6, 0.75, 1.0) } else { Color::new(0.55, 0.55, 0.5, 1.0) };
    for i in -6..=6 {
        let o = i as f32 * 15.0;
        add(&mut b, vec3(o, 0.02, 0.0), vec3(0.2, 0.02, 200.0), line, false);
        add(&mut b, vec3(0.0, 0.02, o), vec3(200.0, 0.02, 0.2), line, false);
    }
    for s in [-100.0, 100.0] {
        add(&mut b, vec3(s, 1.0, 0.0), vec3(2.0, 2.0, 200.0), GRAY, false);
        add(&mut b, vec3(0.0, 1.0, s), vec3(200.0, 2.0, 2.0), GRAY, false);
    }
    let paints = [
        Color::new(0.75, 0.22, 0.15, 1.0),
        Color::new(0.15, 0.42, 0.68, 1.0),
        Color::new(0.2, 0.55, 0.32, 1.0),
    ];
    let count = [18, 26, 32][level];
    let mut made = 0;
    while made < count {
        let p = vec3(gen_range(-85.0, 85.0), 0.0, gen_range(-85.0, 85.0));
        if p.x.abs() < 20.0 && p.z.abs() < 40.0 {
            continue;
        }
        made += 1;
        let c = paints[made % 3];
        if level == 0 {
            for j in 0..3 {
                let tc = if j % 2 == 0 { RED } else { WHITE };
                add(&mut b, p + vec3(0.0, 0.3 + j as f32 * 0.55, 0.0), vec3(2.0, 0.5, 2.0), tc, j == 0);
            }
        } else if level == 1 {
            let size = if made % 2 == 0 { vec3(12.0, 3.0, 3.0) } else { vec3(3.0, 3.0, 12.0) };
            add(&mut b, p + vec3(0.0, 1.5, 0.0), size, c, true);
            add(&mut b, p + vec3(0.0, 3.05, 0.0), size * vec3(1.03, 0.04, 1.03), DARKGRAY, false);
            add(&mut b, p + vec3(0.0, 1.5, 0.0), size * vec3(1.02, 0.08, 1.02), DARKGRAY, false);
        } else {
            let h = gen_range(9.0, 22.0);
            add(&mut b, p + vec3(0.0, h / 2.0, 0.0), vec3(8.0, h, 8.0), Color::new(0.11, 0.12, 0.22, 1.0), true);
            let neon = [PINK, SKYBLUE, LIME][made % 3];
            add(&mut b, p + vec3(0.0, h, 0.0), vec3(8.3, 0.4, 8.3), neon, false);
            let mut y = 2.0;
            while y < h - 1.0 {
                add(&mut b, p + vec3(0.0, y, 0.0), vec3(8.05, 0.35, 8.05), Color::new(0.95, 0.82, 0.4, 1.0), false);
                y += 4.0;
            }
        }
    }
    b
}
