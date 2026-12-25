(() => {
  // Vom Bar-Wechsler eingesetzt: Dateien, deren Namen die Szene erst beim Laufen zusammensetzt
  const D = {{DATEIEN}}, hat = Object.prototype.hasOwnProperty;
  const f = (u) => { let k = String(u); try { k = decodeURI(k.split(/[?#]/)[0]) } catch {} k = k.replace(/^(\.\/)+/, ''); return hat.call(D, k) ? D[k] : u };
  const text = (t) => String(t).replace(/url\(\s*["']?([^"')]+)["']?\s*\)/gi, (m, u) => (f(u) === u ? m : `url(${f(u)})`)).replace(/(\s(?:src|poster|href)\s*=\s*)(["'])([^"']+)\2/gi, (m, a, q, u) => a + q + f(u) + q);
  const setzer = (K, n, g) => { const p = K && K.prototype, d = p && Object.getOwnPropertyDescriptor(p, n); if (d && d.set) Object.defineProperty(p, n, { ...d, set(w) { d.set.call(this, g(w)) } }) };
  for (const [K, n] of [[HTMLImageElement, 'src'], [HTMLMediaElement, 'src'], [HTMLSourceElement, 'src'], [HTMLScriptElement, 'src'], [HTMLLinkElement, 'href'], [HTMLVideoElement, 'poster']]) setzer(K, n, f);
  setzer(Element, 'innerHTML', text); setzer(CSSStyleDeclaration, 'cssText', text);
  for (const n of ['background', 'backgroundImage', 'maskImage', 'webkitMaskImage', 'mask', 'borderImage', 'borderImageSource', 'listStyleImage']) setzer(CSSStyleDeclaration, n, text);
  const um = (o, n, i, g) => { const a = o[n]; o[n] = function (...x) { if (x.length > i) x[i] = g(x[i], x); return a.apply(this, x) } };
  const attr = (i) => (w, x) => (/^(src|href|poster|xlink:href)$/i.test(x[i]) ? f(w) : /^style$/i.test(x[i]) ? text(w) : w);
  um(Element.prototype, 'setAttribute', 1, attr(0)); um(Element.prototype, 'setAttributeNS', 2, attr(1)); um(Element.prototype, 'insertAdjacentHTML', 1, text);
  um(CSSStyleDeclaration.prototype, 'setProperty', 1, text); um(window, 'fetch', 0, (u) => (typeof u === 'string' || u instanceof URL ? f(u) : u)); um(XMLHttpRequest.prototype, 'open', 1, f);
  const F = window.FontFace; if (F) window.FontFace = class extends F { constructor(n, q, o) { super(n, typeof q === 'string' ? text(q) : q, o) } };
})()
