# Design

- Apply the DRY and one-responsibility conventions of `AGENTS.md` to all code written: reuse what the project already has (component, composable, Rust module, CSS rule or variable, test helper of `src/tests/app.js` and `src/tests/program.js`) before writing new code.
- Before writing code, design the contracts (inputs, outputs, errors), the interfaces (IPC commands, composables, component props and events, Rust functions) and the file tree, write them in the chat as `AGENTS.md` requires for any validation, and wait for the user's validation. A small fix that adds no file, interface or contract skips this step.
- These principles apply to the code being written: they never justify refactoring existing code beyond the request and the extractions `AGENTS.md` already requires.
