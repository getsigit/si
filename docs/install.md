# Install

`si` is one binary. Pick the channel you already use.

```sh
cargo install sigit-si-cli                  # crates.io
npm install -g @getsigit/si                 # npm
pipx install sigit-si-cli                   # PyPI (or: uvx --from sigit-si-cli si)
dotnet tool install --global SiGit.Cli      # .NET
```

From a checkout of this repo:

```sh
cargo install --path crates/cli
```

Each of these installs a binary named `si`.

## Prebuilt binaries

Download a binary for your platform from
[GitHub Releases](https://github.com/getsigit/si/releases). Each asset has a
`.sha256` file next to it.

## Check it works

```sh
si --version
si auth login
```

Next: [usage](usage.md).
