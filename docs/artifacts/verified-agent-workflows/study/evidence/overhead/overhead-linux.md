# Overhead probe on Linux-7.0.0-1021-aws-x86_64-with-glibc2.43

- **Machine:** Intel(R) Xeon(R) 6975P-C, 4 logical processors. OMA 27.6.1, Node.js v26.15.0, Python 3.13.18, git version 2.56.1.
- **Times:** seconds, the median and in brackets the first and the third quartile of 10 repetitions. "verify, added" is the time of `oma agent verify --required` minus that of the bare check right before it.
- **Inputs:** `files` declares a few files, `directory` one directory, and `none` nothing, so that OMA hashes every tracked file.

| Repository | Tracked files | Check | Inputs | Files in them | MB | Bare check | verify, added | begin | finish | resume --dry-run |
|---|---|---|---|---|---|---|---|---|---|---|
| packaging | 150 | nothing | files | 5 | 0.1 | 0.020 (0.019 to 0.021) | 0.453 (0.451 to 0.457) | 0.442 (0.441 to 0.450) | 0.446 (0.443 to 0.448) | 0.439 (0.435 to 0.444) |
| packaging | 150 | nothing | directory | 23 | 0.5 | 0.020 (0.019 to 0.022) | 0.454 (0.444 to 0.467) | 0.446 (0.442 to 0.453) | 0.447 (0.446 to 0.457) | 0.439 (0.439 to 0.442) |
| packaging | 150 | nothing | none | 150 | 1.8 | 0.021 (0.020 to 0.022) | 0.483 (0.479 to 0.485) | 0.462 (0.460 to 0.468) | 0.467 (0.461 to 0.469) | 0.458 (0.454 to 0.464) |
| packaging | 150 | suite | files | 5 | 0.1 | 4.970 (4.960 to 4.981) | 0.421 (0.409 to 0.431) | 0.451 (0.442 to 0.455) | 0.451 (0.446 to 0.460) | 0.441 (0.434 to 0.451) |
| packaging | 150 | suite | directory | 23 | 0.5 | 4.949 (4.946 to 4.969) | 0.438 (0.419 to 0.448) | 0.446 (0.442 to 0.451) | 0.448 (0.444 to 0.457) | 0.441 (0.433 to 0.447) |
| packaging | 150 | suite | none | 150 | 1.8 | 4.956 (4.940 to 4.960) | 0.474 (0.452 to 0.497) | 0.468 (0.459 to 0.478) | 0.473 (0.467 to 0.476) | 0.463 (0.455 to 0.468) |
| humanize | 90 | nothing | files | 3 | 0.0 | 0.020 (0.020 to 0.021) | 0.451 (0.449 to 0.463) | 0.452 (0.437 to 0.454) | 0.444 (0.438 to 0.452) | 0.447 (0.437 to 0.450) |
| humanize | 90 | nothing | directory | 77 | 0.4 | 0.019 (0.019 to 0.020) | 0.458 (0.450 to 0.476) | 0.445 (0.440 to 0.459) | 0.446 (0.445 to 0.456) | 0.444 (0.435 to 0.451) |
| humanize | 90 | nothing | none | 90 | 0.4 | 0.020 (0.019 to 0.020) | 0.478 (0.474 to 0.483) | 0.468 (0.453 to 0.474) | 0.466 (0.460 to 0.473) | 0.458 (0.445 to 0.465) |
| humanize | 90 | suite | files | 3 | 0.0 | 0.398 (0.397 to 0.399) | 0.439 (0.435 to 0.442) | 0.441 (0.438 to 0.448) | 0.442 (0.440 to 0.445) | 0.433 (0.432 to 0.442) |
| humanize | 90 | suite | directory | 77 | 0.4 | 0.398 (0.397 to 0.400) | 0.447 (0.440 to 0.451) | 0.442 (0.441 to 0.449) | 0.444 (0.438 to 0.450) | 0.435 (0.434 to 0.443) |
| humanize | 90 | suite | none | 90 | 0.4 | 0.398 (0.395 to 0.399) | 0.475 (0.467 to 0.484) | 0.456 (0.453 to 0.463) | 0.456 (0.452 to 0.465) | 0.448 (0.446 to 0.452) |
| semver | 151 | nothing | files | 5 | 0.0 | 0.021 (0.020 to 0.022) | 0.441 (0.439 to 0.444) | 0.436 (0.430 to 0.438) | 0.434 (0.430 to 0.439) | 0.429 (0.427 to 0.431) |
| semver | 151 | nothing | directory | 24 | 0.0 | 0.020 (0.020 to 0.020) | 0.443 (0.442 to 0.446) | 0.435 (0.431 to 0.437) | 0.435 (0.427 to 0.441) | 0.431 (0.429 to 0.433) |
| semver | 151 | nothing | none | 151 | 0.3 | 0.021 (0.020 to 0.022) | 0.472 (0.469 to 0.476) | 0.453 (0.443 to 0.455) | 0.455 (0.452 to 0.457) | 0.450 (0.445 to 0.451) |
| semver | 151 | suite | files | 5 | 0.0 | 0.542 (0.524 to 0.548) | 0.435 (0.433 to 0.446) | 0.431 (0.430 to 0.436) | 0.437 (0.436 to 0.442) | 0.428 (0.426 to 0.430) |
| semver | 151 | suite | directory | 24 | 0.0 | 0.533 (0.529 to 0.540) | 0.445 (0.433 to 0.448) | 0.433 (0.430 to 0.437) | 0.435 (0.433 to 0.438) | 0.428 (0.428 to 0.432) |
| semver | 151 | suite | none | 151 | 0.3 | 0.528 (0.525 to 0.530) | 0.477 (0.469 to 0.491) | 0.451 (0.449 to 0.452) | 0.456 (0.455 to 0.457) | 0.448 (0.445 to 0.451) |
| picomatch | 79 | nothing | files | 4 | 0.1 | 0.020 (0.019 to 0.021) | 0.444 (0.442 to 0.448) | 0.436 (0.432 to 0.440) | 0.439 (0.436 to 0.444) | 0.436 (0.432 to 0.437) |
| picomatch | 79 | nothing | directory | 5 | 0.1 | 0.020 (0.020 to 0.021) | 0.446 (0.442 to 0.450) | 0.431 (0.427 to 0.440) | 0.436 (0.433 to 0.440) | 0.431 (0.426 to 0.432) |
| picomatch | 79 | nothing | none | 79 | 0.8 | 0.021 (0.020 to 0.021) | 0.472 (0.465 to 0.476) | 0.452 (0.450 to 0.461) | 0.455 (0.452 to 0.461) | 0.448 (0.446 to 0.454) |
| picomatch | 79 | suite | files | 4 | 0.1 | 0.105 (0.105 to 0.107) | 0.451 (0.448 to 0.455) | 0.449 (0.448 to 0.451) | 0.452 (0.448 to 0.454) | 0.441 (0.440 to 0.442) |
| picomatch | 79 | suite | directory | 5 | 0.1 | 0.105 (0.103 to 0.105) | 0.449 (0.447 to 0.451) | 0.447 (0.446 to 0.450) | 0.451 (0.448 to 0.454) | 0.441 (0.440 to 0.442) |
| picomatch | 79 | suite | none | 79 | 0.8 | 0.104 (0.104 to 0.106) | 0.480 (0.480 to 0.483) | 0.466 (0.464 to 0.470) | 0.471 (0.468 to 0.474) | 0.461 (0.459 to 0.464) |
| cpython | 5,034 | nothing | files | 3 | 0.0 | 0.020 (0.020 to 0.021) | 0.455 (0.450 to 0.461) | 0.452 (0.449 to 0.455) | 0.449 (0.448 to 0.452) | 0.443 (0.441 to 0.447) |
| cpython | 5,034 | nothing | directory | 2,325 | 46.4 | 0.020 (0.019 to 0.021) | 0.574 (0.570 to 0.577) | 0.492 (0.490 to 0.499) | 0.498 (0.495 to 0.499) | 0.491 (0.489 to 0.492) |
| cpython | 5,034 | nothing | none | 5,034 | 111.4 | 0.022 (0.021 to 0.023) | 0.798 (0.797 to 0.799) | 0.616 (0.613 to 0.617) | 0.619 (0.614 to 0.621) | 0.611 (0.608 to 0.611) |
| node | 52,645 | nothing | files | 3 | 0.2 | 0.021 (0.020 to 0.021) | 0.458 (0.453 to 0.465) | 0.454 (0.449 to 0.458) | 0.451 (0.449 to 0.455) | 0.445 (0.444 to 0.447) |
| node | 52,645 | nothing | directory | 482 | 7.4 | 0.020 (0.020 to 0.021) | 0.486 (0.481 to 0.488) | 0.463 (0.460 to 0.466) | 0.462 (0.459 to 0.465) | 0.459 (0.456 to 0.462) |
| node | 52,645 | nothing | none | 52,645 | 713.5 | 0.020 (0.020 to 0.021) | 2.699 (2.664 to 2.739) | 1.562 (1.558 to 1.585) | 1.574 (1.563 to 1.580) | 1.568 (1.552 to 1.580) |

Bytes that OMA stores for one run:

| Repository | Check | Inputs | Run record | Claim | Plan pin | Execution ledger | Resume report | Other files |
|---|---|---|---|---|---|---|---|---|
| packaging | nothing | files | 1833 | 78 | 248 | 427 | 428 | 1178 |
| packaging | nothing | directory | 1686 | 78 | 256 | 435 | 432 | 1202 |
| packaging | nothing | none | 1631 | 78 | 246 | 425 | 427 | 1172 |
| packaging | suite | files | 2205 | 78 | 244 | 423 | 426 | 1164 |
| packaging | suite | directory | 2058 | 78 | 252 | 431 | 430 | 1188 |
| packaging | suite | none | 2003 | 78 | 242 | 421 | 425 | 1158 |
| humanize | nothing | files | 1746 | 78 | 248 | 425 | 427 | 1177 |
| humanize | nothing | directory | 1682 | 78 | 256 | 433 | 431 | 1201 |
| humanize | nothing | none | 1628 | 78 | 246 | 423 | 426 | 1171 |
| humanize | suite | files | 1966 | 78 | 244 | 422 | 425 | 1167 |
| humanize | suite | directory | 1902 | 78 | 252 | 430 | 429 | 1191 |
| humanize | suite | none | 1848 | 78 | 242 | 420 | 424 | 1161 |
| semver | nothing | files | 1793 | 78 | 248 | 422 | 425 | 1179 |
| semver | nothing | directory | 1673 | 78 | 256 | 430 | 429 | 1203 |
| semver | nothing | none | 1622 | 78 | 246 | 420 | 424 | 1173 |
| semver | suite | files | 2071 | 78 | 244 | 418 | 423 | 1165 |
| semver | suite | directory | 1951 | 78 | 252 | 426 | 427 | 1189 |
| semver | suite | none | 1900 | 78 | 242 | 416 | 422 | 1159 |
| picomatch | nothing | files | 1760 | 78 | 248 | 428 | 428 | 1182 |
| picomatch | nothing | directory | 1676 | 78 | 256 | 436 | 432 | 1206 |
| picomatch | nothing | none | 1631 | 78 | 246 | 426 | 427 | 1176 |
| picomatch | suite | files | 1986 | 78 | 244 | 424 | 426 | 1168 |
| picomatch | suite | directory | 1902 | 78 | 252 | 432 | 430 | 1192 |
| picomatch | suite | none | 1857 | 78 | 242 | 422 | 425 | 1162 |
| cpython | nothing | files | 1713 | 78 | 248 | 408 | 418 | 1172 |
| cpython | nothing | directory | 1646 | 78 | 256 | 416 | 422 | 1196 |
| cpython | nothing | none | 1601 | 78 | 246 | 406 | 417 | 1166 |
| node | nothing | files | 1678 | 78 | 248 | 402 | 415 | 1169 |
| node | nothing | directory | 1637 | 78 | 256 | 410 | 419 | 1193 |
| node | nothing | none | 1592 | 78 | 246 | 400 | 414 | 1163 |

The same with more receipts in one run (packaging, `nothing`, `files`):

| Receipts | Run record | Claim | Plan pin | Execution ledger | Resume report | Other files |
|---|---|---|---|---|---|---|
| 1 | 1801 | 78 | 216 | 395 | 412 | 1082 |
| 2 | 2254 | 78 | 216 | 615 | 412 | 1397 |
| 5 | 3613 | 78 | 216 | 1275 | 412 | 2342 |
| 10 | 5880 | 78 | 218 | 2386 | 413 | 3932 |
| 20 | 10410 | 78 | 218 | 4596 | 413 | 7092 |
| 50 | 24000 | 78 | 218 | 11226 | 413 | 16572 |
