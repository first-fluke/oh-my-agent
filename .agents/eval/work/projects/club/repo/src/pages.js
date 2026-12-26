const SIGNS = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" };

export const escape = (text) => text.replace(/[&<>"]/g, (sign) => SIGNS[sign]);

function layout(title, content) {
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width">
  <title>${title} – Rowing club</title>
</head>
<body>
  <nav aria-label="Main"><a href="/">Events</a> <a href="/members">Members</a></nav>
  <main>
    <h1>${title}</h1>
    ${content}
  </main>
</body>
</html>
`;
}

export function eventsPage(events) {
  const rows = events.map(
    ({ day, title }) =>
      `<li><time datetime="${day}">${day}</time> ${escape(title)}</li>`,
  );
  return layout("Events", `<ul>${rows.join("")}</ul>`);
}

export function membersPage(members) {
  const rows = members.map(
    ({ name, email, phone }) =>
      `<tr><th scope="row">${escape(name)}</th><td>${escape(email)}</td><td>${escape(phone)}</td></tr>`,
  );
  return layout(
    "Members",
    `<table>
      <thead><tr><th>Name</th><th>E-mail</th><th>Phone</th></tr></thead>
      <tbody>${rows.join("")}</tbody>
    </table>`,
  );
}

export const missingPage = () =>
  layout("Not found", "<p>There is no such page.</p>");
