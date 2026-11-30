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

function finishSession(game) {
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
    game.tick(16);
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

test("each hit adds half a percent of base speed", () => {
  const game = loadGame().game;
  const state = game.state;
  game.press(" ", true);
  game.press(" ", false);
  const base = state.baseSpeed;
  state.ball.vy = 0;
  state.ball.vx = base;
  state.ball.y = state.right.y + state.paddleH / 2;
  state.ball.x = state.right.x - state.ball.r - 1;
  game.tick(16);
  const speed = Math.hypot(state.ball.vx, state.ball.vy);
  near(speed, base * 1.005, "each hit adds half a percent of base speed");
  assert.ok(state.ball.vx < 0, "paddle hit reverses the ball");
  const mag = speed;
  state.ball.vx = -Math.sqrt(mag * mag - 1);
  state.ball.vy = -1;
  state.ball.x = state.court.w / 2;
  state.ball.y = 0;
  game.tick(16);
  near(Math.hypot(state.ball.vx, state.ball.vy), mag, "a wall keeps the speed");
});

test("the next serve puts the speed back", () => {
  const game = loadGame().game;
  const state = game.state;
  game.press(" ", true);
  game.press(" ", false);
  state.ball.vy = 0;
  state.ball.vx = state.baseSpeed;
  state.ball.y = state.right.y + state.paddleH / 2;
  state.ball.x = state.right.x - state.ball.r - 1;
  game.tick(16);
  placeMiss(game);
  game.tick(16);
  game.press(" ", true);
  game.press(" ", false);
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

test("serves in a pair mirror one opening", () => {
  const game = loadGame().game;
  const state = game.state;
  game.press(" ", true);
  game.press(" ", false);
  const vx = state.ball.vx;
  const vy = state.ball.vy;
  assert.ok(vx > 0, "the first serve goes to the right");
  placeMiss(game);
  game.tick(16);
  game.press(" ", true);
  game.press(" ", false);
  near(state.ball.vx, -vx, "a pair mirrors the opening path");
  near(state.ball.vy, vy, "a pair keeps the same vertical speed");
});

test("seven rallies complete the session", () => {
  const game = loadGame().game;
  finishSession(game);
  assert.equal(game.state.phase, "summary", "seven rallies complete the session");
  assert.equal(game.state.history.length, 1, "the session is stored once");
  assert.equal(game.state.history[0].id, "session-1");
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
  state.right.y = 100;
  state.ball.y = 140;
  state.ball.vx = 12;
  state.ball.vy = 0;
  state.ball.x = state.court.w + 1;
  game.tick(16);
  assert.equal(/move up earlier|move down earlier/.test(state.cue), false, "an overlapping height adds no vertical cue");
  game.press(" ", true);
  game.press(" ", false);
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
  game.press(" ", true);
  game.press(" ", false);
  assert.equal(state.markerOn, true, "practice can show the landing marker");
  assert.equal(typeof state.landingY, "number");
  assert.ok(state.landingY > 0 && state.landingY < state.court.h);
  near(Math.hypot(state.ball.vx, state.ball.vy), 3, "practice is slower");
});

test("history keeps the newest ten sessions", () => {
  const game = loadGame().game;
  for (let i = 0; i < 11; i++) finishSession(game);
  assert.equal(game.state.history.length, 10, "history keeps the newest ten sessions");
  assert.equal(game.state.history[0].id, "session-2");
  assert.equal(game.state.history[9].id, "session-11");
  assert.equal(game.state.history[0].bestHits, 0);
  assert.ok(game.state.history[0].longestMs >= 16);
});

test("import keeps one copy of a session id", () => {
  const game = loadGame().game;
  finishSession(game);
  const text = game.exportHistory();
  const parsed = JSON.parse(text);
  parsed.history[0].hits = 99;
  parsed.history[0].bestHits = 4;
  parsed.history[0].longestMs = 80;
  assert.equal(game.importHistory(JSON.stringify(parsed)), true);
  assert.equal(game.state.history.length, 1, "import keeps one copy of a session id");
  assert.equal(game.state.history[0].hits, 99);
  assert.equal(game.importHistory("nope"), false);
  assert.equal(game.state.history.length, 1, "a bad import leaves history in place");
  assert.equal(game.importHistory(JSON.stringify({ history: [{ id: "bad" }] })), false);
  assert.equal(game.state.history[0].id, "session-1");
});

test("history stays after the page is opened again", () => {
  const storage = memoryStorage();
  const create = loadGame().create;
  const first = create(storage);
  finishSession(first);
  assert.equal(first.state.history.length, 1);
  const second = create(storage);
  assert.equal(second.state.history.length, 1, "history stays after the page is opened again");
  assert.equal(second.state.history[0].id, "session-1");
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
  assert.equal(other.state.history[0].id, "session-1");
});

test("the next scored session starts on the other side", () => {
  const game = loadGame().game;
  game.press(" ", true);
  game.press(" ", false);
  const firstVx = game.state.ball.vx;
  assert.ok(firstVx > 0, "the first session starts toward the right");
  finishSession(game);
  game.press(" ", true);
  game.press(" ", false);
  assert.ok(game.state.ball.vx < 0, "the next scored session starts on the other side");
  near(Math.abs(game.state.ball.vx), Math.abs(firstVx), "the opening speed stays the same");
});
