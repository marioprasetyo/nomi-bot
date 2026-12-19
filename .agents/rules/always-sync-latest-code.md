---
trigger: always_on
description: Always fetch and sync with the latest origin/main and check PR status before starting, continuing, or submitting any work.
---

# Always Sync With Latest Code

Every task must start and finish against the true latest `origin/main` so work is never built on stale history or already-merged pull request branches.

## 1. Mandatory Sync Before Starting Work
Before planning, editing, or branching, always run:
```bash
git fetch --prune origin
git status -sb
git log --oneline -n 5 origin/main
```
Never assume local `main` or the currently checked-out branch matches `origin/main`.

## 2. Check Branch & Pull Request State
When resuming on a feature branch, check whether its pull request is still open:
```bash
gh pr view --json state,mergedAt,url
# or
gh pr list --head "$(git branch --show-current)" --state all
```
**Never commit or push new work onto a branch whose PR is already merged or closed.** Instead, fast-forward local `main` to `origin/main` and cut a fresh branch from `origin/main`.

## 3. Branching & Keeping Branches Current
Start every new task from the latest `origin/main`:
```bash
git fetch --prune origin
git checkout main
git pull --ff-only origin main
git checkout -b <type>/<short-slug>
```
Before opening or updating a PR (or whenever `origin/main` advances mid-task), fetch and rebase or merge `origin/main`, preserve upstream changes when resolving conflicts, and re-run all required tests and lint checks.

## 4. Never Push Directly to `main`
All changes land through a dedicated feature branch and Pull Request with the `ci-gate` check green.

## 5. Release Tagging Discipline
Only push release tags (`vX.Y.Z`) on a clean, synced `origin/main` commit whose `ci-gate` check has passed.
