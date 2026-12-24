#!/usr/bin/env bash
# filter-test-output.sh — Strip passing test indicators, keep failures and summaries
# Pipe usage: test_command 2>&1 | bash filter-test-output.sh
#
# Supported: vitest, jest, mocha, pytest, go test, cargo test, rspec,
#            flutter/dart test, swift test, dotnet test, gradle/mvn test,
#            mix test, phpunit
# Bypass: OMA_TEST_FILTER=0

if [[ "${OMA_TEST_FILTER:-1}" == "0" ]]; then
  cat
  exit 0
fi

awk '
  # vitest/jest/mocha: remove individual passing tests
  /^[[:space:]]*[✓√✔][[:space:]]/ { hidden++; next }

  # jest: remove PASS file headers
  /^[[:space:]]*PASS[[:space:]]/ { hidden++; next }

  # go test: remove passing tests and ok package lines
  /^--- PASS:/ { hidden++; next }
  /^[[:space:]]*ok[[:space:]]+[a-zA-Z]/ { hidden++; next }

  # pytest: remove PASSED lines
  /PASSED[[:space:]]*$/ { hidden++; next }

  # cargo test: remove "test ... ok" lines
  /^test .+ \.\.\. ok$/ { hidden++; next }

  # flutter/dart: remove passing tests (+N without -N, excluding summary)
  /^[0-9][0-9]:[0-9][0-9] \+[0-9]+: / && !/\-[0-9]+/ && !/All tests/ { hidden++; next }

  # swift: remove passed test cases
  /Test Case .* passed/ { hidden++; next }

  # dotnet: remove individual Passed lines (keep "Passed!" summary)
  /^[[:space:]]*Passed[[:space:]]/ && !/Passed!/ { hidden++; next }

  # gradle/mvn: remove individual test pass indicators
  /^[[:space:]]*Tests run:.*Failures: 0.*Errors: 0/ { hidden++; next }

  # phpunit: remove dots-only progress lines
  /^[.]+$/ { hidden++; next }

  # rspec: remove passing example dots (single-char lines)
  /^[.]+[[:space:]]*$/ { hidden++; next }

  # keep everything else
  { print }
  /[^[:space:]]/ { shown = 1 }

  # An empty result does not tell whether the tests ran: say what was hidden.
  END {
    if (!shown && hidden)
      printf "[oma test filter] %d passing lines hidden, no other output\n", hidden
  }
'
