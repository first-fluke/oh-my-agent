# Back office

- `src/orders/`: which warehouse sends which piece
- `src/tax/`: tax on an invoice line
- `src/export/`: the nightly CSV for the old accounting program. It ends with
  that program next month; the new one reads the database itself.
- `src/ui/`: small helpers for the pages

Tests: `npm test`. Node only, no packages.
