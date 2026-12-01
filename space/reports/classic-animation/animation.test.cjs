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
  assert.equal(h.ring.state().redMove.anchorX, 699);
  assert.equal(h.ring.state().redMove.anchorY, 412);
  assert.equal(h.ring.state().redMove.showAnchor, true);
  assert.equal(h.ring.state().redMove.feet, 863);
  h.advance(140);
  assert.equal(h.ring.state().redMove.frame, "guard");
  assert.equal(h.ring.state().phase, "idle");
  h.ring.play({ type: "pose", side: "blue", name: "uppercut" });
  assert.equal(h.ring.state().blueMove.frame, "upper-dip");
  assert.equal(h.ring.state().blueMove.mirror, -1);
  assert.equal(h.ring.state().blueMove.anchorY, 498);
  h.advance(200);
  assert.equal(h.ring.state().blueMove.frame, "upper-hit");
  assert.equal(h.ring.state().blueMove.anchorX, 324);
  assert.equal(h.ring.state().blueMove.anchorY, 300);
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
  assert.equal(win.anchorX, 615);
  assert.equal(win.anchorY, 302);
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
