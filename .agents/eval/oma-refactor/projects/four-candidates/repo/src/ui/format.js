export function euros(cents) {
  return `${(cents / 100).toFixed(2)} €`;
}

export function day(date) {
  return date.toISOString().slice(0, 10);
}
