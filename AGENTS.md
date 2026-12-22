# IconXray

Windows desktop icon reveal tool (Rust). This repo is the working fork (`DestyPwnsU/IconXray`).

## Git synchronization and snapshots

- Before editing project files, confirm the repository root, current branch, working-tree status, configured remote and upstream branch when one exists. Fetch the upstream before work when available.
- If the working tree is clean and the upstream has commits missing locally, fast-forward before editing. Use fast-forward-only pulls; do not create merge commits just to synchronize routine work.
- If local edits or commits are present, inspect and preserve them. Never discard them with reset/clean, overwrite them with a pull, or include unrelated changes in a commit.
- Before starting a substantial runnable task, record the baseline commit/checkpoint. Do not create an empty duplicate baseline commit. Keep unrelated edits out of task commits.
- After completing a task or meaningful checkpoint, update status/docs where appropriate, commit the task's changes, then push the current branch to its configured upstream when available. Verify that the push succeeded.
- Never force-push, rewrite shared history, or change repository visibility/remote settings without the owner's explicit direction. If no remote/auth is available, keep the local commit and report that it still needs to be pushed.
