# Harbour CRM

Follow **Laravel Rust for PHP Developers** and build Harbour CRM one chapter at a time. The example uses the MIT-licensed Laravel Rust application skeleton v0.3.0 and pins the framework crate to v0.3.0.

## Run locally

Install Rust via rustup, Git, and Node 24.11 or later in the Node 24 line. Run these commands from the repository root in a POSIX shell.

```sh
cp -n .env.example .env
mkdir -p storage/app
npm ci
npm run build
cargo run --locked -- key:generate
cargo run --locked -- migrate
cargo run --locked
```

Open http://localhost:8000. Use the key command once per new local environment. Keep your existing key when reusing a database or session. Rust tests initialise a separate in-memory SQLite database. Run them with `cargo test --locked`.

Browse the tags named `v0.3.0-chapter-01`, `v0.3.0-chapter-02`, and onwards. Start with the previous chapter, make your changes on your own branch, and use the next tag to compare your solution. Use a fresh clone and SQLite database when going back to an earlier checkpoint.

## Use the CRM

Starting at chapter 07, run `cargo run --locked -- db:seed` and visit `/login`. The local fixture accounts are `editor@example.test` and `viewer@example.test`. Both use `harbour-local-demo`.

Starting at chapter 13, queue a contact export from the Contacts page. On the same SQLite database, run `cargo run --locked -- queue:work --stop-when-empty`. Refresh Contacts and download the snapshot. The course uses one local worker and a limit of 500 contacts per export.

## Rehearse a cutover

Chapter 14 includes two synthetic fixtures and a Python 3 comparator. The fixture uses normalised email as its identity key and compares names. A real cutover needs a domain-specific comparison of stable IDs, associations and write ownership.

```sh
python3 exercises/cutover/reconcile.py exercises/cutover/php-contacts.csv exercises/cutover/rust-contacts.json
cargo build --release --locked
./target/release/laravel-rust-crm migrate
./target/release/laravel-rust-crm
```

The completed rehearsal also includes `php-feed.json` and `feed.py`. Capture `/crm/contacts.json` from the signed-in release app as `exercises/cutover/rust-feed.json`, then run `python3 exercises/cutover/feed.py check`. It checks the first page’s fields, order and contents against the PHP fixture.

The lab selects a saved response via `exercises/cutover/active-source`. Write `php` or `rust` into that file and run `python3 exercises/cutover/feed.py show` to print the selected response. The fixture models the current PHP read path.

This is a teaching application. Run these steps with local fixture data. The release binary still needs the built UI assets, templates and runtime configuration available in the project directory.
