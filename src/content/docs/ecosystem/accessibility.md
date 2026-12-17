---
title: Accessibility
description: >-
  Accessibility in terminal applications built with Ratatui, current experiments and related
  projects.
sidebar:
  order: 6
---

Ratatui helps you render a terminal interface, but accessibility also depends on how an application
communicates its meaning and interaction to assistive technology. This page summarizes the current
work and points to projects exploring the problem.

## Why this takes application work

Ratatui is an [immediate mode rendering](/concepts/rendering/) library. It writes styled characters
into terminal cells; it does not retain a tree of controls with names, roles, focus, selection, and
values. Those semantics belong to each application's state and interaction model, so they cannot
reliably be recovered from the rendered cells alone.

Making a TUI accessible therefore means exposing a semantic view of the application alongside its
usual terminal rendering. The application needs to describe useful elements and update that view as
focus, selection, and other state changes. A screen reader or another accessibility client can then
navigate and announce the interface.

Support also depends on the platform and the route from the application to assistive technology.
Terminal emulators do not generally expose a TUI's controls as an accessibility tree. A library may
need to publish that tree through an operating system accessibility API directly, and the available
APIs and integration requirements differ across platforms.

## Related projects and tools

- [AccessKit](https://accesskit.dev/) provides a platform-independent model for describing
  accessibility trees. It is used by the Ratatui accessibility prototype below.
- [AT-SPI](https://gnome.pages.gitlab.gnome.org/at-spi2-core/devel-docs/) is the Linux accessibility
  infrastructure used to expose application semantics to clients such as screen readers.
- [Orca](https://orca.gnome.org/) is a free, open-source screen reader for Linux. It was used to
  validate the Ratatui proof of concept.
- [Accerciser](https://gitlab.gnome.org/GNOME/accerciser) lets developers inspect the AT-SPI tree
  exposed by an application.
- [xa11y](https://github.com/xa11y/xa11y) is a library for finding and driving the controls that
  desktop applications expose through the accessibility APIs on Linux, macOS, and Windows. It can be
  used for end-to-end tests.
- The [Ratatui accessibility discussion](https://github.com/ratatui/ratatui/discussions/2888) and
  [experimental AT-SPI pull request](https://github.com/ratatui/ratatui/pull/2739) describe an
  application-defined semantic tree published through AccessKit to Linux AT-SPI. The author reported
  testing it with Orca, including focus and selection updates. The prototype is Linux-only, remains
  experimental, and is not built into Ratatui. Windows and macOS are not covered.

Some TUIs also offer a non-interactive or simplified text mode. That can help with particular
workflows, but it is a separate design choice from exposing interactive controls and state to a
screen reader.

## molerat

[molerat](https://github.com/orhun/molerat) is an accessibility and agent interface for Rust UI
applications, with first-class Ratatui integration. Applications describe a semantic UI and can
expose it through AT-SPI on Unix; the project also offers an MCP integration for agent clients.

<video controls src="https://github.com/orhun/molerat/raw/refs/heads/main/assets/molerat-demo-with-intro.mp4"></video>

Read [Introducing Molerat](https://blog.orhun.dev/introducing-molerat/) or see its
[documentation](https://docs.rs/molerat/) and [repository](https://github.com/orhun/molerat) for
current setup details and platform support.
