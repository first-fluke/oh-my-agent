# Round two

The design is [DESIGN-2.md](../DESIGN-2.md). This folder has what only round two uses. The rest it takes from the folders beside this one.

| Path | Contents |
|---|---|
| `lot.json` | The lot of section 9.3: the first pulse of the NIST beacon after the merge of the design, as the beacon gave it on 27 December 2026. Its `outputValue` starts with E, so Q2 is in humanize. Look it up again at [the beacon](https://beacon.nist.gov/beacon/2.0/chain/2/pulse/2081136). |
| `selection.py` | The choice of the commits (section 9 and Amendment 1), and the replacement of one after its third draft (section 10). |
| `merged.py` | Upstream's fixes of one session, one after the other on the base of the oldest. |
| `selftest.py`, `selftest_selection.py` | The self-test. It needs Git, Node.js and Python. It uses toy projects and calls no model. |

All of it runs in CI, in the workflow `study-round-2.yml`. The manual step `selection` chooses the commits. It counts once, and what it printed is kept here.
