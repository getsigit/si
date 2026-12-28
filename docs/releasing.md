# Releasing

To cut a release, bump:

- `[workspace.package].version` and the `sigit-si-api` dependency in the root
  `Cargo.toml`;
- `version` in `packaging/npm/si/package.json` and its lockfile
  (`release-npm.yml` fails when it differs from the tag; PyPI and NuGet read the
  version from the crate);
- `version` in `packaging/claude-plugin/.claude-plugin/plugin.json` and
  `packaging/openai-plugin/plugin.json`.

Then merge `development` into `main` and push a `vX.Y.Z` tag.

## What the tag starts

`release-crates.yml` checks the crate versions against the tag, publishes
whichever of `sigit-si-api` and `sigit-si-cli` isn't on crates.io yet (through
Trusted Publishing, so no token is stored), then dispatches
`release-mcp-registry.yml`.

The same tag also starts `release-github.yml` (release assets with checksums,
including the [OpenAI plugin](openai-plugin.md) ZIP),
`release-npm.yml`, `release-pypi.yml` and `release-nuget.yml`. They run
independently, publish through Trusted Publishing where the registry supports
it, and skip a version that is already published, so any of them can be re-run
on its own.
