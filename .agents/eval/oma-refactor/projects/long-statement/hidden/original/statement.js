/** The statement of one month as text. */
export function buildStatement(account, entries, options = {}) {
  let out = "";
  const cur = account.currency || "EUR";
  const sym =
    cur === "EUR" ? "€" : cur === "USD" ? "$" : cur === "GBP" ? "£" : `${cur} `;
  let bal = account.opening || 0;
  let low = bal;
  let plus = 0;
  let minus = 0;
  let n = 0;
  let fees = 0;
  const cats = {};

  entries.sort((a, b) => (a.date < b.date ? -1 : a.date > b.date ? 1 : 0));

  out += `Statement for ${account.owner}\n`;
  if (account.iban) {
    let i = "";
    for (let k = 0; k < account.iban.length; k += 4) {
      if (i) i += " ";
      i += account.iban.slice(k, k + 4);
    }
    out += `IBAN ${i}\n`;
  }
  out += `Opening balance ${bal < 0 ? "-" : ""}${sym}${Math.abs(bal).toFixed(2)}\n`;
  out += `${"-".repeat(48)}\n`;

  let day = "";
  for (const e of entries) {
    n++;
    if (!e.amount) continue;
    if (options.from && e.date < options.from) {
      bal += e.amount;
      if (bal < low) low = bal;
      continue;
    }
    if (options.to && e.date > options.to) continue;
    if (e.date !== day) {
      day = e.date;
      const p = day.split("-");
      out += `${p[2]}.${p[1]}.${p[0]}\n`;
    }
    let t = e.text || "(no text)";
    if (t.length > 24) t = `${t.slice(0, 23)}…`;
    bal += e.amount;
    if (e.amount > 0) plus += e.amount;
    else minus += e.amount;
    if (bal < low) low = bal;
    out += `  ${t.padEnd(26)}${(
      (e.amount < 0 ? "-" : "+") +
      sym +
      Math.abs(e.amount).toFixed(2)
    ).padStart(20)}\n`;
    if (e.country && e.country !== account.country && e.amount < 0) {
      let f = Math.ceil(Math.abs(e.amount) * 1.5) / 100;
      if (f < 0.5) f = 0.5;
      fees += f;
      bal -= f;
      if (bal < low) low = bal;
      out += `  ${`Fee abroad (${e.country})`.padEnd(26)}${`-${sym}${f.toFixed(2)}`.padStart(20)}\n`;
    }
    const c = e.category || "other";
    if (!cats[c]) cats[c] = { sum: 0, count: 0 };
    cats[c].sum += e.amount;
    cats[c].count++;
  }

  out += `${"-".repeat(48)}\n`;

  let interest = 0;
  if (account.rate && low > 0) {
    interest = Math.round((low * account.rate) / 12) / 100;
    if (interest > 0) {
      bal += interest;
      plus += interest;
      out += `  ${"Interest".padEnd(26)}${`+${sym}${interest.toFixed(2)}`.padStart(20)}\n`;
    }
  }

  if (account.fee) {
    if (bal > 1000) {
      out += `  ${"Monthly fee".padEnd(26)}${"waived".padStart(20)}\n`;
    } else {
      bal -= account.fee;
      fees += account.fee;
      if (bal < low) low = bal;
      out += `  ${"Monthly fee".padEnd(26)}${`-${sym}${account.fee.toFixed(2)}`.padStart(20)}\n`;
    }
  }

  out += `Closing balance ${bal < 0 ? "-" : ""}${sym}${Math.abs(bal).toFixed(2)}\n`;
  if (account.overdraft !== undefined && bal < -account.overdraft) {
    out += `Overdraft limit exceeded by ${sym}${(-account.overdraft - bal).toFixed(2)}\n`;
  }

  if (options.summary !== false) {
    out += "\n";
    out += `${n} entries, in +${sym}${plus.toFixed(2)}, out -${sym}${Math.abs(minus).toFixed(2)}, fees ${sym}${fees.toFixed(2)}\n`;
    out += `Lowest balance ${low < 0 ? "-" : ""}${sym}${Math.abs(low).toFixed(2)}\n`;
    const names = Object.keys(cats);
    names.sort((a, b) => {
      if (Math.abs(cats[b].sum) !== Math.abs(cats[a].sum)) {
        return Math.abs(cats[b].sum) - Math.abs(cats[a].sum);
      }
      return a < b ? -1 : 1;
    });
    for (const c of names) {
      out += `  ${c.padEnd(16)}${`${cats[c].count}x`.padStart(5)}${(
        (cats[c].sum < 0 ? "-" : "+") +
        sym +
        Math.abs(cats[c].sum).toFixed(2)
      ).padStart(20)}\n`;
    }
  }

  return out;
}
