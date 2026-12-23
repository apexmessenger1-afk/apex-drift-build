use macroquad::models::Vertex;
use macroquad::prelude::*;

pub struct Tri {
    p: [Vec3; 3],
    uv: [Vec2; 3],
    c: Color,
}

// Yandan profil (z, y) genisletilerek araba parcasi uretilir
fn extrude(out: &mut Vec<Tri>, prof: &[(f32, f32)], x: f32, half: f32, c: Color) {
    let n = prof.len();
    let at = |i: usize, s: f32| vec3(x + s * half, prof[i].1, prof[i].0);
    let cz = prof.iter().map(|p| p.0).sum::<f32>() / n as f32;
    let cy = prof.iter().map(|p| p.1).sum::<f32>() / n as f32;
    let center = vec3(x, cy, cz);
    let mut tri = |a: Vec3, b: Vec3, d: Vec3| {
        let flip = (b - a).cross(d - a).dot((a + b + d) / 3.0 - center) < 0.0;
        let p = if flip { [a, d, b] } else { [a, b, d] };
        out.push(Tri { p, uv: [Vec2::ZERO; 3], c });
    };
    for i in 1..n - 1 {
        for s in [-1.0, 1.0] {
            tri(at(0, s), at(i, s), at(i + 1, s));
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        tri(at(i, -1.0), at(j, -1.0), at(j, 1.0));
        tri(at(i, -1.0), at(j, 1.0), at(i, 1.0));
    }
}

fn wheel(z: f32, r: f32) -> Vec<(f32, f32)> {
    (0..12)
        .map(|i| {
            let a = i as f32 / 12.0 * std::f32::consts::TAU;
            (z + a.cos() * r, 0.42 + a.sin() * r)
        })
        .collect()
}

pub fn sport_car(paint: Color) -> Vec<Tri> {
    let mut t = Vec::new();
    let glass = Color::new(0.12, 0.18, 0.26, 1.0);
    let black = Color::new(0.05, 0.05, 0.06, 1.0);
    extrude(&mut t, &[(-2.1, 0.35), (2.1, 0.35), (2.2, 0.62), (1.1, 0.9), (-1.9, 0.98), (-2.15, 0.75)], 0.0, 0.95, paint);
    extrude(&mut t, &[(-1.45, 0.93), (0.85, 0.9), (0.0, 1.38), (-0.85, 1.42)], 0.0, 0.76, glass);
    extrude(&mut t, &[(-0.95, 1.39), (0.02, 1.36), (-0.15, 1.45), (-0.82, 1.47)], 0.0, 0.74, paint);
    extrude(&mut t, &[(-2.2, 1.17), (-1.8, 1.17), (-1.85, 1.25), (-2.18, 1.28)], 0.0, 0.98, black);
    for s in [-1.0, 1.0] {
        extrude(&mut t, &[(-2.05, 0.95), (-1.9, 0.95), (-1.95, 1.18), (-2.05, 1.18)], s * 0.65, 0.05, black);
        extrude(&mut t, &[(2.1, 0.52), (2.22, 0.52), (2.2, 0.64), (2.1, 0.66)], s * 0.62, 0.22, Color::new(1.0, 0.97, 0.75, 1.0));
        extrude(&mut t, &[(-2.2, 0.68), (-2.1, 0.68), (-2.1, 0.82), (-2.2, 0.82)], s * 0.62, 0.24, RED);
        for z in [-1.35, 1.35] {
            extrude(&mut t, &wheel(z, 0.43), s * 0.92, 0.17, black);
            extrude(&mut t, &wheel(z, 0.24), s * 0.93, 0.18, LIGHTGRAY);
        }
    }
    t
}

pub fn parse_obj(src: &str, c: Color) -> Vec<Tri> {
    let mut v: Vec<Vec3> = Vec::new();
    let mut vt: Vec<Vec2> = Vec::new();
    let mut out: Vec<Tri> = Vec::new();
    for line in src.lines() {
        let mut it = line.split_whitespace();
        match it.next().unwrap_or("") {
            "v" => {
                let n: Vec<f32> = it.filter_map(|s| s.parse().ok()).collect();
                if n.len() >= 3 {
                    v.push(vec3(n[0], n[1], n[2]));
                }
            }
            "vt" => {
                let n: Vec<f32> = it.filter_map(|s| s.parse().ok()).collect();
                if n.len() >= 2 {
                    vt.push(vec2(n[0], 1.0 - n[1]));
                }
            }
            "f" => {
                let f: Vec<(Vec3, Vec2)> = it
                    .filter_map(|s| {
                        let mut k = s.split('/');
                        let i: usize = k.next()?.parse().ok()?;
                        let p = *v.get(i.checked_sub(1)?)?;
                        let uv = k.next().and_then(|t| t.parse::<usize>().ok()).and_then(|t| vt.get(t.wrapping_sub(1))).copied();
                        Some((p, uv.unwrap_or(Vec2::ZERO)))
                    })
                    .collect();
                for i in 1..f.len().saturating_sub(1) {
                    out.push(Tri { p: [f[0].0, f[i].0, f[i + 1].0], uv: [f[0].1, f[i].1, f[i + 1].1], c });
                }
            }
            _ => {}
        }
    }
    // 4.2 birim boya olcekle, ortala, yere oturt
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for p in out.iter().flat_map(|t| t.p) {
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let k = 4.2 / (hi.x - lo.x).max(hi.z - lo.z).max(0.001);
    let mid = vec3((lo.x + hi.x) / 2.0, lo.y, (lo.z + hi.z) / 2.0);
    for t in &mut out {
        for p in &mut t.p {
            *p = (*p - mid) * k + vec3(0.0, 0.05, 0.0);
        }
    }
    out
}

pub fn draw_tris(tris: &[Tri], pos: Vec3, yaw: f32, tex: &Option<Texture2D>) {
    let rot = Mat3::from_rotation_y(yaw);
    let sun = vec3(0.4, 0.8, 0.3).normalize();
    for chunk in tris.chunks(1000) {
        let mut vertices = Vec::with_capacity(chunk.len() * 3);
        for t in chunk {
            let p = [rot * t.p[0] + pos, rot * t.p[1] + pos, rot * t.p[2] + pos];
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            let k = 0.5 + 0.5 * n.dot(sun).max(0.0);
            let c = Color::new(t.c.r * k, t.c.g * k, t.c.b * k, 1.0);
            for i in 0..3 {
                vertices.push(Vertex::new2(p[i], t.uv[i], c));
            }
        }
        let indices = (0..vertices.len() as u16).collect();
        draw_mesh(&Mesh { vertices, indices, texture: tex.clone() });
    }
}
