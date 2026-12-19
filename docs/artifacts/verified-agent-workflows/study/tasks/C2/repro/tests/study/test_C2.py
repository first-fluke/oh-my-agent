"""Reproduction test for C2: expose syntax error details on InvalidRequirement
and InvalidMarker.

When a requirement or marker string fails to parse, the raised exception
should carry the parser's syntax error details (the error message, the source
text being parsed and the span of the offending text) as attributes, matching
the attributes of the underlying ``ParserSyntaxError``.
"""

from __future__ import annotations

import pytest

from packaging.markers import InvalidMarker, Marker
from packaging.requirements import InvalidRequirement, Requirement

REQUIREMENT_CASES = [
    ("name @ ", "Expected URL after @", (7, 7)),
    (
        "foo[bar",
        "Expected matching RIGHT_BRACKET for LEFT_BRACKET, after extras",
        (3, 7),
    ),
    (
        "foo >= 1.0 ; os_name ===",
        "Expected a marker variable or quoted string",
        (24, 24),
    ),
]

MARKER_CASES = [
    ("python_version >", "Expected a marker variable or quoted string", (16, 16)),
    (
        'os_name == "a" and',
        "Expected a marker variable or quoted string",
        (18, 18),
    ),
]


@pytest.mark.parametrize(("source", "message", "span"), REQUIREMENT_CASES)
def test_invalid_requirement_exposes_syntax_details(
    source: str, message: str, span: tuple[int, int]
) -> None:
    with pytest.raises(InvalidRequirement) as exc_info:
        Requirement(source)

    exc = exc_info.value
    assert exc.message == message
    assert exc.source == source
    assert tuple(exc.span) == span
    # The human-readable rendering is unchanged.
    assert str(exc) == str(exc.__cause__)
    assert str(exc).startswith(message + "\n    " + source + "\n")


@pytest.mark.parametrize(("source", "message", "span"), MARKER_CASES)
def test_invalid_marker_exposes_syntax_details(
    source: str, message: str, span: tuple[int, int]
) -> None:
    with pytest.raises(InvalidMarker) as exc_info:
        Marker(source)

    exc = exc_info.value
    assert exc.message == message
    assert exc.source == source
    assert tuple(exc.span) == span
    # The human-readable rendering is unchanged.
    assert str(exc) == str(exc.__cause__)
    assert str(exc).startswith(message + "\n    " + source + "\n")
