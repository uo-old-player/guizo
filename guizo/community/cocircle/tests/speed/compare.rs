mod timing;

use robust::{incircle, orient2d, Coord};
use timing::measure;

fn main() {
    let point = |x, y| Coord { x: x as f64, y: y as f64 };
    match std::env::args().nth(1).unwrap().as_str() {
        "turn" => measure(point, |[a, b, c, _]| sign(orient2d(a, b, c))),
        "circle" => measure(point, |[a, b, c, d]| sign(incircle(a, b, c, d))),
        _ => panic!("unknown predicate"),
    }
}

fn sign(value: f64) -> u8 {
    if value < 0.0 {
        0
    } else if value == 0.0 {
        1
    } else {
        2
    }
}
