// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A rattlesnake that follows the mouse. Everything about the snake is in Guizo. The window and the graphics card
//! are reached through `screen`, a library of Cargo.
//!
//! `window --frames N FILE.ppm` paints N frames, writes the last one to the file, and ends.

use std::io::Write;

#[rust_path = "screen"]
unsafe extern "Rust" {
    type Screen: Drop;

    #[rust_name = "Screen::open"]
    safe fn open(title: &str, width: u32, height: u32) -> Screen;
    #[rust_name = "Screen::step"]
    safe fn step(screen: &mut Screen) -> bool;
    #[rust_name = "Screen::width"]
    safe fn width(screen: &Screen) -> u32;
    #[rust_name = "Screen::height"]
    safe fn height(screen: &Screen) -> u32;
    #[rust_name = "Screen::mouse_x"]
    safe fn mouse_x(screen: &Screen) -> f32;
    #[rust_name = "Screen::mouse_y"]
    safe fn mouse_y(screen: &Screen) -> f32;
    #[rust_name = "Screen::paint"]
    safe fn paint(screen: &mut Screen, corners: &[f32]);
    #[rust_name = "Screen::picture"]
    safe fn picture(screen: &Screen, pixels: &mut [u8]) -> bool;
    #[rust_name = "Screen::print_adapter"]
    safe fn print_adapter(screen: &Screen);
}

type Color = [f32; 3];

const YELLOW: Color = [0.957, 0.761, 0.122];
const INK: Color = [0.09, 0.075, 0.055];
const LINKS: usize = 64;
const GAP: f32 = 0.028;
const SIDES: usize = 28;

#[derive(Clone, Copy)]
struct Point {
    x: f32,
    y: f32,
}

struct Snake {
    links: Vec<Point>,
    turn: f32,
}

impl Snake {
    fn new() -> Snake {
        Snake { links: vec![Point { x: 0.0, y: 0.0 }; LINKS], turn: 0.0 }
    }

    /// Moves the head towards a point, a little to each side in turns, and pulls each link behind the one before.
    fn crawl(&mut self, to: Point) {
        self.turn += 0.16;
        let head = self.links[0];
        let (dx, dy) = (to.x - head.x, to.y - head.y);
        let far = (dx * dx + dy * dy).sqrt().max(0.001);
        let speed = far.min(0.022);
        let sway = 0.8 * self.turn.sin() * speed;
        self.links[0] = Point {
            x: head.x + dx / far * speed - dy / far * sway,
            y: head.y + dy / far * speed + dx / far * sway,
        };

        for i in 1..self.links.len() {
            let (front, own) = (self.links[i - 1], self.links[i]);
            let (dx, dy) = (own.x - front.x, own.y - front.y);
            let far = (dx * dx + dy * dy).sqrt();
            if far > GAP {
                self.links[i] = Point { x: front.x + dx / far * GAP, y: front.y + dy / far * GAP };
            }
        }
    }

    fn thickness(i: usize) -> f32 {
        let along = i as f32 / LINKS as f32;
        if i < 4 { 0.05 + 0.006 * i as f32 } else { 0.07 * (1.0 - along * along) + 0.012 }
    }
}

struct Picture {
    corners: Vec<f32>,
    stretch: f32,
}

impl Picture {
    fn triangle(&mut self, all: [Point; 3], color: Color) {
        for at in all {
            self.corners.extend_from_slice(&[at.x * self.stretch, at.y, color[0], color[1], color[2]]);
        }
    }

    fn disc(&mut self, center: Point, size: f32, sides: usize, first: f32, color: Color) {
        let on_edge = |i: usize| {
            let angle = first + std::f32::consts::TAU * i as f32 / sides as f32;
            Point { x: center.x + size * angle.cos(), y: center.y + size * angle.sin() }
        };
        for i in 0..sides {
            self.triangle([center, on_edge(i), on_edge(i + 1)], color);
        }
    }

    fn snake(&mut self, snake: &Snake) {
        for i in (0..LINKS).rev() {
            let rattle = i + 7 > LINKS;
            let size = if rattle { 0.03 - 0.002 * (i + 7 - LINKS) as f32 } else { Snake::thickness(i) };
            self.disc(snake.links[i], size, SIDES, 0.0, INK);
            if rattle {
                self.disc(snake.links[i], size * 0.55, SIDES, 0.0, YELLOW);
            }
        }
        for i in (6..LINKS - 9).step_by(5) {
            let (own, next) = (snake.links[i], snake.links[i + 1]);
            let along = (next.y - own.y).atan2(next.x - own.x);
            self.disc(own, Snake::thickness(i) * 0.62, 4, along, YELLOW);
            self.disc(own, Snake::thickness(i) * 0.28, 4, along, INK);
        }
        let (head, neck) = (snake.links[0], snake.links[2]);
        let (dx, dy) = (head.x - neck.x, head.y - neck.y);
        let far = (dx * dx + dy * dy).sqrt().max(0.001);
        let (dx, dy) = (dx / far, dy / far);
        for side in [-0.024, 0.024] {
            let eye = Point { x: head.x + 0.02 * dx - side * dy, y: head.y + 0.02 * dy + side * dx };
            self.disc(eye, 0.011, SIDES, 0.0, YELLOW);
        }
    }
}

/// Where the snake goes when nobody holds the mouse: along an eight.
fn wander(frame: u32) -> Point {
    let t = frame as f32 * 0.02;
    Point { x: 1.1 * t.sin(), y: 0.6 * (2.0 * t).sin() }
}

fn write_picture(screen: &Screen, file: &str) -> std::io::Result<()> {
    let (width, height) = (width(screen), height(screen));
    let mut pixels = vec![0u8; (4 * width * height) as usize];
    if !picture(screen, &mut pixels) {
        return Err(std::io::Error::other("there is no picture"));
    }
    let mut out = format!("P6\n{width} {height}\n255\n").into_bytes();
    for pixel in pixels.chunks_exact(4) {
        out.extend_from_slice(&pixel[..3]);
    }
    std::fs::File::create(file)?.write_all(&out)
}

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let last: Option<u32> = if args.len() == 4 && args[1] == "--frames" { args[2].parse().ok() } else { None };
    let mut screen = open("A snake in Guizo", 960, 640);
    let mut snake = Snake::new();
    let mut frame = 0;

    while step(&mut screen) {
        if frame == 0 {
            print_adapter(&screen);
        }
        let stretch = height(&screen) as f32 / width(&screen) as f32;
        let mouse = Point { x: mouse_x(&screen) / stretch, y: mouse_y(&screen) };
        let alone = last.is_some() || (mouse.x == 0.0 && mouse.y == 0.0);
        snake.crawl(if alone { wander(frame) } else { mouse });

        let mut picture = Picture { corners: Vec::new(), stretch };
        let far = 1.0 / stretch;
        let low = [Point { x: -far, y: -1.0 }, Point { x: far, y: -1.0 }, Point { x: far, y: 1.0 }];
        picture.triangle(low, YELLOW);
        picture.triangle([low[0], low[2], Point { x: -far, y: 1.0 }], YELLOW);
        picture.snake(&snake);
        paint(&mut screen, &picture.corners);

        frame += 1;
        if Some(frame) == last {
            write_picture(&screen, &args[3])?;
            println!("{frame} frames, the last of {} triangles", picture.corners.len() / 15);
            break;
        }
    }
    Ok(())
}
