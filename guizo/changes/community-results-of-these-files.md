### Fixed

- `guizo/community/take.py` leaves the folders as they were when a source or a patch fails, and writes over no change that it does not know.
- The page of the community shows a result only for the files that were measured, and names the compiler. `take.py --record` records a run, and `take.py --check` runs with the other checks.
