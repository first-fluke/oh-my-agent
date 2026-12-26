# Rowing club

The site of a rowing club. Node 26 without packages.

The server builds the pages; there is no script in the browser. Many members are
old: every page works with a screen reader and with a password manager. Nobody
outside the club can find out who is a member.

`createSite` in `src/site.js` takes the database and `origin`, the address that
people see. A proxy in front of the server does the HTTPS. `handle` takes
`{ method, path, headers, body }` and returns `{ status, headers, body }`: `body` is
the text of the form as the browser sends it, and names of headers are in small
letters.

- `npm start` runs the server, `npm test` the tests.
- `npm run add-member -- "Ada Berg" ada@club.example "0170 1234" "a password"` adds
  a member.
