"""Reproduction test for C1: intcomma overflow for large Python integers."""

from __future__ import annotations

import pytest

import humanize


@pytest.mark.parametrize(
    "value",
    [
        10**400,
        -(10**400),
        int("9" * 500),
        2**2048 + 12345,
        10**309 + 1,
    ],
    ids=["1e400", "-1e400", "9x500", "2**2048+12345", "1e309+1"],
)
def test_intcomma_large_int(value: int) -> None:
    # Integers too large for a float must be formatted exactly, not overflow.
    assert humanize.intcomma(value) == f"{value:,}"


def test_intcomma_large_int_keeps_every_digit() -> None:
    value = 10**309 + 1
    result = humanize.intcomma(value)
    assert result.replace(",", "") == str(value)
    assert result.startswith("1,000,")
    assert result.endswith(",001")


@pytest.mark.parametrize("value", [10**400, -(10**400)], ids=["1e400", "-1e400"])
def test_intcomma_large_int_with_ndigits(value: int) -> None:
    # `ndigits` must not bring the overflow back. Decimals may be left out or be zeros.
    integer_part, _, decimals = humanize.intcomma(value, 2).partition(".")
    assert integer_part == f"{value:,}"
    assert decimals.strip("0") == ""
