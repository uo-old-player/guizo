# Trying again, a limit on calls, and a pool of connections

A service that is busy says no for a while. `retry` has the three things that a good client of it needs, for the tasks of [`runtime`](../runtime/README.md). Tested, not proved.

```rust
use retry::{again, random_seed, Failure, Policy};

let policy = Policy::new(5, Duration::from_millis(200)).within(Duration::from_secs(30));
let page = again(&policy, random_seed(), async |attempt| match ask().await {
    Ok(answer) if answer.status == 503 => Err(Failure::After("busy", answer.retry_after)),
    Ok(answer) => Ok(answer.body),
    Err(_) => Err(Failure::Again("no answer")),
})
.await?;
```

[examples/flaky.rs](examples/flaky.rs) uses all three, in simulated time:

```sh
guizo/stack/build.sh guizo/stack/retry/examples/flaky.rs flaky retry runtime
./flaky
```

```text
task 3: answered by call 3
task 1: answered by call 6
task 4: answered by call 9
task 5: answered by call 12
task 6: answered by call 15
task 2: answered by call 18
18 calls in 5.6 s
```

## Trying again

- **The waits double** from the first one that you give, up to 30 seconds or `longest`. Each is drawn from zero to the whole of it, so that clients that failed together do not come back together.
- **`within` is one limit of time** for all tries. No try starts after it. A try that runs is not cut short: put `runtime::timeout` around what it does.
- **What the other side asks for is kept.** With `Failure::After` the wait is never shorter than asked, and a longer one than the policy allows ends the tries at once.
- **You say what may be tried again.** `Failure::Never` ends the tries: use it for a wrong password, and for a payment that may have gone through.
- `again_blocking` does the same in a program without tasks. `Waits` has no clock at all, for a loop of your own.

## A limit on calls

`Limit::new(5, Duration::from_secs(1), 10)` is five calls a second, of which ten may come at once. `Limiter::take` says yes, or how long to wait. `reserve` takes a turn that comes later, in the order of asking. The rate is exact: three calls a second are three after a year too, because no third of a second is rounded.

`Limiters` keeps one limit for each key, such as an address. It remembers as many keys as you allow. When all of them are in use, a new one gets `Take::Full`, so strangers with many names can't fill the memory, but they can keep new names out for a while.

## A pool

`Pool::get` gives a connection that is at rest, or makes one. It goes back when it is dropped, or not, after `discard`. In use and at rest together there are never more than `most`. The others wait in line, and each of them for `wait` at most. A connection that rested for longer than `rest` is dropped, and not used again.

The pool is for the tasks of one thread. It does not ask whether a connection still works, so a call on an old one can fail: `Failure::Again` after `discard` makes a new one.

## How it was tested

The clock of the tests is simulated, so an hour of waits takes no time. Two tests of the pool run [in every order that the tasks can take](../runtime/README.md#tests-in-every-order): four tasks for two connections, and a task that stops waiting as its turn comes. The limiter agrees with a bucket counted drop by drop, in 60,000 calls with rates drawn from a seed.

## Where it comes from

The doubling with a longest wait is that of [`jobs`](../jobs/src/queue.rs), by the contributors of Open Rattle. One limit of time for all tries, exact rates and a limit on the keys are ideas of [Blood](https://github.com/anomalyco/blood), at commit `63a0c19c18d48c8789183b847d10446208451af2`, under MIT. No code of it was taken.
