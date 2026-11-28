# Safe local configuration

[README](README.md) · [Security policy](SECURITY.md)

## Optional Spotify artwork credentials

Verselyr's artwork resolver supports the following runtime environment variables. They are optional; do not put actual values into a public repository.

| Preferred name | Supported fallback |
| :-- | :-- |
| `VERSELYR_SPOTIFY_CLIENT_ID` | `SPOTIFY_CLIENT_ID` |
| `VERSELYR_SPOTIFY_CLIENT_SECRET` | `SPOTIFY_CLIENT_SECRET` |

Both values are required for the authenticated Spotify artwork lookup. The preferred names take precedence. This is not required for general MPRIS playback integration.

### Launch with temporary credentials

From a terminal, run the following Bash block. The prompts do not echo your values, and the values are not written as shell commands. They exist in the child process environment only.

```sh
bash -c '
  read -rsp "Spotify client ID: " VERSELYR_SPOTIFY_CLIENT_ID; printf "\\n"
  read -rsp "Spotify client secret: " VERSELYR_SPOTIFY_CLIENT_SECRET; printf "\\n"
  export VERSELYR_SPOTIFY_CLIENT_ID VERSELYR_SPOTIFY_CLIENT_SECRET
  exec verselyr
'
```

This example assumes `verselyr` is on PATH. For an AppImage, replace the final executable with the local AppImage path. For a source build, use `exec cargo run -p verselyr-app`.

Environment variables are not an absolute security boundary: privileged processes and, depending on OS configuration, other processes running as the same user may inspect them. Do not include them in logs, crash reports, screenshots or public CI jobs. No shared production secret should be distributed in a desktop client.

## Keep local data out of Git

Verselyr stores preferences and per-track offsets under `~/.config/verselyr/`, cached lyrics under `~/.cache/verselyr/`, and exported cards under `~/Pictures/Verselyr/`. Do not copy personal versions of these directories into the repository.

Generated Hyperframes state, local credential files, private keys and caches are excluded through `.gitignore`. Ignore rules do not protect files already tracked or explicitly force-added.

Before committing:

```sh
git status --short
git diff --cached --stat
git diff --cached
```

Review the staged diff locally; never post it publicly without checking its contents. Use GitHub's [email privacy settings](https://github.com/settings/emails) and configure the repository's Git author email to the noreply address GitHub provides. This changes future commits only.

If a secret was exposed, rotate or revoke it first and contact the maintainer privately. See [SECURITY.md](SECURITY.md).
