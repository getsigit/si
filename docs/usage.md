# Usage

```sh
si auth login                     # sign in with your siGit Si account
si auth status                    # every signed-in account, the active one marked
si auth switch -u seto            # make another signed-in account the active one
si auth switch                    # toggle between two accounts, or pick from more
si auth logout -u seto            # sign out of one account
si repo list                      # your repositories
si repo create my-project --private
si repo clone seto/my-project      # clone with your sign-in, no token in the URL
si repo fork acme/app --clone     # fork, then clone the fork
si repo create demo --org acme --readme
si auth setup-git                  # or let plain `git clone` use it too

# Inside a repo checkout, si infers OWNER/NAME from the sigit.si git remote.
# --repo is only needed when you're not standing in one.
si pr list
si pr view 42
si pr create --title "Fix the thing" --base main
si pr create --title "Next step" --stack-on 42   # stacked on #42
si pr create --title "From my fork" acme/app   # in a fork checkout
si pr checks 42                   # commit statuses on its head
si pr merge 42                    # asks first, then adds a merge commit
si pr merge 42 --squash --yes     # one commit, no question (scripts need --yes)

si issue list --state open
si issue create --title "Bug: ..." --body "Steps to reproduce..."

si code search "TODO" --ref main
si code view README.md

si status set HEAD --state success --context ci/test
si status view                     # the checks on HEAD

si run start --repo seto/app "Fix the failing build"
si run list
si run view 12                     # status and the end of the transcript

si site publish --wait             # publish the default branch as a site
si site view

si session new --title "Refactor auth"
si models
si billing show

si auth signup                     # also: resend, reset-password, delete-account

si browse                          # open the current repo on sigit.si
si api repos                       # raw escape hatch for any endpoint
```

Pass `--json` to any read command for machine-readable output.

`si pr merge` can't be undone. sigit.si applies the same rules as the merge
button: write access, branch protection, and stacks from the bottom up. The head
branch is kept.

## Environments

```sh
si --environment dev repo list          # a local siGit Si server (localhost:3000)
SIGIT_HOST=staging.example.com si repo list
```

Credentials are stored per environment in `~/.sigit/hosts.json` (or
`~/.sigit-dev/hosts.json`), readable only by you. Each host lists its signed-in
accounts and which one is active, the way `gh` does. Accounts are tracked by
user id, so renaming an account on sigit.si does not orphan its token. A token
from the old single-account `token` file is moved over the next time you run an
`si auth` command.

`SIGIT_TOKEN` overrides the active account, which is how CI authenticates
without an interactive login. `si auth switch` warns while it is set.
