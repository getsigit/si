<p align="center">
  <img src="https://raw.githubusercontent.com/getsigit/si/development/assets/sigit-si.svg" alt="siGit Si" width="96" height="96">
</p>

<h1 align="center">si</h1>

<p align="center"><strong>siGit Si from the terminal.</strong></p>

<p align="center">
  <a href="https://crates.io/crates/sigit-si-cli"><img src="https://img.shields.io/crates/v/sigit-si-cli?style=flat-square&labelColor=15171A&color=FE6D36" alt="Crates.io"></a>
  <a href="https://www.npmjs.com/package/@getsigit/si"><img src="https://img.shields.io/npm/v/@getsigit/si?style=flat-square&labelColor=15171A&color=FE6D36" alt="npm"></a>
  <a href="https://pypi.org/project/sigit-si-cli/"><img src="https://img.shields.io/pypi/v/sigit-si-cli?style=flat-square&labelColor=15171A&color=FE6D36" alt="PyPI"></a>
  <a href="https://www.nuget.org/packages/SiGit.Cli"><img src="https://img.shields.io/nuget/v/SiGit.Cli?style=flat-square&labelColor=15171A&color=FE6D36&label=nuget" alt="NuGet"></a>
  <a href="https://github.com/getsigit/si/releases"><img src="https://img.shields.io/github/v/release/getsigit/si?style=flat-square&labelColor=15171A&color=FE6D36" alt="Release"></a>
  <a href="https://github.com/getsigit/si/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/getsigit/si/ci.yml?style=flat-square&labelColor=15171A&label=ci" alt="CI"></a>
  <a href="https://github.com/getsigit/si/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-FE6D36?style=flat-square&labelColor=15171A" alt="License"></a>
</p>

`si` is the command line interface for [siGit Si](https://sigit.si), the Git forge of Sigit AI. Sign in, manage repositories, review pull requests, triage issues, search code, and drive Cloud Sessions, all from the terminal. It is also an MCP server, so an AI agent can do the same through the same account.

siGit Si's MCP server is built into [siGit Code](https://sigit.si/code), so once you sign in, the coding agent can work with your repositories without extra setup.

MCP Registry name: `mcp-name: si.sigit/cli`

## Install

```sh
cargo install sigit-si-cli
npm install -g @getsigit/si
pipx install sigit-si-cli
```

More ways, including .NET and prebuilt binaries with checksums, are in [docs/install.md](docs/install.md).

## Use it your way

- **In the terminal.** `si auth login`, then `si repo list`, `si pr list`, `si issue create` and the rest. Inside a checkout, `si` infers the repository from the git remote. Add `--json` to any read command for machine-readable output. See [usage](docs/usage.md).
- **In scripts and CI.** `SIGIT_TOKEN` replaces the interactive login, and `si api` reaches any endpoint. See [environments](docs/usage.md#environments).
- **As an MCP server.** `si mcp` serves the same commands to an agent over stdio, with `--read-only` and `--toolsets` to trim what it can do. It is listed in the MCP Registry as `si.sigit/cli`, and there is a [Claude plugin](docs/claude-plugin.md) for the hosted server. See [MCP](docs/mcp.md).

## Docs

[Install](docs/install.md), [usage](docs/usage.md), [MCP](docs/mcp.md), [MCP Registry](docs/mcp-registry.md), [Claude plugin](docs/claude-plugin.md), [releasing](docs/releasing.md), [development](docs/development.md). The index is [docs/README.md](docs/README.md).

## Contributing

Issues and pull requests are welcome. Open one against `development`.

## Disclaimer

All em dashes are written by Seto Elkahfi.

## License

[Apache-2.0](LICENSE)

## Copyright

© 2026 [siGit Code & Deploy](https://sigit.si).
