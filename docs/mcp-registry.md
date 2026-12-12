# MCP Registry listings

This repo publishes two entries to the
[official MCP Registry](https://registry.modelcontextprotocol.io), one per way
of reaching the same tools, so registry-aware clients can add either in one
click:

| Listing | File | What it is |
| --- | --- | --- |
| `si.sigit/cli` | `server.json` | This CLI: a cargo package listing that runs `si mcp` over stdio. |
| `si.sigit/sigit` | `server-sigit.json` | The hosted server at `sigit.si/api/v1/mcp`, a remote Streamable-HTTP listing. The endpoint `sigit-si-api` talks to, and the official server siGit Code bakes in. |

The CLI holds `server.json` because it's what this repo ships, and that's the
filename `mcp-publisher` defaults to. Sibling listings are named after their
own leaf, so the file says which entry it publishes.

Both go out through the `release-mcp-registry.yml` workflow, and both prove
namespace ownership with a DNS TXT record on `sigit.si` rather than GitHub
OIDC, so one credential covers the pair.

## The README marker

A package listing has a second hurdle: the registry fetches the crate from
crates.io and looks for the `mcp-name: si.sigit/cli` marker in its README. That
marker is a visible line in the root `README.md`, not an HTML comment: the registry
reads the README as crates.io renders it, and the renderer drops comments. Crate versions are immutable,
so a release that ships without the marker can never be listed, and fixing it
costs a new version. Keep the marker when you edit the README.

The internal setup and release runbook live with the server (private `sigit-si`
repo).
