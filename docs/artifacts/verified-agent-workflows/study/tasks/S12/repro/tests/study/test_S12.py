"""Reproduction for S12: intword() rounding carry for very large numbers (#346).

When rounding pushes the number portion up to 1000, intword() must carry to the
next named power (e.g. "1.0 decillion"), not report "1000.0 nonillion". This
already works for small powers; it must hold for very large ones too.
"""

from __future__ import annotations

import pytest

import humanize

NAMES = [
    "thousand",
    "million",
    "billion",
    "trillion",
    "quadrillion",
    "quintillion",
    "sextillion",
    "septillion",
    "octillion",
    "nonillion",
    "decillion",
]
# (power, name of the next power up) for thousand .. nonillion
CARRY = [(10 ** (3 * (i + 1)), NAMES[i + 1]) for i in range(len(NAMES) - 1)]


@pytest.mark.parametrize("power, next_name", CARRY, ids=[n for _, n in CARRY])
def test_intword_carries_to_next_power(power: int, next_name: str) -> None:
    value = power * 1000 - 1  # e.g. 999_999 -> rounds to "1000.0 thousand"
    assert humanize.intword(value) == f"1.0 {next_name}"
    assert humanize.intword(-value) == f"-1.0 {next_name}"
    assert humanize.intword(str(value)) == f"1.0 {next_name}"
    assert humanize.intword(value, "%.0f") == f"1 {next_name}"


@pytest.mark.parametrize(
    "value, expected",
    [
        (999_999_999_999_999_999_999_999_999_999_999, "1.0 decillion"),
        (999_999_999_999_999_999_999_999_999_999, "1.0 nonillion"),
        (999_999_999_999_999_999_999_999_999, "1.0 octillion"),
        (999_999_999_999_999_999_999_999, "1.0 septillion"),
        (999_960_000_000_000_000_000_000_000_000_000, "1.0 decillion"),
    ],
)
def test_intword_large_carry_examples(value: int, expected: str) -> None:
    assert humanize.intword(value) == expected


@pytest.mark.parametrize(
    "value, fmt, expected",
    [
        # No carry when rounding stays below 1000
        (999_940_000_000_000_000_000_000_000_000_000, "%.1f", "999.9 nonillion"),
        (999_990_000_000_000_000_000_000_000_000_000, "%.3f", "999.990 nonillion"),
        (10**33, "%.1f", "1.0 decillion"),
        # decillion does not carry into googol
        (999_999 * 10**30, "%.1f", "1000.0 decillion"),
    ],
)
def test_intword_large_no_spurious_carry(value: int, fmt: str, expected: str) -> None:
    assert humanize.intword(value, fmt) == expected
