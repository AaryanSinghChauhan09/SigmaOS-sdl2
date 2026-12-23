# SigmaOS-sdl2

SDL2 hardware-accelerated windowing and input layer for SigmaOS

## Overview
- **Category**: `platform`
- **Repository**: [AaryanSinghChauhan09/SigmaOS-sdl2](https://github.com/AaryanSinghChauhan09/SigmaOS-sdl2)
- **License**: GPL-3.0-or-later
- **Release Model**: Rolling release (`0.1.0`, no release tags)

## Architecture & Principles
- `#![forbid(unsafe_code)]` enforced
- Structured error handling via `thiserror`
- Deterministic Arrange-Act-Assert unit tests
- Environment-variable configuration only (no hardcoded credentials)

## Commands

```sh
usage: sigmaos-sdl2 <command> [args]
commands:
  info                        detected SDL2 runtime
  env                         SDL hint environment exports
  launch <app> [args...]      run an SDL2 application
  config [args...]            run sdl2-config
```

Run `sigmaos-sdl2` with no arguments for usage.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
