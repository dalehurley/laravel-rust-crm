# Harbour CRM

Follow **Laravel Rust for PHP Developers** and build Harbour CRM one chapter at a time. The example uses the MIT-licensed Laravel Rust application skeleton v0.1.2 and pins the framework crate to v0.1.3.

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

Browse the tags named `chapter-01`, `chapter-02`, and onwards. Start with the previous chapter, make your changes on your own branch, and use the next tag to compare your solution. Use a fresh clone and SQLite database when going back to an earlier checkpoint.
