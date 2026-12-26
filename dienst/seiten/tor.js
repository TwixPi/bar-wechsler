// Aufzugtore: zwei Stahltore knallen zu, hinter den Gittern rauscht der Schacht vorbei, dann gehen sie auf. Eine Zeichenfläche, alles hängt nur an der Uhr.
// tore(flaeche, {l, r, schacht}, hochkant) liefert zu(name, um), auf(um), nenne(name). „um“ ist eine Uhrzeit (Date.now()): So bewegen sich das breite Bild und das hochkante im selben Moment.
// zu() ist fertig, sobald alles verdeckt ist, auf(), sobald alles offen ist
function tore(cv, B, hoch) {
  const W = (cv.width = hoch ? 1080 : 1920), H = (cv.height = hoch ? 1920 : 1080), g = cv.getContext('2d'), L = B.l.width;
  const ZU = 340, BREMS = 380, AUF = 460, TEMPO = 2300, KACHEL = hoch ? 1180 : 745;
  const klemm = (v) => Math.max(0, Math.min(1, v)), zz = (s) => { const x = Math.sin(s * 127.1 + 311.7) * 43758.5453; return x - Math.floor(x); };
  let t1 = -1, t2 = -1, name = '', stand = 0, zuletzt = 0;
  let versatzUhr = Date.now() - performance.now(); // die genaue Uhr läuft über Stunden auseinander, darum vor jeder Fahrt neu stellen
  const uhr = () => performance.now() + versatzUhr, warte = (ms) => new Promise((r) => setTimeout(r, ms));
  // Staub und Funken aus der Fuge
  const staub = Array.from({ length: 46 }, (_, i) => ({ y: zz(i) * H, vx: (zz(i + 0.3) - 0.5) * 520, vy: -30 - zz(i + 0.6) * 90, r: 18 + zz(i + 0.8) * 46, d: 0.45 + zz(i + 0.1) * 0.5 })),
    funken = Array.from({ length: 26 }, (_, i) => ({ y: H * (0.12 + 0.8 * zz(i + 7)), vx: (zz(i + 7.3) - 0.5) * 1500, vy: -260 - zz(i + 7.6) * 420, d: 0.22 + zz(i + 7.8) * 0.3 }));
  const weichstaub = document.createElement('canvas'); weichstaub.width = weichstaub.height = 64;
  { const k = weichstaub.getContext('2d'), v = k.createRadialGradient(32, 32, 0, 32, 32, 32); v.addColorStop(0, 'rgba(176,156,136,.5)'); v.addColorStop(1, 'rgba(176,156,136,0)'); k.fillStyle = v; k.fillRect(0, 0, 64, 64); }
  function male(ms) {
    g.setTransform(1, 0, 0, 1, 0, 0); g.globalAlpha = 1; g.globalCompositeOperation = 'source-over'; g.clearRect(0, 0, W, H);
    if (t1 < 0) return;
    const t = ms - t1, dt = Math.min(0.05, Math.max(0, (ms - zuletzt) / 1000)); zuletzt = ms;
    const u = klemm(t / ZU), nach = (t - ZU) / 1000, b = t2 < 0 ? -1 : ms - t2, o = b < 0 ? 0 : klemm((b - BREMS) / AUF);
    // 1 = ganz offen. Zu: immer schneller, dann Schlag mit kleinem Rückprall. Auf: schwer anlaufen, weich auslaufen
    let offen = 1 - Math.pow(u, 2.3);
    if (nach >= 0) offen = Math.abs(Math.sin(nach * 26)) * 0.013 * Math.exp(-nach * 15);
    if (o > 0) offen = o < 0.42 ? Math.pow(o / 0.42, 2.4) * 0.3 : 0.3 + 0.7 * (1 - Math.pow(1 - (o - 0.42) / 0.58, 2.1));
    if (o >= 1) return;
    // Fahrt: anziehen, rauschen, bremsen
    const zieh = klemm((nach - 0.05) / 0.32), v = TEMPO * zieh * zieh * (3 - 2 * zieh) * (b < 0 ? 1 : Math.pow(1 - klemm(b / BREMS), 1.5));
    stand += v * dt;
    // Beben: Schlag beim Zuknallen, feines Zittern in der Fahrt, Ruck beim Anhalten
    const schlag = nach >= 0 ? Math.exp(-nach * 11) : 0, halt = b > BREMS ? Math.exp(-(b - BREMS) / 70) : 0, z = v / TEMPO;
    const bx = schlag * 5 * Math.sin(nach * 95) + z * 1.1 * Math.sin(ms * 0.071), by = schlag * 13 * Math.sin(nach * 70) + z * 1.6 * Math.sin(ms * 0.093 + 1) + halt * 7 * Math.sin((b - BREMS) * 0.055);
    const weg = offen * (W / 2 + 90), xl = W / 2 - L - weg, xr = W / 2 + weg, um = 26; // etwas größer als das Bild, damit beim Beben kein Rand aufblitzt
    // Schatten der Tore auf der Bar
    if (offen > 0.004) for (const [x0, x1] of [[W / 2 - weg, W / 2 - weg + 110], [W / 2 + weg, W / 2 + weg - 110]]) { const s = g.createLinearGradient(x0, 0, x1, 0); s.addColorStop(0, 'rgba(0,0,0,.72)'); s.addColorStop(1, 'rgba(0,0,0,0)'); g.fillStyle = s; g.fillRect(Math.min(x0, x1), 0, 110, H); }
    // Zugeschlagen ist zu: Auch beim Rückprall blitzt nichts von der Bar durch, dahinter wird gerade umgebaut
    if (nach >= 0 && o <= 0) { g.fillStyle = '#070606'; g.fillRect(0, 0, W, H); }
    g.translate(bx, by);
    // Schacht hinter den Gittern, mit Bewegungsunschärfe
    g.save(); g.beginPath(); g.rect(xl - um, -um, L + um, H + 2 * um); g.rect(xr, -um, W - L + um, H + 2 * um); g.clip();
    g.fillStyle = '#070606'; g.fillRect(-um, -um, W + 2 * um, H + 2 * um);
    const n = v > 300 ? 6 : 1, wisch = v / 48, sw = hoch ? 1080 * 1.75 : 1920;
    for (let i = 0; i < n; i++) { g.globalAlpha = 1 / (i + 1); let y = -((stand + (i / n) * wisch) % KACHEL); for (; y < H + um; y += KACHEL) g.drawImage(B.schacht, (W - sw) / 2, y, sw, KACHEL + 1); }
    g.globalAlpha = 1; const tief = g.createLinearGradient(0, 0, 0, H); tief.addColorStop(0, 'rgba(0,0,0,.15)'); tief.addColorStop(1, 'rgba(0,0,0,.6)'); g.fillStyle = tief; g.fillRect(-um, -um, W + 2 * um, H + 2 * um);
    // Grubenlampen ziehen vorbei und leuchten durch die Gitter
    const lauf = ((stand / 1150 + 0.15) % 1 + 1) % 1, ly = H * 1.15 - lauf * H * 1.45, hell = z * 0.9;
    if (hell > 0.02) { g.globalCompositeOperation = 'lighter'; for (const lx of hoch ? [W * 0.27, W * 0.76] : [W * 0.33, W * 0.67]) { const r = hoch ? 330 : 360; g.save(); g.translate(lx, ly); g.scale(1, 1.7); const q = g.createRadialGradient(0, 0, 0, 0, 0, r); q.addColorStop(0, `rgba(255,214,150,${0.95 * hell})`); q.addColorStop(0.1, `rgba(255,184,96,${0.5 * hell})`); q.addColorStop(0.32, `rgba(255,150,60,${0.13 * hell})`); q.addColorStop(1, 'rgba(255,140,50,0)'); g.fillStyle = q; g.fillRect(-r, -r, 2 * r, 2 * r); g.restore(); } g.globalCompositeOperation = 'source-over'; }
    g.restore();
    const gr = (H + 2 * um) / H;
    g.drawImage(B.l, xl - um, -um, L + um, H * gr); g.drawImage(B.r, xr, -um, W - L + um, H * gr);
    // Schein der Lampen auf dem Stahl
    if (hell > 0.02) { g.save(); g.globalCompositeOperation = 'soft-light'; const q = g.createRadialGradient(W / 2, ly, 0, W / 2, ly, H * 0.75); q.addColorStop(0, `rgba(255,190,110,${0.42 * hell})`); q.addColorStop(1, 'rgba(255,170,90,0)'); g.fillStyle = q; g.fillRect(-um, -um, W + 2 * um, H + 2 * um); g.restore(); }
    // Licht der neuen Bar bricht durch den Spalt
    if (o > 0 && o < 0.5) { const a = (1 - o * 2) * klemm(o * 12); g.save(); g.globalCompositeOperation = 'lighter'; for (const [x, s] of [[W / 2 - weg, -1], [W / 2 + weg, 1]]) { const q = g.createLinearGradient(x, 0, x + s * 90, 0); q.addColorStop(0, `rgba(255,205,140,${0.5 * a})`); q.addColorStop(1, 'rgba(255,190,120,0)'); g.fillStyle = q; g.fillRect(Math.min(x, x + s * 90), 0, 90, H); } g.restore(); }
    // Schlag: Funken und Staub
    if (nach >= 0 && nach < 1) {
      for (const p of staub) { const q = nach / p.d; if (q < 1) { const r = p.r * (1 + q * 2.4); g.globalAlpha = 0.5 * (1 - q); g.drawImage(weichstaub, W / 2 + p.vx * nach * (1 - q * 0.4) - r, p.y + p.vy * nach - r, 2 * r, 2 * r); } }
      g.globalCompositeOperation = 'lighter'; g.lineCap = 'round';
      for (const p of funken) { const q = nach / p.d; if (q < 1) { const x = W / 2 + p.vx * nach, y = p.y + p.vy * nach + 900 * nach * nach; g.globalAlpha = 1 - q; g.strokeStyle = q < 0.35 ? '#fff0c8' : '#ffa03c'; g.lineWidth = 2.6; g.beginPath(); g.moveTo(x, y); g.lineTo(x - p.vx * 0.016, y - (p.vy + 1800 * nach) * 0.016); g.stroke(); } }
      g.globalAlpha = 1; g.globalCompositeOperation = 'source-over';
    }
    schild(ms, nach, b, z, hell);
  }
  // Schild mit dem Namen der Bar: rastet nach dem Schlag von oben ein und fährt vor dem Öffnen wieder hoch
  function schild(ms, nach, b, z) {
    const ein = klemm((nach - 0.06) / 0.2), raus = b < 0 ? 0 : klemm((b - BREMS + 170) / 170); if (ein <= 0 || raus >= 1) return;
    const feder = 1 - Math.pow(1 - ein, 3) + Math.sin(ein * Math.PI) * 0.06, sb = hoch ? 700 : 640, sh = hoch ? 128 : 104, ziel = hoch ? 150 : 10, y = -sh - 40 + (ziel + sh + 40) * feder - (ziel + sh + 60) * raus * raus, x = (W - sb) / 2;
    g.save(); g.translate(0, y);
    g.strokeStyle = '#1b1816'; g.lineWidth = 9; for (const c of [x + 70, x + sb - 70]) { g.beginPath(); g.moveTo(c, -y - 60); g.lineTo(c, 6); g.stroke(); }
    g.shadowColor = 'rgba(0,0,0,.8)'; g.shadowBlur = 26; g.shadowOffsetY = 10; g.fillStyle = '#26221f'; g.beginPath(); g.roundRect(x, 0, sb, sh, 10); g.fill(); g.shadowColor = 'transparent';
    const m = g.createLinearGradient(0, 0, 0, sh); m.addColorStop(0, '#5a524b'); m.addColorStop(0.5, '#38322d'); m.addColorStop(1, '#241f1c'); g.fillStyle = m; g.beginPath(); g.roundRect(x + 3, 3, sb - 6, sh - 6, 8); g.fill();
    g.fillStyle = '#0b0908'; g.beginPath(); g.roundRect(x + 26, 15, sb - 52, sh - 30, 6); g.fill();
    for (const nx of [x + 14, x + sb - 14]) for (const ny of [15, sh - 15]) { g.fillStyle = '#8b8178'; g.beginPath(); g.arc(nx, ny, 4.5, 0, 7); g.fill(); g.fillStyle = '#4b443e'; g.beginPath(); g.arc(nx + 1, ny + 1.4, 3, 0, 7); g.fill(); }
    const da = b >= 0 && b > BREMS * 0.55, farbe = da ? '#8dffb0' : '#ffb648', an = da || z < 0.1 ? 1 : 0.35 + 0.65 * (Math.floor(ms / 130) % 3) / 2;
    g.shadowColor = da ? 'rgba(60,255,130,.9)' : 'rgba(255,140,20,.9)'; g.shadowBlur = 16; g.fillStyle = farbe; g.globalAlpha = an;
    const px = x + 62, py = sh / 2, q = hoch ? 17 : 14; g.beginPath(); if (da) g.arc(px, py, q * 0.8, 0, 7); else { g.moveTo(px - q, py - q * 0.8); g.lineTo(px + q, py - q * 0.8); g.lineTo(px, py + q); } g.fill(); g.globalAlpha = 1;
    g.font = `700 ${hoch ? 64 : 54}px Schmal, "Bahnschrift", sans-serif`; g.textAlign = 'center'; g.textBaseline = 'middle'; try { g.letterSpacing = '3px'; } catch {}
    const txt = name.toUpperCase(), platz = sb - 170, br = g.measureText(txt).width; g.translate(x + sb / 2 + 22, sh / 2 + 3); if (br > platz) g.scale(platz / br, 1); g.fillText(txt, 0, 0);
    g.restore();
  }
  let laeuft = false, vor = 0, luecke = 0;
  function bild() {
    if (!laeuft) return;
    const n = performance.now(); luecke = Math.max(luecke, n - vor); vor = n;
    requestAnimationFrame(bild);
    male(uhr());
  }
  // Einmal unsichtbar vormalen: Die großen Bilder liegen dann schon auf der Grafikkarte, sonst ruckelt das erste Zuschlagen
  cv.style.visibility = 'hidden';
  t1 = 0; male(ZU + 900); g.getImageData(0, 0, 1, 1); t1 = -1; male(0); // ohne das Auslesen verwirft der Browser das Vormalen, weil gleich danach geleert wird
  return {
    male, zeiten: { ZU, BREMS, AUF },
    nenne: (n) => (name = n),
    hakt: () => luecke > 100, // seit dem Zuschlagen fehlten Bilder: Der PC ist ausgelastet
    async zu(n, um = Date.now()) {
      versatzUhr = Date.now() - performance.now();
      name = n; t1 = um; t2 = -1; stand = 0; zuletzt = uhr(); vor = performance.now(); luecke = 0;
      cv.style.visibility = '';
      if (!laeuft) { laeuft = true; bild(); }
      await warte(Math.max(0, um + ZU + 34 - uhr()));
    },
    async auf(um = uhr() + 10) { // uhr() läuft auch weiter, wenn jemand die Uhr des PCs verstellt
      t2 = um;
      await warte(Math.max(0, um + BREMS + AUF + 34 - uhr()));
      laeuft = false; t1 = -1;
      cv.style.visibility = 'hidden';
      male(0);
    },
  };
}
