const SIGNS = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" };

const escape = (text) => text.replace(/[&<>"]/g, (sign) => SIGNS[sign]);

function button(address, label, sign) {
  return `<form method="post" action="${address}">
      <button aria-label="${escape(label)}">${sign}</button>
    </form>`;
}

function row({ key }, { id, text, done, position }) {
  const address = `/lists/${key}/entries/${id}`;
  return `
  <li${done ? ' class="done"' : ""}>
    <span>${escape(text)}</span>
    ${button(`${address}/done`, done ? `Open ${text} again` : `Tick off ${text}`, done ? "↺" : "✓")}
    ${position > 1 ? button(`${address}/up`, `Move ${text} up`, "↑") : ""}
  </li>`;
}

export function listPage(list, entries) {
  return `<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width">
<title>${escape(list.name)}</title>
<style>
  li { display: flex; gap: 0.5rem; align-items: center }
  span { flex: 1 }
  .done span { text-decoration: line-through }
  button { min-width: 2.75rem; min-height: 2.75rem }
</style>
<h1>${escape(list.name)}</h1>
<ol>${entries.map((entry) => row(list, entry)).join("")}
</ol>
<form method="post" action="/lists/${list.key}/entries">
  <label>New entry <input name="text" required></label>
  <button>Add</button>
</form>
</html>
`;
}
