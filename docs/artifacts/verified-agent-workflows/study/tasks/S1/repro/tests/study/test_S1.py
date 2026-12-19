"""Reproduction test for S1: platform_tags() must recognize iPadOS.

On iPadOS, CPython reports ``platform.system() == "iPadOS"`` (while
``sys.platform`` is still ``"ios"``). ``platform_tags()`` must treat that
like iOS and yield iOS platform tags, not fall back to the generic tag.
"""

from __future__ import annotations

import platform
import sys
import sysconfig

import pytest

from packaging import tags


@pytest.fixture
def mock_ipados(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(sys, "platform", "ios")
    monkeypatch.setattr(platform, "system", lambda: "iPadOS")
    monkeypatch.setattr(
        sys.implementation, "_multiarch", "arm64-iphoneos", raising=False
    )
    monkeypatch.setattr(sysconfig, "get_platform", lambda: "ios-17.0-arm64-iphoneos")

    def mock_ios_ver(*args: object) -> tuple[str, str, str, bool]:
        return ("iPadOS", "17.0", "iPad14,1", False)

    monkeypatch.setattr(platform, "ios_ver", mock_ios_ver, raising=False)


@pytest.mark.usefixtures("mock_ipados")
def test_ipados_dispatches_to_ios_platforms(monkeypatch: pytest.MonkeyPatch) -> None:
    expected = ["sillywalk"]
    monkeypatch.setattr(tags, "ios_platforms", lambda *a, **k: iter(expected))
    assert list(tags.platform_tags()) == expected


@pytest.mark.usefixtures("mock_ipados")
def test_ipados_yields_ios_tags() -> None:
    platforms = list(tags.platform_tags())
    assert platforms, "no platform tags yielded"
    assert platforms[0] == "ios_17_0_arm64_iphoneos"
    assert all(p.startswith("ios_") and p.endswith("_arm64_iphoneos") for p in platforms)
    assert "ios_12_0_arm64_iphoneos" in platforms
