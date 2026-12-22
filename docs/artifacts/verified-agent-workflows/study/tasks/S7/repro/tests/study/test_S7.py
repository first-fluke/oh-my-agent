"""Reproduction test for S7: `naturaldelta` should round years, not truncate them."""

from __future__ import annotations

import datetime as dt

import pytest

import humanize


@pytest.mark.parametrize(
    "delta, expected",
    [
        # 2.99 years -> rounds to 3, truncation gives 2
        (dt.timedelta(days=365 * 2 + 364), "3 years"),
        # 2.82 years -> 3
        (dt.timedelta(days=365 * 2 + 300), "3 years"),
        # 5.68 years -> 6
        (dt.timedelta(days=365 * 5 + 250), "6 years"),
        # 9.9 years -> 10
        (dt.timedelta(days=365 * 9 + 330), "10 years"),
        # 1,141.82 years -> 1,142
        (dt.timedelta(days=365 * 1_141 + 300), "1,142 years"),
    ],
)
def test_naturaldelta_rounds_years_up(delta: dt.timedelta, expected: str) -> None:
    assert humanize.naturaldelta(delta) == expected
    assert humanize.naturaldelta(-delta) == expected


@pytest.mark.parametrize(
    "delta, expected",
    [
        # Fractions below one half still round down.
        (dt.timedelta(days=365 * 2 + 35), "2 years"),
        (dt.timedelta(days=365 * 2 + 100), "2 years"),
        (dt.timedelta(days=365 * 5 + 60), "5 years"),
    ],
)
def test_naturaldelta_rounds_years_down(delta: dt.timedelta, expected: str) -> None:
    assert humanize.naturaldelta(delta) == expected


def test_naturaltime_rounds_years() -> None:
    now = dt.datetime(2020, 1, 1)
    when = now - dt.timedelta(days=365 * 2 + 350)
    assert humanize.naturaltime(when, when=now) == "3 years ago"


def test_naturaldelta_keeps_months_between_one_and_two_years() -> None:
    # 600 days is 1.64 years, but the months are shown, so no year is truncated here.
    assert humanize.naturaldelta(dt.timedelta(days=600)) == "1 year, 8 months"
