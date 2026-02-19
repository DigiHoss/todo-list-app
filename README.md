# todo-list-app

A simple CLI todo list manager in Rust that persists tasks to a JSON file using serde.

Summary

- Interactive CLI to add, view, modify, mark complete, and remove tasks.
- Persists tasks to `tasks.json` using `serde` and `serde_json`.

Features

- Add/View/Modify/Delete tasks.
- Mark tasks as completed.
- Counts uncompleted tasks.

Build

```powershell
cargo build --release
```

Run

```powershell
cargo run --release
```

Data file

- The app saves tasks to `tasks.json` in the project root. That file is committed by default in this repo; you may choose to add it to `.gitignore` if you don't want to commit user data.

Notes / Next steps

- Add unit tests for serialization/deserialization and task operations.
- Add command-line flags for non-interactive operation (e.g., `--add "Buy milk"`).

License

MIT — see LICENSE file.
