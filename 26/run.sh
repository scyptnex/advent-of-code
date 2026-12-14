#!/usr/bin/env bash

set -eux

function latestbin() {
    cargo metadata --no-deps --format-version 1 | jq -r '.packages[].targets[] | select(.kind[] == "bin") | .name' | sort | tail -n 1 | sed 's/^p//'
}

BINARY=p${1:-`latestbin`}

cargo test --bin $BINARY
cargo run --bin $BINARY
