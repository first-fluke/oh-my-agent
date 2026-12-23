"""Reproduction for S5: free-threaded wheel tags when a generic ABI comes first.

When the ABIs passed to ``cpython_tags`` list a generic ABI (``abi3``,
``abi3t`` or ``none``) before the free-threaded CPython ABI (e.g. ``cp315t``),
the interpreter must still be treated as free-threaded: the result must be the
same as when the free-threaded ABI is given alone or first.
"""

import pytest

from packaging import tags

PLATFORM = "platform"

EXPECTED_315T = [
    tags.Tag("cp315", "cp315t", PLATFORM),
    tags.Tag("cp315", "abi3t", PLATFORM),
    tags.Tag("cp315", "none", PLATFORM),
] + [tags.Tag(f"cp3{minor}", "abi3t", PLATFORM) for minor in range(14, 1, -1)]


def test_free_threaded_abi_alone_baseline():
    result = list(tags.cpython_tags((3, 15), ["cp315t"], [PLATFORM]))
    assert result == EXPECTED_315T


@pytest.mark.parametrize(
    "abis",
    [
        ["abi3t", "cp315t"],
        ["none", "cp315t"],
        ["abi3", "cp315t"],
        ["none", "abi3t", "cp315t"],
    ],
)
def test_free_threaded_tags_when_generic_abi_first(abis):
    result = list(tags.cpython_tags((3, 15), abis, [PLATFORM]))
    assert result == EXPECTED_315T


@pytest.mark.parametrize("abis", [["abi3t", "cp315t"], ["none", "cp315t"]])
def test_no_gil_abi3_tags_for_free_threaded(abis):
    result = list(tags.cpython_tags((3, 15), abis, [PLATFORM]))
    assert all(tag.abi != "abi3" for tag in result)
    assert tags.Tag("cp315", "abi3t", PLATFORM) in result
