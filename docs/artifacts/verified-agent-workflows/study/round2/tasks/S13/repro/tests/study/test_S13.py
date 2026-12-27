"""Reproduction test for S13: tz-aware datetimes in naturalday and naturaldate.

A timezone-aware datetime that denotes the present moment must be described
as "today" (and the moments one day before/after as "yesterday"/"tomorrow"),
even when the calendar date in that datetime's own timezone differs from the
local calendar date.
"""

from __future__ import annotations

import datetime as dt

import pytest

import humanize


def _offset_with_other_date() -> dt.timezone:
    """Return a fixed-offset timezone whose current date differs from today's."""
    today = dt.date.today()
    for hours in list(range(-12, 15)):
        tz = dt.timezone(dt.timedelta(hours=hours))
        if dt.datetime.now(tz).date() != today:
            return tz
    pytest.skip("no UTC offset gives a date different from the local date")


@pytest.mark.parametrize("func", [humanize.naturalday, humanize.naturaldate])
@pytest.mark.parametrize(
    "days, expected", [(0, "today"), (1, "tomorrow"), (-1, "yesterday")]
)
def test_aware_datetime_relative_day(func, days: int, expected: str) -> None:
    tz = _offset_with_other_date()
    value = dt.datetime.now(tz) + dt.timedelta(days=days)
    assert func(value) == expected


@pytest.mark.parametrize("func", [humanize.naturalday, humanize.naturaldate])
def test_aware_utc_now_is_today(func) -> None:
    assert func(dt.datetime.now(dt.timezone.utc)) == "today"
