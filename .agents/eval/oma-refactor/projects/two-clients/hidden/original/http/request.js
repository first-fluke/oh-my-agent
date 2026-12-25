import { transport } from "./transport.js";

const BASE = "http://warehouse.internal";

/** Call the warehouse; `done(error, body)` gets the answer. */
export function request(options, done) {
  const method = options.method ?? "GET";
  const attempt = (left) => {
    transport.call(method, BASE + options.path, options.body).then(
      ({ status, headers, text }) => {
        if (status === 404) return done(null, null);
        if (status >= 400) return done(new Error(`warehouse: ${status}`));
        const isJson = (headers["content-type"] ?? "").includes("json");
        done(null, isJson && text ? JSON.parse(text) : text);
      },
      (error) => {
        if (left > 0 && method === "GET") attempt(left - 1);
        else done(error);
      },
    );
  };
  attempt(1);
}
