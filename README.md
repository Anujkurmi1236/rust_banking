# Rust Banking

## Run

Set these environment variables before starting the server:

- `DATABASE_URL`: PostgreSQL connection string.
- `JWT_SECRET`: secret used to sign authentication tokens (at least 32 bytes).
- `JWT_EXPIRY_HOURS`: positive integer token lifetime in hours.

Then run:

```sh
cargo run
```

The application runs database migrations at startup and listens on
`127.0.0.1:8080`.