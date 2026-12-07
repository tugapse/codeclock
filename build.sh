#!/bin/env bash
#
# build.sh - Project Build Script
#
# This script compiles the project using Cargo in release mode.
# It is intended to be run before deployment or final testing.
#
cargo build --release