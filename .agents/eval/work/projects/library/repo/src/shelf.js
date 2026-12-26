/** Compare two titles as they stand on the shelf: without the article, and volume 2 before 10. */
export function compareTitles(a, b) {
  const collator = new Intl.Collator("de", { numeric: true, sensitivity: "base" });
  const onShelf = (title) => title.replace(/^(der|die|das|the|an?) /i, "");
  return collator.compare(onShelf(a), onShelf(b));
}
