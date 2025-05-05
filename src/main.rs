//use pixels::Pixels;
//use std::time::{Duration, SystemTime};
// okay so here i need to define the bodies, so they'll have size/density, x and y pos and vel. x
// and y pos will not be signed and vel will be. we need to watch out for overflows likely.
//

use rand::Rng;
use sdl2::{keyboard::Keycode, pixels::Color, rect::Rect, render::Canvas, video::Window};
use std::env;
mod player;


let mut RED_BUS: [u8] = [];
let mut GREEN_BUS: [u8];
let mut BLUE_BUS: [u8];

struct Planet {
    x_pos: f64,
    y_pos: f64,
    x_vel: f64,
    y_vel: f64,
    mass: u64,
    _current_dt: f32,
}

impl Planet {
    fn new() -> Self {
        let mut rng = rand::thread_rng();
        Planet {
            x_pos: rng.gen_range(1.0..10.0),
            y_pos: rng.gen_range(1.0..10.0),
            //            x_vel: rng.gen_range(1.0..10.0),
            //            y_vel: rng.gen_range(1.0..10.0),
            x_vel: 0.0,
            y_vel: 0.0,
            mass: rng.gen_range(1..1000),
            _current_dt: 0.1,
        }
    }

    fn get_pos_data(&self) -> (f64, f64, u64) {
        (self.x_pos, self.y_pos, self.mass)
    }
    fn repr(&self) {
        println!("x_pos: {0}", self.x_pos);
        println!("y_pos: {0}", self.y_pos);
        println!("x_vel: {0}", self.x_vel);
        println!("y_vel: {0}", self.y_vel);
        println!("mass: {0}", self.mass);
    }

    fn update(&mut self, others: &[(f64, f64, u64)], dt: f64) {
        let mut ax = 0.0;
        let mut ay = 0.0;
        let g = 6.67430e-1; // gravitational constant (you can scale it up for visual simulation)

        for (ox, oy, omass) in others {
            let dx = ox - self.x_pos;
            let dy = oy - self.y_pos;
            let dist_sq = dx * dx + dy * dy + 1e-10; // add small number to avoid div by 0
            let dist = dist_sq.sqrt();
            let force = g * (self.mass as f64) * (*omass as f64) / dist_sq;
            let accel = force / (self.mass as f64);

            ax += accel * dx / dist;
            ay += accel * dy / dist;
        }

        // Euler update
        self.x_vel += ax * dt;
        self.y_vel += ay * dt;
        self.x_pos += self.x_vel * dt;
        self.y_pos += self.y_vel * dt;
    }
}

fn draw_screen(planet_set: Vec<Planet>, canvas: &mut Canvas<Window>) {

    canvas.set_draw_color(Color::RGB(0,0,0);
    canvas.clear();

}

fn main() {
    let args: Vec<_> = env::args().collect();
    let planet_count: u32;
    if args.len() != 2 {
        planet_count = 100
    } else {
        planet_count = args[1].parse::<u32>().unwrap();
    }
    let sdl_context = sdl2::init().unwrap();
    let window_subsystem = sdl_context.video().unwrap();
    let window = window_subsystem
        .window("Chip-8 Emulator", 1920, 1080)
        .position_centered()
        .opengl()
        .build()
        .unwrap();
    let mut canvas = window.into_canvas().present_vsync().build().unwrap();
    let mut planet_vec: Vec<Planet> = (0..planet_count).map(|_| Planet::new()).collect();
    let dt = 0.01;
    let mut max_x_vel: f64 = 0.0;
    let mut max_y_vel: f64 = 0.0;
    for x in 0..10000 {
        //        println!("step {}", x);
        for i in 0..planet_count {
            // Split: create the "other planets" before mutably borrowing the current one
            let other_planets: Vec<_> = planet_vec
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i.try_into().unwrap())
                .map(|(_, p)| p.get_pos_data())
                .collect();

            // Then safely mutably borrow the i-th planet
            let planet: &mut Planet = &mut planet_vec[i as usize];
            planet.update(&other_planets, dt);
            println!("step: {}", x);
            println!("Planet : {}", i);
            planet.repr();
            max_x_vel = f64::max(max_x_vel, planet.x_vel.abs());
            max_y_vel = f64::max(max_y_vel, planet.y_vel.abs());
        }
        draw_screen(&planet_vec, &mut canvas);
    }
    println!("max x {}", max_x_vel);
    println!("max y {}", max_y_vel);
}
