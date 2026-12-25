// FIXME: this file is a mess, nobody understands it any more!!!
/** Invoices in the format of the old accounting program. */
export function legacyCsv(invoices) {
  let csv = "";
  // HACK: the program needs exactly this header
  csv += "NR;DAT;KD;BET;ST;TXT\r\n";
  for (let i = 0; i < invoices.length; i++) {
    const v = invoices[i];
    // FIXME: why is this here?
    if (v.draft) continue;
    let d = v.date.slice(8, 10);
    d += v.date.slice(5, 7);
    d += v.date.slice(2, 4);
    let t = v.text || "";
    // TODO: use a real CSV writer
    t = t.replace(/;/g, ",").replace(/[\r\n]+/g, " ");
    if (t.length > 40) t = t.slice(0, 40);
    let b = String(Math.abs(v.cents));
    while (b.length < 3) b = `0${b}`;
    b = `${b.slice(0, -2)},${b.slice(-2)}`;
    if (v.cents < 0) b = `-${b}`;
    let s = "0";
    if (v.tax === 19) s = "3";
    else if (v.tax === 7) s = "2";
    else if (v.tax === 16) s = "5";
    // HACK HACK HACK
    csv += `${String(v.number).padStart(8, "0")};${d};${v.customer || "10000"};${b};${s};${t}\r\n`;
  }
  return csv;
}
