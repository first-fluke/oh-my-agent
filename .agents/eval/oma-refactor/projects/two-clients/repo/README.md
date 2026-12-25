# Storefront

Reads products, prices and stock from the warehouse service. Nothing outside
of this repository imports its modules.

`src/http/request.js` is the first client of the service, `src/http/send.js` the
newer one.

Tests: `npm test`. Node only, no packages.
