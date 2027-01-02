# The Guizo part of this repository

Everything the fork adds lives here, in `.github/`, and in the community files at the root. The rest of the tree is the core that Guizo is built on: Rattle, as [Open Rattle](https://github.com/openrattleorg/rattle) has it, with [what this project changed](docs/DIVERGENCES.md). The [page at the root](../README.md) and those of `rattle/` and `antt/` speak of that core.

<!-- A list, because a table of these cells is wider than a phone. Each item starts with: Path. -->

- **[learn/](learn/README.md)**<br>Eight short lessons for people who have never written a proof
- **[AGENTS.md](AGENTS.md)**<br>Rules for anyone, human or agent, who changes this repository
- **[docs/](docs/PROJECT_CHARTER.md)**<br>Charter, status, roadmap, decisions, policies
- **[docs/GUARANTEES.md](docs/GUARANTEES.md)**<br>What is proved, tested, taken on trust and known to be false, on one page
- **[docs/QUESTIONS.md](docs/QUESTIONS.md)**<br>Short answers to doubts, and how to check the claims yourself
- **[docs/inventory/](docs/inventory/README.md)**<br>Evidence based inventory of the base language
- **[docs/research/](docs/RESEARCH.md)**<br>Research notes on other projects
- **[registry/upstreams.toml](registry/upstreams.toml)**<br>Machine readable list of the projects that Guizo follows
- **[registry/policy.toml](registry/policy.toml)**<br>The upstream base and every declared divergence from it
- **[registry/snapshots/latest.json](registry/snapshots/latest.json)**<br>State of every tracked repository at the last review
- **[tools/](tools/run.py)**<br>Checks: registry, provenance guard, leak scan, links, upstream watch, reading list
- **[ci/](ci/antt-build.sh)**<br>Scripts that continuous integration runs: AnTT build, smoke test, bootstrap probe
- **[examples/](examples/installments/README.md)**<br>A program of the fork's own, with its contract, its proof and a version with a mistake
- **[programs/](programs/README.md)**<br>The project's tools in its own language, each with its contract, its proof and versions with a mistake
- **[repairs/](repairs/README.md)**<br>Broken programs to repair, to measure whether an agent keeps what a program promises
- **[site/](site/README.md)**<br>The pages at <https://guizo-lang.org/>, with the checker of the fork and that of the base in the reader's browser

Start with [docs/STATUS.md](docs/STATUS.md).
