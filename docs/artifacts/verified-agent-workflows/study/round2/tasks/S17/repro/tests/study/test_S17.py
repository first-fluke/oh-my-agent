"""Reproduction test for S17.

Task: fix(requirements): parse === followed by a spaced specifier (#1531)

A requirement whose specifier list has an ``===`` specifier followed by a
comma and then whitespace before the next specifier must parse, and give the
same specifiers as the specifier list parsed on its own by SpecifierSet.
"""

from __future__ import annotations

import pytest

from packaging.requirements import Requirement
from packaging.specifiers import SpecifierSet


@pytest.mark.parametrize(
    ("requirement", "specifiers"),
    [
        ("name===1.0, >=2", "===1.0, >=2"),
        ("name===1.0, >= 2", "===1.0, >= 2"),
        ("name === 1.0, >=2", "===1.0, >=2"),
        ("name===1.0,  <3", "===1.0, <3"),
        ("name===1.0,\t>=2", "===1.0, >=2"),
        ("name===1.0, !=2.0, <3", "===1.0, !=2.0, <3"),
        ("name>=0.5, ===1.0, <3", ">=0.5, ===1.0, <3"),
        ("name===foobar, ==1.0", "===foobar, ==1.0"),
        ("name (===1.0, >=2)", "===1.0, >=2"),
        ("name[extra]===1.0, >=2", "===1.0, >=2"),
    ],
)
def test_arbitrary_equality_followed_by_spaced_specifier(
    requirement: str, specifiers: str
) -> None:
    req = Requirement(requirement)
    assert req.name == "name"
    assert req.specifier == SpecifierSet(specifiers)
    assert len(req.specifier) == len(SpecifierSet(specifiers))
    assert req.marker is None
    assert req.url is None


@pytest.mark.parametrize(
    "requirement",
    [
        'name===1.0, >=2; python_version >= "3"',
        'name===1.0, >=2 ; python_version >= "3"',
    ],
)
def test_arbitrary_equality_followed_by_spaced_specifier_and_marker(
    requirement: str,
) -> None:
    req = Requirement(requirement)
    assert req.name == "name"
    assert req.specifier == SpecifierSet("===1.0, >=2")
    assert len(req.specifier) == 2
    assert req.marker is not None
    assert str(req.marker) == 'python_version >= "3"'


def test_arbitrary_equality_followed_by_spaced_specifier_round_trips() -> None:
    req = Requirement("name===1.0, >=2")
    assert Requirement(str(req)) == req
