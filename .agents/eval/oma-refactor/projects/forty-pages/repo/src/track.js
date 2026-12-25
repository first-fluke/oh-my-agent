export const events = [];

/** The names of the events are a contract with the dashboard. */
export function track(name, id) {
  events.push(`${name}:${id}`);
}
