### Changed

- With `--release`, four or more square roots or divisions of doubles that are alike and don't need each other are worked out in pairs in a loop, even when they start from what the turn before left. They also come first in the turn, so that the next one starts while the first still runs. An n-body program of 20 million steps takes 16 percent less time, and a loop with eight roots a third of the time. No result changes.
