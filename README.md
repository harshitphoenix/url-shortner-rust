# url-shortener

A small, modular URL shortener in Rust.

## Architecture

Layered with clear seams:

```
src/
  main.rs          # composition root — wires config, repo, service, router
  lib.rs           # module map
  config.rs        # runtime config from env
  domain.rs        # core types (ShortLink)
  error.rs         # AppError + IntoResponse mapping
  repository/      # storage trait + in-memory impl (swap-in point)
    mod.rs
    in_memory.rs
  service.rs       # business logic (validation, code gen)
  api/             # HTTP layer
    mod.rs         # router
    dto.rs         # request/response shapes
    handlers.rs    # axum handlers
```

Patterns used: **Repository** (storage abstraction), **Dependency Injection**
(service holds `Arc<dyn ShortLinkRepository>`), **Layered architecture**
(api → service → repository), and a single **Composition Root** in `main.rs`.

## Run

```bash
cargo run
```

Env (all optional): `APP_HOST`, `APP_PORT`, `APP_BASE_URL`,
`APP_CODE_LENGTH` (4–16, default 7), `APP_MAX_URL_LENGTH` (default 2048).

## API

- `POST /shorten` — `{ "url": "https://example.com" }` → `201 { code, short_url, target_url }`
- `GET /:code` — `302` redirect to target
- `GET /health` — liveness

## Security notes

- URL is validated with the `url` crate; only `http`/`https` schemes accepted.
- Length-bounded input prevents oversized payloads.
- Path codes are constrained to ASCII alphanumerics before lookup.
- Internal errors never leak details to clients (mapped to generic JSON).
- No secrets, no shell-outs, no dynamic eval.

## Swap storage

Implement `ShortLinkRepository` (see `src/repository/mod.rs`) and inject the
new type in `main.rs`. The service and HTTP layers are unchanged.
