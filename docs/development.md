# Development

```sh
make build   # cargo build --workspace
make test    # cargo test --workspace
make lint    # cargo clippy --workspace --all-targets -- -D warnings
make fmt     # cargo fmt --all
make check   # fmt + lint + test
```

## Workspace layout

- **`crates/sigit-si-api`**: a standalone, typed Rust client for the siGit Si
  JSON API. No CLI dependencies (clap, dialoguer, and so on), so any Rust
  project that wants to talk to siGit Si can use it.
- **`crates/cli`**: the `si` binary: command parsing, terminal rendering, git
  remote resolution, and credential storage, built on top of `sigit-si-api`.

Issues, code search, and reading or opening pull requests have no REST surface
for a user's token on siGit Si yet. They're served over the same MCP JSON-RPC
endpoint the AI agent uses. Merging a pull request is REST.
`sigit-si-api` speaks that transport internally; it's not visible at the call
site.

Open pull requests against `development`.
