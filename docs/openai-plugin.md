# OpenAI plugin

`packaging/openai-plugin` is the siGit Si plugin for the OpenAI plugin directory, which
ChatGPT and Codex share. It bundles the same hosted server as the
[Claude plugin](claude-plugin.md), `https://sigit.si/api/v1/mcp`, under the same name
(`sigitsi`) and display name, so the two listings stay one plugin.

Nothing tracks a branch. The package changes only when you upload a new ZIP in the
portal. The server is rescanned daily on its own.

## Build the ZIP

```sh
scripts/build-openai-plugin.sh sigitsi-openai-plugin.zip
```

The script puts the files at the root of the archive and refuses a package with
headers, secrets, more than one server, a pointer to another plugin or server, a
short description over 30 characters, or the wrong number of test cases.
`version` in `plugin.json` moves with the crates (`release-crates.yml` checks it).

## Releases

`release-github.yml` builds the ZIP for every tag and attaches it to the GitHub release
as `sigitsi-openai-plugin.zip`. When the listing differs from the previous tag, it also
opens an issue asking for the upload. `scripts/openai-plugin-changed.sh` decides that; it
ignores `version` and `publication`. OpenAI has no upload API, so uploading and
publishing stay manual.

## Before you upload

1. `GET https://sigit.si/.well-known/openai-apps-challenge` returns the token the
   portal issued, as plain text.
2. `scripts/check-openai-mcp.sh https://sigit.si/api/v1/mcp <token>` in the `sigit-si`
   repository passes. Run it again after each server deploy.
3. A reviewer account exists (email and password, no MFA) with a repository named
   `demo` that has a README, a search hit for `webhook`, an open pull request, and
   issue 1. The comment test case posts on that repository, so it stays inside the
   account.
4. The demo video plays without signing in.

Reviewer credentials go into the portal only, never into the ZIP.

## Tool annotations

| Tool | readOnly | destructive | openWorld | Why |
| --- | --- | --- | --- | --- |
| `list_repositories`, `get_file_contents`, `search_code`, `list_issues`, `get_issue`, `list_pull_requests`, `get_pull_request` | true | false | false | Reads the user's own account data |
| `web_search` | true | false | true | Sends the query to Brave Search |
| `create_issue`, `create_pull_request`, `add_issue_comment` | false | false | true | Adds a record to a repository, nothing is overwritten or deleted. Other people can see it. |

## After approval

Approval does not publish. Press Publish plugin in the portal, then install it and
make one call. Keep the reviewer account and its sample data, keep serving the
challenge token, and keep the privacy and terms pages loading. A renamed tool is a
new tool, and new tools stay unavailable until approved.
