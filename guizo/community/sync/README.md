# rattle-sync

Zero-`unsafe` lock-free concurrency and resilience primitives built purely on `std::sync::atomic` for Rattle (`x86_64-linux`, Bazel `9.3.1`).

## Features

- **`AtomicMpmcQueue`**: Vyukov sequence-turnstile lock-free bounded multi-producer / multi-consumer queue for `u64` tokens/handles.
- **`AtomicSemaphore` & `SemaphorePermit`**: CAS-backed concurrency limiter with RAII permit release on drop.
- **`CancellationToken`**: Cooperative shareable (`Arc`-backed) hierarchical cancellation signal.
- **`AtomicSeqCell`**: Optimistic version-stamped atomic snapshot cell.
- **`AtomicCircuitBreaker`**: Lock-free `Closed -> Open -> HalfOpen` fault-isolation state machine.
