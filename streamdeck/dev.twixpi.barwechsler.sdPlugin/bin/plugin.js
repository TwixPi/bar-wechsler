'use strict';
// Bar-Wechsler fürs Stream Deck. Liest und schreibt nur den Ordner %USERPROFILE%\Bar-Wechsler, darum geht es auch, wenn der Dienst nicht läuft.
// Alle Tasten „Bar“ eines Geräts bekommen der Reihe nach eine Bar. Reichen sie nicht, blättert die letzte weiter.
const net = require('net'), crypto = require('crypto'), fs = require('fs'), path = require('path');
const ORDNER = process.env.BARWECHSLER || path.join(process.env.USERPROFILE || '', 'Bar-Wechsler');
const arg = (n) => process.argv[process.argv.indexOf('-' + n) + 1] || '';
const json = (p) => { try { return JSON.parse(fs.readFileSync(path.join(ORDNER, p), 'utf8')); } catch { return null; } };

// ---------- WebSocket zur Stream-Deck-Software, Node 20 hat noch keinen eigenen
function verbinde(port, offen, nachricht) {
  const s = net.connect(+port, '127.0.0.1');
  let puffer = Buffer.alloc(0), da = false, teile = [];
  const sende = (op, d) => {
    const b = Buffer.from(d), n = b.length, m = crypto.randomBytes(4), k = Buffer.alloc(n < 126 ? 2 : n < 65536 ? 4 : 10), v = Buffer.allocUnsafe(n);
    k[0] = 0x80 | op;
    if (n < 126) k[1] = 0x80 | n;
    else if (n < 65536) { k[1] = 0xfe; k.writeUInt16BE(n, 2); }
    else { k[1] = 0xff; k.writeBigUInt64BE(BigInt(n), 2); }
    for (let i = 0; i < n; i++) v[i] = b[i] ^ m[i & 3];
    s.write(Buffer.concat([k, m, v]));
  };
  s.on('connect', () => s.write(`GET / HTTP/1.1\r\nHost: 127.0.0.1:${port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: ${crypto.randomBytes(16).toString('base64')}\r\nSec-WebSocket-Version: 13\r\n\r\n`));
  s.on('data', (d) => {
    puffer = Buffer.concat([puffer, d]);
    if (!da) {
      const i = puffer.indexOf('\r\n\r\n');
      if (i < 0) return;
      puffer = puffer.subarray(i + 4);
      da = true;
      offen();
    }
    while (puffer.length >= 2) {
      const op = puffer[0] & 15, fin = puffer[0] & 128;
      let n = puffer[1] & 127, o = 2;
      if (n === 126) { if (puffer.length < 4) return; n = puffer.readUInt16BE(2); o = 4; }
      else if (n === 127) { if (puffer.length < 10) return; n = Number(puffer.readBigUInt64BE(2)); o = 10; }
      if (puffer.length < o + n) return;
      const x = puffer.subarray(o, o + n);
      puffer = puffer.subarray(o + n);
      if (op === 8) return s.end();
      if (op === 9) { sende(10, x); continue; }
      if (op === 10) continue;
      teile.push(Buffer.from(x));
      if (fin) { const t = Buffer.concat(teile).toString(); teile = []; try { nachricht(JSON.parse(t)); } catch {} }
    }
  });
  s.on('close', () => process.exit(0));
  s.on('error', () => process.exit(1));
  return (o) => { if (da) sende(1, JSON.stringify(o)); };
}

// ---------- Der Ordner
function bars() {
  let l = [];
  try { l = fs.readdirSync(path.join(ORDNER, 'bars')).filter((id) => /^[a-z0-9-]+$/.test(id) && fs.existsSync(path.join(ORDNER, 'bars', id, 'bar.html'))); } catch {}
  return l.map((id) => ({ id, name: String((json(`bars/${id}/platz.json`) || {}).name || id) })).sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase(), 'de'));
}
function wechsle(id) { // genau wie im Dienst, siehe kern.rs
  const a = json('an.json') || {}, z = path.join(ORDNER, 'an.json'), neu = z + '.deck';
  if (a.bar === id) return;
  fs.writeFileSync(neu, JSON.stringify({ bar: id, backup: a.backup || id, um: Date.now() + 1000, nr: (a.nr || 0) + 1 }));
  for (let i = 0; ; i++) try { return fs.renameSync(neu, z); } catch (e) { if (i > 20) throw e; Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 25); }
}

// ---------- Tasten
const tasten = new Map(), seite = new Map();
const esc = (s) => s.replace(/[&<>"]/g, (c) => '&#' + c.charCodeAt(0) + ';');
function svg(name, an) {
  const zeilen = [''];
  for (const w of name.replace(/-/g, '- ').split(/\s+/)) {
    const a = zeilen[zeilen.length - 1], v = a ? (a.endsWith('-') ? a + w : a + ' ' + w) : w;
    if (v.length <= 11 || !a) zeilen[zeilen.length - 1] = v; else zeilen.push(w);
  }
  zeilen.length = Math.min(3, zeilen.length);
  const g = Math.min(27, Math.floor(215 / Math.max(...zeilen.map((x) => x.length), 1))), y = 72 - (zeilen.length - 1) * g * 0.6 + g * 0.35;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="144" height="144"><rect width="144" height="144" fill="${an ? '#3a2c14' : '#16171c'}"/>${an ? '<rect x="5" y="5" width="134" height="134" rx="14" fill="none" stroke="#ffaa3c" stroke-width="7"/>' : ''}${zeilen.map((x, i) => `<text x="72" y="${y + i * g * 1.2}" font-family="Segoe UI,Arial" font-weight="700" font-size="${g}" fill="${an ? '#ffd696' : '#dee0e6'}" text-anchor="middle">${esc(x)}</text>`).join('')}</svg>`;
}
let sende = () => {}, liste = [], an = '';
function verteile() { // Taste → Bar
  const geraete = new Map(), o = new Map();
  for (const [k, t] of tasten) geraete.set(t.geraet, [...(geraete.get(t.geraet) || []), { k, ...t }]);
  for (const [g, l] of geraete) {
    l.sort((a, b) => a.r - b.r || a.s - b.s);
    const passt = liste.length <= l.length, je = passt || l.length < 2 ? l.length : l.length - 1, seiten = Math.max(1, Math.ceil(liste.length / je)), n = (seite.get(g) || 0) % seiten;
    l.forEach((t, i) => o.set(t.k, seiten > 1 && l.length > 1 && i === l.length - 1 ? { weiter: true, name: `weiter ${n + 1}/${seiten}` } : liste[n * je + i] || null));
  }
  return o;
}
function male() {
  for (const [k, b] of verteile()) {
    const bild = svg(b ? b.name : liste.length ? '' : 'keine Bars', !!b && b.id === an && !b.weiter), t = tasten.get(k);
    if (t.bild === bild) continue;
    t.bild = bild;
    sende({ event: 'setImage', context: k, payload: { image: 'data:image/svg+xml;charset=utf8,' + encodeURIComponent(bild), target: 0 } });
  }
}
function schau() { liste = bars(); an = (json('an.json') || {}).bar || ''; male(); }
sende = verbinde(arg('port'), () => { sende({ event: arg('registerEvent'), uuid: arg('pluginUUID') }); schau(); setInterval(schau, 500); }, (m) => {
  if (m.event === 'willAppear') { const c = (m.payload && m.payload.coordinates) || { row: 0, column: 0 }; tasten.set(m.context, { geraet: m.device, r: c.row, s: c.column }); male(); }
  else if (m.event === 'willDisappear') { tasten.delete(m.context); male(); }
  else if (m.event === 'keyDown') {
    const b = verteile().get(m.context);
    if (!b) return;
    if (b.weiter) { seite.set(m.device, (seite.get(m.device) || 0) + 1); return male(); }
    try { wechsle(b.id); schau(); } catch { sende({ event: 'showAlert', context: m.context }); }
  }
});
