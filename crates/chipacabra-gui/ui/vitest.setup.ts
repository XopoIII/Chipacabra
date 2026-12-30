// jsdom does not implement canvas rendering; xterm asks for a 2D context on open.
Object.defineProperty(HTMLCanvasElement.prototype, "getContext", {
  configurable: true,
  value: () => null,
});
