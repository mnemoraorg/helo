---
description: "Helo Separation of Concerns principle. Apply when organizing files, packages, modules, classes, functions, refactoring boundaries, or deciding where new behavior belongs."
trigger: model_decision
---

# Separation of Concerns

- Separate code by responsibility and reason to change, not by technical symmetry or file count.
- Keep composition at explicit boundaries: `main.py` and package `__init__.py` files in the Python service; `main.rs`, `lib.rs`, and module `mod.rs` files in the Rust API. Feature entrypoints own domain composition.
- Keep implementation details close to the owner that uses them. Do not create one file for every tiny private helper unless the helper is shared, independently meaningful, or the owner file is becoming difficult to understand.
- Split a file when it mixes independent responsibilities or has multiple reasons to change. Do not split merely because a file contains several small cohesive functions, and do not wrap a single cohesive file in a directory for symmetry.
- Within a crate or package, loose root files are the backbone (entrypoint, composition, cross-cutting contracts); directories are areas containing multiple related files. A file earns a directory when it actually has multiple files' worth of one responsibility or mixes responsibilities that change for different reasons.
- Keep public interfaces stable while reorganizing internals. Callers should depend on narrow package-level interfaces rather than deep implementation paths where practical; reorganizing internals must not force import changes on callers.
- Follow the established ownership boundaries for the area being changed; do not move transport, runtime wiring, business logic, configuration, persistence, or shared utilities into each other merely for convenience.
- Do not create empty abstraction layers, directories, interfaces, or factories for hypothetical future use. Add them when a real responsibility or second implementation requires them.
- When introducing a new boundary, name it after the responsibility it owns and keep the registration or composition path obvious.

Examples: `ext/middleware/request_context.py` owns the request-context middleware implementation in the Python service, while `ext/middleware/__init__.py` owns registration. In the Rust API, `src/error/mod.rs` owns the error taxonomy (what can go wrong) while `src/error/response.rs` owns HTTP rendering (how errors look on the wire); callers use `crate::error::AppError` regardless of how `error/` is internally organized. Conversely, a private validation sanitizer used only by one exception handler should stay in that handler's file until it becomes shared or independently meaningful.
