# Claude plugin

`packaging/claude-plugin` is the siGit Si plugin for the Claude plugin directory.
It bundles the hosted server at `https://sigit.si/api/v1/mcp`, not `si mcp`, so
it works in claude.ai and Cowork as well as Claude Code, and users sign in
through the browser with siGit Si's OAuth server.

The directory tracks `main` and reads that folder, and it publishes an update
only when `version` in `.claude-plugin/plugin.json` rises, so that version moves
with the crates (`release-crates.yml` fails if it doesn't match the tag).

Its README is the listing text and goes through the directory's policy review,
so it must not tell people to install or add any other MCP server.
