#!/usr/bin/env bash
# Select a branch, tag, or full commit SHA in an already checked-out repository.
set -euo pipefail

requested_ref="${1:?source ref is required}"
repository="${2:-.}"

if [[ "$requested_ref" == main ]]; then
  exit 0
fi

if [[ "$requested_ref" =~ ^([0-9a-fA-F]{40}|[0-9a-fA-F]{64})$ ]]; then
  git -C "$repository" fetch --no-tags --depth=1 origin "$requested_ref"
elif [[ "$requested_ref" == refs/heads/* || "$requested_ref" == refs/tags/* ]]; then
  git check-ref-format "$requested_ref"
  git -C "$repository" fetch --no-tags --depth=1 origin "$requested_ref"
else
  git check-ref-format --branch "$requested_ref" >/dev/null
  if ! git -C "$repository" fetch --no-tags --depth=1 origin "refs/heads/$requested_ref"; then
    git -C "$repository" fetch --no-tags --depth=1 origin "refs/tags/$requested_ref"
  fi
fi

git -C "$repository" checkout --quiet --detach FETCH_HEAD
