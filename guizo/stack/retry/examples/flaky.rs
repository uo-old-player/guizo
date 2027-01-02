// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Six tasks ask a service that fails two times out of three. They share two connections, and make five calls a second
//! at most. The time is simulated, so the program ends at once and prints the same each time.

use retry::{again, Config, Failure, Limit, Limiter, Policy, Pool};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

/// A stand-in for a connection.
struct Connection {
    calls: Rc<Cell<u32>>,
}

impl Connection {
    async fn ask(&mut self) -> Result<u32, String> {
        runtime::sleep(Duration::from_millis(80)).await;
        let call = self.calls.get() + 1;
        self.calls.set(call);
        if call % 3 == 0 { Ok(call) } else { Err("503 Service Unavailable".to_string()) }
    }
}

async fn all() {
    let began = runtime::now();
    let calls = Rc::new(Cell::new(0));
    let limit = Limit::new(5, Duration::from_secs(1), 1).expect("a rate that makes sense");
    let limiter = Rc::new(RefCell::new(Limiter::new(limit, began)));
    let pool = Pool::new(Config { most: 2, wait: Duration::from_secs(30), rest: Duration::from_secs(60) });
    let policy = Policy::new(9, Duration::from_millis(200)).within(Duration::from_secs(60));
    let mut tasks = Vec::new();
    for name in 1..=6 {
        let (calls, limiter, pool) = (calls.clone(), limiter.clone(), pool.clone());
        tasks.push(runtime::spawn(async move {
            let said = again(&policy, name, async |_| {
                let turn = limiter.borrow_mut().reserve(runtime::now(), 1, Duration::from_secs(30));
                runtime::sleep(turn.map_err(|_| Failure::Again("too many calls".to_string()))?).await;
                let mut connection = pool
                    .get(async || Ok::<_, String>(Connection { calls: calls.clone() }))
                    .await
                    .map_err(|error| Failure::Again(error.to_string()))?;
                connection.ask().await.map_err(Failure::Again)
            })
            .await;
            match said {
                Ok(call) => println!("task {name}: answered by call {call}"),
                Err(error) => println!("task {name}: {error}"),
            }
        }));
    }
    for task in tasks {
        let _ = task.await;
    }
    println!("{} calls in {:.1} s", calls.get(), (runtime::now() - began).as_secs_f64());
}

fn main() {
    if let Err(stopped) = runtime::simulate::simulate(1, all()) {
        eprintln!("flaky: {stopped:?}");
        std::process::exit(1);
    }
}
