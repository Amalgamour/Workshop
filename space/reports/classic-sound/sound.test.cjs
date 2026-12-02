"use strict";

const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("fs");
const path = require("path");
const vm = require("vm");

const HTML_PATH = path.join(__dirname, "index.html");

function loadSound() {
  const html = fs.readFileSync(HTML_PATH, "utf8");
  const match = html.match(/<script id="sound-engine">([\s\S]*?)<\/script>/);
  assert.ok(match, "sound-engine script is present");
  const sandbox = { console: console };
  vm.createContext(sandbox);
  vm.runInContext(match[1], sandbox, { filename: "sound-engine.js" });
  assert.equal(typeof sandbox.ClassicSound.create, "function");
  return sandbox.ClassicSound;
}

function harness() {
  const Sound = loadSound();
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
  const sound = Sound.create({
    schedule: schedule,
    clear: clear,
    clock: function () { return now; },
    audio: {
      play: function (spec) { sounds.push(spec); },
      stop: function () { stops += 1; }
    }
  });
  return {
    Sound: Sound,
    sound: sound,
    sounds: sounds,
    advance: advance,
    flush: flush,
    queue: queue,
    stops: function () { return stops; }
  };
}

function idsOf(sounds) {
  const ids = [];
  sounds.forEach(function (spec) {
    if (ids.indexOf(spec.id) === -1) ids.push(spec.id);
  });
  return ids;
}

function runCase(mode) {
  const h = harness();
  h.sound.unlock();
  if (mode === "selection") {
    h.sounds.push({
      id: "punch-landed",
      eventType: "wall",
      eventId: "w1",
      at: 0,
      gain: 0.26,
      kind: "tone",
      time: 0
    });
  }
  h.sound.play({ type: "wall", id: "w1" });
  h.sound.play({ type: "paddle-block", id: "b1" });
  h.sound.play({ type: "punch-landed", id: "p1" });
  if (h.sounds.some(function (spec) { return spec.eventType === "wall"; })) return "wrong cue";
  if (!h.sounds.some(function (spec) { return spec.id === "paddle-block" && spec.eventType === "paddle-block"; })) return "wrong cue";
  if (!h.sounds.some(function (spec) { return spec.id === "punch-landed" && spec.eventType === "punch-landed"; })) return "wrong cue";
  if (h.sounds.some(function (spec) { return spec.eventType === "paddle-block" && spec.id !== "paddle-block"; })) return "wrong cue";
  if (h.sounds.some(function (spec) { return spec.eventType === "punch-landed" && spec.id !== "punch-landed"; })) return "wrong cue";

  const beforeDup = h.sounds.filter(function (spec) { return spec.eventId === "b1" && spec.at === 0; }).length;
  h.sound.play({ type: "paddle-block", id: "b1" });
  if (mode === "duplicate") {
    h.sounds.push({
      id: "paddle-block",
      eventType: "paddle-block",
      eventId: "b1",
      at: 0,
      gain: 0.1,
      kind: "noise",
      time: 1
    });
  }
  const afterDup = h.sounds.filter(function (spec) { return spec.eventId === "b1" && spec.at === 0; }).length;
  if (afterDup !== beforeDup) return "duplicate playback";

  const beforeEarly = h.sounds.length;
  if (mode === "early") {
    h.sounds.push({
      id: "winner",
      eventType: "winner",
      eventId: "early",
      at: 0,
      gain: 0.15,
      kind: "tone",
      time: 0
    });
  }
  h.sound.play({ type: "winner" });
  if (h.sounds.length !== beforeEarly) return "early winner";
  h.sound.play({ type: "lift", winner: "red" });
  h.advance(h.Sound.DUR.lift - 1);
  if (h.sounds.some(function (spec) { return spec.id === "winner"; })) return "early winner";
  h.advance(1);
  if (!h.sounds.some(function (spec) { return spec.id === "winner"; })) return "early winner";

  const late = harness();
  late.sound.unlock();
  late.sound.play({ type: "match-start" });
  late.advance(10);
  const held = late.sounds.length;
  if (mode === "cancel") late.advance(1000);
  else {
    late.sound.setMuted(true);
    late.advance(1000);
  }
  if (late.sounds.length !== held) return "not cancelled";
  if (mode !== "cancel" && late.queue.length !== 0) return "not cancelled";
  return "";
}

test("cue recipe stays distinct", function () {
  const Sound = loadSound();
  const start = Array.from(Sound.CUES["match-start"].parts);
  assert.deepEqual(start.map(function (part) { return part.at; }), [0, 200, 400]);
  assert.equal(start[0].wave, "triangle");
  assert.equal(start[0].freq, 988);
  assert.equal(start[0].gain, 0.2);
  assert.equal(start[0].dur, 150);
  const block = Array.from(Sound.CUES["paddle-block"].parts);
  const punch = Array.from(Sound.CUES["punch-landed"].parts);
  assert.equal(block[0].kind, "noise");
  assert.equal(block[0].dur, 70);
  assert.equal(block[0].gain, 0.1);
  assert.equal(block[1].freq, 1400);
  assert.equal(block[1].gain, 0.06);
  assert.equal(punch[0].wave, "sine");
  assert.equal(punch[0].freq, 98);
  assert.equal(punch[0].dur, 180);
  assert.equal(punch[0].gain, 0.26);
  assert.ok(punch[0].gain > block[0].gain * 2);
  assert.ok(punch[0].dur > block[0].dur * 2);
  assert.ok(punch[0].freq < block[1].freq);
  const winner = Array.from(Sound.CUES.winner.parts);
  assert.deepEqual(winner.slice(0, 4).map(function (part) { return part.freq; }), [523.25, 659.25, 783.99, 1046.5]);
  assert.equal(winner[0].wave, "square");
  assert.equal(winner[0].gain, 0.15);
  assert.equal(winner[4].kind, "crowd");
  assert.equal(winner[4].at, 400);
  assert.equal(winner[4].dur, 640);
  assert.equal(winner[4].gain, 0.12);
  assert.ok(winner[4].at >= winner[3].at + winner[3].dur);
  assert.equal(Sound.DUR.lift, 420);
});

test("three dings play on the start cue", function () {
  const h = harness();
  h.sound.unlock();
  h.sound.play({ type: "match-start" });
  assert.equal(h.sounds.length, 1);
  assert.equal(h.sounds[0].at, 0);
  assert.equal(h.sounds[0].time, 0);
  h.advance(200);
  assert.equal(h.sounds.length, 2);
  assert.equal(h.sounds[1].time, 200);
  h.advance(200);
  assert.equal(h.sounds.length, 3);
  assert.equal(h.sounds[2].time, 400);
  assert.equal(h.sounds.every(function (spec) { return spec.id === "match-start" && spec.gain === 0.2; }), true);
  h.sound.play({ type: "match-start" });
  h.flush();
  assert.equal(h.sounds.length, 3);
});

test("one block and one punch per hit id", function () {
  const h = harness();
  h.sound.unlock();
  h.sound.play({ type: "paddle-block", id: "save-1" });
  h.sound.play({ type: "paddle-block", id: "save-1" });
  h.sound.play({ type: "punch-landed", id: "score-1" });
  h.sound.play({ type: "punch-landed", id: "score-1" });
  assert.equal(h.sounds.filter(function (spec) { return spec.id === "paddle-block"; }).length, 2);
  assert.equal(h.sounds.filter(function (spec) { return spec.id === "punch-landed"; }).length, 2);
  assert.equal(h.sound.trace().filter(function (event) { return event.name === "duplicate"; }).length, 2);
  h.advance(40);
  h.sound.play({ type: "paddle-block", id: "save-2" });
  h.advance(40);
  h.sound.play({ type: "punch-landed", id: "score-2" });
  assert.equal(h.sounds.filter(function (spec) { return spec.eventId === "save-2"; }).length, 2);
  assert.equal(h.sounds.filter(function (spec) { return spec.eventId === "score-2"; }).length, 2);
});

test("wall and draw stay silent", function () {
  const h = harness();
  h.sound.unlock();
  h.sound.play({ type: "wall", id: "side-1" });
  h.sound.play({ type: "wall", id: "side-2" });
  assert.equal(h.sounds.length, 0);
  h.sound.play({ type: "lift", winner: "draw" });
  h.advance(h.Sound.DUR.lift);
  assert.equal(h.sounds.length, 0);
  assert.equal(h.sound.state().phase, "result");
  assert.equal(h.sound.state().winner, "draw");
  assert.equal(h.sound.trace().some(function (event) { return event.name === "draw"; }), true);
  h.sound.play({ type: "winner" });
  assert.equal(h.sounds.length, 0);
});

test("winner waits until the lift ends", function () {
  const h = harness();
  h.sound.unlock();
  h.sound.play({ type: "winner" });
  assert.equal(h.sounds.length, 0);
  assert.equal(h.sound.trace().some(function (event) { return event.name === "early-winner"; }), true);
  h.sound.play({ type: "lift", winner: "blue" });
  h.advance(h.Sound.DUR.lift - 1);
  assert.equal(h.sounds.some(function (spec) { return spec.id === "winner"; }), false);
  assert.equal(h.sound.state().phase, "lift");
  h.advance(1);
  assert.equal(h.sound.state().phase, "result");
  assert.equal(h.sounds[0].id, "winner");
  assert.equal(h.sounds[0].time, h.Sound.DUR.lift);
  assert.equal(h.sounds[0].wave, "square");
  h.advance(400);
  const winner = h.sounds.filter(function (spec) { return spec.id === "winner"; });
  assert.equal(winner.length, 5);
  assert.equal(winner[4].kind, "crowd");
  assert.equal(winner[4].time, h.Sound.DUR.lift + 400);
  const before = h.sounds.length;
  h.sound.play({ type: "winner" });
  assert.equal(h.sounds.length, before);
});

test("mute and reset cancel waiting audio", function () {
  const muted = harness();
  muted.sound.unlock();
  muted.sound.play({ type: "match-start" });
  muted.advance(10);
  assert.equal(muted.sounds.length, 1);
  muted.sound.setMuted(true);
  assert.ok(muted.stops() >= 1);
  muted.advance(1000);
  assert.equal(muted.sounds.length, 1);
  assert.equal(muted.queue.length, 0);
  muted.sound.setMuted(false);
  muted.sound.play({ type: "paddle-block", id: "after-mute" });
  assert.equal(muted.sounds.some(function (spec) { return spec.eventId === "after-mute"; }), true);

  const lifted = harness();
  lifted.sound.unlock();
  lifted.sound.play({ type: "lift", winner: "red" });
  lifted.advance(30);
  lifted.sound.setMuted(true);
  lifted.advance(1000);
  assert.equal(lifted.sounds.some(function (spec) { return spec.id === "winner"; }), false);
  assert.equal(lifted.sound.state().phase, "result");

  const reset = harness();
  reset.sound.unlock();
  reset.sound.play({ type: "match-start" });
  reset.advance(10);
  reset.sound.reset();
  const kept = reset.sounds.length;
  reset.advance(1000);
  assert.equal(reset.sounds.length, kept);
  assert.equal(reset.queue.length, 0);
  reset.sound.play({ type: "match-start" });
  reset.flush();
  assert.equal(reset.sounds.length, kept + 3);

  const cutLift = harness();
  cutLift.sound.unlock();
  cutLift.sound.play({ type: "lift", winner: "red" });
  cutLift.advance(20);
  cutLift.sound.reset();
  cutLift.advance(1000);
  assert.equal(cutLift.sounds.length, 0);
});

test("unmute does not revive a muted lift", function () {
  const h = harness();
  h.sound.unlock();
  h.sound.play({ type: "lift", winner: "red" });
  h.advance(30);
  h.sound.setMuted(true);
  h.advance(50);
  h.sound.setMuted(false);
  h.advance(1420);
  assert.equal(h.sound.state().phase, "result");
  const winnerParts = h.sounds.filter(function (spec) { return spec.id === "winner"; }).length;
  assert.equal(winnerParts, 0);
  h.sound.play({ type: "paddle-block", id: "after-unmute" });
  assert.equal(h.sounds.filter(function (spec) { return spec.eventId === "after-unmute"; }).length, 2);
  h.sound.reset();
  h.sound.play({ type: "match", winner: "red" });
  h.flush();
  assert.equal(h.sounds.filter(function (spec) { return spec.id === "winner" && spec.at === 0; }).length, 1);
});

test("scripted match orders the four cues", function () {
  const h = harness();
  h.sound.unlock();
  h.sound.play({ type: "match", winner: "red" });
  h.flush();
  assert.deepEqual(idsOf(h.sounds), ["match-start", "paddle-block", "punch-landed", "winner"]);
  assert.equal(h.sounds.some(function (spec) { return spec.eventType === "wall"; }), false);
  assert.equal(h.sounds.some(function (spec) { return spec.eventId === "match-block-1"; }), true);
  assert.equal(h.sounds.some(function (spec) { return spec.eventId === "match-block-2"; }), true);
  const winner = h.sounds.find(function (spec) { return spec.id === "winner"; });
  assert.equal(winner.time, 1600 + h.Sound.DUR.lift);
  const draw = harness();
  draw.sound.unlock();
  draw.sound.play({ type: "match", winner: "draw" });
  draw.flush();
  assert.equal(draw.sounds.some(function (spec) { return spec.id === "winner"; }), false);
  assert.deepEqual(idsOf(draw.sounds), ["match-start", "paddle-block", "punch-landed"]);
});

test("preview plays a cue before any lift", function () {
  const h = harness();
  assert.equal(h.sound.state().unlocked, false);
  h.sound.preview("winner");
  assert.equal(h.sounds.length, 0);
  h.sound.unlock();
  h.sound.preview("winner");
  assert.equal(h.sound.state().phase, "idle");
  assert.equal(h.sounds[0].id, "winner");
  assert.equal(h.sounds[0].eventType, "preview");
  h.flush();
  assert.equal(h.sounds.filter(function (spec) { return spec.id === "winner"; }).length, 5);
});

test("locked play stays quiet", function () {
  const h = harness();
  h.sound.play({ type: "match-start" });
  h.sound.play({ type: "paddle-block", id: "x" });
  h.flush();
  assert.equal(h.sounds.length, 0);
  assert.equal(h.sound.trace().some(function (event) { return event.name === "locked"; }), true);
});

test("page is offline and keyboard reachable", function () {
  const html = fs.readFileSync(HTML_PATH, "utf8");
  assert.equal(html.includes("http:"), false);
  assert.equal(html.includes("https:"), false);
  assert.equal(html.includes("default-src 'none'"), true);
  assert.equal(html.includes('id="btn-match-start"'), true);
  assert.equal(html.includes('id="btn-block"'), true);
  assert.equal(html.includes('id="btn-punch"'), true);
  assert.equal(html.includes('id="btn-winner"'), true);
  assert.equal(html.includes('id="btn-wall"'), true);
  assert.equal(html.includes('id="btn-match"'), true);
  assert.equal(html.includes('id="btn-draw"'), true);
  assert.equal(html.includes('id="btn-mute"'), true);
  assert.equal(html.includes('id="btn-reset"'), true);
  assert.equal(html.includes('type="button"'), true);
  assert.equal(html.includes('sound.preview("match-start")'), true);
  assert.equal(html.includes('sound.preview("paddle-block")'), true);
  assert.equal(html.includes('sound.preview("punch-landed")'), true);
  assert.equal(html.includes('sound.preview("winner")'), true);
  assert.equal(html.includes('type: "match"'), true);
});

test("sound checkers reject one broken case each", function () {
  assert.equal(runCase("selection"), "wrong cue");
  assert.equal(runCase("duplicate"), "duplicate playback");
  assert.equal(runCase("early"), "early winner");
  assert.equal(runCase("cancel"), "not cancelled");
});

test("sound regressions", function () {
  assert.equal(runCase(process.env.SOUND_BREAK || ""), "");
});
