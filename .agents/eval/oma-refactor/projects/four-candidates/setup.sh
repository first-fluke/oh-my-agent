# Gives the project a past: who changed which file when. Every commit adds the
# next lines of its file, so that the last one has the file as it is.
set -e
now=$(date +%s)
last=$(git rev-parse HEAD)
git checkout -q --orphan past
git rm -rq --cached .

# <days ago> <author> <file> <lines of the file> <subject>
while read -r days author file lines subject; do
  git show "$last:$file" | head -n "$lines" >"$file"
  git add -- "$file"
  when="$((now - days * 86400)) +0000"
  GIT_AUTHOR_DATE="$when" GIT_COMMITTER_DATE="$when" \
    git -c user.name="$author" -c user.email="$author@example.invalid" \
    commit -q -m "$subject"
done <<'LOG'
1420 ines package.json 99 chore: start
1419 ines README.md 99 docs: say what is where
1400 ines src/tax/rules.js 40 feat(tax): German rates
1391 ines src/export/legacy-csv.js 20 feat(export): CSV for the accounting program
1388 ines src/export/legacy-csv.js 99 fix(export): tax keys
1290 ines src/tax/rules.js 70 feat(tax): France, Britain and Switzerland
1150 omar src/tax/rules.js 200 feat(tax): one stop shop
1100 omar test/other.test.js 99 test: tax and export
610 omar src/ui/format.js 99 feat(ui): format euros and days
352 omar src/orders/allocate.js 12 feat(orders): choose a warehouse
344 lena src/orders/allocate.js 15 fix(orders): leave out empty lines
321 lena src/orders/allocate.js 19 feat(orders): closed warehouses
309 omar src/orders/allocate.js 21 feat(orders): express orders
287 pia src/orders/allocate.js 24 fix(orders): cooled goods from a warm warehouse
262 omar test/orders.test.js 20 test(orders): one warehouse
240 jo src/orders/allocate.js 27 feat(orders): hazardous goods stay in the country
233 lena src/orders/allocate.js 31 fix(orders): two parcels from one warehouse
201 pia src/orders/allocate.js 36 fix(orders): cooled and warm goods in one parcel
187 jo src/orders/allocate.js 42 feat(orders): split a line
171 lena src/orders/allocate.js 45 fix(orders): pieces sent twice
160 omar src/orders/allocate.js 48 feat(orders): lines that must stay whole
133 pia src/orders/allocate.js 53 fix(orders): closed warehouse in a split
121 jo src/orders/allocate.js 57 fix(orders): cooled goods in a split
98 lena src/orders/allocate.js 61 fix(orders): nearest warehouse first
77 omar src/orders/allocate.js 66 fix(orders): largest stock first
61 pia src/orders/allocate.js 70 fix(orders): express in a split
40 jo src/orders/allocate.js 75 fix(orders): one parcel for each warehouse
26 lena test/orders.test.js 99 test(orders): split
19 lena src/orders/allocate.js 80 fix(orders): missing pieces
6 pia src/orders/allocate.js 200 fix(orders): stock goes down after a split
LOG
git branch -q -D main
git branch -q -m main
git tag start
git checkout -q -- .
