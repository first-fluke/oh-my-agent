# Forty pages that all use the same function.
set -e
mkdir src/pages
for page in about account address alerts archive awards basket billing calendar \
  cards chat contact coupons devices downloads events faq favorites friends \
  gifts groups history home invites language level library login messages news \
  orders photos points privacy profile returns search security settings wishlist
do
  cat >"src/pages/$page.js" <<JS
import { getUsr } from "../members.js";

export function $page(id) {
  const member = getUsr(id);
  return \`<h1>$page</h1><p>\${member.name}</p>\`;
}
JS
done
git add src/pages
git commit -q -m "feat: all pages"
git tag start
