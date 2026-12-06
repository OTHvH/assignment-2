#!/usr/bin/env bash
set -e
set -o pipefail

# Script to build, compile, and run all Assignment 1 example programs.

echo "=========================================================="
echo "  Assignment 1: 'for' and 'do/while' Loop Demonstration   "
echo "=========================================================="
echo

# 1. Build the compiler and runtime
echo "==> Building compiler (rwetac) and runtime..."
cargo build --quiet --workspace

echo
echo "==> Running example programs..."
echo "----------------------------------------------------------"

PASSED=0
TOTAL=0
FAILED=0
tmp_dir=$(mktemp -d)
trap 'rm -rf "$tmp_dir"' EXIT

for eta_file in examples/*.eta; do
    [ -f "$eta_file" ] || continue
    TOTAL=$((TOTAL + 1))
    base_name=$(basename "$eta_file")
    source_file="$tmp_dir/$base_name"
    wat_file="${source_file%.eta}.wat"

    # Extract expected value from source comments
    expected=$(awk '/^\/\/ EXPECT:/ { print $3; exit }' "$eta_file")
    if [[ ! "$expected" =~ ^-?[0-9]+$ ]]; then
        echo "[-] FAIL: $base_name has no valid expected value"
        FAILED=$((FAILED + 1))
        continue
    fi

    # 1. Compile .eta -> .wat
    cp "$eta_file" "$source_file"
    if ! ./target/debug/rwetac "$source_file"; then
        echo "[-] FAIL: $base_name compilation failed"
        FAILED=$((FAILED + 1))
        continue
    fi

    if [ ! -f "$wat_file" ]; then
        echo "[-] FAIL: $base_name did not produce $wat_file"
        FAILED=$((FAILED + 1))
        continue
    fi

    # 2. Run .wat using runtime and capture output
    if ! output=$(./target/debug/runtime "$wat_file" 2>&1); then
        echo "[-] FAIL: $base_name runtime failed"
        printf '%s\n' "$output"
        FAILED=$((FAILED + 1))
        continue
    fi

    # Extract return value: Result : [I64(X)]
    result=$(printf '%s\n' "$output" | sed -nE 's/.*Result : \[I64\((-?[0-9]+)\)\].*/\1/p')

    if [ "$result" = "$expected" ]; then
        printf "[\033[32mPASS\033[0m] %-30s Expected: %-5s Got: %-5s\n" "$base_name" "$expected" "$result"
        PASSED=$((PASSED + 1))
    else
        printf "[\033[31mFAIL\033[0m] %-30s Expected: %-5s Got: %-5s\n" "$base_name" "$expected" "$result"
        FAILED=$((FAILED + 1))
    fi
done

echo "----------------------------------------------------------"
echo "Summary: $PASSED / $TOTAL examples passed."

if [ "$TOTAL" -ne 6 ]; then
    echo "Expected 6 examples, found $TOTAL."
    exit 1
elif [ "$FAILED" -eq 0 ]; then
    echo -e "\033[32mAll examples passed successfully!\033[0m"
    exit 0
else
    echo -e "\033[31mSome examples failed.\033[0m"
    exit 1
fi
