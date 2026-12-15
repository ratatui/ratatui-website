---
title: Colors (RGB)
description: Rendering a full RGB color gradient.
---

Demonstrates the available RGB
[`Color`](https://docs.rs/ratatui/0.30.2/ratatui/style/enum.Color.html) options. These can be used
in any style field. Uses a half block technique to render two square-ish pixels in the space of a
single rectangular terminal cell. Source
[main.rs](https://github.com/ratatui/ratatui/blob/ratatui-v0.30.2/examples/apps/colors-rgb/src/main.rs).

This example needs a terminal that supports 24-bit color (truecolor), and may look wrong in others.
See [Choose Colors for Every Terminal](/recipes/render/choose-colors/) for how to support both in
your own app.

```shell title=run example
git clone https://github.com/ratatui/ratatui.git --branch ratatui-v0.30.2 --depth 1
cd ratatui
cargo run -p colors-rgb
```

<!-- TODO update this to use the mov file -->

![colors_rgb](https://github.com/ratatui/ratatui/blob/images/examples/colors-rgb.gif?raw=true)

```rust title=main.rs
{{ #include @code/examples/ratatui-examples/examples/colors_rgb.rs }}
```
