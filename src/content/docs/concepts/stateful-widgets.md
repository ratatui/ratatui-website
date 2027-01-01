---
title: Stateful Widgets
description: Where widget state lives and why it can survive a redraw.
---

A terminal UI typically redraws its widgets on every frame. That doesn't mean the application should
forget which row is selected or where a list was scrolled. A [`StatefulWidget`] separates the value
that describes what to draw from the state that needs to live between frames.

## Keep state in the caller

The [List example](/examples/widgets/list/) creates a [`ListState`] once, before the draw loop. Each
call to `draw` borrows the same state mutably. The event handler changes the selection between
draws, without needing to retain the previous `List` value.

```rust
{{ #include @code/examples/ratatui-examples/examples/list.rs:27:40 }}
```

The render function builds a fresh [`List`] and gives the frame a mutable reference to the existing
state. The list can adjust the scroll offset to keep the selected item in view, for example after
the terminal is resized. That adjustment is still available on the next draw because the caller owns
the state.

```rust
{{ #include @code/examples/ratatui-examples/examples/list.rs:63:72 }}
```

Creating a new `ListState` inside `render_list` would reset both the selection and the offset on
every draw. When drawing more than one interactive list, keep a separate `ListState` for each list
that should scroll and select independently.

## Compare borrowing with external state

These are different choices about which value owns the state:

- `impl Widget for &MyWidget` consumes a shared reference, not the widget. Use it to draw a stored
  widget without changing its fields.
- `impl Widget for &mut MyWidget` consumes a mutable reference. The widget can update its own fields
  while drawing, and those changes last as long as you keep that widget value.
- `impl StatefulWidget for MyWidget` takes an additional `&mut Self::State`. You can replace the
  widget value without replacing that state. This is useful when rebuilding the widget from fresh
  data or styling each frame.

You don't need an unstable feature for any of these forms. The separate
[reference traits](/concepts/widgets/#widgetref-and-statefulwidgetref), `WidgetRef` and
`StatefulWidgetRef`, are feature-gated and aren't required to implement `Widget` on a reference.

[`StatefulWidget`]: https://docs.rs/ratatui/latest/ratatui/widgets/trait.StatefulWidget.html
[`ListState`]: https://docs.rs/ratatui/latest/ratatui/widgets/struct.ListState.html
[`List`]: https://docs.rs/ratatui/latest/ratatui/widgets/struct.List.html
