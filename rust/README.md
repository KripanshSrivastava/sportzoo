# Sportzoo Rust staging build

The Rust server uses Axum. The browser module in browser/src/lib.rs compiles to WebAssembly. assets/start.js loads the generated wasm-bindgen bridge. No React, Next.js or Node process is required for this build.

## Run

Run from this directory with Rust stable and a linker installed.

```sh
cargo test --locked
cargo run --locked
```

The Windows x64 preview archive includes a debug binary. Extract the folder, run sportzoo.exe there and visit http://127.0.0.1:8080/ or /admin/login. Stop with Ctrl+C. The preview uses public image URLs from the existing Supabase storage bucket. It serves 36 embedded page templates without a database. The login needs ADMIN_PASSWORD and the data editors require Supabase. No credentials are bundled.

## Build

Build with cargo build --release --locked. Keep assets in the working directory. Templates, schema and section data are compiled into the executable. The Dockerfile uses this directory as its context and includes the prebuilt browser module. To rebuild the browser module, use the following from this directory with the matching CLI version.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo build --manifest-path browser/Cargo.toml --locked --release --target wasm32-unknown-unknown
wasm-bindgen browser/target/wasm32-unknown-unknown/release/sportzoo_browser.wasm --target web --out-dir assets/wasm --no-typescript
```

## Host configuration

Inject variables through your host at runtime. The executable does not automatically read .env files. Select the rust directory as the deployment root. A managed Node application entry point has not been tested for Rust executables. Use a host that supports containers or a native Rust server. Do not replace the active site until staging passes.

| Variable | Purpose |
| --- | --- |
| NEXT_PUBLIC_SITE_ENV | Set staging during tests. The production value enables indexability and checks required settings at startup. |
| BIND | Defaults to 127.0.0.1:8080. Docker uses 0.0.0.0:8080. |
| SITE_ORIGIN | Exact external HTTPS origin without trailing slash. Required for non-loopback hosting and production. |
| ADMIN_PASSWORD | Unique password of 12 or more bytes. |
| ADMIN_SESSION_SECRET | Random secret of 32 or more bytes in production. |
| SUPABASE_URL and SUPABASE_SERVICE_ROLE_KEY | Project HTTPS URL and server-only key. New secret keys use the apikey header. Legacy JWT keys also use bearer authorization. Use an isolated staging project for testing. |
| RESEND_API_KEY, RESEND_FROM_EMAIL and LEAD_NOTIFY_EMAIL | Credentials, verified sender and designated recipient. Use a test inbox in staging. |
| LEAD_WEBHOOK_URL | Optional HTTPS webhook for quote requests. |

The admin dashboard uses the original navigation groups and section definitions. Page editing supports drag and drop, ordering buttons, adding, duplicating, hiding and removing sections. Edits to order are saved on drop. Nested list fields use JSON. Uploads require the media bucket and must fit below 10 MiB. Registrations are read-only in admin. A quote requires a successful email or webhook response. Paid registrations record pending status without charging a card.

## Before cutover

- Rotate credentials previously exposed in the screenshot. Replace the runtime values, verify access and revoke the previous keys. Keep them outside Git, images and build contexts.
- Verify the container on your hosting plan with HTTPS and an unchanged Origin header. /healthz checks the process only. The app keeps sessions and limits in memory. Sessions expire in eight hours or on restart. Run one replica. Behind a reverse proxy the immediate peer may share a rate limit across visitors. Configure trusted proxy handling and client limits before public traffic.
- Verify published and hidden content using a staging clone. Check dynamic navigation, category, city, service and event detail layouts, gallery, social embeds, SEO and business details. Several data-backed views use simplified layouts. Public templates reflect a point-in-time copy and may contain earlier business information. The three broken city links were removed from the fallback footer.
- Compare authenticated editors to the production admin. The data editors, media workflow, registration filters, nested fields and URLs differ. Test every create, update and delete on disposable records. The original JSON endpoints are not API-compatible. Validate analytics, email delivery, media uploads, form error states and capacity enforcement. Capacity currently limits one request rather than the aggregate seats sold.
- The browser menu and submenu were tested locally. The database tests use fixtures. No production write or email was performed. The Windows preview is not a Linux deployment artifact. Run a dependency scan and staging acceptance tests before routing traffic.

