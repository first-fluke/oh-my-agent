"""Reproduction test for S9: defer formatting parse exception messages.

Building the human-readable message of a parse error (message, source line
and the ``~~~^`` marker line) should not happen when the error is raised;
it should only happen when the exception is actually turned into a string.
"""

from __future__ import annotations

import pickle

import pytest

from packaging import _tokenizer
from packaging.markers import InvalidMarker, Marker
from packaging.requirements import InvalidRequirement, Requirement


def _expected_display(message: str, source: str, span: tuple[int, int]) -> str:
    marker = " " * span[0] + "~" * (span[1] - span[0]) + "^"
    return f"{message}\n    {source}\n    {marker}"


@pytest.fixture
def format_calls(monkeypatch: pytest.MonkeyPatch) -> list[object]:
    calls: list[object] = []
    original = _tokenizer.ParserSyntaxError.__str__

    def counting_str(self: _tokenizer.ParserSyntaxError) -> str:
        calls.append(self)
        return original(self)

    monkeypatch.setattr(_tokenizer.ParserSyntaxError, "__str__", counting_str)
    return calls


CASES = [
    (
        InvalidRequirement,
        Requirement,
        "name[bar",
        "Expected matching RIGHT_BRACKET for LEFT_BRACKET, after extras",
        (4, 8),
    ),
    (
        InvalidRequirement,
        Requirement,
        "name @",
        "Expected URL after @",
        (6, 6),
    ),
    (
        InvalidMarker,
        Marker,
        'os_name == "C:\\"',
        "Invalid quoted string",
        (11, 16),
    ),
    (
        InvalidMarker,
        Marker,
        "os_name ==",
        "Expected a marker variable or quoted string",
        (10, 10),
    ),
]


@pytest.mark.parametrize(("exc_type", "factory", "source", "message", "span"), CASES)
def test_parse_error_message_not_formatted_when_raised(
    format_calls: list[object],
    monkeypatch: pytest.MonkeyPatch,
    exc_type: type[Exception],
    factory: object,
    source: str,
    message: str,
    span: tuple[int, int],
) -> None:
    caught: Exception | None = None
    try:
        factory(source)  # type: ignore[operator]
    except exc_type as exc:
        caught = exc
    assert caught is not None

    # Raising the public exception must not have formatted the display text.
    assert format_calls == []

    # Structured details are available without formatting.
    assert caught.message == message  # type: ignore[attr-defined]
    assert caught.source == source  # type: ignore[attr-defined]
    assert caught.span == span  # type: ignore[attr-defined]

    # Formatting on demand still yields the full display text.
    monkeypatch.undo()
    expected = _expected_display(message, source, span)
    assert str(caught) == expected

    loaded = pickle.loads(pickle.dumps(caught))
    assert type(loaded) is exc_type
    assert str(loaded) == expected
    assert loaded.message == message
    assert loaded.source == source
    assert loaded.span == span


@pytest.mark.parametrize("exc_type", [InvalidRequirement, InvalidMarker])
def test_manual_construction_unchanged(exc_type: type[Exception]) -> None:
    err = exc_type("custom")
    assert str(err) == "custom"
    assert err.message == "custom"  # type: ignore[attr-defined]
    assert err.source is None  # type: ignore[attr-defined]
    assert err.span is None  # type: ignore[attr-defined]
