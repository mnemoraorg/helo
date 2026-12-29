---
description: "Helo Separation of Concerns principle. Apply when organizing files, packages, modules, classes, functions, refactoring boundaries, or deciding where new behavior belongs."
trigger: model_decision
---

# Separation of Concerns

- Separate code by responsibility and reason to change, not by technical symmetry or file count.
- Keep composition at explicit boundaries: `main.py` for application composition, package `__init__.py` files for package-level registration or exports, and feature entrypoints for domain composition.
- Keep implementation details close to the owner that uses them. Do not create one file for every tiny private helper unless the helper is shared, independently meaningful, or the owner file is becoming difficult to understand.
- Split a file when it mixes independent responsibilities, has multiple reasons to change, or hides important behavior behind unrelated code. Do not split merely because a file contains several small cohesive functions.
- Keep public interfaces stable while reorganizing internals. Callers should depend on narrow package-level interfaces rather than deep implementation paths where practical.
- Follow the established ownership boundaries for the area being changed; do not move transport, runtime wiring, business logic, configuration, persistence, or shared utilities into each other merely for convenience.
- Do not create empty abstraction layers, directories, interfaces, or factories for hypothetical future use. Add them when a real responsibility or second implementation requires them.
- When introducing a new boundary, name it after the responsibility it owns and keep the registration or composition path obvious.

Example: `ext/middleware/request_context.py` owns the request-context middleware implementation, while `ext/middleware/__init__.py` owns registration. Conversely, a private validation sanitizer used only by the validation exception handler should stay in `ext/exceptions/validation.py` until it becomes shared or independently meaningful.
