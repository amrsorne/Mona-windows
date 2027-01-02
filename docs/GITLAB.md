# GitLab layout

**Local checkout (this repo):** `E:\Work\~Codings\v4_current\Ideas\project_luna\luna`

Canonical project:

- **Group:** [ameersorne/ideas/ambik-luna](https://gitlab.com/ameersorne/ideas/ambik-luna) (Ambik-Luna subgroup under Ideas)
- **Project:** [luna](https://gitlab.com/ameersorne/ideas/ambik-luna/luna)

Primary development and releases stay on GitHub: [amrsorne/Luna-windows](https://github.com/amrsorne/Luna-windows).

## Local remote

```powershell
git remote set-url gitlab-ambik https://gitlab.com/ameersorne/ideas/ambik-luna/luna.git
git push gitlab-ambik main
```

## Older paths (redirect)

These are superseded; you can archive or delete them in GitLab when convenient:

| Path | Note |
| --- | --- |
| `ideas/ambik/ambik-luna` | Original Ambik path; see `MOVED.md` on `main` |
| `ideas/ambik/luna` | Short-lived interim repo |
| `ideas/luna` | Optional mirror under Ideas (not canonical) |

GitLab does not auto-move an existing project into a subgroup without a **transfer** (Settings → General → Advanced → Transfer project). The live code was pushed to `ambik-luna/luna` so you do not need to transfer manually unless you want to retire duplicate empty projects.