# A window

A rattlesnake that follows the mouse. The snake is written in Guizo. The window is made by [`winit`](https://crates.io/crates/winit), and [`wgpu`](https://crates.io/crates/wgpu) paints in it with the graphics card.

![A black rattlesnake with yellow diamonds on a yellow background](picture.svg)

```sh
git clone --depth 1 https://github.com/guizo-project/guizo ~/guizo-checkout
cd ~/guizo-checkout/guizo/examples/window
~/guizo-checkout/guizo/cargo/cargo-guizo run
```

It needs [an installation of Guizo](../../toolchain/README.md), Python 3.11, Cargo, and a Linux with a screen. The first build takes a few minutes, since Cargo builds some 250 crates. The next ones take seconds.

## How the two languages meet

`winit` and `wgpu` are in Rust, and the compiler of Guizo can't build them. So [`screen`](screen/src/lib.rs) is a library of Cargo that `rustc` builds, and the program says what it calls:

```rust
#[rust_path = "screen"]
unsafe extern "Rust" {
    type Screen: Drop;

    #[rust_name = "Screen::open"]
    safe fn open(title: &str, width: u32, height: u32) -> Screen;
    #[rust_name = "Screen::paint"]
    safe fn paint(screen: &mut Screen, corners: &[f32]);
}
```

One word in [`Rattle.json`](Rattle.json) names the folder: `"rust": "screen"`. [The page of `cargo guizo`](../../cargo/README.md#libraries-in-rust) says what can cross between the two.

## Without a screen

This paints 200 frames, writes the last one to a file, and ends. [A workflow](../../../.github/workflows/crates.yml) does it with a screen that is not there and a graphics card made of software:

```sh
xvfb-run ./target/debug/window --frames 200 snake.ppm
```

Nothing here is proved: `rustc` built half of it, and no proof covers that half.
