# An async runtime on one thread

The library `runtime` runs tasks that wait: for a clock, for a socket, a pipe or a program, for each other, or for another thread. It is a port of the runtime of [Open Rattle](https://github.com/openrattleorg/rattle/tree/a0582d826dd6f805ca2345c12ac156852eceab3c/stack/runtime). This project added UDP and Unix sockets, waiting on any descriptor, programs under a limit, the macro `select!` and the proof of one part.

It is EXPERIMENTAL. **The runtime is tested, and it is not proved.** Only its queue, and the counts that tell an old task from a new one, are proved, and [what the scheduler promises](#what-the-scheduler-promises) says what that leaves open.

```rust
use runtime::{block_on, select, sleep_until, spawn};

select! {
    _ = &mut stop => return,
    _ = sleep_until(next_ping) => next_ping = ping(&socket).await,
    received = socket.recv(&mut buffer) => handle(received),
}
```

[examples/reconnect](examples/reconnect/main.rs) is a whole program: a worker talks to a server over UDP, both on one thread. The server isn't there at first, comes, goes without a word, and comes back. While nobody answers, the worker waits twice as long before each new try.

## What is in it

<!-- A list, because a table of these cells is wider than a phone. Each item starts with: Module. -->

- **`executor`**<br>**What it has:** `block_on`, `spawn`, `yield_now`, and handles that wait for a task or abort it<br>**Who wrote it:** noler-projects
- **`future`**<br>**What it has:** `join`, `join_all`, `select` and `select_all`<br>**Who wrote it:** willchristophersander, AlxcBTW
- **`time`**<br>**What it has:** `sleep`, `sleep_until` and `timeout` · **Who wrote it:** noler-projects
- **`reactor`**<br>**What it has:** One `poll` for the next clock, every socket and a wake from another thread<br>**Who wrote it:** noler-projects, Alec Fritsch
- **`net`**<br>**What it has:** `TcpListener` and `TcpStream`<br>**Who wrote it:** noler-projects, AlxcBTW, Alec Fritsch
- **`net/udp`**<br>**What it has:** `UdpSocket`: `bind`, `connect`, `send`, `send_to`, `recv`, `recv_from`<br>**Who wrote it:** This project
- **`net/unix`**<br>**What it has:** `UnixListener` and `UnixStream`, with the functions of the TCP ones. Unix only<br>**Who wrote it:** This project, after `net`
- **`fd`**<br>**What it has:** `AsyncFd`: `readable` and `writable` for any descriptor, such as the one of `Signals`. Unix only<br>**Who wrote it:** This project
- **`process`**<br>**What it has:** `run`, a program under a limit of time and of output, and `Child`, whose streams and end a task can wait for. Linux only<br>**Who wrote it:** This project
- **`simulate`**<br>**What it has:** `simulate`, `every_order` and `replay`: tests in simulated time, with an order from a seed or in every order there is<br>**Who wrote it:** This project
- **`branches`**<br>**What it has:** `select!`, for any number of futures of different kinds<br>**Who wrote it:** This project
- **`ready`**<br>**What it has:** The queue of the executor and the count of the tasks of each place, taken out of `executor`<br>**Who wrote it:** This project, after noler-projects

The names are those of the commits of the origin. Each file that comes from there says so, and [changes.patch](changes.patch) has all that differs. [take.py](take.py) writes the files again from the origin and that patch.

The library is in the Rust dialect, so rustc builds the same sources.

## Tests in every order

Two tasks that work on the same thing can be right in one order and wrong in another. A test that runs them once sees one order. `every_order` runs them once for each order there is, and tells you the one that breaks your promise:

```rust
use runtime::simulate::{every_order, replay, Orders};
use runtime::{spawn, yield_now};

async fn both_count() -> u32 {
    let count = Rc::new(Cell::new(0));
    let add = |count: Rc<Cell<u32>>| async move {
        let read = count.get();
        yield_now().await; // Another task may write here.
        count.set(read + 1);
    };
    let (one, two) = (spawn(add(count.clone())), spawn(add(count.clone())));
    let _ = (one.await, two.await);
    count.get()
}

if let Orders::Broken(broken) = every_order(10_000, || async { both_count().await == 2 }) {
    // The same order, as often as you like, until you see why.
    assert_eq!(replay(&broken.order, both_count()), Ok(1));
}
```

`Orders::Every(runs)` means that the promise held in every order. `Orders::Part(runs)` means that there are more orders than the limit let it try. The number of orders grows fast, so keep the tasks of such a test small. For larger ones `simulate(seed, future)` runs one order, and the same seed gives the same one again. Tasks that all wait for each other give `Stopped::Stuck`, and the test does not hang.

The time is simulated too. When every task waits, the clock jumps to the next deadline, so a test with a `sleep` of a day ends at once. Ask for the time with `runtime::now`, not with `Instant::now`, which is that of the system.

These are all the orders of tasks on one thread, which give way only where they wait. A simulated run has no sockets and no other threads. It is a test, and no proof: it speaks of the inputs that you gave it.

The simulated clock is an idea that [Blood](https://github.com/anomalyco/blood) has in its tests, and going through every order is one of [loom](https://github.com/tokio-rs/loom). No code of either is here.

## Programs

`run` gives the status and the output of a program, or says which limit it passed. The program that passed one is killed and waited for. The programs that it started are not.

```rust
use runtime::process::{run, RunError};

match run(Command::new("git").arg("log"), Duration::from_secs(10), 1 << 20).await {
    Ok(output) => show(&output.stdout),
    Err(RunError::TimedOut | RunError::TooMuchOutput) => give_up(),
    Err(RunError::Io(error)) => report(error),
}
```

No proof covers `std::process`, so a program that uses `process` is built with `--unproved`. [guizo/programs.rs](guizo/programs.rs) is a program that uses it, and `Signals` too. Each pipe of a child has a thread of its own, since the `std` of this compiler gives no descriptor for it. The end of a child is a descriptor that the reactor waits on.

## What ran

| Compiler | Tests of the origin | Tests that we added | Tests of `process` | The programs |
|---|---|---|---|---|
| Rattle, of the published version of this project | 26 of 27 pass | 20 of 20 pass | Not built | Both print what they should |
| rustc 1.100.1 | 27 of 27 pass | 20 of 20 pass | 8 of 8 pass | The example prints what it should |

Those that we added are about UDP, `select!`, `fd` and Unix sockets. The tests of `process` run with rustc only: they start programs, and the tests are not built with `--unproved`. With this compiler, [guizo/programs.rs](guizo/programs.rs) has their cases. All of this is tested, not proved.

That was [run 52208858147](https://github.com/guizo-lang/guizo/actions/runs/52208858147) on 2026-12-28, on x86-64 Linux, with v0.1.0-alpha.6 of the compiler ([record](../../measurements/async-run-52208858147.json), MEASURED).

One test fails with the compiler of this project. `a_panic_fails_only_its_task` wants a panic to end one task and no other. In a program that Rattle builds, a panic ends the whole process, so `catch_unwind` has nothing to catch. **A task that panics takes the program with it.** Give back an error where another program would rely on this.

[guizo/ci/async.sh](../../ci/async.sh) runs the tests, each in a process of its own, and the example. It asks rustc the same.

## What the scheduler promises

<!-- A list, because a table of these cells is wider than a phone. Each item starts with: Promise. -->

- **A task that is woken gets a turn.**<br>Proved of the queue: `Turns::ask` keeps every turn that waits and puts the new one last, and `Turns::take` gives all of them in that order and leaves none. **Not proved:** that every waker ends in `ask`, and that the executor goes through all that `take` gave.
- A task that has ended or was aborted never runs again, even if an old waker of it is still around.<br>Proved of the counts: once `Places::end` has ended a task, `Places::is_live` says `false` for its turns, whatever tasks come and end after it. **Not proved:** that the executor asks `is_live` before each turn, and calls `end` for each task that ends. `cancel`, `release` and `run` in `executor` are where to read it.
- **A wake that comes just before the executor goes to sleep isn't lost.**<br>Proved of a model, [Wakes.antt](ready/specs/Wakes.antt): whatever the order in which wakers and executor act, if the executor sleeps, a turn waits and every waker is done, then a byte is in the pipe, so `poll` returns. **The model was written by hand, and nothing checks that the code does what it says.** It takes each act as one step that all threads see in the same order.
- **Many wakes before a turn count as one, and one that comes during the turn gives another.**<br>**Not proved**, and no test is about it alone. The flag `queued` of `executor` does it, and the model leaves it out.
- **A task is polled only after something woke it.**<br>**Not proved.** The test `only_the_woken_task_is_polled` counts the polls.

What is not proved rests on the tests and on the reading of the code.

The proofs are in [ready](ready). `ready/src/ready.rt` has the contracts, and the executor uses [src/ready.rs](src/ready.rs), which is the same text without them. The CI compares the two. The runtime itself is built without proofs, so nothing checks that the executor keeps the conditions of these contracts: a place that it asks for or ends is there, and no place has had 2^64 - 1 tasks.

In the same run `guizo prove` accepted these proofs, and refused each of the seven changes in [ready/mistakes](ready/mistakes) for the reason that its file says. [guizo/ci/async-proof.sh](../../ci/async-proof.sh) does this.

Three things stand in the way of proving the rest. The futures are `dyn`, the wakers are shared between threads, and `poll` is a call of Linux whose contract nobody has written here.

## Limits

- **A task that never waits stops all others.** There is one thread. In a loop that always has work, call `yield_now`.
- **In `select!`, the first line that is ready wins at the first look.** Put the stop signal and the clock above a socket that may always have something.
- `TcpStream::connect` uses a thread of its own, since the standard library has no other way.
- `UdpSocket::bind` and `connect` block while they look up a name. Give them an address.
- Only Linux was tried here. The sources have code for Windows and for other Unix systems, and it was not built here.
- Its speed was not measured.
