### Fixed

- A file that came with a download could run while `verify.sh` checked it: through another spelling of a folder in `PATH`, through a link, or through settings for Cargo beside the download. It refuses these now. By Rishi Jindal.
- `verify.sh` looks for Bash 5 before it builds AnTT, and builds AnTT on a Mac without link-time optimization, which took more than 8 GiB of memory. By Rishi Jindal.
