"""Reproduction test for S15: accept licenses added in SPDX 3.28 and 3.29.

The SPDX license list bundled with packaging must cover at least release
3.29 of the SPDX License List, so that identifiers introduced in 3.28 and
3.29 are accepted by ``canonicalize_license_expression``.
"""

from packaging.licenses import canonicalize_license_expression
from packaging.licenses._spdx import EXCEPTIONS, LICENSES, VERSION


def test_bundled_spdx_list_covers_3_29() -> None:
    major, minor = (int(part) for part in VERSION.split(".")[:2])
    assert (major, minor) >= (3, 29), VERSION


def test_every_bundled_license_is_accepted() -> None:
    for key, entry in LICENSES.items():
        assert canonicalize_license_expression(key) == entry["id"]


def test_every_bundled_exception_is_accepted() -> None:
    for key, entry in EXCEPTIONS.items():
        expr = f"MIT WITH {key}"
        assert canonicalize_license_expression(expr) == f"MIT WITH {entry['id']}"
