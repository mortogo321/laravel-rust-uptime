# Laravel Rust Uptime

An uptime monitor with incident escalation, built as a proof of concept on [Laravel for Rust](https://laravel.com/rust/docs) 0.1.4 with an Inertia, React, and [Flux](https://fluxui.dev/react/docs/installation) frontend.

It checks HTTP endpoints on a schedule, opens an incident when a monitor goes down, and keeps escalating by email until someone acknowledges it. Pages update live over WebSockets.

## Features

- **Monitors**: HTTP checks with a per-monitor interval, timeout, and failure threshold. Pause a monitor, or run a check on demand.
- **Scheduled checks**: the scheduler queues due checks every 10 seconds, and queue workers run them. Check history is pruned after 30 days.
- **Incidents**: once a monitor fails its threshold of consecutive checks, it goes down and an incident opens. When the monitor recovers, the incident resolves and the owner gets a recovery email with the downtime.
- **Escalation**: every incident runs a durable [workflow](https://laravel.com/rust/docs/workflows). It emails the owner, then escalates up to three levels, waiting the monitor's *escalate after* minutes before each, to the monitor's escalation email (or the owner), until the incident is acknowledged or resolved.
- **Acknowledgement** from the dashboard or the API.
- **Live updates**: monitor changes broadcast on private channels through Reverb, so open pages refresh on their own.
- **JSON API** authenticated with a per-user token.
- **Tracing**: OpenTelemetry traces, exported to Jaeger in the Docker setup.

The moving parts live in `src/jobs/check_monitor.rs` (the check), `src/workflows/escalate_incident.rs` (escalation), `src/listeners/mod.rs` (starting and stopping it), and `src/console/mod.rs` (the schedule).

## Running with Docker

You only need Docker. The `app` profile in `docker-compose.yml` builds the image and runs the whole stack:

| Service | Runs | Purpose |
| --- | --- | --- |
| `migrate` | `migrate --force` | Migrates the database and exits. The services below start once it succeeds. |
| `app` | the web server | http://localhost:8000 (change the port with `APP_PORT`) |
| `worker` | `queue:work` | Runs checks, escalation workflows, emails, and broadcasts |
| `scheduler` | `schedule:work` | Queues due checks and prunes old data |
| `reverb` | `reverb:start` | WebSocket server on port 8080 (`FORWARD_REVERB_PORT`) |
| `postgres`, `redis`, `jaeger` | | Postgres on 5432, Redis on 6380, and the Jaeger UI at http://localhost:16686 |

Create your `.env` file and generate an application key. The first run builds the image, which takes a few minutes:

```shell
cp .env.example .env
docker compose --profile app run --rm --no-deps app key:generate --show
```

Set `APP_KEY` in `.env` to the key it prints, then start everything:

```shell
docker compose --profile app up -d
```

Open http://localhost:8000, register, and add a monitor. With `MAIL_MAILER=log`, emails are written to the worker's log: `docker compose logs -f worker`.

The containers read `.env`, but compose overrides the database, Redis, Reverb, and tracing settings so they reach the other services. Reverb uses local credentials unless you set `REVERB_APP_ID`, `REVERB_APP_KEY`, and `REVERB_APP_SECRET` in `.env`. The key is also built into the frontend bundle, so rebuild with `docker compose --profile app up -d --build` after changing it. `reverb:start` is meant for local use: in production, point the `REVERB_*` variables at a managed Reverb server instead.

## Local development

You'll need [Rust](https://rustup.rs), [Node.js](https://nodejs.org), and the [Laravel CLI](https://laravel.com/rust/docs/installation) (or use `cargo run -- <command>` in place of `laravel <command>`). Start Postgres, Redis, and Jaeger, then set up the application:

```shell
docker compose up -d
npm install
cp .env.example .env
laravel key:generate
laravel migrate
laravel dev
```

`laravel dev` runs the server, a queue worker, and Vite, but not the scheduler. Run it in another terminal so monitors get checked:

```shell
laravel schedule:work
```

For live updates, set `BROADCAST_CONNECTION=reverb` and the three `REVERB_APP_*` variables in `.env`, then run `laravel reverb:start` too. To send traces to Jaeger, set `OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4318`.

## Testing

Tests need Postgres and Redis from `docker compose up -d`. Each test runs against its own copy of the `DATABASE_URL` database:

```shell
cargo test
cargo clippy --all-targets -- -D warnings
npm run types:check
npm run check
```

CI runs the same checks, then builds the Docker image and smoke-tests the `app` profile.

## API

Create a token on the **API token** page, then send it as a bearer token. Requests are limited to 60 a minute.

| Method | Path | Purpose |
| --- | --- | --- |
| `GET` | `/api/monitors` | List your monitors |
| `GET` | `/api/monitors/{id}` | Show a monitor |
| `POST` | `/api/incidents/{id}/acknowledgement` | Acknowledge an incident, which stops its escalation |

```shell
curl -H "Authorization: Bearer $TOKEN" http://localhost:8000/api/monitors
```

## License

Built from the Laravel for Rust starter kit and released under the [MIT license](LICENSE.md).
