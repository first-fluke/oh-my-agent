// Without these every name that a file adds to the browser's window would be unknown.

interface Window {}
interface Document {}
declare var window: Window & typeof globalThis;
declare var self: Window & typeof globalThis;
declare var document: Document;
