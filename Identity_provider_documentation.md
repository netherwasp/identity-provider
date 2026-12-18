# Identity provider documentation

Dec 18, 2026 · @netherwasp · reflects `main` at commit `8a6882d` (Dec 18, 2026)

## Overview

The identity provider (IdP) is a Rust service that registers users, hashes their passwords with Argon2id and a server-side pepper, signs ID tokens, and serves its own Angular sign-in pages. It is an early-stage OpenID Connect style provider: registration, login (returning an ID token), client registration and the start of the authorization flow work, while the token exchange and the remaining OIDC endpoints are still to be built.

The repository ([netherwasp/identity-provider](https://github.com/netherwasp/identity-provider)) holds four parts:

- `idp-server`: the Axum HTTP server, PostgreSQL access, key management and JWT signing.
- `api_wasm`: a Rust crate compiled to WebAssembly that the browser uses to call the server (CSRF handling, password pre-hash, request and response shaping).
- `frontend/auth_service`: the Angular app with the login and register pages, built into `idp-server` and served under `/auth/`.
- `frontend/register_service`: a second Angular app, currently the untouched Angular starter template.

**Working today**

- User registration: `POST /api/auth/register` writes to `auth_users` and `user_profile`.
- User login: `POST /api/auth/login` verifies the password and returns an RS256-signed `id_token`.
- Client registration: `GET /register` creates a row in `clients` and returns a `client_id` and `client_secret` (a development helper, see the gaps in API and auth flows).
- Start of the authorization flow: `GET /authorize` checks the `client_id`, parks the request in a short-lived cache and redirects to the login page with `?req=<key>`.
- Discovery document and key set: `/.well-known/openid-configuration` and `/.well-known/jwks.json` are served from files.
- CSRF token issue (`GET /csrf`) and a Postgres-backed session layer.
- Every handler runs its queries in a database transaction (`IdentityPool::transact` and `commit`).
- Automatic creation of the database role, the database and its tables at start-up.
- Generation of signing and encryption keys, a `jwks.json` file and a password pepper.

**Not implemented yet**

- `/token`, `/userinfo`, `/check_session` and `/end_session`: they are listed in `config/discovery.json` but have no routes.
- Authorization codes, PKCE checks and the redirect back to the client's `redirect_uri`.
- The link between `/authorize` and the login page: the Angular app does not read the `req` parameter and does not understand the login response (see API and auth flows).
- The `sessions` table (refresh tokens) is created by the migration but nothing reads or writes it.
- `frontend/register_service` and its `make register` target: nothing serves its build output.

**Stack**

| Layer | Technology |
| --- | --- |
| Server | Rust (edition 2024), Axum 0.8, Tokio |
| Database | PostgreSQL via sqlx 0.9, `tower-sessions` 0.15 with a Postgres store |
| Passwords | Argon2id (argon2 0.6) with a pepper, SHA3-256 pre-hash in the browser |
| Tokens and keys | `josekit`, OpenSSL, JWKS |
| Browser client | Rust compiled with `wasm-pack`, `gloo-net` |
| Frontend | Angular 21, `@openng/optimus-ui`, Tailwind CSS 4 |

## Architecture

API calls reach the server only through the WASM client; the same server hands the built Angular files back to the browser.

```mermaid
flowchart LR
    A[Angular app<br/>auth_service] --> W[WASM client<br/>api_wasm]
    W -->|"HTTP + cookies + X-CSRF-Token"| R[Axum router]
    R --> H[Handlers]
    H --> S[Salter / Signer]
    H --> D[(PostgreSQL)]
    H --> C[TimedCache]
    R -->|"/auth/*"| F[Built Angular files<br/>src/priv/auth_service]
    R -->|"/.well-known/*"| J[discovery.json<br/>jwks.json]
```

A request goes from the Angular app through the WASM client to the Axum router, then to a handler that uses the hashing, signing, cache and database layers. Layers run in this order on every request: CORS, session, CSRF, then the handler.

**Project layout**

| Path | Role |
| --- | --- |
| `idp-server/src/main.rs` | Entry point: CORS, environment, key generation, shared state, router, listener |
| `idp-server/src/server/handlers/` | `csrf.rs`, `registration.rs`, `login.rs`, `authorize.rs`, `client_registration.rs` |
| `idp-server/src/database.rs` | Role and database creation, migration run, `IdentityPool` with `transact()` and `commit()` |
| `idp-server/src/key_manager/` | `KeyWorker` (key files, JWKS, pepper) and the JWK structs |
| `idp-server/src/utilities/` | `Salter` (Argon2id), `Signer` and `TokenSigners` (JWT), `TimedCache`, `env_loader`, random and cookie helpers (`dry.rs`) |
| `idp-server/src/structs.rs` | `ServerState`, request structs and row structs |
| `idp-server/migrations/` | SQL migrations |
| `idp-server/config/` | `database_configuration.json` and `discovery.json` |
| `idp-server/src/priv/` | Built frontend served at `/auth/` (build output, currently committed) |
| `api_wasm/` | The browser API client crate |
| `frontend/auth_service/` | Angular login and register app |
| `frontend/register_service/` | Angular starter template |

**Shared server state** (`ServerState`): CSRF config, the database pool, `TokenSigners` (RS256 and ES256), the `Salter`, and two `TimedCache` instances: `handler_cache` (swept every 20 minutes, used by `/authorize`) and `auth_cache` (swept every 15 minutes, not used yet).

## Getting started

Five steps take a fresh clone to a running server on `http://127.0.0.1:3000`; run every `make` command from the `idp-server` directory, because the server reads its config and the built frontend through relative paths.

**Prerequisites**

- Rust toolchain that supports edition 2024, plus OpenSSL development headers (the `openssl` crate).
- PostgreSQL, with a superuser the server can connect as (the project was developed against 15).
- `wasm-pack` and the `wasm32-unknown-unknown` target.
- Node.js, npm and the Angular CLI.
- Optional: `cargo-watch` for `make server-dev` and `make watch`.

**Steps**

1. Create `idp-server/.env` with the three variables in the Configuration section. `.env` is git-ignored. The README example shows only the two database URLs; `KEY_PATH` is also required.
2. Build the WASM client: `make wasm`. It runs `wasm-pack build --target web` and writes the package into `frontend/auth_service/src/assets/wasm_package`. That folder is not committed, so this step is required before the first Angular build.
3. Build the login app: `make auth`. It runs `ng build --configuration production --base-href /auth/ --deploy-url /auth/` and writes the output to `idp-server/src/priv/auth_service`. Run `npm install` in `frontend/auth_service` first.
4. Start the server: `make server`, or `make server-debug` for `RUST_LOG=debug`.
5. Open `http://127.0.0.1:3000/auth/`.

The repository already contains a built copy of the login app in `src/priv/auth_service`, so steps 2 and 3 are only needed after changing `api_wasm` or `frontend/auth_service`, or after `make clean` or `make run` has deleted `src/priv`.

On first start the server creates the database role and database named in `IDP_ADMIN_URL`, runs the migration, creates the session table and generates the key files; no manual SQL is needed.

**Make targets** (in `idp-server/makefile`)

| Target | What it does |
| --- | --- |
| `wasm` | Build `api_wasm` into the `auth_service` assets |
| `auth` | Build the `auth_service` Angular app into `src/priv/auth_service` |
| `register` | Build the `register_service` app into `src/priv/register_service` (not served by the server) |
| `server`, `server-debug`, `server-dev` | Run the server; with debug logs; with `cargo watch` |
| `run` | `clean`, `wasm`, `auth`, `server` |
| `watch` | `clean`, `wasm`, `auth`, then `cargo watch` ignoring `src/priv` |
| `debug`, `dev` | `wasm`, `auth`, then `server-debug` or `server-dev` |
| `compile` | `wasm` and `auth` only |
| `clean` | Delete `src/priv` |
| `createdb`, `dropdb`, `createuser`, `dropuser`, `psql` | Manual database role and database helpers (`DB_NAME`, `USER`, `PASSWORD`) |
| `setup`, `teardown`, `reset` | Create, drop, or drop and recreate the role and database |

The README still refers to `login_service` and to `src/priv/login_service`; the folders in the repository are `auth_service` and `src/priv/auth_service`, which is what the makefile uses.

The `auth_service` `package.json` lists `@angular/cli` ^22 next to Angular 21 packages (`register_service` uses CLI ^21). If `ng build` reports a version mismatch, bring the CLI and `@angular/build` to the same major version as `@angular/core`.

## Configuration

The server needs three environment variables, one JSON config file and a key directory it fills itself. Everything else, including the listen address, is hard-coded today.

**Environment variables** (read from `idp-server/.env` by `dotenvy`; start-up panics if the file or a variable is missing)

| Variable | Purpose | Example shape |
| --- | --- | --- |
| `SUPER_ADMIN_URL` | Postgres superuser URL, used once at start-up to create the role and database | `postgres://postgres:<secret>@localhost:5432/postgres` |
| `IDP_ADMIN_URL` | Application role and database; the server creates both if missing, then connects with this URL | `postgres://idp_admin:<secret>@localhost:5432/idp_db` |
| `KEY_PATH` | Directory for signing keys, the JWKS file and the pepper | a directory path |
| `RUST_LOG` | Log filter for `tracing` (optional) | `debug` |

**`config/database_configuration.json`** is loaded from `./config/` at start-up; only `migrations_dir` is used by the code (`./migrations`). `host`, `port` and `database` are parsed but the connection comes from `IDP_ADMIN_URL`.

**`config/discovery.json`** is an OpenID Connect discovery document for `http://127.0.0.1:3000`. The server serves it as `/.well-known/openid-configuration`. It lists endpoints, scopes, claims and algorithms that are intended, not all implemented: `/token`, `/userinfo`, `/check_session`, `/end_session` and `service_documentation.html` do not exist yet, and `name` is listed as a claim but never issued.

**Key directory** (`KEY_PATH`). `KeyWorker` creates it on every start and keeps existing keys:

| Path | Contents |
| --- | --- |
| `private/<alg>_<kid>.pem` | Private key for RS256, ES256 and RSA-OAEP-256 |
| `public/<alg>_<kid>.pem` | Matching public key |
| `private/<alg>_<kid>.key` | Random secret for HS256 (32 bytes) and A128KW (16 bytes) |
| `private/pepper.key` | P-256 key; its DER bytes are the Argon2 secret (pepper) |
| `jwks.json` | Public keys as a JWK set, rewritten when the set of `kid` values changes; served as `/.well-known/jwks.json` |

The `kid` is a 44-character base62 string derived from a SHA3-256 hash of the creation time and algorithm. Only the public RS256, RSA-OAEP-256 and ES256 keys go into `jwks.json`. Only RS256 and ES256 are loaded as token signers. Keep the key directory out of version control and back it up: losing `pepper.key` makes every stored password unverifiable.

**CORS** (in `main.rs`): allowed origins are `http://127.0.0.1:3000`, `http://localhost:4200` and `http://127.0.0.1:4200`; methods `GET`, `POST`, `OPTIONS`; credentials allowed; `X-CSRF-Token` is allowed and exposed.

**Hard-coded values to change before deploying**

- Listen address `127.0.0.1:3000` and the CORS origin list in `idp-server/src/main.rs`.
- `HOST_IDP` (`http://127.0.0.1:3000`) in `api_wasm/src/lib.rs`; rebuild the WASM package after changing it. `HOST_AUTH` in the same file is unused.
- The session cookie is created with `with_secure(false)`.
- Access-token lifetime is 900 seconds and the issuer claim is `http://127.0.0.1:3000` in `utilities/signer.rs`; keep it equal to `issuer` in `discovery.json`.
- The discovery document's URLs all use `http://127.0.0.1:3000`.

## Database

The schema lives in one migration, `idp-server/migrations/0001_init.sql`, applied by sqlx at every start. Files must be named `<VERSION>_<DESCRIPTION>.sql`; a file such as `teardown.sql` makes the migrator fail to load.

Start-up runs in this order: connect as the superuser, create the role (with `CREATEDB`) and database if they do not exist, connect as the application role, read `migrations_dir` from the JSON config, run the migrator, then create the session table through `PostgresStore::migrate`. A migration failure is returned as an error and stops the server.

| Table | Columns | Notes |
| --- | --- | --- |
| `clients` | `client_id` (UUID, default `gen_random_uuid()`), `client_name` (unique), `client_secret` | OAuth clients. Written by `GET /register`, read by `GET /authorize`. |
| `auth_users` | `user_id` (UUID, default `gen_random_uuid()`), `username`, `pass_hash` | Credentials. `pass_hash` is the Argon2id PHC string. |
| `user_profile` | `user_id` (FK to `auth_users`, cascade delete), `email`, `email_verified`, `given_name`, `family_name`, `contact` | Claims copied into the ID token at login. Unique index on `lower(email)`. |
| `sessions` | `sessions_id`, `user_id` (FK), `refresh_token` (unique), `expires_at`, `revoked_at`, `created_at` | Reserved for refresh tokens; not used by any handler yet. |

Browser sessions are a separate matter: `tower-sessions` stores them in tables it creates itself, which the migration does not touch.

The migration enables `pgcrypto`, so the application role must be able to create it (a database owner can on PostgreSQL 13 and later; older versions need a superuser). The makefile's `createuser` target gives the role `SUPERUSER`.

**Transactions.** Every handler opens a transaction with `state.database.transact()`, runs its queries on `&mut *tx`, and calls `state.database.commit(tx)` on its success path. Both return a ready-made `500` response if they fail. An early `return` drops `tx` without committing, which rolls it back; this is what keeps a failed profile insert from leaving an orphan `auth_users` row. A transaction holds one pooled connection (the pool has 5), and registration and login keep theirs open while Argon2 or RS256 signing runs.

**Resetting the database**

- `make teardown` drops the database and then the role; `make setup` creates the role and then the database; `make reset` does both in order.
- `make psql` opens a shell as the application role. Override the defaults with `DB_NAME=`, `USER=` and `PASSWORD=`.

**Known gaps in the schema and start-up code**

- `auth_users.username` has no unique constraint; uniqueness is checked by a `SELECT` inside the registration transaction, which does not stop two simultaneous registrations from both succeeding. A unique index in a new migration would close this.
- The `set_updated_at()` function assigns `NEW.update_at`, and no trigger uses it yet.
- The result of the session-table migration is discarded (`let _ =`).

## API and auth flows

The server exposes these routes; error responses from the JSON handlers carry a `type` field the Angular app switches on.

| Route | Request | Responses |
| --- | --- | --- |
| `GET /csrf` | none | `204` with the token in the `X-CSRF-Token` header and the CSRF cookie set; `401` if the token cannot be created |
| `POST /api/auth/register` | JSON: `username`, `password`, `email`, `given_name`, `family_name`, `contact` | `201 {"type":"registered","message":"User Registered Successfully."}`; `409 {"type":"error","message":"Username Already Taken"}` or `"Email Already Registered"`; `500 {"type":"error","message":"Internal Error"}` |
| `POST /api/auth/login` | JSON: `username`, `password` | `200 {"id_token":"<jwt>"}`; `401 {"type":"error","message":"Invalid username or password"}` (wrong password) or `"Internal Error"` (unknown username); `500 {"type":"error","message":"Internal Error"}` |
| `GET /authorize` | query: `response_type`, `client_id`, `redirect_uri`, `scope`, `code_challenge`, `code_challenge_method`, optional `state`, `nonce` | `303` redirect to `/auth/?req=<key>`; `401 {"message":"Unregistered Client"}`; `400` from Axum if a required parameter is missing |
| `GET /register` | none | `201 {"client_id","client_secret"}`; `500 {"type":"error","message":"Internal error"}` |
| `GET /.well-known/openid-configuration` | none | The contents of `config/discovery.json` |
| `GET /.well-known/jwks.json` | none | The contents of `KEY_PATH/jwks.json` |
| `GET /auth/*` | none | Files from `src/priv/auth_service/browser`; unknown paths fall back to `index.html` |

Do not confuse `GET /register` (client registration, server route) with `/auth/register` (the user registration page inside the Angular app).

**Registration flow**

1. The Angular form calls `registration_request(json)` in the WASM package.
2. WASM asks for a CSRF token (`GET /csrf`, cookie included), caches it for 50 minutes and adds it as the `X-CSRF-Token` header.
3. WASM replaces `password` with the base64 (no padding) SHA3-256 digest of the typed password and sends `POST /api/auth/register`.
4. The handler opens a transaction, looks the username up in `auth_users` and returns `409` if it exists.
5. `Salter::hash` hashes the received value with Argon2id, the pepper as secret and a fresh random salt, and returns a PHC string.
6. The handler inserts the row in `auth_users`, then the profile row in `user_profile`, commits, and answers `201`. A duplicate email violates the unique index on `lower(email)`, so the profile insert fails, the transaction is rolled back (no orphan user row) and the handler answers `409` with `Email Already Registered`.
7. WASM returns `{status, body}` to Angular. `ApiState.call()` stores it in a signal and the component's `effect` shows a toast, branching on `status >= 400` and then on `body.type` (`registered`, `logged_in`, `event_message`, `error`).

**Login flow**

1. The login form calls `login_request(json)`, which uses the same CSRF and password pre-hash steps as registration and sends `POST /api/auth/login`.
2. The handler loads the user by username and checks the pre-hashed password with `Salter::verify` against the stored PHC string.
3. A wrong password returns `401` with `Invalid username or password`. An unknown username also returns `401`, but with the message `Internal Error`: the missing row becomes an empty hash that fails to parse, and that error arm shares the status code. A database error on the user lookup panics the request task.
4. On success the handler reads the user's `user_profile` row and builds the claims: `email`, `email_verified`, `given_name`, `family_name`, `contact`, `sub` (the user id) and `auth_time`. `Signer::sign` with RS256 adds `iss`, `iat`, `nbf` and `exp` and returns the token as `id_token`. The transaction is committed after the token is signed.
5. The response has no `type` field, and the Angular login component only acts on `body.type === 'logged_in'`, so a successful login currently shows nothing and the token is dropped. The component has a comment where the redirect back to `/authorize` is meant to go.

**Authorization flow (partly built)**

1. A client registers with `GET /register` and receives a `client_id` and `client_secret`.
2. The client sends the browser to `GET /authorize` with the query parameters above.
3. The handler checks that `client_id` is a UUID present in `clients`, stores the whole query in `handler_cache` under a random key (`generate_ref`) and redirects to `/auth/?req=<key>`.
4. Not built yet: the login page reading `req`, redeeming it from the cache (`TimedCache::redeem` exists but nothing calls it), issuing a code, validating `redirect_uri`, `response_type` and the PKCE parameters, and `/token`.

Gaps in this part:

- `GET /authorize` does not validate `redirect_uri`, `response_type`, `scope` or the PKCE values; it only parses them.
- `GET /register` needs no authentication and changes the database on every call. The `client_secret` it returns is the value stored in `clients.client_secret`, so the secret is kept in plaintext rather than as a hash.
- The login page ignores `req`, although the router preserves query parameters.

**Password handling.** The password is hashed twice: SHA3-256 in the browser so the typed password is not sent as typed, and Argon2id on the server so the stored value cannot be checked without the pepper. Registration uses `Salter::hash` and login uses `Salter::verify`.

**Tokens.** `TokenSigners` loads the RS256 and ES256 key pairs found in the key directory at start-up and sits in the shared server state. `Signer::sign(claims)` adds `iss` (`http://127.0.0.1:3000`), `iat`, `nbf` and `exp` (15 minutes), sets `alg`, `typ` and `kid` in the JWS header, and signs. `Signer::unsign` verifies the signature and rejects expired or not-yet-valid tokens. Only the login handler issues tokens (RS256); no handler verifies them. The ID token has no `aud` or `nonce` claim yet.

**Sessions.** `tower-sessions` with a Postgres store wraps all routes. Handlers receive a `Session` but only log it; nothing is read from or written to it yet.

**CSRF.** `CsrfLayer` is installed and `GET /csrf` issues a token in an HTTP-only cookie (path `/`, one-day lifetime) and the `X-CSRF-Token` header. The WASM client sends the matching header, but no handler extracts the token and calls `verify`, so the check is not enforced yet.

## Security notes and development

The items below describe the code as it stands and should be closed before the server faces a network.

**Security notes**

- The `makefile` contains a database password (`PASSWORD=`) in plain text, and the repository is public. Move it to the environment and rotate it.
- Never commit `KEY_PATH`, `.env` or `pepper.key`. The root `.gitignore` covers `.env` (plus `auth-server/`, `Cargo.lock` and `test.txt`) and `idp-server/.gitignore` covers `src/key_manager/keys/` only, so add the real key directory if it is elsewhere.
- Logging exposes secrets. `main.rs` logs the whole server state at start-up, and the register and login handlers log it on every request. `Salter` derives `Debug` with its `secret` field, so the pepper bytes end up in the logs. Registration also logs usernames and email addresses. Remove these `tracing::info!` calls and the `println!` of the session in `csrf.rs`.
- The session cookie is not marked `Secure`, and the server listens on plain HTTP. Serve it behind TLS and replace the localhost CORS origins with the real front-end origin.
- CSRF tokens are issued but not verified by any handler (see API and auth flows).
- `GET /register` lets anyone create clients and stores their secret unhashed; protect it or remove it before deployment.
- Login uses status `401` for both an unknown user and a wrong password, but the messages differ (`Internal Error` and `Invalid username or password`), which still reveals which usernames exist, and there is no rate limiting.
- The database role, name and password are interpolated into `CREATE USER` and `CREATE DATABASE` statements (`AssertSqlSafe`) from `IDP_ADMIN_URL`; treat that URL as trusted input only, and avoid quotes in the password.
- The WASM client sends cookies with every request (`credentials: include`). Browsers refuse a wildcard CORS origin for such requests, so keep listing exact origins.

**Development workflow**

- Backend only: `cd idp-server && RUST_LOG=debug cargo run`, or `make server-dev` for auto-restart.
- After a change in `api_wasm`, run `make wasm`, then `make auth`; the Angular app imports the generated package from `src/assets/wasm_package`.
- After a change in `frontend/auth_service`, run `make auth` and restart nothing: the server serves files from `src/priv/auth_service/browser` on each request.
- `src/priv` holds build output; `make clean` deletes it.
- To add a table or column, add the next migration file (`0002_<name>.sql`) rather than editing `0001_init.sql` once a database has run it.
- To add a route, create a handler under `src/server/handlers/`, re-export it in `handlers/mod.rs` and register it on the `Router` in `main.rs`. Follow the transaction pattern in the Database section: `transact()` first, queries on `&mut *tx`, `commit(tx)` on the success path.

**Next steps visible in the code and config**

- Make the login response match what the Angular app expects (`type`, `message`), read `req` on the login page, and complete the redirect back to `/authorize`.
- Issue authorization codes, validate `redirect_uri` and PKCE, and add `/token`.
- Add the remaining routes named in `config/discovery.json`, or trim the document to what exists.
- Use the `sessions` table for refresh tokens.
- Add a unique constraint on `auth_users.username` in a new migration and answer a violation with a `409`.
- Store only a hash of each client secret.
- Build out `frontend/register_service`, or remove it and the `register` make target.
