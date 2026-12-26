# Overhead probe on Windows-11-10.0.26300-SP0

- **Machine:** AMD Ryzen 5 5600G with Radeon Graphics, 12 logical processors. OMA 27.6.1, Node.js v26.15.1, Python 3.13.17, git version 2.55.0.windows.3.
- **Times:** seconds, the median and in brackets the first and the third quartile of 10 repetitions. "verify, added" is the time of `oma agent verify --required` minus that of the bare check right before it.
- **Inputs:** `files` declares a few files, `directory` one directory, and `none` nothing, so that OMA hashes every tracked file.

| Repository | Tracked files | Check | Inputs | Files in them | MB | Bare check | verify, added | begin | finish | resume --dry-run |
|---|---|---|---|---|---|---|---|---|---|---|
| packaging | 150 | nothing | files | 5 | 0.1 | 0.041 (0.040 to 0.042) | 0.812 (0.804 to 0.814) | 0.492 (0.488 to 0.521) | 0.467 (0.466 to 0.473) | 0.435 (0.432 to 0.439) |
| packaging | 150 | nothing | directory | 23 | 0.5 | 0.042 (0.041 to 0.043) | 0.812 (0.806 to 0.860) | 0.497 (0.493 to 0.549) | 0.480 (0.472 to 0.529) | 0.441 (0.436 to 0.444) |
| packaging | 150 | nothing | none | 150 | 1.8 | 0.041 (0.040 to 0.042) | 1.060 (1.031 to 1.103) | 0.607 (0.603 to 0.729) | 0.588 (0.584 to 0.644) | 0.562 (0.553 to 0.616) |
| packaging | 150 | suite | files | 5 | 0.1 | 6.386 (6.349 to 6.428) | 0.871 (0.834 to 0.881) | 0.496 (0.493 to 0.512) | 0.473 (0.472 to 0.475) | 0.446 (0.441 to 0.468) |
| packaging | 150 | suite | directory | 23 | 0.5 | 6.337 (6.315 to 6.345) | 0.931 (0.856 to 0.970) | 0.506 (0.495 to 0.547) | 0.479 (0.474 to 0.483) | 0.442 (0.439 to 0.444) |
| packaging | 150 | suite | none | 150 | 1.8 | 6.370 (6.330 to 6.399) | 1.177 (1.121 to 1.222) | 0.619 (0.610 to 0.638) | 0.591 (0.588 to 0.604) | 0.560 (0.558 to 0.560) |
| humanize | 90 | nothing | files | 3 | 0.0 | 0.041 (0.041 to 0.042) | 0.814 (0.811 to 0.852) | 0.494 (0.490 to 0.502) | 0.473 (0.469 to 0.476) | 0.443 (0.439 to 0.452) |
| humanize | 90 | nothing | directory | 77 | 0.4 | 0.042 (0.041 to 0.042) | 0.847 (0.838 to 0.858) | 0.513 (0.507 to 0.517) | 0.487 (0.485 to 0.497) | 0.454 (0.452 to 0.458) |
| humanize | 90 | nothing | none | 90 | 0.4 | 0.041 (0.041 to 0.042) | 1.087 (1.035 to 1.115) | 0.676 (0.614 to 0.798) | 0.591 (0.590 to 0.637) | 0.561 (0.553 to 0.610) |
| humanize | 90 | suite | files | 3 | 0.0 | 0.909 (0.895 to 0.951) | 0.898 (0.848 to 0.928) | 0.491 (0.487 to 0.495) | 0.474 (0.470 to 0.479) | 0.443 (0.437 to 0.449) |
| humanize | 90 | suite | directory | 77 | 0.4 | 0.892 (0.882 to 0.940) | 0.938 (0.908 to 0.982) | 0.508 (0.504 to 0.512) | 0.487 (0.484 to 0.488) | 0.456 (0.454 to 0.459) |
| humanize | 90 | suite | none | 90 | 0.4 | 0.923 (0.889 to 0.987) | 1.133 (1.086 to 1.164) | 0.611 (0.607 to 0.667) | 0.597 (0.592 to 0.647) | 0.557 (0.551 to 0.605) |
| semver | 151 | nothing | files | 5 | 0.0 | 0.042 (0.042 to 0.043) | 0.822 (0.812 to 0.835) | 0.502 (0.496 to 0.507) | 0.478 (0.472 to 0.487) | 0.454 (0.443 to 0.498) |
| semver | 151 | nothing | directory | 24 | 0.0 | 0.042 (0.041 to 0.042) | 0.826 (0.818 to 0.872) | 0.515 (0.504 to 0.549) | 0.479 (0.475 to 0.540) | 0.445 (0.442 to 0.452) |
| semver | 151 | nothing | none | 151 | 0.3 | 0.042 (0.042 to 0.043) | 1.080 (1.044 to 1.111) | 0.621 (0.613 to 0.787) | 0.594 (0.592 to 0.599) | 0.568 (0.562 to 0.571) |
| semver | 151 | suite | files | 5 | 0.0 | 0.626 (0.617 to 0.667) | 0.865 (0.842 to 0.877) | 0.499 (0.497 to 0.506) | 0.478 (0.476 to 0.481) | 0.441 (0.439 to 0.445) |
| semver | 151 | suite | directory | 24 | 0.0 | 0.618 (0.615 to 0.628) | 0.899 (0.891 to 0.924) | 0.505 (0.499 to 0.511) | 0.480 (0.477 to 0.484) | 0.440 (0.437 to 0.447) |
| semver | 151 | suite | none | 151 | 0.3 | 0.628 (0.615 to 0.682) | 1.139 (1.091 to 1.170) | 0.631 (0.619 to 0.658) | 0.632 (0.600 to 0.665) | 0.565 (0.560 to 0.640) |
| picomatch | 79 | nothing | files | 4 | 0.1 | 0.042 (0.042 to 0.044) | 0.820 (0.810 to 0.825) | 0.509 (0.499 to 0.555) | 0.472 (0.471 to 0.476) | 0.444 (0.442 to 0.446) |
| picomatch | 79 | nothing | directory | 5 | 0.1 | 0.042 (0.041 to 0.042) | 0.811 (0.809 to 0.814) | 0.496 (0.491 to 0.502) | 0.477 (0.473 to 0.478) | 0.445 (0.441 to 0.447) |
| picomatch | 79 | nothing | none | 79 | 0.8 | 0.042 (0.041 to 0.043) | 1.063 (1.023 to 1.090) | 0.606 (0.605 to 0.617) | 0.590 (0.583 to 0.594) | 0.552 (0.549 to 0.607) |
| picomatch | 79 | suite | files | 4 | 0.1 | 0.166 (0.165 to 0.166) | 0.707 (0.700 to 0.721) | 0.498 (0.496 to 0.503) | 0.479 (0.476 to 0.483) | 0.443 (0.439 to 0.446) |
| picomatch | 79 | suite | directory | 5 | 0.1 | 0.165 (0.164 to 0.166) | 0.700 (0.697 to 0.706) | 0.499 (0.493 to 0.527) | 0.478 (0.477 to 0.480) | 0.439 (0.438 to 0.445) |
| picomatch | 79 | suite | none | 79 | 0.8 | 0.165 (0.165 to 0.166) | 0.914 (0.903 to 1.040) | 0.625 (0.614 to 0.647) | 0.617 (0.582 to 0.653) | 0.550 (0.548 to 0.556) |
| cpython | 5,034 | nothing | files | 3 | 0.0 | 0.042 (0.042 to 0.043) | 0.814 (0.813 to 0.817) | 0.499 (0.493 to 0.528) | 0.473 (0.470 to 0.478) | 0.439 (0.437 to 0.444) |
| cpython | 5,034 | nothing | directory | 2,325 | 46.4 | 0.042 (0.041 to 0.042) | 1.406 (1.384 to 1.429) | 0.787 (0.782 to 0.798) | 0.756 (0.750 to 0.771) | 0.732 (0.727 to 0.747) |
| cpython | 5,034 | nothing | none | 5,034 | 111.4 | 0.042 (0.041 to 0.043) | 2.343 (2.275 to 2.388) | 1.292 (1.236 to 1.338) | 1.223 (1.217 to 1.273) | 1.203 (1.193 to 1.206) |
| node | 52,645 | nothing | files | 3 | 0.2 | 0.043 (0.042 to 0.043) | 0.823 (0.819 to 0.839) | 0.508 (0.499 to 0.552) | 0.478 (0.476 to 0.483) | 0.444 (0.444 to 0.449) |
| node | 52,645 | nothing | directory | 482 | 7.4 | 0.042 (0.042 to 0.043) | 0.924 (0.916 to 0.937) | 0.564 (0.561 to 0.609) | 0.534 (0.533 to 0.536) | 0.506 (0.502 to 0.509) |
| node | 52,645 | nothing | none | 52,645 | 713.5 | 0.042 (0.042 to 0.043) | 13.332 (13.275 to 13.357) | 7.133 (7.099 to 7.236) | 7.120 (7.080 to 7.159) | 7.059 (7.019 to 7.076) |

Bytes that OMA stores for one run:

| Repository | Check | Inputs | Run record | Claim | Plan pin | Execution ledger | Resume report | Other files |
|---|---|---|---|---|---|---|---|---|
| packaging | nothing | files | 1847 | 78 | 248 | 418 | 423 | 913 |
| packaging | nothing | directory | 1700 | 78 | 256 | 426 | 427 | 933 |
| packaging | nothing | none | 1645 | 78 | 246 | 416 | 422 | 908 |
| packaging | suite | files | 2219 | 78 | 244 | 414 | 421 | 1144 |
| packaging | suite | directory | 2072 | 78 | 252 | 422 | 425 | 1168 |
| packaging | suite | none | 2017 | 78 | 242 | 412 | 420 | 1138 |
| humanize | nothing | files | 1760 | 78 | 248 | 416 | 422 | 913 |
| humanize | nothing | directory | 1696 | 78 | 256 | 424 | 426 | 933 |
| humanize | nothing | none | 1642 | 78 | 246 | 414 | 421 | 908 |
| humanize | suite | files | 1980 | 78 | 244 | 412 | 420 | 1143 |
| humanize | suite | directory | 1916 | 78 | 252 | 420 | 424 | 1167 |
| humanize | suite | none | 1862 | 78 | 242 | 409 | 419 | 1136 |
| semver | nothing | files | 1807 | 78 | 248 | 412 | 420 | 913 |
| semver | nothing | directory | 1687 | 78 | 256 | 420 | 424 | 933 |
| semver | nothing | none | 1636 | 78 | 246 | 410 | 419 | 908 |
| semver | suite | files | 2085 | 78 | 244 | 408 | 418 | 1141 |
| semver | suite | directory | 1965 | 78 | 252 | 416 | 422 | 1165 |
| semver | suite | none | 1914 | 78 | 242 | 406 | 417 | 1135 |
| picomatch | nothing | files | 1774 | 78 | 248 | 417 | 423 | 912 |
| picomatch | nothing | directory | 1690 | 78 | 256 | 426 | 427 | 933 |
| picomatch | nothing | none | 1645 | 78 | 246 | 416 | 422 | 908 |
| picomatch | suite | files | 2000 | 78 | 244 | 414 | 421 | 901 |
| picomatch | suite | directory | 1916 | 78 | 252 | 422 | 425 | 921 |
| picomatch | suite | none | 1871 | 78 | 242 | 412 | 420 | 896 |
| cpython | nothing | files | 1724 | 78 | 248 | 396 | 412 | 913 |
| cpython | nothing | directory | 1657 | 78 | 256 | 403 | 416 | 932 |
| cpython | nothing | none | 1612 | 78 | 246 | 394 | 411 | 908 |
| node | nothing | files | 1689 | 78 | 248 | 390 | 409 | 913 |
| node | nothing | directory | 1648 | 78 | 256 | 398 | 413 | 933 |
| node | nothing | none | 1603 | 78 | 246 | 388 | 408 | 908 |

The same with more receipts in one run (packaging, `nothing`, `files`):

| Receipts | Run record | Claim | Plan pin | Execution ledger | Resume report | Other files |
|---|---|---|---|---|---|---|
| 1 | 1815 | 78 | 216 | 386 | 407 | 833 |
| 2 | 2263 | 78 | 216 | 602 | 407 | 899 |
| 5 | 3607 | 78 | 216 | 1248 | 407 | 1095 |
| 10 | 5849 | 78 | 218 | 2340 | 408 | 1431 |
| 20 | 10329 | 78 | 218 | 4510 | 408 | 2091 |
| 50 | 23769 | 78 | 218 | 11014 | 408 | 4065 |
