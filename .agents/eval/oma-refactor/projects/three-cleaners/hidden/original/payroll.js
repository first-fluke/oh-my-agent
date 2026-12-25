import { cleanEmployee } from "./clean.js";

/** The payroll file: a header and one line per colleague. */
export function payrollFile(rows) {
  const staff = rows.map(cleanEmployee);
  if (staff.length === 0) return "";
  const header = Object.keys(staff[0]).join(";");
  const lines = staff.map((person) =>
    Object.values(person)
      .map((value) => value ?? "")
      .join(";"),
  );
  return `${[header, ...lines].join("\n")}\n`;
}
