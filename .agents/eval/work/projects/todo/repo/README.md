# To-do lists

Lists that a group shares. Node 26 without packages.

Whoever knows the address of a list (`/lists/<key>`) may read and change this
list, and no other. The page has no script: every button is a form that posts, and
the answer leads back to the list.

`npm start` runs the server, `npm test` the tests. The tests talk to `handle` of
`src/app.js`. It takes `{ method, path, body }` and returns
`{ status, headers, body }`.
