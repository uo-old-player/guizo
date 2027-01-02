# Changelog

All notable changes to opus are recorded here. Versions follow [Semantic Versioning](https://semver.org).

## [0.2.0] - 2026-12-29

### Changed

- `OpusPacer::start` and `OpusPacer::is_due` follow the clock of the machine, so a loop needs no counter. `start_at` and `is_due_at` take the time, for simulations and tests.
- The `play` example runs on discord.rt v0.4.0, which joins end-to-end encrypted calls. The call has its own thread, and the file starts when the call is ready for audio.

### Fixed

- The `play` example keeps the speed of the file. Its loop counted 20 ms for a turn that took over 200, so the audio came out in pieces.

## [0.1.0] - 2026-12-29

### Added

- `OggOpusReader`, which reads an Ogg Opus file or stream and gives each Opus packet with its length in samples.
- Ogg pages and packets: checksums, packets that cross pages, resynchronization after damaged data, several streams in one file and chained streams.
- The `OpusHead` and `OpusTags` headers, with channel mapping and comments.
- Mode, bandwidth, channels, frame count and samples of an Opus packet.
- `OpusPacer`, which says when the next packet is due.
- The `inspect` example, which prints every packet of a file, and the `play` example, a discord.rt bot that plays a file in a voice channel.
- A check in every build that compares the packets with FFmpeg's on files made by libopus.

[0.2.0]: https://github.com/discordRT/opus/releases/tag/v0.2.0
[0.1.0]: https://github.com/discordRT/opus/releases/tag/v0.1.0