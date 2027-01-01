"""The second task of S17, written by the study (DESIGN-2.md, section 3): the default context of Marker.evaluate."""

from __future__ import annotations

import pytest

from packaging.markers import Marker, UndefinedEnvironmentName


def test_a_marker_about_extra_needs_a_value() -> None:
    with pytest.raises(UndefinedEnvironmentName):
        Marker('extra == "docs"').evaluate()


def test_the_value_is_used() -> None:
    assert Marker('extra == "docs"').evaluate({"extra": "docs"})
    assert not Marker('extra == "docs"').evaluate({"extra": "tests"})


def test_the_old_default_is_there_by_its_name() -> None:
    assert not Marker('extra == "docs"').evaluate(context="metadata")
