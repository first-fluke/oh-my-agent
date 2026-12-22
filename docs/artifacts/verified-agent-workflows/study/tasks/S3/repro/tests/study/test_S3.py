"""Reproduction test for S3: no OverflowError in naturaltime/precisedelta
for far-future dates (#479)."""

from __future__ import annotations

import datetime as dt
import re

import pytest

import humanize

WHEN = dt.datetime(2020, 1, 1)
FAR_FUTURE_DATES = [
    dt.datetime(5000, 1, 1),
    dt.datetime(9999, 12, 31),
    dt.datetime.max,
]


@pytest.mark.parametrize("value", FAR_FUTURE_DATES)
def test_naturaltime_far_future_datetime_with_when(value: dt.datetime) -> None:
    result = humanize.naturaltime(value, when=WHEN)
    assert result == f"{humanize.naturaldelta(value - WHEN)} from now"


@pytest.mark.parametrize("value", FAR_FUTURE_DATES)
def test_naturaltime_far_future_datetime_relative_to_now(value: dt.datetime) -> None:
    result = humanize.naturaltime(value)
    assert result.endswith(" years from now")


def test_naturaltime_far_future_timedelta() -> None:
    # A negative timedelta denotes a moment in the future.
    delta = dt.timedelta(days=-2_000_000)
    assert humanize.naturaltime(delta) == "5,479 years from now"


def test_precisedelta_far_future_timedelta() -> None:
    delta = dt.timedelta(days=-2_000_000)
    result = humanize.precisedelta(delta)
    assert result.startswith("5,479 years, 5 months")


def test_precisedelta_far_future_timedelta_minimum_unit_years() -> None:
    delta = dt.timedelta(days=-2_000_000)
    result = humanize.precisedelta(delta, minimum_unit="years")
    assert re.fullmatch(r"5,?479\.\d+ years", result), result


def test_far_future_delta_that_ends_after_year_9999() -> None:
    # 2020 to 9999, counted from today, ends after the last date datetime can hold.
    delta = WHEN - dt.datetime(9999, 12, 31)
    assert humanize.naturaltime(delta) == f"{humanize.naturaldelta(delta)} from now"
    assert humanize.precisedelta(delta).startswith("7,985 years, 3 months")
