### Fixed

- In the text of a contract that a macro writes, an argument such as `_1` is a name again, and is refused. The correction that let `0b1010`, `0o17` and `0x_ff` through, which came with the core of Open Rattle, read it as the number 1. xWuWux found that by reading the change (issue 113).
