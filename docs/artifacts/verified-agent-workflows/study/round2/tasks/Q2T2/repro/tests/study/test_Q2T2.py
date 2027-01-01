"""Reproduction test for Q2T2: fractional() must not emit degenerate output
(such as "1/1" or "1 1/1") when the fractional part rounds to a whole."""

from __future__ import annotations

import pytest

import humanize


@pytest.mark.parametrize(
    "test_input, expected",
    [
        (0.9999, "1"),
        (0.99999, "1"),
        ("0.9999", "1"),
        (1.9999, "2"),
        (2.9996, "3"),
        (99.9999, "100"),
        (-0.9999, "-1"),
        (-1.9999, "-2"),
        (-2.9996, "-3"),
    ],
)
def test_fraction_rounding_to_whole_gives_whole_number(
    test_input: float | str, expected: str
) -> None:
    assert humanize.fractional(test_input) == expected


@pytest.mark.parametrize("test_input", [0.9999, 1.9999, -0.9999, -1.9999, 7.9995])
def test_no_degenerate_denominator_one(test_input: float) -> None:
    result = humanize.fractional(test_input)
    assert not result.endswith("/1"), result
