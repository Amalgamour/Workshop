"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("fs");
const path = require("path");
const vm = require("vm");
const crypto = require("crypto");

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
