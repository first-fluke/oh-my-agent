"""Reproduction for S5: free-threaded wheel tags when a generic ABI comes first.

When the list of ABIs passed to ``cpython_tags`` names a generic ABI
(``none`` or the stable ``abi3t``) before the free-threaded ABI
(e.g. ``cp315t``), the interpreter must still be treated as free-threaded:
the ``abi3t`` stable-ABI tags are generated and GIL-only ``abi3`` tags are not.
"""

import pytest

from packaging import tags

PLATFORMS = ["plat1", "plat2"]


def _expected(version, abi):
    return list(tags.cpython_tags(version, [abi], PLATFORMS))


@pytest.mark.parametrize(
    ("version", "abi"),
    [((3, 15), "cp315t"), ((3, 14), "cp314t"), ((3, 13), "cp313t")],
)
@pytest.mark.parametrize(
    "generic_first",
    [["none"], ["abi3t"], ["none", "abi3t"], ["abi3t", "none"]],
)
def test_free_threaded_tags_with_generic_abi_first(version, abi, generic_first):
    result = list(tags.cpython_tags(version, [*generic_first, abi], PLATFORMS))

    abis = {t.abi for t in result}
    assert "abi3" not in abis
    assert "abi3t" in abis
    # Same tags, same order, as when only the free-threaded ABI is given.
    assert result == _expected(version, abi)
    assert result[0] == tags.Tag(f"cp{version[0]}{version[1]}", abi, "plat1")
    assert len(result) == len(set(result))


def test_free_threaded_with_abi3_first_yields_no_abi3_tags():
    result = list(tags.cpython_tags((3, 15), ["abi3", "cp315t"], PLATFORMS))
    assert result[0] == tags.Tag("cp315", "cp315t", "plat1")
    assert tags.Tag("cp315", "abi3t", "plat1") in result
    assert tags.Tag("cp314", "abi3t", "plat1") in result
    assert not any(t.abi == "abi3" for t in result)
