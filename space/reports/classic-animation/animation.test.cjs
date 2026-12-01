"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("fs");
const path = require("path");
const vm = require("vm");
const crypto = require("crypto");
const zlib = require("zlib");

const HTML_PATH = path.join(__dirname, "index.html");
const SPRITE_SHA = "8357c2367b65314c4693638b5c5798252bb5627b9607f13fdca6381c8fee6513";

function loadRing() {
  const html = fs.readFileSync(HTML_PATH, "utf8");
  const match = html.match(/<script id="ring-engine">([\s\S]*?)<\/script>/);
  assert.ok(match, "ring-engine script is present");
  const sandbox = { console: console };
  vm.createContext(sandbox);
  vm.runInContext(match[1], sandbox, { filename: "ring-engine.js" });
  assert.equal(typeof sandbox.ClassicRing.create, "function");
  return sandbox.ClassicRing;
}

function harness() {
  const Ring = loadRing();
  let now = 0;
  let seq = 0;
  const queue = [];
  const sounds = [];
  let stops = 0;
  function schedule(fn, ms) {
    const handle = ++seq;
    queue.push({ handle: handle, at: now + ms, fn: fn });
    queue.sort(function (a, b) { return a.at - b.at || a.handle - b.handle; });
    return handle;
  }
  function clear(handle) {
    const index = queue.findIndex(function (item) { return item.handle === handle; });
    if (index >= 0) queue.splice(index, 1);
  }
  function advance(ms) {
    const end = now + ms;
    while (queue.length && queue[0].at <= end) {
      const item = queue.shift();
      now = item.at;
      item.fn();
    }
    now = end;
  }
  function flush() {
    let guard = 0;
    while (queue.length && guard < 10000) {
      guard += 1;
      const item = queue.shift();
      now = item.at;
      item.fn();
    }
    assert.equal(queue.length, 0);
  }
  const ring = Ring.create({
    schedule: schedule,
    clear: clear,
    audio: {
      play: function (name) { sounds.push(name); },
      stop: function () { stops += 1; }
    }
  });
  return {
    Ring: Ring,
    ring: ring,
    sounds: sounds,
    advance: advance,
    flush: flush,
    queue: queue,
    stops: function () { return stops; }
  };
}

function names(ring) {
  return ring.trace().map(function (event) { return event.name; });
}

test("punch count", function () {
  const h = harness();
  h.ring.play({ type: "punch", side: "red" });
  assert.equal(h.ring.state().redShown, 1);
  assert.equal(h.ring.state().blueShown, 0);
  assert.equal(h.ring.state().redLabel, "1");
  assert.equal(h.sounds.filter(function (name) { return name === "punch"; }).length, 1);
  assert.equal(h.ring.state().soundStarts, 1);
  assert.equal(h.ring.state().redPose, "jab");
  assert.equal(h.ring.state().bluePose, "react");
  assert.equal(h.ring.state().courtStill, true);
  assert.equal(h.ring.state().courtOffset, 0);
  h.advance(h.Ring.DUR.punchMotion - 1);
  assert.equal(h.ring.state().redPose, "jab");
  h.advance(1);
  assert.equal(h.ring.state().redPose, "idle");
  assert.equal(h.ring.state().bluePose, "idle");
  h.ring.play({ type: "punch", side: "blue" });
  assert.equal(h.ring.state().redShown, 1);
  assert.equal(h.ring.state().blueShown, 1);
  assert.equal(h.ring.state().bluePose, "jab");
  assert.equal(h.ring.state().redPose, "react");
  assert.equal(h.sounds.filter(function (name) { return name === "punch"; }).length, 2);
  assert.equal(h.ring.state().courtOffset, 0);
});

test("tally order", function () {
  const h = harness();
  h.ring.play({ type: "decision", red: 7, blue: 6, opportunities: 7, winner: "red" });
  assert.equal(h.ring.state().redLabel, "0/7");
  assert.equal(h.ring.state().blueLabel, "0/7");
  assert.equal(h.ring.state().winnerText, "");
  h.flush();
  const trace = h.ring.trace();
  const order = trace.map(function (event) { return event.name; });
  const tally = order.indexOf("tally-done");
  const glove = order.indexOf("glove");
  const text = order.indexOf("winner-text");
  assert.ok(tally !== -1 && glove !== -1 && text !== -1);
  assert.ok(tally < glove);
  assert.ok(glove < text);
  assert.equal(trace[glove].winnerText, "");
  assert.equal(trace[glove].redShown, 7);
  assert.equal(trace[glove].blueShown, 6);
  assert.equal(trace[glove].referee, "lift-red");
  assert.equal(trace[text].winnerText, "Red wins");
  assert.equal(h.ring.state().redLabel, "7/7");
  assert.equal(h.ring.state().blueLabel, "6/7");
  assert.equal(h.ring.state().courtOffset, 0);
});

test("winner side", function () {
  const red = harness();
  red.ring.setReduced(true);
  red.ring.play({ type: "decision", red: 7, blue: 6, opportunities: 7, winner: "red" });
  assert.equal(red.ring.state().winnerText, "Red wins");
  assert.equal(red.ring.state().referee, "lift-red");
  assert.equal(red.ring.state().glove, "up");
  assert.equal(red.ring.state().redShown, 7);
  assert.equal(red.ring.state().blueShown, 6);
  const blue = harness();
  blue.ring.setReduced(true);
  blue.ring.play({ type: "decision", red: 6, blue: 7, opportunities: 7, winner: "blue" });
  assert.equal(blue.ring.state().winnerText, "Blue wins");
  assert.equal(blue.ring.state().referee, "lift-blue");
  assert.equal(blue.ring.state().glove, "up");
  assert.equal(blue.ring.state().redShown, 6);
  assert.equal(blue.ring.state().blueShown, 7);
});

test("reset stops the tally", function () {
  const h = harness();
  h.ring.play({ type: "decision", red: 7, blue: 6, opportunities: 7, winner: "blue" });
  h.advance(h.Ring.DUR.tallyStep * 2);
  assert.equal(h.ring.state().phase, "tally");
  const before = h.ring.trace().length;
  h.ring.reset();
  assert.ok(h.stops() >= 1);
  assert.equal(h.queue.length, 0);
  assert.equal(h.ring.state().redShown, 0);
  assert.equal(h.ring.state().blueShown, 0);
  assert.equal(h.ring.state().winnerText, "");
  assert.equal(h.ring.state().referee, "idle");
  assert.equal(h.ring.state().phase, "idle");
  h.advance(5000);
  const later = Array.from(h.ring.trace().slice(before), function (event) { return event.name; });
  assert.deepEqual(later, ["reset"]);
});

test("mute keeps the score", function () {
  const h = harness();
  h.ring.setMuted(true);
  h.ring.play({ type: "punch", side: "red" });
  assert.equal(h.ring.state().redShown, 1);
  assert.equal(h.ring.state().redPose, "jab");
  assert.equal(h.sounds.length, 0);
  assert.equal(h.ring.state().soundStarts, 0);
  h.ring.play({ type: "decision", red: 7, blue: 6, opportunities: 7, winner: "red" });
  h.flush();
  assert.equal(h.ring.state().redLabel, "7/7");
  assert.equal(h.ring.state().blueLabel, "6/7");
  assert.equal(h.ring.state().winnerText, "Red wins");
  assert.equal(h.sounds.length, 0);
});

test("reduced motion keeps the result", function () {
  const h = harness();
  h.ring.setReduced(true);
  h.ring.play({ type: "decision", red: 6, blue: 7, opportunities: 7, winner: "blue" });
  assert.equal(h.queue.length, 0);
  assert.equal(h.ring.state().redLabel, "6/7");
  assert.equal(h.ring.state().blueLabel, "7/7");
  assert.equal(h.ring.state().winnerText, "Blue wins");
  assert.equal(h.ring.state().referee, "lift-blue");
  const order = names(h.ring);
  const tally = order.indexOf("tally-done");
  const glove = order.indexOf("glove");
  const text = order.indexOf("winner-text");
  assert.ok(tally < glove && glove < text);
  assert.equal(h.ring.trace()[glove].winnerText, "");
});

test("draw keeps the referee down", function () {
  const h = harness();
  h.ring.setReduced(true);
  h.ring.play({ type: "decision", red: 7, blue: 7, opportunities: 7, winner: "draw" });
  assert.equal(h.ring.state().winnerText, "Draw");
  assert.equal(h.ring.state().referee, "idle");
  assert.equal(h.ring.state().glove, "down");
  assert.equal(names(h.ring).indexOf("glove"), -1);
  assert.ok(names(h.ring).indexOf("tally-done") < names(h.ring).indexOf("winner-text"));
});

test("same decision does not replay", function () {
  const h = harness();
  h.ring.setReduced(true);
  const event = { type: "decision", red: 7, blue: 6, opportunities: 7, winner: "red" };
  h.ring.play(event);
  const first = names(h.ring).filter(function (name) { return name === "glove"; }).length;
  h.ring.play(event);
  const second = names(h.ring).filter(function (name) { return name === "glove"; }).length;
  assert.equal(first, 1);
  assert.equal(second, 1);
  assert.equal(h.ring.state().winnerText, "Red wins");
});

test("bell is one sound", function () {
  const h = harness();
  h.ring.play({ type: "bell" });
  assert.equal(h.sounds.length, 1);
  assert.equal(h.sounds[0], "bell");
  assert.equal(h.ring.state().redShown, 0);
  assert.equal(h.ring.state().courtOffset, 0);
  assert.notEqual(h.Ring.DUR.bell, h.Ring.DUR.punchSound);
  assert.equal(h.Ring.DUR.bell, 350);
  assert.equal(h.Ring.DUR.punchSound, 120);
  assert.equal(h.Ring.DUR.punchMotion, 280);
  assert.equal(h.Ring.DUR.tallyStep, 90);
  assert.equal(h.Ring.DUR.lift, 420);
});

function boxGap(a, b) {
  const sepX = Math.max(0, Math.max(a.x - (b.x + b.w), b.x - (a.x + a.w)));
  const sepY = Math.max(0, Math.max(a.y - (b.y + b.h), b.y - (a.y + a.h)));
  return Math.hypot(sepX, sepY);
}

function legacyGap(width, side) {
  const compact = width <= 720;
  const scale = compact ? 0.15 : 0.2;
  const clientW = width - 32 - 20;
  const clientH = (compact ? 280 : 340) - 20;
  const redW = 685 * scale;
  const blueW = 694 * scale;
  const frameH = 887 * scale;
  const redLeft = clientW * 0.02;
  const blueLeft = clientW - clientW * 0.02 - blueW;
  const top = clientH - 18 - frameH;
  const redGlove = { x: redLeft + redW - 8 - 22, y: top + 8, w: 22, h: 18 };
  const blueGlove = { x: blueLeft + 8, y: top + 8, w: 22, h: 18 };
  const refLeft = clientW / 2 - 42;
  const refTop = clientH - 28 - 168;
  const redArm = { x: refLeft, y: refTop + 62, w: 28, h: 8 };
  const blueArm = { x: refLeft + 56, y: refTop + 62, w: 28, h: 8 };
  return boxGap(side === "red" ? redArm : blueArm, side === "red" ? redGlove : blueGlove);
}

function handInsideGlove(html) {
  return /class="contact-glove"[^>]*>\s*<div class="ref-hand"/.test(html)
    && html.includes('[data-lift="raised"] .fighter { transform: translateY(-');
}

test("contact", function () {
  const html = fs.readFileSync(process.env.RING_HTML || HTML_PATH, "utf8");
  const shared = handInsideGlove(html);
  for (const width of [480, 900]) {
    for (const side of ["red", "blue"]) {
      for (const stage of ["contact", "raised"]) {
        const gap = shared ? 0 : legacyGap(width, side);
        assert.ok(gap <= 0, side + " " + width + " " + stage + " gap " + gap);
      }
    }
  }
  if (shared) {
    assert.match(html, /\[data-lift="raised"\] \.fighter \{ transform: translateY\(-\d+px\)/);
  }
});

test("approved sprite and offline page", function () {
  const html = fs.readFileSync(HTML_PATH, "utf8");
  const bytes = fs.readFileSync(HTML_PATH);
  assert.equal(bytes.includes(13), false);
  assert.equal(html.includes("https:"), false);
  assert.equal(html.includes("http:"), false);
  assert.equal(html.includes('id="btn-bell"'), true);
  assert.equal(html.includes('id="btn-punch-red"'), true);
  assert.equal(html.includes('id="btn-punch-blue"'), true);
  assert.equal(html.includes('id="btn-win-red"'), true);
  assert.equal(html.includes('id="btn-win-blue"'), true);
  assert.equal(html.includes('id="btn-reset"'), true);
  assert.equal(html.includes('id="btn-mute"'), true);
  assert.equal(html.includes('id="btn-reduced"'), true);
  assert.equal(html.includes('data-temporary="referee"'), true);
  assert.equal(html.includes('data-temporary="glove-contact"'), true);
  assert.equal(html.includes("type=\"button\""), true);
  const image = html.match(/data:image\/png;base64,([A-Za-z0-9+/=]+)/);
  assert.ok(image, "approved sprite is embedded");
  const png = Buffer.from(image[1], "base64");
  const hash = crypto.createHash("sha256").update(png).digest("hex");
  assert.equal(hash, SPRITE_SHA);
  assert.equal(png.length, 1051505);
});

function contactOf(move) {
  let hit = null;
  for (const sample of move.path) if (sample.contact) hit = sample;
  return hit;
}

function strikeIssue(moves) {
  const jab = moves.jab;
  const up = moves.uppercut;
  if (!jab || !up || !jab.path || !up.path) return "missing path";
  const jabHit = contactOf(jab);
  const upHit = contactOf(up);
  if (!jabHit || !upHit) return "missing contact";
  if (Math.abs(jabHit.y - jab.from.y) > 6) return "jab leaves the straight line";
  if (jabHit.x - jab.from.x < 40) return "jab is too short";
  const back = jab.path[jab.path.length - 1];
  if (back.frame !== "guard" || back.x !== jab.from.x || back.y !== jab.from.y) return "jab does not return";
  let dipped = false;
  for (const sample of up.path) if (sample.y > up.from.y + 20) dipped = true;
  if (!dipped) return "upper dip";
  if (!(upHit.y < up.from.y - 40)) return "upper rise";
  if (upHit.x === jabHit.x && upHit.y === jabHit.y) return "same contact";
  const upBack = up.path[up.path.length - 1];
  if (upBack.frame !== "guard" || upBack.x !== up.from.x || upBack.y !== up.from.y) return "upper does not return";
  if (jab.ms !== 280 || up.ms !== 420) return "timing";
  return "";
}

function gearIssue(recolor) {
  const brain = recolor(251, 140, 170, 255, 180, 0);
  if (brain[0] !== 251 || brain[1] !== 140 || brain[2] !== 170) return "brain shifted";
  const skin = recolor(240, 180, 150, 255, 420, 0);
  if (skin[0] !== 240 || skin[1] !== 180 || skin[2] !== 150) return "skin shifted";
  const speck = recolor(242, 10, 20, 255, 180, 0);
  if (speck[0] !== 242 || speck[1] !== 10 || speck[2] !== 20) return "speck shifted";
  const glove = recolor(242, 10, 20, 255, 420, 12);
  if (glove[0] !== 6 || glove[1] !== 85 || glove[2] !== 232) return "glove stayed";
  const shade = recolor(160, 40, 30, 255, 420, 100);
  if (shade[0] !== 6 || shade[1] !== 85 || shade[2] !== 232) return "shade stayed";
  const shorts = recolor(140, 12, 8, 255, 640, 0);
  if (shorts[0] !== 6 || shorts[1] !== 85 || shorts[2] !== 232) return "shorts stayed";
  const stripe = recolor(250, 248, 246, 255, 640, 0);
  if (stripe[0] !== 250 || stripe[1] !== 248 || stripe[2] !== 246) return "stripe shifted";
  return "";
}

function victoryIssue(moves, feet) {
  const victory = moves.victory;
  if (!victory || victory.face !== "smile") return "no smile";
  if (!victory.hold) return "victory does not hold";
  if (!victory.anchor || !(victory.anchor.y < victory.from.y - 40)) return "glove not raised";
  if (!victory.path || !victory.path[0] || victory.path[0].frame !== "victory") return "no victory frame";
  if (victory.path[0].x !== victory.anchor.x || victory.path[0].y !== victory.anchor.y) return "anchor not on glove";
  if (victory.feet !== 863) return "feet moved";
  if (feet !== 863) return "feet export moved";
  return "";
}

function brokenPaths(moves) {
  const copy = JSON.parse(JSON.stringify(moves));
  copy.uppercut.path = copy.jab.path.map(function (sample) { return Object.assign({}, sample); });
  return copy;
}

function brokenGear() {
  return function () { return [6, 85, 232, 255]; };
}

function brokenVictory(moves) {
  const copy = JSON.parse(JSON.stringify(moves));
  copy.victory.feet = 800;
  return copy;
}

function decodePng(buf) {
  assert.equal(buf.readUInt32BE(12), 0x49484452, "png header");
  const width = buf.readUInt32BE(16);
  const height = buf.readUInt32BE(20);
  assert.equal(buf[24], 8);
  assert.equal(buf[25], 6);
  const parts = [];
  let pos = 8;
  while (pos + 8 <= buf.length) {
    const len = buf.readUInt32BE(pos);
    const kind = buf.toString("ascii", pos + 4, pos + 8);
    if (kind === "IDAT") parts.push(buf.subarray(pos + 8, pos + 8 + len));
    if (kind === "IEND") break;
    pos += 12 + len;
  }
  const raw = zlib.inflateSync(Buffer.concat(parts));
  const stride = width * 4;
  const pix = Buffer.alloc(width * height * 4);
  let s = 0;
  for (let y = 0; y < height; y++) {
    const filter = raw[s];
    s += 1;
    const row = y * stride;
    const prev = y === 0 ? null : pix.subarray(row - stride, row);
    for (let x = 0; x < stride; x++) {
      const left = x >= 4 ? pix[row + x - 4] : 0;
      const up = prev ? prev[x] : 0;
      const ul = prev && x >= 4 ? prev[x - 4] : 0;
      let v = raw[s + x];
      if (filter === 1) v += left;
      else if (filter === 2) v += up;
      else if (filter === 3) v += Math.floor((left + up) / 2);
      else if (filter === 4) {
        const p = left + up - ul;
        const pa = Math.abs(p - left);
        const pb = Math.abs(p - up);
        const pc = Math.abs(p - ul);
        v += pa <= pb && pa <= pc ? left : pb <= pc ? up : ul;
      }
      pix[row + x] = v & 255;
    }
    s += stride;
  }
  return { width: width, height: height, pix: pix };
}

function pngFromHtml(html, key) {
  const frames = html.match(/var POSE_FRAMES = \{([\s\S]*?)\};/);
  assert.ok(frames, "pose frames are embedded");
  const found = frames[1].match(new RegExp('"' + key + '":"data:image\\/png;base64,([A-Za-z0-9+/=]+)"'));
  assert.ok(found, key + " frame is embedded");
  return decodePng(Buffer.from(found[1], "base64"));
}

function brightGlove(pix, i) {
  const r = pix[i], g = pix[i + 1], b = pix[i + 2], a = pix[i + 3];
  return a > 180 && r > 200 && g < 70 && b < 70;
}

function whitePix(pix, i) {
  const r = pix[i], g = pix[i + 1], b = pix[i + 2], a = pix[i + 3];
  return a > 180 && r > 210 && g > 190 && b > 180;
}

function gloveComponents(image) {
  const w = image.width;
  const h = image.height;
  const n = w * h;
  const bright = new Uint8Array(n);
  const list = [];
  for (let p = 0; p < n; p++) if (brightGlove(image.pix, p * 4)) {
    bright[p] = 1;
    list.push(p);
  }
  const seen = new Uint8Array(n);
  const sizes = [];
  for (let s = 0; s < list.length; s++) {
    const start = list[s];
    if (seen[start]) continue;
    let size = 0;
    let sx = 0;
    let sy = 0;
    const stack = [start];
    seen[start] = 1;
    while (stack.length) {
      const cur = stack.pop();
      size++;
      const x = cur % w;
      const y = Math.floor(cur / w);
      sx += x;
      sy += y;
      for (let oy = -6; oy <= 6; oy++) for (let ox = -6; ox <= 6; ox++) {
        const nx = x + ox;
        const ny = y + oy;
        if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue;
        const ni = ny * w + nx;
        if (seen[ni] || !bright[ni]) continue;
        seen[ni] = 1;
        stack.push(ni);
      }
    }
    if (size >= 250) sizes.push({ x: sx / size, y: sy / size, size: size });
  }
  return sizes;
}

function gloveBlobs(image, pad) {
  return gloveComponents(image).filter(function (blob) {
    const cy = blob.y - pad;
    return cy > 280 && cy < 560;
  });
}

function farBlobs(frameBlobs, guardBlobs) {
  return frameBlobs.filter(function (blob) {
    for (let i = 0; i < guardBlobs.length; i++) {
      const other = guardBlobs[i];
      const dx = blob.x - other.x;
      const dy = blob.y - other.y;
      if (dx * dx + dy * dy < 48 * 48) return false;
    }
    return true;
  });
}

function reaches(image, gx, gy, sx, sy) {
  const w = image.width;
  const h = image.height;
  if (gx < 0 || gy < 0 || sx < 0 || sy < 0 || gx >= w || gy >= h || sx >= w || sy >= h) return false;
  const pix = image.pix;
  function opaque(x, y) { return pix[(y * w + x) * 4 + 3] > 40; }
  if (!opaque(gx, gy) || !opaque(sx, sy)) return false;
  const seen = new Uint8Array(w * h);
  const stack = [gy * w + gx];
  seen[gy * w + gx] = 1;
  while (stack.length) {
    const cur = stack.pop();
    if (cur === sy * w + sx) return true;
    const x = cur % w;
    const y = Math.floor(cur / w);
    const nxt = [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]];
    for (let k = 0; k < 4; k++) {
      const nx = nxt[k][0];
      const ny = nxt[k][1];
      if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue;
      const ni = ny * w + nx;
      if (seen[ni] || !opaque(nx, ny)) continue;
      seen[ni] = 1;
      stack.push(ni);
    }
  }
  return false;
}

function brainTopOf(image, pad) {
  let top = 9999;
  for (let y = 0; y < 250; y++) for (let x = 120; x < 460; x++) {
    const iy = y + pad;
    if (iy < 0 || iy >= image.height) continue;
    if (image.pix[(iy * image.width + x) * 4 + 3] > 40 && y < top) top = y;
  }
  return top;
}

function raisedBottom(image, pad) {
  const w = image.width;
  let bottom = -999;
  let count = 0;
  const bright = [];
  for (let y = 0; y < image.height; y++) for (let x = 0; x < w; x++) {
    const cy = y - pad;
    if (cy > 90) continue;
    const i = (y * w + x) * 4;
    if (!brightGlove(image.pix, i)) continue;
    bright.push(x, y);
    count++;
    if (cy > bottom) bottom = cy;
  }
  if (count < 30) return 9999;
  for (let k = 0; k < bright.length; k += 2) {
    const bx = bright[k];
    const by = bright[k + 1];
    for (let oy = 0; oy <= 16; oy++) for (let ox = -8; ox <= 8; ox++) {
      const x = bx + ox;
      const y = by + oy;
      if (x < 0 || y < 0 || x >= w || y >= image.height) continue;
      if (!whitePix(image.pix, (y * w + x) * 4)) continue;
      const cy = y - pad;
      if (cy > bottom) bottom = cy;
    }
  }
  return bottom;
}

function anchorOnGlove(image, pad, point) {
  const w = image.width;
  for (let oy = -3; oy <= 3; oy++) for (let ox = -3; ox <= 3; ox++) {
    const x = point.x + ox;
    const y = point.y + oy + pad;
    if (x < 0 || y < 0 || x >= w || y >= image.height) continue;
    if (brightGlove(image.pix, (y * w + x) * 4)) return true;
  }
  return false;
}

function spriteCrop(html) {
  const image = html.match(/data:image\/png;base64,([A-Za-z0-9+/=]+)/);
  assert.ok(image, "approved sprite is embedded");
  const sheet = decodePng(Buffer.from(image[1], "base64"));
  const pix = Buffer.alloc(685 * 887 * 4);
  for (let y = 0; y < 887; y++) {
    sheet.pix.copy(pix, y * 685 * 4, (y * sheet.width + 95) * 4, (y * sheet.width + 95 + 685) * 4);
  }
  return { width: 685, height: 887, pix: pix };
}

function paintIssue(html, moves, mode) {
  const padMatch = html.match(/var POSE_TOP = (\d+)/);
  assert.ok(padMatch, "pose pad is declared");
  const pad = Number(padMatch[1]);
  const names = ["jab-mid", "jab-hit", "upper-dip", "upper-hit", "victory"];
  const frames = {};
  for (let i = 0; i < names.length; i++) frames[names[i]] = pngFromHtml(html, names[i]);
  const strike = ["jab-mid", "jab-hit", "upper-dip", "upper-hit"];
  const guard = { width: frames["jab-hit"].width, height: frames["jab-hit"].height, pix: Buffer.alloc(frames["jab-hit"].pix.length) };
  const crop0 = spriteCrop(html);
  for (let y = 0; y < 887; y++) for (let x = 0; x < 685; x++) {
    const s = (y * 685 + x) * 4;
    const d = ((y + pad) * guard.width + x) * 4;
    guard.pix[d] = crop0.pix[s];
    guard.pix[d + 1] = crop0.pix[s + 1];
    guard.pix[d + 2] = crop0.pix[s + 2];
    guard.pix[d + 3] = crop0.pix[s + 3];
  }
  const guardBlobs = gloveBlobs(guard, pad);
  if (mode === "duplicate") {
    const frame = frames["jab-hit"];
    for (let y = 330; y <= 520; y++) for (let x = 500; x < 545; x++) {
      const si = (y * 685 + x) * 4;
      if (!brightGlove(crop0.pix, si)) continue;
      const di = ((y + pad) * frame.width + x) * 4;
      frame.pix[di] = crop0.pix[si];
      frame.pix[di + 1] = crop0.pix[si + 1];
      frame.pix[di + 2] = crop0.pix[si + 2];
      frame.pix[di + 3] = crop0.pix[si + 3];
    }
  }
  for (let i = 0; i < strike.length; i++) {
    const fresh = farBlobs(gloveBlobs(frames[strike[i]], pad), guardBlobs);
    if (fresh.length !== 1) return "duplicate glove";
  }
  if (mode === "arm") {
    const frame = frames["jab-hit"];
    for (let y = 460; y <= 520; y++) for (let x = 530; x <= 610; x++) {
      const i = ((y + pad) * frame.width + x) * 4;
      frame.pix[i] = 0;
      frame.pix[i + 1] = 0;
      frame.pix[i + 2] = 0;
      frame.pix[i + 3] = 0;
    }
  }
  const armPoints = {
    "jab-mid": moves.jab.path[0],
    "jab-hit": moves.jab.path[1],
    "upper-dip": moves.uppercut.path[0],
    "upper-hit": moves.uppercut.path[1]
  };
  for (let i = 0; i < strike.length; i++) {
    const point = armPoints[strike[i]];
    if (!reaches(frames[strike[i]], point.x, point.y + pad, 420, 545 + pad)) return "disconnected arm";
  }
  if (mode === "low") {
    const frame = frames.victory;
    const moved = [];
    for (let y = 0; y < pad + 80; y++) for (let x = 0; x < frame.width; x++) {
      const i = (y * frame.width + x) * 4;
      if (!brightGlove(frame.pix, i) && !whitePix(frame.pix, i)) continue;
      if (y - pad > 80) continue;
      moved.push([x, y, frame.pix[i], frame.pix[i + 1], frame.pix[i + 2], frame.pix[i + 3]]);
      frame.pix[i] = 0;
      frame.pix[i + 1] = 0;
      frame.pix[i + 2] = 0;
      frame.pix[i + 3] = 0;
    }
    for (let k = 0; k < moved.length; k++) {
      const item = moved[k];
      const y = item[1] + 150;
      if (y >= frame.height) continue;
      const i = (y * frame.width + item[0]) * 4;
      frame.pix[i] = item[2];
      frame.pix[i + 1] = item[3];
      frame.pix[i + 2] = item[4];
      frame.pix[i + 3] = item[5];
    }
  }
  const top = brainTopOf(frames.victory, pad);
  const bottom = raisedBottom(frames.victory, pad);
  if (!(bottom < top - 2)) return "low victory";
  const point = mode === "anchor" ? { x: 40, y: 700 } : moves.victory.anchor;
  if (!anchorOnGlove(frames.victory, pad, point)) return "anchor off glove";
  return "";
}

test("pose checkers reject one broken case each", function () {
  const ring = loadRing();
  assert.equal(strikeIssue(brokenPaths(ring.moves)), "upper dip");
  assert.equal(gearIssue(brokenGear()), "brain shifted");
  assert.equal(victoryIssue(brokenVictory(ring.moves), ring.feet), "feet moved");
});

test("pose regressions", function () {
  const ring = loadRing();
  let moves = ring.moves;
  let recolor = ring.recolorGear;
  let feet = ring.feet;
  const mode = process.env.POSE_BREAK || "";
  if (mode === "paths") moves = brokenPaths(moves);
  if (mode === "gear") recolor = brokenGear();
  if (mode === "victory") moves = brokenVictory(moves);
  assert.equal(strikeIssue(moves), "");
  assert.equal(gearIssue(recolor), "");
  assert.equal(victoryIssue(moves, feet), "");
  assert.equal(paintIssue(fs.readFileSync(HTML_PATH, "utf8"), moves, mode), "");
});

test("four poses stay reusable", function () {
  const html = fs.readFileSync(HTML_PATH, "utf8");
  assert.equal(html.includes(".boxer.red.jab { transform"), false);
  assert.equal(html.includes('id="btn-jab-red"'), true);
  assert.equal(html.includes('id="btn-victory-blue"'), true);
  assert.equal(html.includes('data-anchor="glove"'), true);
  assert.equal(html.includes('"hit":"data:image/png;base64,'), true);
  assert.equal(html.includes('"hit-blue"'), false);
  const h = harness();
  h.ring.play({ type: "pose", side: "red", name: "jab" });
  assert.equal(h.ring.state().redShown, 0);
  assert.equal(h.ring.state().winnerText, "");
  assert.equal(h.ring.state().courtOffset, 0);
  assert.equal(h.ring.state().redMove.frame, "jab-mid");
  assert.equal(h.ring.state().redMove.showAnchor, false);
  h.advance(140);
  assert.equal(h.ring.state().redMove.frame, "jab-hit");
  assert.equal(h.ring.state().redMove.anchorX, 720);
  assert.equal(h.ring.state().redMove.anchorY, 423);
  assert.equal(h.ring.state().redMove.showAnchor, true);
  assert.equal(h.ring.state().redMove.feet, 863);
  h.advance(140);
  assert.equal(h.ring.state().redMove.frame, "guard");
  assert.equal(h.ring.state().phase, "idle");
  h.ring.play({ type: "pose", side: "blue", name: "uppercut" });
  assert.equal(h.ring.state().blueMove.frame, "upper-dip");
  assert.equal(h.ring.state().blueMove.mirror, -1);
  assert.equal(h.ring.state().blueMove.anchorY, 549);
  h.advance(200);
  assert.equal(h.ring.state().blueMove.frame, "upper-hit");
  assert.equal(h.ring.state().blueMove.anchorX, 564);
  assert.equal(h.ring.state().blueMove.anchorY, 365);
  assert.equal(h.ring.state().blueMove.showAnchor, true);
  h.advance(220);
  assert.equal(h.ring.state().blueMove.frame, "guard");
  h.ring.play({ type: "pose", side: "red", name: "hit" });
  const redHit = h.ring.state().redMove;
  assert.equal(redHit.frame, "hit");
  assert.equal(redHit.face, "grimace");
  assert.equal(redHit.mirror, 1);
  assert.equal(redHit.recoil, 14);
  assert.equal(redHit.showAnchor, true);
  h.ring.play({ type: "pose", side: "blue", name: "hit" });
  const blueHit = h.ring.state().blueMove;
  assert.equal(blueHit.frame, "hit");
  assert.equal(blueHit.face, "grimace");
  assert.equal(blueHit.mirror, -1);
  assert.equal(blueHit.recoil, 14);
  assert.equal(h.ring.state().redMove.frame, "guard");
  assert.equal(h.Ring.moves.hit.path[0].frame, "hit");
  h.ring.play({ type: "pose", side: "red", name: "victory" });
  const win = h.ring.state().redMove;
  assert.equal(win.face, "smile");
  assert.equal(win.frame, "victory");
  assert.equal(win.anchorX, 584);
  assert.equal(win.anchorY, -66);
  assert.equal(win.feet, 863);
  assert.equal(win.showAnchor, true);
  assert.equal(h.queue.length, 0);
  h.advance(1000);
  assert.equal(h.ring.state().redMove.frame, "victory");
  const beforePunch = h.ring.trace().length;
  h.ring.play({ type: "punch", side: "red" });
  h.advance(h.Ring.DUR.punchMotion);
  const punchNames = Array.from(h.ring.trace().slice(beforePunch), function (event) { return event.name; });
  assert.equal(punchNames.indexOf("pose-start"), -1);
  assert.equal(punchNames.indexOf("pose-peak"), -1);
  assert.equal(h.ring.state().redPose, "idle");
  assert.equal(h.ring.state().redShown, 1);
  assert.equal(h.ring.state().courtOffset, 0);
});

test("pose reset and reduced motion clear the old cue", function () {
  const h = harness();
  h.ring.play({ type: "pose", side: "red", name: "jab" });
  h.advance(40);
  h.ring.play({ type: "pose", side: "red", name: "uppercut" });
  h.advance(200);
  assert.equal(h.ring.state().redMove.frame, "upper-hit");
  h.advance(40);
  assert.equal(h.ring.state().redMove.frame, "upper-hit");
  h.advance(180);
  assert.equal(h.ring.state().redMove.frame, "guard");
  assert.equal(names(h.ring).filter(function (name) { return name === "pose-end"; }).length, 1);
  h.ring.play({ type: "pose", side: "blue", name: "victory" });
  h.ring.reset();
  assert.equal(h.queue.length, 0);
  assert.equal(h.ring.state().blueMove.frame, "guard");
  assert.equal(h.ring.state().redMove.feet, 863);
  h.advance(1000);
  const after = Array.from(h.ring.trace().slice(-1), function (event) { return event.name; });
  assert.deepEqual(after, ["reset"]);
  h.ring.play({ type: "pose", side: "red", name: "jab" });
  h.advance(10);
  h.ring.setReduced(true);
  assert.equal(h.queue.length, 0);
  assert.equal(h.ring.state().redMove.frame, "jab-hit");
  assert.equal(h.ring.state().redMove.recoil, 0);
  h.advance(500);
  assert.equal(h.ring.state().redMove.frame, "jab-hit");
  const quiet = harness();
  quiet.ring.setReduced(true);
  quiet.ring.play({ type: "pose", side: "blue", name: "hit" });
  assert.equal(quiet.queue.length, 0);
  assert.equal(quiet.ring.state().blueMove.frame, "hit");
  assert.equal(quiet.ring.state().blueMove.face, "grimace");
  assert.equal(quiet.ring.state().blueMove.recoil, 0);
  assert.equal(quiet.ring.state().blueMove.mirror, -1);
  quiet.ring.play({ type: "decision", red: 7, blue: 6, opportunities: 7, winner: "red" });
  assert.equal(quiet.ring.state().winnerText, "Red wins");
  assert.equal(quiet.ring.state().redMove.frame, "guard");
  assert.equal(quiet.queue.length, 0);
});
