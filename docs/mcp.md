# MCP server

`si mcp` serves the same commands to an AI agent as
[MCP](https://modelcontextprotocol.io) tools over stdio:

```jsonc
{
  "mcpServers": {
    "sigit": { "command": "si", "args": ["mcp"] }
  }
}
```

There is nothing to authenticate. The server reuses the token `si auth login`
stored. Point your editor at the directory of a checkout and repository tools
default to the repo you're standing in, so the agent can say "list the open
pull requests" without naming one. `create_pull_request` likewise defaults its
head to the checked-out branch.

`merge_pull_request` can't be undone, and is marked destructive so a client can
ask before it runs. It's only in this local server, not the hosted one.

## Trim the tool list

Trim the tool list when an agent doesn't need all of it:

```sh
si mcp --read-only                    # drop every tool that writes
si mcp --toolsets repo,issue,pr,code  # or SIGIT_TOOLSETS=repo,issue
```

Toolsets are `account`, `repo`, `issue`, `pr`, `code`, `hook`, `session`, and
`billing`.

## The hosted server

siGit Si also hosts a remote MCP server at `/api/v1/mcp` for clients that would
rather connect over HTTP than spawn a binary.

[siGit Code](https://sigit.si/code) has this server built in as its official MCP
server. Once you sign in to siGit Code, its tools are available to the agent
with no setup. A user-defined `mcp.toml` entry named `sigit` in siGit Code
overrides it, so you can point the agent at a different deployment.

The CLI and the hosted server are both listed in the MCP Registry, see
[MCP Registry](mcp-registry.md). The hosted one is also bundled as a
[Claude plugin](claude-plugin.md) and an [OpenAI plugin](openai-plugin.md).
