"""Reproduction test for C6: naturalsize() rounding rollover at unit boundaries.

When the scaled value rounds up to the base (1000 for decimal, 1024 for
binary/GNU) at the requested precision, naturalsize() must move on to the
next unit instead of printing e.g. "1000.0 kB" or "1024.0 KiB".
"""

from __future__ import annotations

import pytest

import humanize


@pytest.mark.parametrize(
    "args, kwargs, expected",
    [
        # Decimal suffixes
        ([999_999], {}, "1.0 MB"),
        ([999_950], {}, "1.0 MB"),
        ([999_999_999], {}, "1.0 GB"),
        ([999_999_999_999], {}, "1.0 TB"),
        ([-999_999], {}, "-1.0 MB"),
        ([999_999.5], {"format": "%.3f"}, "1.000 MB"),
        # Binary suffixes
        ([1024**2 - 1], {"binary": True}, "1.0 MiB"),
        ([1024**3 - 1], {"binary": True}, "1.0 GiB"),
        ([-(1024**2 - 1)], {"binary": True}, "-1.0 MiB"),
        # GNU suffixes
        ([1024**2 - 1], {"gnu": True}, "1.0M"),
        ([1024**3 - 1], {"gnu": True}, "1.0G"),
    ],
)
def test_naturalsize_rolls_over_to_next_unit(
    args: list[float], kwargs: dict[str, object], expected: str
) -> None:
    assert humanize.naturalsize(*args, **kwargs) == expected


@pytest.mark.parametrize(
    "args, kwargs, expected",
    [
        # Values that do not round up to the base keep their unit.
        ([999_949], {}, "999.9 kB"),
        ([10**6], {}, "1.0 MB"),
        ([1024**2 - 1024 * 0.06], {"binary": True}, "1023.9 KiB"),
        ([10**34 * 3], {}, "30000.0 QB"),
    ],
)
def test_naturalsize_no_spurious_rollover(
    args: list[float], kwargs: dict[str, object], expected: str
) -> None:
    assert humanize.naturalsize(*args, **kwargs) == expected
