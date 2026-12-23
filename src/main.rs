mod level;
mod models;

use macroquad::prelude::*;

struct Spec {
    name: &'static str,
    max: f32,
    accel: f32,
    steer: f32,
    grip: f32,
    paint: Color,
}

const CARS: [Spec; 3] = [
    Spec { name: "Toyodota Super", max: 42.0, accel: 18.0, steer: 2.3, grip: 6.0, paint: Color::new(0.9, 0.12, 0.08, 1.0) },
    Spec { name: "Nizzan Skylain", max: 38.0, accel: 21.0, steer: 2.6, grip: 7.0, paint: Color::new(0.1, 0.35, 0.95, 1.0) },
    Spec { name: "Mazdo RX-Yedi", max: 36.0, accel: 17.0, steer: 2.9, grip: 5.0, paint: Color::new(1.0, 0.76, 0.05, 1.0) },
];

#[derive(Default)]
struct Run {
    pos: Vec3,
    vel: Vec3,
    yaw: f32,
    steer: f32,
    grip: f32,
    angle: f32,
    total: f32,
    pending: f32,
    combo: f32,
    grace: f32,
    time: f32,
    skids: Vec<Vec3>,
    smoke: Vec<(Vec3, f32)>,
}

impl Run {
    fn new(car: &Spec) -> Run {
        Run { grip: car.grip, time: 90.0, ..Default::default() }
    }
    fn forward(&self) -> Vec3 {
        vec3(self.yaw.sin(), 0.0, self.yaw.cos())
    }
    fn mult(&self) -> f32 {
        1.0 + (self.combo / 2.5).floor().min(4.0)
    }
    fn bank(&mut self) {
        self.total += self.pending * self.mult();
        self.drop_combo();
    }
    fn drop_combo(&mut self) {
        self.pending = 0.0;
        self.combo = 0.0;
        self.grace = 0.0;
    }

    fn step(&mut self, car: &Spec, blocks: &[level::Block], steer: f32, gas: f32, hand: bool, dt: f32) {
        self.steer += (steer - self.steer).clamp(-6.0 * dt, 6.0 * dt);
        let fwd = self.forward();
        let side = vec3(fwd.z, 0.0, -fwd.x);
        let mut f = self.vel.dot(fwd);
        let mut s = self.vel.dot(side);
        if gas > 0.0 {
            f += car.accel * gas * dt * (1.0 - (f / car.max).clamp(0.0, 1.0));
        } else if gas < 0.0 {
            f += car.accel * gas * dt * if f > 0.0 { 1.6 } else { 0.6 };
        }
        f *= 1.0 - 0.2 * dt;

        let target = if hand {
            car.grip * 0.22
        } else if self.steer.abs() > 0.5 && f > 18.0 && gas > 0.0 {
            car.grip * 0.55
        } else {
            car.grip
        };
        let rate = car.grip * if target < self.grip { 6.0 } else { 0.9 } * dt;
        self.grip += (target - self.grip).clamp(-rate, rate);
        let old = s;
        s *= (-self.grip * dt).exp();
        if f > 0.0 {
            f += (old - s).abs() * 0.35;
        }
        f = f.clamp(-12.0, car.max);
        self.vel = fwd * f + side * s;

        let dir = if f >= 0.0 { 1.0 } else { -1.0 };
        let mut turn = self.steer * car.steer * (f.abs() / 10.0).min(1.0) * dir;
        turn *= 1.0 - 0.3 * (f / car.max).clamp(0.0, 1.0);
        if hand {
            turn *= 1.35;
        }
        self.yaw -= turn * dt;
        self.pos += self.vel * dt;
        self.collide(blocks);

        let speed = self.vel.length();
        self.angle = if speed > 5.0 && f > 0.0 {
            (self.forward().dot(self.vel) / speed).clamp(-1.0, 1.0).acos().to_degrees()
        } else {
            0.0
        };

        if self.angle > 18.0 && speed > 8.0 {
            self.pending += self.angle * speed * dt * 0.15;
            self.combo += dt;
            self.grace = 1.5;
            let right = vec3(self.forward().z, 0.0, -self.forward().x);
            for w in [-0.9, 0.9] {
                let p = self.pos - self.forward() * 1.35 + right * w;
                self.skids.push(vec3(p.x, 0.04, p.z));
                self.smoke.push((vec3(p.x, 0.4, p.z), 0.6));
            }
            let extra = self.skids.len().saturating_sub(400);
            self.skids.drain(..extra);
        } else if self.grace > 0.0 {
            self.grace -= dt;
            if self.grace <= 0.0 {
                self.bank();
            }
        }
        for p in &mut self.smoke {
            p.0.y += dt;
            p.1 -= dt;
        }
        self.smoke.retain(|p| p.1 > 0.0);
    }

    fn collide(&mut self, blocks: &[level::Block]) {
        let r = 1.5;
        let limit = 99.0 - r;
        if self.pos.x.abs() > limit {
            self.hit(vec3(-self.pos.x.signum(), 0.0, 0.0));
            self.pos.x = self.pos.x.clamp(-limit, limit);
        }
        if self.pos.z.abs() > limit {
            self.hit(vec3(0.0, 0.0, -self.pos.z.signum()));
            self.pos.z = self.pos.z.clamp(-limit, limit);
        }
        for b in blocks.iter().filter(|b| b.solid) {
            let near = vec3(
                self.pos.x.clamp(b.pos.x - b.size.x / 2.0, b.pos.x + b.size.x / 2.0),
                0.0,
                self.pos.z.clamp(b.pos.z - b.size.z / 2.0, b.pos.z + b.size.z / 2.0),
            );
            let d = self.pos - near;
            let len = d.length();
            if len < r && len > 0.001 {
                let n = d / len;
                self.pos = near + n * r;
                self.hit(n);
            }
        }
    }

    fn hit(&mut self, n: Vec3) {
        let v = self.vel.dot(n);
        if v < 0.0 {
            self.vel -= n * v * 1.3;
            if v < -5.0 {
                self.drop_combo();
            }
        }
    }
}

fn label(text: &str, x: f32, y: f32, size: f32, u: f32, color: Color) {
    draw_text(text, x * u, y * u, size * u, color);
}

fn button(r: Rect, text: &str, on: bool, u: f32, tap: Option<Vec2>) -> bool {
    let bg = if on { Color::new(1.0, 0.5, 0.0, 0.9) } else { Color::new(0.0, 0.0, 0.0, 0.55) };
    draw_rectangle(r.x * u, r.y * u, r.w * u, r.h * u, bg);
    draw_rectangle_lines(r.x * u, r.y * u, r.w * u, r.h * u, 3.0, WHITE);
    let m = measure_text(text, None, (32.0 * u) as u16, 1.0);
    let x = (r.x + r.w / 2.0) * u - m.width / 2.0;
    draw_text(text, x, (r.y + r.h / 2.0 + 10.0) * u, 32.0 * u, WHITE);
    tap.map_or(false, |p| r.contains(p))
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Menu,
    Play,
    Done,
}

fn conf() -> Conf {
    Conf { window_title: "Apex Drift".to_owned(), fullscreen: true, sample_count: 4, ..Default::default() }
}

#[macroquad::main(conf)]
async fn main() {
    set_pc_assets_folder("assets");
    let tex = load_texture("cars/colormap.png").await.ok();
    let mut cars = Vec::new();
    for i in 0..3 {
        let paint = CARS[i].paint;
        let mut model = (models::sport_car(paint), None);
        if let Ok(src) = load_string(&format!("cars/car{}.obj", i)).await {
            let obj = models::parse_obj(&src, if tex.is_some() { WHITE } else { paint });
            if !obj.is_empty() {
                model = (obj, tex.clone());
            }
        }
        cars.push(model);
    }

    let (mut car, mut lvl, mut unlocked) = (0usize, 0usize, 0usize);
    let mut blocks = level::build(lvl);
    let mut run = Run::new(&CARS[car]);
    let mut state = State::Menu;
    let mut cam_dir = vec3(0.0, 0.0, 1.0);

    loop {
        let dt = get_frame_time().min(1.0 / 30.0);
        let u = screen_height() / 720.0;
        let w = screen_width() / u;
        let tap = if is_mouse_button_pressed(MouseButton::Left) { Some(Vec2::from(mouse_position()) / u) } else { None };

        let left = Rect::new(30.0, 530.0, 170.0, 160.0);
        let right = Rect::new(230.0, 530.0, 170.0, 160.0);
        let gas = Rect::new(w - 200.0, 490.0, 170.0, 200.0);
        let brake = Rect::new(w - 390.0, 560.0, 170.0, 130.0);
        let drift = Rect::new(w - 200.0, 320.0, 170.0, 150.0);

        if state == State::Play {
            let all = touches();
            let mut pts: Vec<Vec2> = all
                .iter()
                .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
                .map(|t| t.position / u)
                .collect();
            if all.is_empty() && is_mouse_button_down(MouseButton::Left) {
                pts.push(Vec2::from(mouse_position()) / u);
            }
            let held = |r: Rect, k: KeyCode| is_key_down(k) || pts.iter().any(|p| r.contains(*p));
            let axis = |a: bool, b: bool| (a as i32 - b as i32) as f32;
            let steer = axis(held(right, KeyCode::D), held(left, KeyCode::A));
            let throttle = axis(held(gas, KeyCode::W), held(brake, KeyCode::S));
            run.step(&CARS[car], &blocks, steer, throttle, held(drift, KeyCode::Space), dt);
            run.time -= dt;
            if run.time <= 0.0 {
                run.bank();
                if run.total >= level::TARGETS[lvl] && lvl < 2 {
                    unlocked = unlocked.max(lvl + 1);
                }
                state = State::Done;
            }
        }

        // gokyuzu
        let night = lvl == 2;
        set_default_camera();
        clear_background(BLACK);
        for i in 0..24 {
            let k = i as f32 / 23.0;
            let sky = if night {
                Color::new(0.02 + 0.18 * k, 0.02 + 0.04 * k, 0.09 + 0.22 * k, 1.0)
            } else {
                Color::new(0.3 + 0.6 * k, 0.55 + 0.3 * k, 0.92, 1.0)
            };
            let h = screen_height() / 24.0;
            draw_rectangle(0.0, i as f32 * h, screen_width(), h + 1.0, sky);
        }

        cam_dir = cam_dir.lerp(run.forward(), 1.0 - (-4.0 * dt).exp()).normalize_or_zero();
        set_camera(&Camera3D {
            position: run.pos - cam_dir * 9.0 + vec3(0.0, 4.2, 0.0),
            target: run.pos + vec3(0.0, 1.0, 0.0),
            up: vec3(0.0, 1.0, 0.0),
            ..Default::default()
        });
        let ground = [Color::new(0.22, 0.23, 0.26, 1.0), Color::new(0.38, 0.35, 0.3, 1.0), Color::new(0.07, 0.07, 0.11, 1.0)][lvl];
        draw_plane(vec3(0.0, 0.0, 0.0), vec2(100.0, 100.0), None, ground);
        for b in &blocks {
            draw_cube(b.pos, b.size, None, b.color);
            if b.solid {
                draw_cube_wires(b.pos, b.size, Color::new(0.0, 0.0, 0.0, 0.6));
            }
        }
        for p in &run.skids {
            draw_cube(*p, vec3(0.35, 0.02, 0.35), None, Color::new(0.03, 0.03, 0.03, 1.0));
        }
        draw_cube(run.pos + vec3(0.0, 0.03, 0.0), vec3(2.0, 0.01, 2.6), None, Color::new(0.0, 0.0, 0.0, 0.4));
        models::draw_tris(&cars[car].0, run.pos, run.yaw, &cars[car].1);
        for (p, life) in &run.smoke {
            let size = Vec3::splat(1.1 - *life);
            draw_cube(*p, size, None, Color::new(0.85, 0.85, 0.88, *life * 0.6));
        }

        set_default_camera();
        let target = level::TARGETS[lvl];
        match state {
            State::Menu => {
                label("APEX DRIFT MOBILE", 40.0, 70.0, 60.0, u, WHITE);
                for i in 0..3 {
                    if button(Rect::new(40.0, 110.0 + i as f32 * 90.0, 430.0, 75.0), CARS[i].name, i == car, u, tap) {
                        car = i;
                        run = Run::new(&CARS[car]);
                    }
                }
                for i in 0..3 {
                    let r = Rect::new(40.0 + i as f32 * 215.0, 410.0, 200.0, 90.0);
                    let text = if i <= unlocked { level::NAMES[i] } else { "KILITLI" };
                    if button(r, text, i == lvl, u, tap) && i <= unlocked {
                        lvl = i;
                        blocks = level::build(lvl);
                        run = Run::new(&CARS[car]);
                    }
                }
                label(&format!("Hedef: {}", target), 40.0, 545.0, 34.0, u, WHITE);
                if button(Rect::new(40.0, 570.0, 630.0, 100.0), "BASLA", true, u, tap) {
                    run = Run::new(&CARS[car]);
                    state = State::Play;
                }
            }
            State::Play => {
                label(&format!("Skor {:.0} / {}", run.total, target), 30.0, 45.0, 40.0, u, WHITE);
                label(&format!("{:.0} km/h", run.vel.length() * 3.6), 30.0, 90.0, 40.0, u, WHITE);
                label(&format!("Sure {:.0}", run.time), w - 180.0, 45.0, 40.0, u, WHITE);
                if run.pending >= 1.0 {
                    label(&format!("{:.0}  x{:.0}", run.pending, run.mult()), w / 2.0 - 80.0, 140.0, 60.0, u, ORANGE);
                }
                button(left, "<", false, u, None);
                button(right, ">", false, u, None);
                button(gas, "GAZ", false, u, None);
                button(brake, "FREN", false, u, None);
                button(drift, "DRIFT", false, u, None);
                if button(Rect::new(w / 2.0 - 70.0, 15.0, 140.0, 55.0), "Menu", false, u, tap) {
                    state = State::Menu;
                }
            }
            State::Done => {
                let passed = run.total >= target;
                label(&format!("Skor: {:.0}", run.total), w / 2.0 - 150.0, 200.0, 60.0, u, WHITE);
                label(if passed { "Level gecildi!" } else { "Hedefe ulasamadin" }, w / 2.0 - 150.0, 270.0, 45.0, u, ORANGE);
                if button(Rect::new(w / 2.0 - 200.0, 330.0, 400.0, 90.0), "Devam", true, u, tap) {
                    if passed && lvl < 2 {
                        lvl += 1;
                        blocks = level::build(lvl);
                    }
                    run = Run::new(&CARS[car]);
                    state = State::Menu;
                }
            }
        }
        next_frame().await
    }
}
