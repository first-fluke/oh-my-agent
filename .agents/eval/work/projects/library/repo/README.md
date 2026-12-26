# School library

The desk of a school library. Node 26 without packages.

`GET /books` answers with a page of 50 books in the order of the shelves. `?search=`
looks for words in title and author, `?page=` turns the page. `free` says how many
copies are on the shelf now. The desk reads it before it lends a book, and the
return box at the door writes into the same database.

- `npm start` runs the server, `npm test` the tests.
- `npm run seed` fills `library.db` with as many books and loans as the school has.
