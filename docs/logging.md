# Application logging

AP Mapper writes tracing events to both the console and daily rolling log files.

## Log output

- Console output is written to standard output.
- File output is written to `logs/ap-mapper.YYYY-MM-DD` relative to the application working directory.
- Both outputs use the `RUST_LOG` filter when it is set. The default level is `info`.
- ANSI color codes are disabled in log files.

The application retains the seven newest daily log files. It prunes older files at startup and once per day while running. The `logs/` directory is ignored by Git.

Set a more detailed filter with:

Bash:

```sh
RUST_LOG=debug cargo run
```

PowerShell:

```powershell
$env:RUST_LOG = "debug"
cargo run
```
