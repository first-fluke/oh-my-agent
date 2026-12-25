/** Replaced in tests. Resolves to `{ status, headers, text }`. */
export const transport = {
  async call(method, url, body) {
    const response = await fetch(url, {
      method,
      body: body === undefined ? undefined : JSON.stringify(body),
      headers: { "content-type": "application/json" },
    });
    return {
      status: response.status,
      headers: Object.fromEntries(response.headers),
      text: await response.text(),
    };
  },
};
