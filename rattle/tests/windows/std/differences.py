# Copyright 2026 Guizo project
# SPDX-License-Identifier: Apache-2.0

# What compare.py needs to know of the programs of the standard library that start other programs. Their tests were written for
# Linux, and came after the 59 that upstream ran on Windows. ../library/src/command.rt tests `Command` as Windows has it.
# As KEY: (CATEGORY, WHY). A program that is here and passes is an error, so the table does not outlive its reasons.
KNOWN = {
    "system_commands__commands": ("by design", "it prints the wait statuses of Linux, with their signals. Windows has exit codes alone"),
    "system_commands_refused__commands_refused": ("test", "it starts /bin/true, echo and true, which Windows does not have"),
    "system_process__process": ("test", "it starts /bin/sh, echo and env, which Windows does not have"),
    "system_redirects__redirects": ("test", "it starts /bin/sh, which Windows does not have"),
}
