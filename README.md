![Laravel Rust Clarity](banners/laravel-rust-clarity.png)

# Laravel Rust Clarity

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-clarity?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-clarity/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-clarity/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-clarity/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-clarity?style=flat-square)](LICENSE.md)

[Microsoft Clarity](https://clarity.microsoft.com) tracking script for [Laravel for Rust](https://laravel.com/rust), with the project ID stored in the database: change it without a deploy.

Rust port of [jeffersongoncalves/laravel-clarity](https://github.com/jeffersongoncalves/laravel-clarity). The settings live in the same `settings` rows (group `clarity`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-clarity = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

Store the project ID:

```rust
use laravel_rust_clarity::ClaritySettings;

laravel_rust_settings::save(&ClaritySettings { project_id: Some("abc123".into()) }).await?;
```

Render the script in your layout's `<head>`:

```rust
let clarity = laravel_rust_clarity::render().await?; // "" without a valid project ID
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

| Setting | Default | Meaning |
|---|---|---|
| `project_id` | `None` | Clarity project ID (Settings > Setup). Letters and digits only; anything else renders nothing. |

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
