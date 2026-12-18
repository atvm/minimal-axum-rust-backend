# Taskr

A tiny task-tracking REST API written in Rust as a learning project, using
[axum](https://github.com/tokio-rs/axum).

## Endpoints

| Method | Path         | Description                    |
|--------|--------------|--------------------------------|
| GET    | `/`          | Root ("Taskr is alive")        |
| GET    | `/health`    | Health check                   |
| GET    | `/tasks`     | List all tasks                 |
| POST   | `/tasks`     | Create a task                  |
| GET    | `/tasks/{id}` | Get a single task             |
| PATCH  | `/tasks/{id}` | Update a task (partial)       |
| DELETE | `/tasks/{id}` | Delete a task                 |

## Running

```sh
cargo run
# server listens on http://localhost:3000
```

## Testing

Open [requests.http](requests.http) and fire the requests with the
[REST Client](https://marketplace.visualstudio.com/items?itemName=humao.rest-client)
VS Code extension (or the JetBrains built-in HTTP client).

## Credits

Based on this axum tutorial video: <https://youtu.be/iPNEhKMIqNg>

I did **not** copy its code exactly — a few deliberate edits of my own:

- Tasks are stored in a `HashMap<u32, Task>` instead of a `Vec<Task>`, since
  lookups/updates/deletes by id are O(1) instead of O(n).
- The `health` and `root` handlers live inside `handlers/mod.rs` to keep the
  module cleaner instead of a separate file for two tiny functions.
