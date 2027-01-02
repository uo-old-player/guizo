// Both compilers see this loop. Convert coordinates before the clock starts.
use std::io::{self, Write};
use std::time::Instant;

pub fn measure<T: Copy>(point: impl Fn(i64, i64) -> T, predicate: impl Fn([T; 4]) -> u8) {
    let mut cases = Vec::new();
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let mut numbers = line.split_whitespace().map(|x| x.parse::<i64>().unwrap());
        let mut next = || point(numbers.next().unwrap(), numbers.next().unwrap());
        cases.push([next(), next(), next(), next()]);
    }

    let mut answers = vec![0; cases.len()];
    let start = Instant::now();
    for (answer, &points) in answers.iter_mut().zip(&cases) {
        *answer = predicate(points);
    }
    let elapsed = start.elapsed().as_nanos();
    println!("{elapsed}");
    io::stdout().write_all(&answers).unwrap();
}
