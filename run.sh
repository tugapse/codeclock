#!/bin/env bash
#
# run.sh - Execution Script
#
# This script executes the compiled codeclock binary in release mode.
# It passes all command-line arguments received by the script to the binary.
#
target/release/codeclock "$@"