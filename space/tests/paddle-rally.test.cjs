"use strict";

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");

function loadGame(storage) {
  const htmlPath = path.join(__dirname, "..", "game", "index.html");
  const html = fs.readFileSync(htmlPath, "utf8");
  const open = '<script id="paddle-rally">';
  const start = html.indexOf(open);
  const end = html.indexOf("</script>", start);
  assert.ok(start >= 0 && end > start, "the game script is inside the html file");
  const code = html.slice(start + open.length, end);
  const create = new Function(`"use strict";\n${code}\nreturn createPaddleRally;`)();
  return { html, create, game: create(storage) };
}

function memoryStorage() {
  const data = Object.create(null);
  return {
    getItem(key) {
      return Object.prototype.hasOwnProperty.call(data, key) ? data[key] : null;
    },
    setItem(key, value) {
      data[key] = String(value);
    },
    removeItem(key) {
      delete data[key];
    }
  };
}

function placeMiss(game) {
  const state = game.state;
  state.phase = "play";
  state.right.y = 300;
  state.ball.y = 20;
  state.ball.vx = 12;
  state.ball.vy = 0;
  state.ball.x = state.court.w + 1;
}

function placeLeftMiss(game) {
  const state = game.state;
  state.phase = "play";
  state.left.y = 300;
  state.ball.y = 20;
  state.ball.vx = -12;
  state.ball.vy = 0;
  state.ball.x = -state.ball.r - 1;
}

function launch(game) {
  if (game.state.phase === "summary" || game.state.phase === "ready") {
    game.press(" ", true);
    game.press(" ", false);
  }
  if (game.state.phase === "countdown") game.tick(3000);
}

function finishSession(game, dt) {
  if (typeof dt !== "number" || !(dt > 0)) dt = 16;
  if (game.state.phase === "summary") {
    game.press(" ", true);
    game.press(" ", false);
  }
  for (let i = 0; i < 7; i++) {
    if (game.state.phase === "ready") {
      game.press(" ", true);
      game.press(" ", false);
    }
    placeMiss(game);
    game.tick(dt);
  }
}

function near(actual, expected, message) {
  assert.ok(Math.abs(actual - expected) < 0.001, message);
}

test("the html file is offline", () => {
  const html = loadGame().html;
  assert.equal(html.includes("fetch("), false, "the file does not fetch");
  assert.equal(/https?:\/\//.test(html), false, "the file has no network address");
  assert.equal(/<script\s+src=/i.test(html), false, "the file has no external script");
  assert.equal(/<link\b/i.test(html), false, "the file has no external style");
  assert.equal(/<img\b/i.test(html), false, "the file has no external image");
  assert.equal(html.includes("W and S"), true, "the left keys are visible");
  assert.equal(html.includes("Up and Down"), true, "the right keys are visible");
  assert.equal(html.includes("Seven rallies"), true, "seven rallies are visible");
  assert.equal(html.includes("First to seven"), false, "a scored session is seven rallies");
  assert.equal(html.includes("Hand comparison in Paddle Rally"), true, "the comparison name is visible");
  assert.equal(html.includes("hand performance"), true, "hand performance is visible");
});

test("one player moves both paddles", () => {
  const game = loadGame().game;
  const state = game.state;
  const left = state.left.y;
  game.press("w", true);
  game.tick(16);
  assert.ok(state.left.y < left, "W moves the left paddle up");
  game.press("w", false);
  game.press("s", true);
  const afterW = state.left.y;
  game.tick(16);
  assert.ok(state.left.y > afterW, "S moves the left paddle down");
  game.press("s", false);
  game.press("ArrowUp", true);
  const right = state.right.y;
  game.tick(16);
  assert.ok(state.right.y < right, "Up moves the right paddle up");
  game.press("ArrowUp", false);
  game.press("ArrowDown", true);
  const afterUp = state.right.y;
  game.tick(16);
  assert.ok(state.right.y > afterUp, "Down moves the right paddle down");
});

test("scored play adds three percent of base speed per hit", () => {
  const game = loadGame().game;
  const state = game.state;
  launch(game);
  const base = state.baseSpeed;
  state.ball.vy = 0;
  state.ball.vx = base;
  state.ball.y = state.right.y + state.paddleH / 2;
  state.ball.x = state.right.x - state.ball.r - 1;
  game.tick(16);
  const speed = Math.hypot(state.ball.vx, state.ball.vy);
  near(speed, base * 1.03, "scored play adds three percent of base speed per hit");
  assert.ok(state.ball.vx < 0, "paddle hit reverses the ball");
  const mag = speed;
  state.ball.vx = -Math.sqrt(mag * mag - 1);
  state.ball.vy = -1;
  state.ball.x = state.court.w / 2;
  state.ball.y = 0;
  game.tick(16);
  near(Math.hypot(state.ball.vx, state.ball.vy), mag, "a wall keeps the speed");
  for (let n = 0; n < 9; n++) {
    const goingRight = state.ball.vx >= 0;
    state.ball.vy = 0;
    state.ball.vx = goingRight ? base : -base;
    state.ball.y = (goingRight ? state.right.y : state.left.y) + state.paddleH / 2;
    state.ball.x = goingRight
      ? state.right.x - state.ball.r - 1
      : state.left.x + state.paddleW + state.ball.r + 1;
    game.tick(16);
  }
  near(Math.hypot(state.ball.vx, state.ball.vy), base * 1.3, "ten hits reach 130 percent of base");
  assert.equal(state.rallyHits, 10);
});

test("the next serve puts the speed back", () => {
  const game = loadGame().game;
  const state = game.state;
  launch(game);
  state.ball.vy = 0;
  state.ball.vx = state.baseSpeed;
  state.ball.y = state.right.y + state.paddleH / 2;
  state.ball.x = state.right.x - state.ball.r - 1;
  game.tick(16);
  placeMiss(game);
  game.tick(16);
  launch(game);
  near(Math.hypot(state.ball.vx, state.ball.vy), 6, "the next serve puts the speed back");
});

test("a fast ball still meets the paddle", () => {
  const game = loadGame().game;
  const state = game.state;
  state.phase = "play";
  state.ball.vy = 0;
  state.ball.vx = 500;
  state.ball.y = state.right.y + state.paddleH / 2;
  state.ball.x = state.right.x - state.ball.r - 2;
  game.tick(16);
  assert.ok(state.ball.vx < 0, "a fast ball still meets the paddle");
  assert.ok(state.ball.x < state.court.w, "the ball stays on the court");
  assert.equal(state.right.saves, 1);
});

test("the side that missed serves toward the other paddle", () => {
  const game = loadGame().game;
  const state = game.state;
  game.press(" ", true);
  game.press(" ", false);
  assert.ok(state.ball.x < state.court.w / 2, "the opening ball starts on the serving side");
  assert.equal(state.ball.vx, 0, "the ball stays still until launch");
  assert.match(state.message, /Left serves/);
  launch(game);
  const vx = state.ball.vx;
  const vy = state.ball.vy;
  assert.ok(vx > 0, "the first serve goes toward the right paddle");
  placeMiss(game);
  game.tick(16);
  game.press(" ", true);
  game.press(" ", false);
  assert.ok(state.ball.x > state.court.w / 2, "the side that missed serves next");
  assert.equal(state.ball.vx, 0, "the ball stays still until launch");
  assert.match(state.message, /Right serves/);
  launch(game);
  assert.ok(state.ball.vx < 0, "a right miss sends the ball toward the left paddle");
  near(state.ball.vy, vy, "the vertical speed stays on the same path");
  near(Math.abs(state.ball.vx), Math.abs(vx), "the opening speed stays the same");
  placeLeftMiss(game);
  game.tick(16);
  game.press(" ", true);
  game.press(" ", false);
  assert.ok(state.ball.x < state.court.w / 2, "a left miss serves from the left");
  launch(game);
  assert.ok(state.ball.vx > 0, "a left miss sends the ball toward the right paddle");
});

test("seven rallies complete the session", () => {
  const game = loadGame().game;
  finishSession(game);
  assert.equal(game.state.phase, "summary", "seven rallies complete the session");
  assert.equal(game.state.history.length, 1, "the session is stored once");
  assert.match(game.state.history[0].id, /^s-1-\d+-[a-z0-9]+$/, "a session name is not the local counter");
  assert.equal(game.state.history[0].preset, "scored-3");
  assert.equal(game.state.history[0].goalsCleared, 0);
  assert.match(game.rallyLabel(), /Goals 0 of 7/);
  placeMiss(game);
  game.tick(16);
  assert.equal(game.state.history.length, 1, "a second pass does not store another copy");
});

test("active time counts only while the rally is moving", () => {
  const game = loadGame().game;
  const state = game.state;
  game.tick(50);
  game.press(" ", true);
  game.press(" ", false);
  game.tick(3000);
  assert.equal(state.phase, "play");
  assert.equal(state.rallyMs, 0, "countdown time stays out of rally time");
  game.tick(100);
  game.pause();
  game.tick(80);
  game.resume();
  game.tick(40);
  assert.equal(state.rallyMs, 140, "active time counts only while the rally is moving");
});

test("each side counts its own opportunities", () => {
  const game = loadGame().game;
  const state = game.state;
  game.press(" ", true);
  game.press(" ", false);
  state.phase = "play";
  placeMiss(game);
  game.tick(16);
  assert.equal(state.right.opportunities, 1, "each side counts its own opportunities");
  assert.equal(state.left.opportunities, 0, "a right miss is not a left opportunity");
  assert.equal(state.right.saves, 0);
  game.press(" ", true);
  game.press(" ", false);
  placeLeftMiss(game);
  game.tick(16);
  assert.equal(state.left.opportunities, 1, "a left miss counts for the left");
  assert.equal(state.right.opportunities, 1);
});

test("a miss shows a direction when the heights disagree", () => {
  const game = loadGame().game;
  const state = game.state;
  game.press(" ", true);
  game.press(" ", false);
  state.phase = "play";
  state.right.y = 300;
  state.ball.y = 20;
  state.ball.vx = 12;
  state.ball.vy = 0;
  state.ball.x = state.court.w + 1;
  game.tick(16);
  assert.match(state.cue, /Right paddle: move up earlier\./, "a miss shows a direction when the heights disagree");
  assert.match(state.cue, /Ball crossed at 20/);
  assert.match(state.cue, /Right paddle was at 300/);
  assert.equal(state.phase, "ready");
  game.press(" ", true);
  game.press(" ", false);
  state.phase = "play";
  state.right.y = 100;
  state.ball.y = 140;
  state.ball.vx = 12;
  state.ball.vy = 0;
  state.ball.x = state.court.w + 1;
  game.tick(16);
  assert.equal(/move up earlier|move down earlier/.test(state.cue), false, "an overlapping height adds no vertical cue");
  game.press(" ", true);
  game.press(" ", false);
  state.phase = "play";
  state.right.y = 20;
  state.ball.y = 400;
  state.ball.vx = 12;
  state.ball.vy = 0;
  state.ball.x = state.court.w + 1;
  game.tick(16);
  assert.match(state.cue, /Right paddle: move down earlier\./);
});

test("practice stays out of history", () => {
  const game = loadGame().game;
  game.setMode("practice");
  finishSession(game);
  assert.equal(game.state.history.length, 0, "practice stays out of history");
  assert.equal(game.state.phase, "ready");
  near(game.state.baseSpeed, 3, "practice is slower");
  launch(game);
  const state = game.state;
  const base = state.baseSpeed;
  state.ball.vy = 0;
  state.ball.vx = base;
  state.ball.y = state.right.y + state.paddleH / 2;
  state.ball.x = state.right.x - state.ball.r - 1;
  game.tick(16);
  near(Math.hypot(state.ball.vx, state.ball.vy), base * 1.005, "practice keeps the slower ramp");
});

test("scored play keeps the landing marker off", () => {
  const game = loadGame().game;
  const state = game.state;
  game.setMarker(true);
  game.press(" ", true);
  game.press(" ", false);
  assert.equal(state.markerOn, false, "scored play keeps the landing marker off");
  assert.equal(state.landingY, null);
  placeMiss(game);
  game.tick(16);
  game.setMode("practice");
  game.setMarker(true);
  launch(game);
  assert.equal(state.markerOn, true, "practice can show the landing marker");
  assert.equal(typeof state.landingY, "number");
  assert.ok(state.landingY > 0 && state.landingY < state.court.h);
  near(Math.hypot(state.ball.vx, state.ball.vy), 3, "practice is slower");
});

test("history keeps the newest ten sessions", () => {
  const game = loadGame().game;
  const ids = [];
  for (let i = 0; i < 11; i++) {
    finishSession(game);
    ids.push(game.state.history[game.state.history.length - 1].id);
  }
  assert.equal(game.state.history.length, 10, "history keeps the newest ten sessions");
  assert.equal(game.state.history[0].id, ids[1]);
  assert.equal(game.state.history[9].id, ids[10]);
  assert.equal(game.state.history[0].bestHits, 0);
  assert.ok(game.state.history[0].longestMs >= 16);
  for (let i = 1; i < game.state.history.length; i++) {
    assert.ok(game.state.history[i].completedAt > game.state.history[i - 1].completedAt);
  }
});

test("import keeps one copy of a session id", () => {
  const game = loadGame().game;
  finishSession(game);
  const id = game.state.history[0].id;
  const hits = game.state.history[0].hits;
  const text = game.exportHistory();
  const parsed = JSON.parse(text);
  parsed.history[0].hits = 99;
  parsed.history[0].bestHits = 4;
  parsed.history[0].longestMs = 80;
  assert.equal(game.importHistory(JSON.stringify(parsed)), true);
  assert.equal(game.state.history.length, 1, "import keeps one copy of a session id");
  assert.equal(game.state.history[0].hits, hits, "reimporting the same session adds nothing");
  assert.equal(game.state.history[0].id, id);
  assert.equal(game.importHistory("nope"), false);
  assert.equal(game.state.history.length, 1, "a bad import leaves history in place");
  assert.equal(game.importHistory(JSON.stringify({ history: [{ id: "bad" }] })), false);
  assert.equal(game.state.history[0].id, id);
  const fresh = loadGame().game;
  const legacy = {
    id: "session-1",
    hits: 3,
    bestHits: 2,
    longestMs: 40,
    left: { saves: 1, opportunities: 2 },
    right: { saves: 0, opportunities: 5 }
  };
  assert.equal(fresh.importHistory(JSON.stringify({ history: [legacy] })), true);
  assert.equal(fresh.state.history.length, 1);
  assert.equal(fresh.state.history[0].id, "session-1");
  assert.equal(fresh.state.history[0].hits, 3);
  assert.equal(fresh.state.history[0].longestMs, 40);
  assert.equal(fresh.state.history[0].preset, undefined, "an older session stays readable without the new preset");
});

test("history stays after the page is opened again", () => {
  const storage = memoryStorage();
  const create = loadGame().create;
  const first = create(storage);
  finishSession(first);
  assert.equal(first.state.history.length, 1);
  const second = create(storage);
  assert.equal(second.state.history.length, 1, "history stays after the page is opened again");
  assert.equal(second.state.history[0].id, first.state.history[0].id);
  assert.equal(second.state.history[0].longestMs, first.state.history[0].longestMs);
  assert.equal(second.state.history[0].right.opportunities, 7);
});

test("storage refusal still exports", () => {
  const refusing = {
    getItem() { return null; },
    setItem() { throw new Error("refused"); }
  };
  const game = loadGame(refusing).game;
  finishSession(game);
  assert.equal(game.state.storageOk, false, "storage refusal stays on the page");
  assert.equal(game.state.history.length, 1);
  const text = game.exportHistory();
  const other = loadGame().create(memoryStorage());
  assert.equal(other.importHistory(text), true);
  assert.equal(other.state.history.length, 1);
  assert.equal(other.state.history[0].id, game.state.history[0].id);
});

test("an import keeps a session from another install", () => {
  const first = loadGame(memoryStorage()).game;
  const second = loadGame(memoryStorage()).game;
  finishSession(first, 16);
  finishSession(second, 32);
  assert.equal(first.importHistory(second.exportHistory()), true);
  assert.equal(first.state.history.length, 2, "an import keeps a session from another install");
  assert.notEqual(first.state.history[0].id, first.state.history[1].id);
  const durations = first.state.history.map((item) => item.longestMs).sort((a, b) => a - b);
  assert.deepEqual(durations, [16, 32]);
  const order = first.state.history.map((item) => item.id).join(",");
  assert.equal(first.importHistory(second.exportHistory()), true);
  assert.equal(first.state.history.length, 2, "reimporting the same session adds nothing");
  assert.equal(first.state.history.map((item) => item.id).join(","), order);
});

test("an older backup does not remove a newer session", () => {
  const game = loadGame().game;
  finishSession(game);
  const backup = game.exportHistory();
  const ids = [game.state.history[0].id];
  for (let i = 0; i < 11; i++) {
    finishSession(game);
    ids.push(game.state.history[game.state.history.length - 1].id);
  }
  assert.equal(game.state.history.length, 10);
  assert.equal(game.state.history[0].id, ids[2]);
  assert.equal(game.state.history[9].id, ids[11]);
  const before = game.state.history.map((item) => item.id).join(",");
  assert.equal(game.importHistory(backup), true);
  assert.equal(
    game.state.history.map((item) => item.id).join(","),
    before,
    "an older backup does not remove a newer session"
  );
  for (let i = 1; i < game.state.history.length; i++) {
    assert.ok(game.state.history[i].completedAt > game.state.history[i - 1].completedAt);
  }
});

test("a miss uses the ball height at the playable crossing", () => {
  const game = loadGame().game;
  const state = game.state;
  game.press(" ", true);
  game.press(" ", false);
  state.phase = "play";
  state.ball.vx = 8;
  state.ball.vy = 2;
  state.ball.y = 100;
  state.ball.x = state.right.x - state.ball.r - 4;
  state.right.y = 300;
  game.tick(16);
  state.right.y = 10;
  let guard = 0;
  while (state.phase === "play" && guard < 50) {
    game.tick(16);
    guard += 1;
  }
  assert.match(state.cue, /Ball crossed at 101/, "a miss uses the ball height at the playable crossing");
  assert.match(state.cue, /Right paddle was at 300/);
  assert.equal(/move up earlier|move down earlier/.test(state.cue), true);
});

test("the next scored session starts on the other side", () => {
  const game = loadGame().game;
  launch(game);
  const firstVx = game.state.ball.vx;
  assert.ok(firstVx > 0, "the first session starts toward the right");
  finishSession(game);
  launch(game);
  assert.ok(game.state.ball.vx < 0, "the next scored session starts on the other side");
  near(Math.abs(game.state.ball.vx), Math.abs(firstVx), "the opening speed stays the same");
});

test("each cleared target counts once and the rally continues", () => {
  const game = loadGame().game;
  const state = game.state;
  const expected = [5000, 10000, 15000, 20000, 25000, 30000, 35000];
  assert.equal(state.targetMs, expected[0], "the seven active-time targets are 5, 10, 15, 20, 25, 30 and 35 seconds");
  for (let i = 0; i < expected.length; i++) {
    if (state.phase === "ready") {
      const goals = state.goalsCleared;
      game.tick(400);
      assert.equal(state.goalsCleared, goals, "time between rallies does not count");
      assert.equal(state.phase, "ready");
      game.press(" ", true);
      game.press(" ", false);
    }
    assert.equal(state.targetMs, expected[i], "the next target is " + (expected[i] / 1000) + " seconds");
    if (state.phase === "countdown") game.tick(3000);
    assert.equal(state.phase, "play");
    assert.equal(state.rallyMs, 0, "the target clock starts at launch");
    state.ball.vx = 0;
    state.ball.vy = 0;
    game.tick(expected[i] - 1);
    assert.equal(state.goalsCleared, i, "the target is still open before its time");
    assert.equal(state.phase, "play", "the rally continues until a miss");
    game.tick(1);
    assert.equal(state.goalsCleared, i + 1, "each cleared target counts once");
    assert.equal(state.phase, "play", "the rally continues until a miss");
    game.tick(25);
    assert.equal(state.goalsCleared, i + 1, "a cleared target is not counted again");
    assert.ok(state.rallyMs > expected[i], "the rally can run past the target");
    placeMiss(game);
    game.tick(16);
  }
  assert.equal(state.phase, "summary", "seven rallies still complete the session");
  assert.equal(state.goalsCleared, 7);
  assert.match(game.rallyLabel(), /Goals 7 of 7/);
  assert.match(game.rallyLabel(), /Hits /);
  assert.match(game.rallyLabel(), /Longest /);
  assert.match(game.handLine(), /hand performance/);
  game.press(" ", true);
  game.press(" ", false);
  assert.equal(state.goalsCleared, 0);
  assert.equal(state.targetMs, 5000);
  if (state.phase === "countdown") game.tick(3000);
  state.ball.vx = 0;
  state.ball.vy = 0;
  game.tick(80);
  placeMiss(game);
  game.tick(16);
  assert.equal(state.goalsCleared, 0, "a miss before the target does not clear it");
  assert.equal(state.targetMs, 10000, "the next serve advances to the next target");
  game.press(" ", true);
  game.press(" ", false);
  if (state.phase === "countdown") game.tick(3000);
  state.rallyMs = 9990;
  state.ball.vy = 0;
  state.ball.vx = 40;
  state.ball.y = 20;
  state.ball.x = state.court.w - 10;
  game.tick(16);
  assert.equal(state.goalsCleared, 1, "a miss on the clearing tick still counts");
  assert.equal(state.targetMs, 15000);
});

test("space starts a countdown and the ball stays still", () => {
  const game = loadGame().game;
  const state = game.state;
  game.press(" ", true);
  game.press(" ", false);
  assert.equal(state.ball.vx, 0, "the ball stays still until launch");
  assert.equal(state.ball.vy, 0);
  assert.equal(state.phase, "countdown");
  assert.equal(state.rallyMs, 0);
  assert.equal(state.message, "Left serves. 3");
  game.press(" ", true);
  assert.equal(state.phase, "countdown", "held space does not restart the countdown");
  assert.equal(state.countdownMs, 0);
  assert.equal(state.ball.vx, 0, "held space does not skip the countdown");
  game.tick(749);
  assert.equal(state.message, "Left serves. 3");
  assert.equal(state.phase, "countdown");
  assert.equal(state.ball.vx, 0);
  game.pause();
  game.tick(2000);
  assert.equal(state.phase, "paused", "focus loss pauses the countdown");
  assert.equal(state.countdownMs, 749, "paused time stays out of the countdown");
  game.press(" ", true);
  game.press(" ", false);
  assert.equal(state.phase, "paused", "space does not resume");
  game.resume();
  assert.equal(state.phase, "countdown");
  assert.equal(state.message, "Left serves. 3");
  const left = state.left.y;
  const right = state.right.y;
  game.press("w", true);
  game.press("ArrowDown", true);
  game.tick(1);
  assert.ok(state.left.y < left, "the left paddle can move during the countdown");
  assert.ok(state.right.y > right, "the right paddle can move during the countdown");
  assert.equal(state.phase, "countdown");
  assert.equal(state.ball.vx, 0);
  assert.equal(state.countdownMs, 750);
  assert.equal(state.message, "Left serves. 2");
  game.press("w", false);
  game.press("ArrowDown", false);
  game.tick(749);
  assert.equal(state.countdownMs, 1499);
  assert.equal(state.message, "Left serves. 2");
  game.tick(1);
  assert.equal(state.message, "Left serves. 1");
  game.tick(750);
  assert.equal(state.message, "Left serves. START!");
  assert.equal(state.phase, "countdown");
  assert.equal(state.ball.vx, 0);
  game.tick(749);
  assert.equal(state.message, "Left serves. START!");
  assert.equal(state.phase, "countdown");
  assert.equal(state.ball.vx, 0, "the ball stays still until launch");
  game.tick(1);
  assert.equal(state.phase, "play");
  assert.notEqual(state.ball.vx, 0);
  assert.equal(state.rallyMs, 0, "countdown time stays out of rally time");
  assert.equal(state.goalCleared, false);
});

test("the speed slider waits for the next serve", () => {
  const loaded = loadGame();
  assert.equal(loaded.html.includes("Speed-up per hit"), true, "the slider is labelled Speed-up per hit");
  assert.match(loaded.html, /id="tune"[^>]*min="0\.5"[^>]*max="10"[^>]*step="0\.5"/);
  const game = loaded.game;
  const state = game.state;
  game.setMode("scored");
  game.setTune(10);
  launch(game);
  state.ball.vy = 0;
  state.ball.vx = state.baseSpeed;
  state.ball.y = state.right.y + state.paddleH / 2;
  state.ball.x = state.right.x - state.ball.r - 1;
  game.tick(16);
  near(Math.hypot(state.ball.vx, state.ball.vy), state.baseSpeed * 1.03, "scored play stays on the 3 percent preset");
  placeMiss(game);
  game.tick(16);
  game.setMode("tuning");
  assert.equal(state.mode, "tuning");
  assert.equal(state.targetMs, 5000, "tuning uses the same seven targets");
  assert.equal(state.history.length, 0, "tuning stays out of history");
  game.setTune(0.4);
  assert.equal(state.tunePct, 0.5);
  game.setTune(10.4);
  assert.equal(state.tunePct, 10);
  game.setTune(1.25);
  assert.equal(state.tunePct, 1.5);
  game.setTune(2);
  launch(game);
  assert.equal(state.rallyRate, 0.02);
  const base = state.baseSpeed;
  state.ball.vy = 0;
  state.ball.vx = base;
  state.ball.y = state.right.y + state.paddleH / 2;
  state.ball.x = state.right.x - state.ball.r - 1;
  game.tick(16);
  near(Math.hypot(state.ball.vx, state.ball.vy), base * 1.02, "tuning uses the selected percent");
  game.setTune(8);
  state.ball.vy = 0;
  state.ball.vx = -base;
  state.ball.y = state.left.y + state.paddleH / 2;
  state.ball.x = state.left.x + state.paddleW + state.ball.r + 1;
  game.tick(16);
  near(Math.hypot(state.ball.vx, state.ball.vy), base * 1.04, "a slider change waits for the next serve");
  assert.equal(state.rallyRate, 0.02);
  placeMiss(game);
  game.tick(16);
  launch(game);
  assert.equal(state.rallyRate, 0.08, "the next serve uses the new percent");
  assert.equal(state.history.length, 0, "tuning stays out of history");
  finishSession(game);
  assert.equal(state.history.length, 0, "tuning stays out of history");
  assert.equal(state.phase, "ready");
});

test("repeated arrow keys are cancelled before the repeat return", () => {
  const html = loadGame().html;
  const open = '<script id="paddle-rally">';
  const start = html.indexOf(open);
  const end = html.indexOf("</script>", start);
  const code = html.slice(start + open.length, end);
  const preventAt = code.indexOf("preventDefault");
  const repeatAt = code.indexOf("event.repeat");
  assert.ok(preventAt !== -1 && preventAt < repeatAt, "repeated arrow keys are cancelled before the repeat return");
  const game = loadGame().game;
  let prevented = 0;
  function ev(key, repeat, tag) {
    return {
      key: key,
      repeat: repeat,
      target: { tagName: tag },
      preventDefault() { prevented += 1; }
    };
  }
  game.onKeyDown(ev("ArrowUp", true, "DIV"));
  assert.equal(prevented, 1, "a repeated arrow is cancelled");
  assert.notEqual(game.state.keys.up, true);
  prevented = 0;
  game.onKeyDown(ev("ArrowDown", false, "DIV"));
  assert.equal(prevented, 1, "the first arrow is cancelled too");
  assert.equal(game.state.keys.down, true);
  const y = game.state.right.y;
  game.tick(16);
  assert.ok(game.state.right.y > y, "the right paddle moves while the arrow is held");
  prevented = 0;
  game.onKeyDown(ev("ArrowUp", false, "INPUT"));
  assert.equal(prevented, 0, "a focused slider keeps its arrows");
  game.onKeyDown(ev("ArrowDown", true, "TEXTAREA"));
  assert.equal(prevented, 0, "a focused text field keeps its arrows");
  game.onKeyDown(ev("ArrowUp", false, "SELECT"));
  assert.equal(prevented, 0);
});

test("the court shows two brain halves behind play", () => {
  const html = loadGame().html;
  assert.equal(html.includes("#d4537e"), true, "the left half has its own color");
  assert.equal(html.includes("#3c8cc4"), true, "the right half has its own color");
  const courtAt = html.indexOf('id="court"');
  const scoresAt = html.indexOf('id="scores"');
  assert.ok(courtAt > 0 && courtAt < scoresAt, "the court is on the first screen");
  assert.equal(html.includes("Left saves 0. Right saves 0."), true, "the scores have a readable label");
  const drawAt = html.indexOf("function draw()");
  const halfAt = html.indexOf("drawHalf(", drawAt);
  const paddleAt = html.indexOf("s.left.x", drawAt);
  const ballAt = html.indexOf("ctx.arc", drawAt);
  assert.ok(halfAt > drawAt && halfAt < paddleAt && paddleAt < ballAt, "the brain sits behind the ball and paddles");
});
