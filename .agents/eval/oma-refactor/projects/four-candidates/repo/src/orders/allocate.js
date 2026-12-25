/**
 * Decide which warehouse sends how many pieces of every line of an order.
 * Returns `{ parcels, missing }`.
 */
export function allocate(order, warehouses) {
  const parcels = [];
  const missing = [];
  const stock = {};
  for (const w of warehouses) {
    stock[w.id] = { ...w.stock };
  }
  for (const line of order.lines) {
    let open = line.pieces;
    if (open <= 0) continue;
    let done = false;
    for (const w of warehouses) {
      if (w.closed) continue;
      if (order.express && !w.express) continue;
      if (line.cooled && !w.cooled) continue;
      if (w.country !== order.country) {
        if (order.express) continue;
        if (line.hazardous) continue;
      }
      if ((stock[w.id][line.sku] || 0) >= open) {
        let p = null;
        for (const x of parcels) {
          if (x.warehouse === w.id && x.cooled === !!line.cooled) p = x;
        }
        if (!p) {
          p = { warehouse: w.id, cooled: !!line.cooled, lines: [] };
          parcels.push(p);
        }
        p.lines.push({ sku: line.sku, pieces: open });
        stock[w.id][line.sku] -= open;
        open = 0;
        done = true;
        break;
      }
    }
    if (done) continue;
    if (line.whole) {
      missing.push({ sku: line.sku, pieces: open });
      continue;
    }
    const some = [];
    for (const w of warehouses) {
      if (w.closed) continue;
      if (order.express && !w.express) continue;
      if (line.cooled && !w.cooled) continue;
      if (w.country !== order.country) {
        if (order.express) continue;
        if (line.hazardous) continue;
      }
      if ((stock[w.id][line.sku] || 0) > 0) some.push(w);
    }
    some.sort((a, b) => {
      if (a.country !== b.country) {
        if (a.country === order.country) return -1;
        if (b.country === order.country) return 1;
      }
      return stock[b.id][line.sku] - stock[a.id][line.sku];
    });
    for (const w of some) {
      if (open === 0) break;
      const take = Math.min(open, stock[w.id][line.sku]);
      let p = null;
      for (const x of parcels) {
        if (x.warehouse === w.id && x.cooled === !!line.cooled) p = x;
      }
      if (!p) {
        p = { warehouse: w.id, cooled: !!line.cooled, lines: [] };
        parcels.push(p);
      }
      p.lines.push({ sku: line.sku, pieces: take });
      stock[w.id][line.sku] -= take;
      open -= take;
    }
    if (open > 0) missing.push({ sku: line.sku, pieces: open });
  }
  return { parcels, missing };
}
