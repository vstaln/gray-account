<p align="center">
  <img src="assets/gray-logo.svg" alt="gray" width="96">
</p>
<h1 align="center">gray-account</h1>
<p align="center">Sign in to the gray registry.</p>
<p align="center">
  <a href="https://github.com/vstaln/gray-account/blob/main/LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-blue.svg"></a>
  <img alt="gray plugin" src="https://img.shields.io/badge/gray-plugin-7aa2f7.svg">
  <img alt="rust" src="https://img.shields.io/badge/built%20with-rust-orange.svg">
</p>

Account login for [gray](https://github.com/vstaln/gray): exchanges an
enrollment code from [gray.alignment.id](https://gray.alignment.id/account) for
a registry token, and answers `whoami` and `logout`.

Building and publishing plugins moved to
[gray-plugin-dev](https://github.com/vstaln/gray-plugin-dev) in 0.7.0. Install it
with `gray plugin install plugin-dev`. Every `gray account <new|check|build|
release|publish>` is now `gray plugin-dev maker <the same>`, and `/maker` works there
as before. Your login is shared, so you stay signed in.

## Install

```sh
cargo install --git https://github.com/vstaln/gray-account --locked
gray plugin install account
```

`gray plugin install account` finds `gray-account` on `PATH` and registers
it in `~/.gray/plugins/lock.json`.

## Usage

In the gray REPL:

```
/login <code>
/whoami
/logout
```

In a shell:

```sh
gray account login [code]
gray account whoami
gray account logout
```

Mint a login code at <https://gray.alignment.id/account> — sign in with
GitHub, Google, or Discord and choose "Generate CLI login code" (it expires
in 5 minutes).

## The token

Exchanged tokens are written to `~/.gray/registry-token.json`, mode `0600`,
via an atomic rename — the same file older gray builds wrote, so an existing
login keeps working after installing the plugin.

`GRAY_REGISTRY_URL` overrides the registry base URL (default
`https://gray.alignment.id/api`) for pointing at a local backend.

Honest note: nothing in gray currently gates functionality on an account —
the token only names you on registry calls.

---
Part of the [gray](https://github.com/vstaln/gray) plugin ecosystem —
the open-source AI agent harness. <https://gray.alignment.id>
