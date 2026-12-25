/** Tax in cents on one line of an invoice. */
export function taxOf(line, seller, buyer, date) {
  let rate = 0;
  let base = line.cents;
  if (line.discount) {
    if (line.discount.percent) {
      base -= Math.round((base * line.discount.percent) / 100);
    } else if (line.discount.cents) {
      base -= line.discount.cents;
      if (base < 0) base = 0;
    }
  }
  if (seller.country === buyer.country) {
    if (seller.country === "DE") {
      if (line.kind === "food" || line.kind === "book") {
        rate = 7;
        if (date >= "2020-07-01" && date <= "2020-12-31") rate = 5;
      } else if (line.kind === "medicine") {
        rate = 19;
        if (date >= "2020-07-01" && date <= "2020-12-31") rate = 16;
      } else if (line.kind === "postage") {
        rate = line.withFood ? 7 : 19;
        if (date >= "2020-07-01" && date <= "2020-12-31") {
          rate = line.withFood ? 5 : 16;
        }
      } else if (line.kind === "insurance") {
        rate = 0;
      } else {
        rate = 19;
        if (date >= "2020-07-01" && date <= "2020-12-31") rate = 16;
      }
    } else if (seller.country === "FR") {
      if (line.kind === "food" || line.kind === "book") {
        rate = 5.5;
      } else if (line.kind === "medicine") {
        rate = line.refunded ? 2.1 : 10;
      } else if (line.kind === "restaurant") {
        rate = 10;
      } else {
        rate = 20;
      }
      if (buyer.region === "corsica") {
        if (rate === 5.5) rate = 2.1;
        else if (rate === 10 && line.kind !== "medicine") rate = 10;
        else if (rate === 20 && line.kind === "energy") rate = 13;
      }
    } else if (seller.country === "GB") {
      if (line.kind === "food") {
        rate = line.hot ? 20 : 0;
      } else if (line.kind === "book") {
        rate = 0;
      } else if (line.kind === "energy") {
        rate = 5;
      } else {
        rate = 20;
      }
    } else if (seller.country === "CH") {
      if (line.kind === "food" || line.kind === "book") {
        rate = date >= "2024-01-01" ? 2.6 : 2.5;
      } else if (line.kind === "hotel") {
        rate = date >= "2024-01-01" ? 3.8 : 3.7;
      } else {
        rate = date >= "2024-01-01" ? 8.1 : 7.7;
      }
    }
  } else if (seller.eu && buyer.eu) {
    if (buyer.taxNumber) {
      rate = 0;
    } else if (seller.oneStopShop) {
      if (buyer.country === "DE") {
        rate = line.kind === "food" || line.kind === "book" ? 7 : 19;
      } else if (buyer.country === "FR") {
        rate = line.kind === "food" || line.kind === "book" ? 5.5 : 20;
      } else if (buyer.country === "HU") {
        rate = line.kind === "food" ? 18 : line.kind === "book" ? 5 : 27;
      } else {
        rate = 21;
      }
    } else {
      return taxOf(line, seller, { ...buyer, country: seller.country }, date);
    }
  } else {
    rate = 0;
  }
  if (line.kind === "used" && rate > 0) {
    const margin = base - (line.boughtFor ?? 0);
    if (margin <= 0) return 0;
    return Math.round((margin * rate) / (100 + rate));
  }
  return Math.round((base * rate) / 100);
}
