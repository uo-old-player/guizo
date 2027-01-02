mod timing;

use cocircle::{Point, Sign};
use rattle_ds::orientation as ds;
use std::cmp::Ordering;
use timing::measure;

fn main() {
    let wide = |x, y| Point { x, y };
    let narrow = |x, y| (i32::try_from(x).unwrap(), i32::try_from(y).unwrap());
    match std::env::args().nth(1).unwrap().as_str() {
        "turn" => measure(wide, |[a, b, c, _]| sign(cocircle::orientation(a, b, c))),
        "circle" => measure(wide, |[a, b, c, d]| sign(cocircle::in_circle(a, b, c, d))),
        "on" => measure(wide, |[a, b, c, _]| cocircle::on_segment(c, a, b) as u8),
        "triangle" => measure(wide, |[a, b, c, d]| cocircle::in_triangle(d, a, b, c) as u8),
        "meet" => measure(wide, |[a, b, c, d]| cocircle::segments_meet(a, b, c, d) as u8),
        "ds-turn" => measure(narrow, |[a, b, c, _]| match ds::orientation(a, b, c) {
            Ordering::Less => 0,
            Ordering::Equal => 1,
            Ordering::Greater => 2,
        }),
        "ds-on" => measure(narrow, |[a, b, c, _]| ds::on_segment(c, a, b) as u8),
        "ds-meet" => measure(narrow, |[a, b, c, d]| ds::segments_meet(a, b, c, d) as u8),
        _ => panic!("unknown predicate"),
    }
}

fn sign(value: Sign) -> u8 {
    match value {
        Sign::Negative => 0,
        Sign::Zero => 1,
        Sign::Positive => 2,
    }
}
