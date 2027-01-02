# opus

## About

opus is a [Rattle][rattle] library for [Opus][opus-codec] audio. It reads Ogg Opus files packet by packet, so a [discord.rt][discord-rt] bot can play them in a voice channel. Every build compares its packets with FFmpeg's on files made by libopus. Today it reads; encoding and decoding audio come next.

## Modules

- `reader` ([source][reader-source]) - Reads an Ogg Opus file or stream and gives each Opus packet with its length in samples
- `ogg` ([source][ogg-source]) - Ogg pages and packets: checksums, packets that cross pages, resynchronization and several streams in one file
- `header` ([source][header-source]) - The `OpusHead` and `OpusTags` headers: channels, pre-skip, gain, channel mapping and comments
- `packet` ([source][packet-source]) - What an Opus packet says about itself: mode, bandwidth, channels, frames and samples
- `pacer` ([source][pacer-source]) - When to send the next packet so audio plays at its real speed

## Installation

Name the library and its version in your `MODULE.bazel`. Bazel downloads it from GitHub:

```starlark
bazel_dep(name = "opus_rt")
git_override(
    module_name = "opus_rt",
    remote = "https://github.com/discordRT/opus.git",
    tag = "v0.2.0",
)
```

Then add `"@opus_rt"` to the `deps` of your `rattle_binary`. The [Kickstart][kickstart] shows how to set up Rattle and a bot project.

## Example usage

Read every packet of a file:

```rust
use opus::{OggOpusReader, OggOpusStep};

let mut reader = OggOpusReader::from_bytes(bytes.as_slice());
loop {
    match reader.next_packet() {
        Ok(OggOpusStep::Packet(packet)) => {
            println!("{} samples in {} bytes", packet.samples(), packet.data().len());
        }
        Ok(OggOpusStep::NeedData) => break,
        Ok(OggOpusStep::End) => break,
        Err(_) => break,
    }
}
```

A stream that arrives in pieces works the same way: call `feed` with each piece, read packets until `NeedData`, and call `finish` at the end.

The [`play`][play-source] example is a bot that joins a voice channel, sends each packet to discord.rt with the pacer and leaves when the file ends:

```sh
DISCORD_TOKEN=your-token DISCORD_GUILD_ID=your-server DISCORD_CHANNEL_ID=your-voice-channel DISCORD_AUDIO_FILE=/path/to/song.opus bazel run //examples/play
```

The [`inspect`][inspect-source] example prints every packet of a file. To turn any audio file into Ogg Opus:

```sh
ffmpeg -i song.mp3 -c:a libopus -b:a 96k song.opus
```

## Links

- [discord.rt][discord-rt]
- [Kickstart][kickstart]
- [discord.rt Discord server][discord]
- [Opus codec][opus-codec]
- [RFC 7845, Ogg encapsulation for Opus][rfc7845]
- [Rattle][rattle]
- [Releases][releases]

## Contributing

Please read through the discord.rt [contribution guidelines][contributing] before starting a pull request. Bug reports, documentation and tests are as welcome as code. A file that the reader gets wrong is the most useful bug report: attach it to an [issue][issues].

## Help

If something in the library is unclear or is not working for you, join our [Discord server][discord] or open an [issue][issues].

[rattle]: https://github.com/anthropics/rattle
[opus-codec]: https://opus-codec.org
[rfc7845]: https://www.rfc-editor.org/rfc/rfc7845
[discord-rt]: https://github.com/discordRT/discord.rt
[kickstart]: https://github.com/discordRT/discord.rt/blob/main/docs/KICKSTART.md
[contributing]: https://github.com/discordRT/discord.rt/blob/main/CONTRIBUTING.md
[discord]: https://discord.gg/dnyfmZaqFa
[releases]: https://github.com/discordRT/opus/releases
[issues]: https://github.com/discordRT/opus/issues
[reader-source]: src/all/reader.rt
[ogg-source]: src/all/ogg.rt
[header-source]: src/all/header.rt
[packet-source]: src/all/packet.rt
[pacer-source]: src/all/pacer.rt
[play-source]: examples/play/src/main.rt
[inspect-source]: examples/inspect/src/main.rt