// WeMod's Turnstile page answers its parent on 'file://', but a file page's origin is null in a browser: the answer is
// dropped. It answers on '*' here, in that one page, so the bridge hears it.
if (location.href.startsWith('https://www.wemod.com/webview/turnstile') && parent !== window) {
  const up = parent;
  Object.defineProperty(window, 'parent', { value: { postMessage: (message) => up.postMessage(message, '*') } });
}
