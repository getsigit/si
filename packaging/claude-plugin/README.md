# siGit Si for Claude

This plugin connects Claude to your account on [siGit Si](https://sigit.si), Git hosting for
code and open-weights models. Once it is connected, Claude can read and search the repositories
you can see, and open issues and pull requests for you, all from the conversation.

## What you can ask

- "What repositories do I have that mention webhooks?"
- "Read `config/routes.rb` on the `development` branch of my app and explain the API routes."
- "List the open pull requests on my repo and summarize the newest one."
- "Open an issue saying the login page times out, and include the steps we just worked out."
- "Search the web for the current guidance on OAuth PKCE and compare it with how my repo does it."

## Signing in

The first time Claude uses a siGit Si tool, it opens a browser window on sigit.si. Sign in to
your siGit Si account, check the access it asks for, and choose Allow. Claude gets read access
to your profile and to the repositories you can see, and permission to act for you on the tools
below. Nothing is shared until you approve. To disconnect Claude, revoke it under Settings,
Authorized applications on sigit.si. Its token stops working immediately.

## Tools

| Tool | What it does |
| --- | --- |
| `list_repositories` | Lists the repositories you can see, optionally filtered by name |
| `get_file_contents` | Reads a file at a branch, tag or commit |
| `search_code` | Searches one repository's code for a string |
| `list_issues`, `get_issue` | Lists issues and reads one with its comments |
| `create_issue` | Opens an issue |
| `list_pull_requests`, `get_pull_request` | Lists pull requests and reads one with its comments and diff |
| `create_pull_request` | Opens a pull request between two branches |
| `add_issue_comment` | Comments on an issue or pull request |
| `web_search` | Searches the web |

`create_issue`, `create_pull_request` and `add_issue_comment` change things on siGit Si. The
other tools only read. Check what Claude proposes before you approve a change.

## What data is sent where

The plugin talks to `https://sigit.si/api/v1/mcp`, the siGit Si API. Claude sends it the
arguments for each tool (a repository, a path, a search query, the text of an issue or comment
you ask it to post) and gets back the results (file contents, issues, pull requests). What
comes back is sent to Claude and handled under Anthropic's terms. The plugin stores nothing on
your machine and has no scripts, executables, or hooks.

`web_search` sends your search query to Telusur, the search service siGit Si runs on the smbCloud
platform. Telusur passes the query to Brave Search or Tavily, which return the results. They
receive the query text, not your account details. siGit Si keeps your repositories, issues and
pull requests until you delete them or your account.

## Privacy

The [siGit Si privacy policy](https://sigit.si/privacy) covers all of this in full. Questions
about your data go to privacy@sigit.si.

## License

Apache-2.0
