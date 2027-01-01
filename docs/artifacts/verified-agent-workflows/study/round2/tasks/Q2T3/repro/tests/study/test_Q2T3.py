"""Reproduction for Q2T3: metric() must not show an extra significant digit
when rounding carries the value into the next power of ten (#359)."""

from __future__ import annotations

import typing

import pytest

import humanize


@pytest.mark.parametrize(
    "test_args, expected",
    [
        # Carry from 9.99... to 10 inside the same SI bucket.
        ([9.996], "10.0"),
        ([9.996, "V"], "10.0 V"),
        ([9996], "10.0 k"),
        ([0.0099996], "10.0 m"),
        ([-9.996], "-10.0"),
        # Carry from 99.9... to 100 inside the same SI bucket.
        ([99.96], "100"),
        ([99.96, "V"], "100 V"),
        ([99960], "100 k"),
        ([0.09996], "100 m"),
        ([-99.96], "-100"),
        # Other precisions.
        ([9.96, "", 2], "10"),
        ([9.9996, "", 4], "10.00"),
        ([99.996, "", 4], "100.0"),
        ([0.0099996, "", 4], "10.00 m"),
    ],
    ids=str,
)
def test_metric_rounding_carry_keeps_precision(
    test_args: list[typing.Any], expected: str
) -> None:
    assert humanize.metric(*test_args) == expected


@pytest.mark.parametrize(
    "test_args, expected",
    [
        # Values that do not carry keep their behaviour.
        ([9.95], "9.95"),
        ([99.94], "99.9"),
        ([999.6], "1.00 k"),
        ([10], "10.0"),
        ([100], "100"),
    ],
    ids=str,
)
def test_metric_without_carry_unchanged(
    test_args: list[typing.Any], expected: str
) -> None:
    assert humanize.metric(*test_args) == expected
