---
title: "Choose Colors for Every Terminal"
description: Detect color support and fall back when a terminal does not support 24-bit color.
sidebar:
  order: 3
  label: Choosing Colors
---

[`Color::Rgb`] needs a terminal that supports 24-bit color, also called truecolor. Other terminals
may show the wrong colors. This recipe picks a theme when the app starts, based on what the terminal
is likely to support.

:::tip[TLDR]

If named colors such as `Color::Blue` are enough for your app, use them and skip detection. They
work almost everywhere and follow the user's terminal theme.

If you want RGB colors, detect support once at startup and have a fallback ready.

:::

## Define a theme for each level

Keep styles in one place, so that the rest of the app doesn't need to know which colors are in use.
See [Styling Text](/recipes/render/style-text/) for how `Style` and `Color` work.

```rust
{{#include @code/recipes/how-to-choose-colors/src/lib.rs:theme}}
```

The theme without colors marks the selected row with `Modifier::REVERSED`. Without that, the
selection would disappear along with its background color.

You can also write only the RGB theme and convert it. The top row here is the themes above, and the
bottom row is an automatic conversion of the RGB theme:

![Four hand-picked themes above automatic conversions to 256 and 16 colors. The 256-color conversion
is close to the RGB theme. In the 16-color conversion, the purple selection is cyan and the orange
title is yellow.](./choose-colors-themes.png)

Conversion to 256 colors usually stays close to the original. With only 16 colors, the nearest match
can be a different hue, so check the result and pick important colors by hand.

## Choose a library

| Library             | Reports                           | Converts colors | Handles `NO_COLOR` |
| ------------------- | --------------------------------- | --------------- | ------------------ |
| [`supports-color`]  | Color level                       | No              | Yes                |
| [`detect-terminal`] | Color level and terminal identity | No              | No                 |
| [`termprofile`]     | Color level                       | Yes             | Yes                |

- Use **`supports-color`** for a small check that follows common environment variables, when you
  have your own fallback colors.
- Use **`detect-terminal`** when you have your own fallback colors and also want to know which
  terminal is running, or need to tell "unknown" apart from "no color". It is written by a Ratatui
  maintainer.
- Use **`termprofile`** when you want to write one RGB theme and have it converted, or want to ask
  the terminal directly instead of relying on environment variables. It is written by [aschey], a
  Ratatui contributor.

Each example below converts the detected level into the `Theme` from the previous section. `run`
draws the app with that theme.

### supports-color

```shell
cargo add supports-color
```

```rust
use supports_color::{ColorLevel, Stream};

{{#include @code/recipes/how-to-choose-colors/src/lib.rs:supports-color}}

{{#include @code/recipes/how-to-choose-colors/src/bin/supports-color.rs:main}}
```

`None` covers several cases: `NO_COLOR` is set, the output isn't a terminal, or no color support was
found.

### detect-terminal

```shell
cargo add detect-terminal
```

```rust
use detect_terminal::ColorSupport;

{{#include @code/recipes/how-to-choose-colors/src/lib.rs:detect-terminal}}

{{#include @code/recipes/how-to-choose-colors/src/bin/detect-terminal.rs:main}}
```

`Unknown` is a common result, including for a plain `TERM=xterm-256color`. The app has to choose
what it means. Most terminal emulators support 256 colors, so that is a reasonable default. It's
still a guess, so [let users override it](#let-users-override-the-result), for example in your app's
config file.

### termprofile

Converting Ratatui styles needs two features:

```shell
cargo add termprofile --features convert,ratatui
```

Instead of choosing between themes, convert each style in the RGB theme with `adapt_style`:

```rust
use termprofile::{DetectorSettings, TermProfile};

{{#include @code/recipes/how-to-choose-colors/src/lib.rs:termprofile}}

{{#include @code/recipes/how-to-choose-colors/src/bin/termprofile.rs:main}}
```

The profiles are ordered, so `profile <= TermProfile::NoColor` also covers output that isn't a
terminal.

On Windows, also enable the `windows-version` feature. It uses the version of Windows to detect
color support, as the usual environment variables are often missing there.

#### Replace a converted color

With 16 colors, the conversion turns the purple selection cyan. Use [`ProfileColor`] to pick that
color yourself and leave the other levels to the conversion:

```rust
{{#include @code/recipes/how-to-choose-colors/src/lib.rs:override}}
```

Then use `selected: selected_style(profile)` in the theme above.

#### Ask the terminal

Enable the `query-detect` feature to ask the terminal whether it supports truecolor. This helps over
SSH, which usually passes on `TERM` but not `COLORTERM`:

```rust
{{#include @code/recipes/how-to-choose-colors/src/bin/termprofile-query.rs:main}}
```

The query reads the terminal's reply, so run it before Ratatui starts and before anything else reads
input. If the terminal doesn't answer, or the app is running inside tmux or Screen, `termprofile`
uses the environment variables as before.

## Let users override the result

Detection is a guess. Variables can be missing over SSH, or left over from another terminal inside
tmux, and the libraries don't always agree. A `--color` option is a good general way to let users
correct it. Many command line tools, including [Cargo], accept `auto`, `always` and `never`. Keep
those values, and add one for each level:

| Option              | Theme                                   |
| ------------------- | --------------------------------------- |
| `--color=auto`      | The detected one (default)              |
| `--color=always`    | The detected one, but always with color |
| `--color=never`     | `Theme::NO_COLOR`                       |
| `--color=truecolor` | `Theme::TRUE_COLOR`                     |
| `--color=256`       | `Theme::ANSI_256`                       |
| `--color=16`        | `Theme::ANSI_16`                        |

`always` skips the checks that turn color off: `NO_COLOR` and whether the output is a terminal. It
doesn't say how many colors to use, so keep the detected level if there is one. `supports-color` and
`termprofile` include those checks in their result, so if they report no color, fall back to a theme
such as `Theme::ANSI_256`.

For `auto`, check the stream that you draw to. An app that draws to stderr so that its stdout can be
piped should pass stderr to the library.

Add the same setting to your config file if you have one, so that users don't have to repeat it.
Check the option first, then the config file, then [`NO_COLOR`], and only then the detected value.

Ratatui's default Crossterm backend also checks `NO_COLOR` itself, and leaves out colors when it is
set to any non-empty value. This has two effects:

- If your styles still contain colors, text can lose modifiers such as bold and reversed wherever
  the color changes. Use a theme with no colors at all to avoid this.
- If the user asks for color with `--color` or the config file, call [`force_color_output(true)`] so
  that Crossterm doesn't remove it.

## Test each theme

You don't need an old terminal to check your fallbacks. A truecolor terminal can display the 256 and
16 color themes too. Run your app with each value of `--color`, which works the same way with every
library.

Two of the libraries can also force a level with the `FORCE_COLOR` environment variable. There is no
shared definition of its values: [force-color.org] only says that a non-empty value turns color on.
This table shows what these two libraries do, not a standard:

| Level     | `supports-color` | `termprofile`           |
| --------- | ---------------- | ----------------------- |
| 16 colors | `FORCE_COLOR=1`  | `FORCE_COLOR=ansi16`    |
| 256       | `FORCE_COLOR=2`  | `FORCE_COLOR=ansi256`   |
| Truecolor | `FORCE_COLOR=3`  | `FORCE_COLOR=truecolor` |

The values aren't interchangeable, and other tools may read them differently, so set the variable
only for the command you are testing.

Finally, run with `NO_COLOR=1` to check that the app is still usable without color. Unset
`FORCE_COLOR` first, because the libraries disagree on which of the two wins.

Full source for this article is available at
<https://github.com/ratatui/ratatui-website/tree/main/code/recipes/how-to-choose-colors>

[Cargo]: https://doc.rust-lang.org/cargo/commands/cargo.html#option-cargo---color
[aschey]: https://github.com/aschey
[`Color::Rgb`]: https://docs.rs/ratatui/latest/ratatui/style/enum.Color.html#variant.Rgb
[`detect-terminal`]: https://docs.rs/detect-terminal
[force-color.org]: https://force-color.org/
[`force_color_output(true)`]:
  https://docs.rs/crossterm/latest/crossterm/style/fn.force_color_output.html
[`NO_COLOR`]: https://no-color.org/
[`ProfileColor`]: https://docs.rs/termprofile/latest/termprofile/struct.ProfileColor.html
[`supports-color`]: https://docs.rs/supports-color
[`termprofile`]: https://docs.rs/termprofile
