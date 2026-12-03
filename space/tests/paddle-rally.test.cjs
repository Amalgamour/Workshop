"use strict";

const assert = require("node:assert/strict");
const crypto = require("node:crypto");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");

function loadGame(storage, rules) {
  const htmlPath = path.join(__dirname, "..", "game", "index.html");
  const html = fs.readFileSync(htmlPath, "utf8");
  const open = '<script id="paddle-rally">';
  const start = html.indexOf(open);
  const end = html.indexOf("</script>", start);
  assert.ok(start >= 0 && end > start, "the game script is inside the html file");
  const code = html.slice(start + open.length, end);
  const create = new Function(`"use strict";\n${code}\nreturn createPaddleRally;`)();
  const game = create(storage);
  if (rules !== "raw" && typeof game.setRules === "function") {
    game.setRules(rules === "boxing" ? "boxing" : "timed");
  }
  return { html, create, game };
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

function openBoxing(round) {
  const game = loadGame(undefined, "raw").game;
  game.requestServe();
  if (game.state.phase === "countdown") game.tick(3000);
  game.state.round = round;
  game.state.phase = "play";
  game.state.countdownMs = 0;
  return game;
}

function placeTwelve(game, side, msLeft, speed) {
  const state = game.state;
  state.ball.vy = 0;
  state.ball.y = 20;
  state.left.y = 300;
  state.right.y = 300;
  state.roundMs = 60000 - msLeft;
  state.matchMs = (state.round - 1) * 60000 + state.roundMs;
  const travel = speed * 12 / 16;
  if (side === "right") {
    state.ball.vx = speed;
    state.ball.x = state.court.w - state.ball.r - travel;
  } else {
    state.ball.vx = -speed;
    state.ball.x = state.ball.r + travel;
  }
}

function addressOpensDev(html, hash, search) {
  const marker = "var DEV_BUILD = ";
  const at = html.indexOf(marker);
  if (at < 0) {
    const here = String(hash || "") + String(search || "");
    return here.indexOf("test") !== -1;
  }
  const raw = html.slice(at + marker.length).split(";")[0].trim();
  return raw === "true";
}

function launch(game) {
  if (game.state.phase === "summary" || game.state.phase === "ready") {
    game.press(" ", true);
    game.press(" ", false);
  }
  if (game.state.phase === "countdown") game.tick(3000);
}

function runOut(game) {
  for (let round = 0; round < 3; round += 1) {
    if (game.state.phase === "ready") game.requestServe();
    if (game.state.phase === "countdown") game.tick(3000);
    game.state.ball.vx = 0;
    game.state.ball.vy = 0;
    game.tick(60000);
  }
}

function flushRing(game) {
  for (let i = 0; i < 400; i += 1) game.tick(16);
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
  assert.equal(html.includes("D down"), true, "D is the left down place");
  assert.equal(html.includes("F up"), true, "F is the left up place");
  assert.equal(html.includes("J up"), true, "J is the right up place");
  assert.equal(html.includes("K down"), true, "K is the right down place");
  assert.equal(html.includes("Rotated"), true, "Rotated is a challenge");
  assert.equal(html.includes("Seven rallies"), true, "seven rallies are visible");
  assert.equal(html.includes("Three rounds of 60 seconds"), true, "classic is three timed rounds");
  const markup = html.slice(0, html.indexOf('<script id="paddle-rally">'));
  assert.equal(markup.includes("dev-mode"), false, "release markup has no dev switch");
  assert.equal(markup.includes("dev-gain"), false, "release markup has no dev slider");
  assert.equal(html.includes("Speed gain per paddle save"), true, "the test build can label the dev slider");
  assert.equal(html.includes("Timed Rally"), true, "timed rally stays on the page");
  assert.equal(html.includes("id=\"rematch\""), true, "rematch is a visible control");
  assert.equal(html.includes("Hand comparison in Paddle Rally"), true, "the comparison name is visible");
  assert.equal(html.includes("hand performance"), true, "hand performance is visible");
  assert.equal(html.includes("Who is stronger?"), true, "the opening question is in the page");
  assert.match(html, /<div class="fighter">[\s\S]*?<div class="glove-anchor" data-anchor="glove"><\/div>\s*<\/div>/, "the glove stays on the fighter");
  assert.match(html, /<div id="spirit-sprite"><div id="spirit-hand" data-hand="spirit"><\/div><\/div>/, "the spirit has one hand");
  assert.equal(html.includes("contact-glove"), false, "the spare glove is gone");
  assert.equal(html.includes('class="ref-hand"'), false, "the stick hand is gone");
  assert.match(html, /--sprite-scale:\s*0\.15/, "the compact boxers use the approved scale");
  const image = html.match(/data:image\/png;base64,([A-Za-z0-9+/=]+)/);
  assert.ok(image, "the approved sprite is embedded");
  const png = Buffer.from(image[1], "base64");
  const hash = crypto.createHash("sha256").update(png).digest("hex");
  assert.equal(hash, "8357c2367b65314c4693638b5c5798252bb5627b9607f13fdca6381c8fee6513", "the sprite is the approved sheet");
  assert.equal(png.length, 1051505, "the sprite has the approved length");
});

test("one player moves both paddles", () => {
  const game = loadGame().game;
  const state = game.state;
  const left = state.left.y;
  game.press("KeyF", true);
  game.tick(16);
  assert.ok(state.left.y < left, "F moves the left paddle up");
  game.press("KeyF", false);
  game.press("KeyD", true);
  const afterW = state.left.y;
  game.tick(16);
  assert.ok(state.left.y > afterW, "S moves the left paddle down");
  game.press("KeyD", false);
  game.press("KeyJ", true);
  const rightHand = state.right.y;
  game.tick(16);
  assert.ok(state.right.y < rightHand, "J moves the right paddle up");
  game.press("KeyJ", false);
  game.press("KeyK", true);
  const afterJ = state.right.y;
  game.tick(16);
  assert.ok(state.right.y > afterJ, "K moves the right paddle down");
  game.press("KeyK", false);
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
  assert.equal(state.phase, "countdown", "a scored miss starts the next countdown");
  assert.match(state.message, /Right serves/);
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
  assert.equal(state.phase, "countdown", "a scored miss starts the next count");
  assert.equal(state.markerOn, false, "the automatic count stays on the scored rules");
  const practice = loadGame().game;
  practice.setMode("practice");
  practice.setMarker(true);
  launch(practice);
  assert.equal(practice.state.markerOn, true, "practice can show the landing marker");
  assert.equal(typeof practice.state.landingY, "number");
  assert.ok(practice.state.landingY > 0 && practice.state.landingY < practice.state.court.h);
  near(Math.hypot(practice.state.ball.vx, practice.state.ball.vy), 3, "practice is slower");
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
  assert.ok(game.state.history[0].longestMs > 9 && game.state.history[0].longestMs < 10);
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
  first.setRules("timed");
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
  assert.ok(durations[0] > 9 && durations[0] < 10, "the first install keeps its miss time");
  assert.ok(durations[1] > 9 && durations[1] < 10, "the second install keeps its miss time");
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
  assert.equal(state.goalsCleared, 0, "a miss before the target earns no clear");
  assert.ok(state.rallyMs < 10000, "the clock stops at the miss");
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
  game.press("KeyF", true);
  game.press("ArrowDown", true);
  game.tick(1);
  assert.ok(state.left.y < left, "the left paddle can move during the countdown");
  assert.ok(state.right.y > right, "the right paddle can move during the countdown");
  assert.equal(state.phase, "countdown");
  assert.equal(state.ball.vx, 0);
  assert.equal(state.countdownMs, 750);
  assert.equal(state.message, "Left serves. 2");
  game.press("KeyF", false);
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
  assert.equal(state.phase, "countdown", "a scored miss starts the next count");
  assert.equal(state.history.length, 0, "one miss does not store the session");
  const tuneGame = loadGame().game;
  const tuneState = tuneGame.state;
  tuneGame.setMode("tuning");
  assert.equal(tuneState.mode, "tuning");
  assert.equal(tuneState.targetMs, 5000, "tuning uses the same seven targets");
  assert.equal(tuneState.history.length, 0, "tuning stays out of history");
  tuneGame.setTune(0.4);
  assert.equal(tuneState.tunePct, 0.5);
  tuneGame.setTune(10.4);
  assert.equal(tuneState.tunePct, 10);
  tuneGame.setTune(1.25);
  assert.equal(tuneState.tunePct, 1.5);
  tuneGame.setTune(2);
  launch(tuneGame);
  assert.equal(tuneState.rallyRate, 0.02);
  const base = tuneState.baseSpeed;
  tuneState.ball.vy = 0;
  tuneState.ball.vx = base;
  tuneState.ball.y = tuneState.right.y + tuneState.paddleH / 2;
  tuneState.ball.x = tuneState.right.x - tuneState.ball.r - 1;
  tuneGame.tick(16);
  near(Math.hypot(tuneState.ball.vx, tuneState.ball.vy), base * 1.02, "tuning uses the selected percent");
  tuneGame.setTune(8);
  tuneState.ball.vy = 0;
  tuneState.ball.vx = -base;
  tuneState.ball.y = tuneState.left.y + tuneState.paddleH / 2;
  tuneState.ball.x = tuneState.left.x + tuneState.paddleW + tuneState.ball.r + 1;
  tuneGame.tick(16);
  near(Math.hypot(tuneState.ball.vx, tuneState.ball.vy), base * 1.04, "a slider change waits for the next serve");
  assert.equal(tuneState.rallyRate, 0.02);
  placeMiss(tuneGame);
  tuneGame.tick(16);
  assert.equal(tuneState.phase, "countdown", "a tuning miss starts the next count");
  launch(tuneGame);
  assert.equal(tuneState.rallyRate, 0.08, "the next serve uses the new percent");
  assert.equal(tuneState.history.length, 0, "tuning stays out of history");
  finishSession(tuneGame);
  assert.equal(tuneState.history.length, 0, "tuning stays out of history");
  assert.equal(tuneState.phase, "summary", "seven tuning rallies stop at the summary");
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

test("the court shows a neuron net behind play", () => {
  const html = loadGame().html;
  assert.equal(html.includes("drawNeuronNet"), true, "the court draws a neuron net");
  assert.equal(html.includes("#d4537e"), false, "the flat left silhouette is gone");
  assert.equal(html.includes("#3c8cc4"), false, "the flat right silhouette is gone");
  const courtAt = html.indexOf('id="court"');
  const scoresAt = html.indexOf('id="scores"');
  assert.ok(courtAt > 0 && courtAt < scoresAt, "the court is on the first screen");
  assert.equal(html.includes("Left saves 0. Right saves 0."), true, "the scores have a readable label");
  const drawAt = html.indexOf("function draw()");
  const netAt = html.indexOf("drawNeuronNet(", drawAt);
  const paddleAt = html.indexOf("drawGlove(", drawAt);
  const ballAt = html.indexOf("ctx.arc", drawAt);
  assert.ok(netAt > drawAt && netAt < paddleAt && paddleAt < ballAt, "the net sits behind the gloves and the ball");
});

test("physical bindings use the key position", () => {
  const game = loadGame().game;
  const y = game.state.left.y;
  game.onKeyDown({
    code: "KeyD",
    key: "s",
    repeat: false,
    target: { tagName: "DIV" },
    preventDefault() {}
  });
  game.tick(16);
  assert.ok(game.state.left.y > y, "Key D moves down when the letter is s");
  game.onKeyUp({
    code: "KeyD",
    key: "s",
    target: { tagName: "DIV" }
  });
  const held = game.state.left.y;
  game.tick(16);
  assert.equal(game.state.left.y, held, "releasing Key D stops the paddle");
  game.onKeyDown({
    code: "KeyS",
    key: "r",
    repeat: false,
    target: { tagName: "DIV" },
    preventDefault() {}
  });
  game.tick(16);
  assert.equal(game.state.left.y, held, "Key S does not move a paddle");
  game.onKeyDown({
    code: "KeyF",
    key: "t",
    repeat: false,
    target: { tagName: "DIV" },
    preventDefault() {}
  });
  game.onKeyDown({
    code: "KeyK",
    key: "e",
    repeat: false,
    target: { tagName: "DIV" },
    preventDefault() {}
  });
  const left = game.state.left.y;
  const right = game.state.right.y;
  game.tick(16);
  assert.ok(game.state.left.y < left, "Key F moves up");
  assert.ok(game.state.right.y > right, "Key K moves down");
  game.releaseKeys();
  const stoppedLeft = game.state.left.y;
  const stoppedRight = game.state.right.y;
  game.tick(16);
  assert.equal(game.state.left.y, stoppedLeft, "focus loss lets go of the left hand");
  assert.equal(game.state.right.y, stoppedRight, "focus loss lets go of the right hand");
});

test("challenge modes change direction", () => {
  const loaded = loadGame();
  assert.equal(loaded.html.includes("Rotated"), true, "Rotated is on the page");
  const game = loaded.game;
  assert.match(game.controlLine(), /Classic/);
  assert.match(game.diagramLine(), /D down/);
  assert.match(game.diagramLine(), /F up/);
  assert.match(game.diagramLine(), /J up/);
  assert.match(game.diagramLine(), /K down/);
  game.setChallenge("reverse");
  const y = game.state.left.y;
  game.press("KeyD", true);
  game.tick(16);
  assert.ok(game.state.left.y < y, "Reverse S moves up");
  game.press("KeyD", false);
  game.press("KeyF", true);
  const afterS = game.state.left.y;
  game.tick(16);
  assert.ok(game.state.left.y > afterS, "Reverse F moves down");
  game.press("KeyF", false);
  const rightY = game.state.right.y;
  game.press("KeyJ", true);
  game.tick(16);
  assert.ok(game.state.right.y > rightY, "Reverse J moves down");
  game.press("KeyJ", false);
  game.press("KeyK", true);
  const afterJ = game.state.right.y;
  game.tick(16);
  assert.ok(game.state.right.y < afterJ, "Reverse K moves up");
  game.press("KeyK", false);
  assert.match(game.controlLine(), /D up/);
  assert.match(game.diagramLine(), /K up/);
  game.setChallenge("rotated");
  assert.equal(game.state.paddleH, 14, "Rotated paddles lie flat");
  assert.ok(game.state.left.y < game.state.right.y, "the left hand is the top paddle");
  const top = game.state.left.x;
  const bottom = game.state.right.x;
  game.press("KeyD", true);
  game.press("KeyJ", true);
  game.tick(16);
  assert.ok(game.state.left.x < top, "Rotated S moves left");
  assert.ok(game.state.right.x < bottom, "Rotated J moves left");
  game.press("KeyD", false);
  game.press("KeyJ", false);
  game.press("KeyF", true);
  game.press("KeyK", true);
  const topAfter = game.state.left.x;
  const bottomAfter = game.state.right.x;
  game.tick(16);
  assert.ok(game.state.left.x > topAfter, "Rotated F moves right");
  assert.ok(game.state.right.x > bottomAfter, "Rotated K moves right");
  game.press("KeyF", false);
  game.press("KeyK", false);
  game.press("ArrowLeft", true);
  const arrowed = game.state.right.x;
  game.tick(16);
  assert.ok(game.state.right.x < arrowed, "ArrowLeft moves the bottom paddle left");
  game.press("ArrowLeft", false);
  assert.match(game.controlLine(), /top paddle/);
  assert.match(game.diagramLine(), /D left/);
  assert.match(game.scoreLine(), /Top saves 0/);
  assert.match(game.scoreLine(), /Bottom saves 0/);
  game.press(" ", true);
  game.press(" ", false);
  assert.ok(game.state.ball.y < game.state.court.h / 2, "a top serve starts on the top half");
  assert.equal(game.state.ball.vy, 0, "the ball stays still until launch");
  assert.match(game.state.message, /Top serves/);
  if (game.state.phase === "countdown") game.tick(3000);
  assert.ok(game.state.ball.vy > 0, "the top paddle sends the ball toward the bottom");
  game.state.ball.vx = 0;
  game.state.ball.vy = 12;
  game.state.ball.x = 20;
  game.state.right.x = 300;
  game.state.ball.y = game.state.court.h + 1;
  game.tick(16);
  assert.match(game.state.cue, /Bottom paddle was at 300/);
  assert.match(game.state.cue, /Ball crossed at 20/);
  assert.match(game.state.cue, /Bottom paddle: move left earlier/);
  game.press(" ", true);
  game.press(" ", false);
  assert.ok(game.state.ball.y > game.state.court.h / 2, "the missed bottom paddle serves next");
  if (game.state.phase === "countdown") game.tick(3000);
  assert.ok(game.state.ball.vy < 0, "a bottom miss sends the ball toward the top");
  game.state.ball.vx = 0;
  game.state.ball.vy = -12;
  game.state.ball.x = 500;
  game.state.left.x = 300;
  game.state.ball.y = -1;
  game.tick(16);
  assert.match(game.state.cue, /Top paddle: move right earlier/);
  const fixed = game.state.challenge;
  game.setChallenge("classic");
  assert.equal(game.state.challenge, fixed, "the challenge stays fixed for this scored session");
  const tune = loadGame().game;
  tune.setMode("tuning");
  tune.setChallenge("rotated");
  tune.press("KeyD", true);
  const tuneX = tune.state.left.x;
  tune.tick(16);
  assert.ok(tune.state.left.x < tuneX, "tuning uses the selected challenge");
  finishSession(tune);
  assert.equal(tune.state.history.length, 0, "tuning stays out of history");
  assert.equal(tune.state.bests.length, 0, "tuning stays out of the personal bests");
});

function clearSeven(game) {
  for (let i = 0; i < 7; i++) {
    if (game.state.phase === "ready" || game.state.phase === "summary") {
      game.press(" ", true);
      game.press(" ", false);
    }
    if (game.state.phase === "countdown") game.tick(3000);
    game.state.ball.vx = 0;
    game.state.ball.vy = 0;
    game.tick(game.state.targetMs);
    placeMiss(game);
    game.tick(16);
  }
}

test("personal bests stay by mode and preset", () => {
  const game = loadGame().game;
  assert.equal(Array.isArray(game.state.bests), true, "personal bests are kept beside the session list");
  assert.match(game.bestLine(), /No personal best yet/);
  finishSession(game);
  assert.equal(game.state.bests.length, 1);
  assert.equal(game.state.bests[0].challenge, "classic");
  assert.equal(game.state.bests[0].preset, "scored-3");
  assert.match(game.state.bestNote, /Initial record/);
  assert.equal(/improved/.test(game.state.bestNote), false, "the first result makes no improvement claim");
  assert.equal(game.sessionLabel(game.state.history[0]), "classic");
  const goals = game.state.bests[0].goals;
  const longest = game.state.bests[0].longestMs;
  const hits = game.state.bests[0].bestHits;
  finishSession(game);
  assert.equal(game.state.bests[0].goals, goals, "a tie keeps the goals");
  assert.equal(game.state.bests[0].longestMs, longest, "a tie keeps the longest rally");
  assert.equal(game.state.bests[0].bestHits, hits, "a tie keeps the hit count");
  assert.equal(game.state.bestNote, "", "a tie makes no improvement claim");
  clearSeven(game);
  assert.ok(game.state.bests[0].goals > goals, "a better goal count replaces the record");
  assert.ok(game.state.bests[0].longestMs > longest, "a longer rally replaces the record");
  assert.match(game.state.bestNote, /Goals improved by/);
  assert.match(game.state.bestNote, /Longest improved by/);
  const kept = game.state.bests[0].longestMs;
  const keptGoals = game.state.bests[0].goals;
  for (let i = 0; i < 10; i++) finishSession(game);
  assert.equal(game.state.history.length, 10, "history still keeps ten sessions");
  assert.ok(game.state.history.every((item) => item.longestMs < 100), "the long session has left the window");
  assert.equal(game.state.bests[0].longestMs, kept, "the best stays after its session leaves the window");
  assert.equal(game.state.bests[0].goals, keptGoals);
  game.setChallenge("reverse");
  finishSession(game);
  assert.equal(game.state.bests.length, 2, "Reverse keeps its own best");
  assert.equal(game.state.bests[0].challenge, "classic");
  assert.equal(game.state.bests[0].longestMs, kept, "Classic does not move when Reverse is saved");
  assert.equal(game.state.bests[1].challenge, "reverse");
  assert.equal(game.state.bests[1].preset, "scored-3");
  const fresh = loadGame().game;
  clearSeven(fresh);
  const high = fresh.state.bests[0].longestMs;
  assert.equal(fresh.importHistory(JSON.stringify({
    history: [],
    bests: [{ challenge: "classic", preset: "scored-3", goals: 1, longestMs: 10, bestHits: 1 }]
  })), true);
  assert.equal(fresh.state.bests[0].goals, 7, "an import cannot lower a greater goal record");
  assert.equal(fresh.state.bests[0].longestMs, high, "an import cannot lower a greater time record");
  assert.equal(fresh.importHistory(JSON.stringify({
    history: [],
    bests: [{ challenge: "classic", preset: "scored-3", goals: 7, longestMs: high + 50, bestHits: 4 }]
  })), true);
  assert.equal(fresh.state.bests[0].longestMs, high + 50, "an imported best can raise a record");
  assert.equal(fresh.state.bests[0].bestHits, 4);
  assert.equal(fresh.state.bests[0].goals, 7);
  const snap = JSON.stringify(fresh.state.bests);
  assert.equal(fresh.importHistory(JSON.stringify({ history: [] })), true);
  assert.equal(JSON.stringify(fresh.state.bests), snap, "an import without bests leaves the local record");
  const storage = memoryStorage();
  const create = loadGame().create;
  const first = create(storage);
  if (typeof first.setRules === "function") first.setRules("timed");
  clearSeven(first);
  const second = create(storage);
  assert.equal(second.state.bests[0].goals, first.state.bests[0].goals, "a personal best stays after reopen");
  assert.equal(second.state.bests[0].longestMs, first.state.bests[0].longestMs);
  const other = create(memoryStorage());
  assert.equal(other.importHistory(first.exportHistory()), true);
  assert.equal(other.state.bests[0].longestMs, first.state.bests[0].longestMs, "export and import keep the best");
  assert.equal(other.state.history.length, 1);
  const legacy = loadGame().game;
  assert.equal(legacy.importHistory(JSON.stringify({
    history: [{
      id: "session-9",
      hits: 1,
      bestHits: 1,
      longestMs: 20,
      left: { saves: 0, opportunities: 1 },
      right: { saves: 0, opportunities: 1 }
    }]
  })), true);
  assert.equal(legacy.sessionLabel(legacy.state.history[0]), "Earlier rules");
  assert.equal(legacy.state.bests.length, 0, "an older session does not invent a best");
  const practice = loadGame().game;
  practice.setMode("practice");
  finishSession(practice);
  assert.equal(practice.state.history.length, 0);
  assert.equal(practice.state.bests.length, 0, "practice stays out of the personal bests");
});

test("space on a focused button does not serve", () => {
  const game = loadGame().game;
  let prevented = false;
  game.onKeyDown({
    key: " ",
    code: "Space",
    repeat: false,
    target: { tagName: "BUTTON" },
    preventDefault() { prevented = true; }
  });
  assert.equal(prevented, false, "Space on a focused button is left to that button");
  assert.equal(game.state.phase, "ready", "Space on a focused button does not serve");
  prevented = false;
  game.onKeyDown({
    key: "Enter",
    code: "Enter",
    repeat: false,
    target: { tagName: "BUTTON" },
    preventDefault() { prevented = true; }
  });
  assert.equal(prevented, false, "Enter on a focused button is left to that button");
  assert.equal(game.state.phase, "ready");
  game.onKeyDown({
    key: " ",
    code: "Space",
    repeat: false,
    target: { tagName: "DIV" },
    preventDefault() { prevented = true; }
  });
  assert.equal(prevented, true, "Space on the game is cancelled");
  assert.equal(game.state.phase, "countdown", "Space on the game starts the countdown");
  let repeats = 0;
  game.onKeyDown({
    key: "ArrowDown",
    code: "ArrowDown",
    repeat: true,
    target: { tagName: "DIV" },
    preventDefault() { repeats += 1; }
  });
  assert.equal(repeats, 1, "a repeated arrow is cancelled");
  game.onKeyDown({
    key: "ArrowLeft",
    code: "ArrowLeft",
    repeat: false,
    target: { tagName: "DIV" },
    preventDefault() { repeats += 1; }
  });
  assert.equal(repeats, 2, "the first sideways arrow is cancelled too");
});

test("a miss before the target earns no clear", () => {
  const game = loadGame().game;
  const state = game.state;
  state.phase = "play";
  state.rallyMs = 4997;
  state.targetMs = 5000;
  state.goalCleared = false;
  state.goalsCleared = 0;
  state.ball.vy = 0;
  state.ball.vx = 8;
  state.ball.y = 20;
  state.right.y = 300;
  state.ball.x = state.court.w + state.ball.r - 0.25;
  game.tick(16);
  assert.equal(state.goalsCleared, 0, "a miss before the target earns no clear");
  assert.ok(state.rallies[0].ms < 5000 && state.rallies[0].ms > 0, "the miss is inside the frame and before the target");
  assert.equal(state.phase, "countdown", "a non-final miss starts the next countdown");
  const at = loadGame().game;
  at.state.phase = "play";
  at.state.rallyMs = 4997;
  at.state.targetMs = 5000;
  at.state.goalCleared = false;
  at.state.goalsCleared = 0;
  at.state.ball.vy = 0;
  at.state.ball.vx = 8;
  at.state.ball.y = 20;
  at.state.right.y = 300;
  at.state.ball.x = at.state.court.w + at.state.ball.r - 1.5;
  at.tick(16);
  assert.equal(at.state.goalsCleared, 1, "a miss at the target earns one clear");
  assert.ok(at.state.rallies[0].ms >= 5000, "the saved miss time stays exact");
  assert.equal(at.state.phase, "countdown", "the next scored rally counts down on its own");
  const after = loadGame().game;
  after.state.phase = "play";
  after.state.rallyMs = 4997;
  after.state.targetMs = 5000;
  after.state.goalCleared = false;
  after.state.goalsCleared = 0;
  after.state.ball.vy = 0;
  after.state.ball.vx = 8;
  after.state.ball.y = 20;
  after.state.right.y = 300;
  after.state.ball.x = after.state.court.w + after.state.ball.r - 4;
  after.tick(16);
  assert.equal(after.state.goalsCleared, 1, "a miss after the target earns one clear");
  const live = loadGame().game;
  live.state.phase = "play";
  live.state.ball.vx = 0;
  live.state.ball.vy = 0;
  live.state.rallyMs = 0;
  live.state.targetMs = 5000;
  live.state.goalCleared = false;
  live.state.goalsCleared = 0;
  live.tick(5000);
  assert.equal(live.state.goalsCleared, 1, "reaching the target while the ball is in earns one clear");
  assert.equal(live.state.phase, "play");
  live.tick(40);
  assert.equal(live.state.goalsCleared, 1, "staying in play does not clear it again");
  placeMiss(live);
  live.tick(16);
  assert.equal(live.state.goalsCleared, 1, "a later miss does not clear it again");
  const spin = loadGame().game;
  spin.setChallenge("rotated");
  spin.state.phase = "play";
  spin.state.rallyMs = 4997;
  spin.state.targetMs = 5000;
  spin.state.goalCleared = false;
  spin.state.goalsCleared = 0;
  spin.state.ball.vx = 0;
  spin.state.ball.vy = 8;
  spin.state.ball.x = 20;
  spin.state.right.x = 300;
  spin.state.ball.y = spin.state.court.h + spin.state.ball.r - 0.25;
  spin.tick(16);
  assert.equal(spin.state.goalsCleared, 0, "Rotated uses the same miss time");
  const spinAt = loadGame().game;
  spinAt.setChallenge("rotated");
  spinAt.state.phase = "play";
  spinAt.state.rallyMs = 4997;
  spinAt.state.targetMs = 5000;
  spinAt.state.goalCleared = false;
  spinAt.state.goalsCleared = 0;
  spinAt.state.ball.vx = 0;
  spinAt.state.ball.vy = 8;
  spinAt.state.ball.x = 20;
  spinAt.state.right.x = 300;
  spinAt.state.ball.y = spinAt.state.court.h + spinAt.state.ball.r - 1.5;
  spinAt.tick(16);
  assert.equal(spinAt.state.goalsCleared, 1, "Rotated counts the goal at the miss");
});

test("a Serve control starts the countdown", () => {
  const loaded = loadGame();
  assert.equal(loaded.html.includes('id="serve"'), true, "a Serve control is on the page");
  const game = loaded.game;
  assert.equal(game.state.mode, "scored");
  assert.equal(game.state.phase, "ready");
  game.requestServe();
  assert.equal(game.state.phase, "countdown", "Serve starts a scored rally");
  assert.equal(game.state.message, "Left serves. 3");
  assert.equal(game.state.ball.vx, 0, "Serve leaves the ball still");
  const practice = loadGame().game;
  practice.setMode("practice");
  practice.requestServe();
  assert.equal(practice.state.phase, "countdown", "Serve starts practice");
  const tuning = loadGame().game;
  tuning.setMode("tuning");
  tuning.requestServe();
  assert.equal(tuning.state.phase, "countdown", "Serve starts tuning");
  const reverse = loadGame().game;
  reverse.setChallenge("reverse");
  reverse.requestServe();
  assert.equal(reverse.state.phase, "countdown", "Serve starts Reverse");
  assert.equal(reverse.state.challenge, "reverse");
  const rotated = loadGame().game;
  rotated.setChallenge("rotated");
  rotated.requestServe();
  assert.equal(rotated.state.phase, "countdown", "Serve starts Rotated");
  assert.match(rotated.state.message, /Top serves/);
  const focused = loadGame().game;
  focused.setChallenge("reverse");
  let prevented = false;
  focused.onKeyDown({
    key: " ",
    code: "Space",
    repeat: false,
    target: { tagName: "BUTTON", id: "reverse" },
    preventDefault() { prevented = true; }
  });
  assert.equal(prevented, false, "Space on a focused mode button stays with that button");
  assert.equal(focused.state.phase, "ready", "a focused mode button does not serve");
  focused.requestServe();
  assert.equal(focused.state.phase, "countdown", "Serve still starts after Reverse");
  const slider = loadGame().game;
  let owned = false;
  slider.onKeyDown({
    key: "ArrowRight",
    code: "ArrowRight",
    repeat: false,
    target: { tagName: "INPUT" },
    preventDefault() { owned = true; }
  });
  assert.equal(owned, false, "a focused setting keeps its arrow key");
  assert.equal(slider.state.phase, "ready");
  const court = loadGame().game;
  court.onKeyDown({
    key: " ",
    code: "Space",
    repeat: false,
    target: { tagName: "DIV" },
    preventDefault() {}
  });
  assert.equal(court.state.phase, "countdown", "Space on the court still starts the countdown");
});

test("right-hand arrows follow the active mode", () => {
  const game = loadGame().game;
  game.setChallenge("reverse");
  const y = game.state.right.y;
  game.press("ArrowUp", true);
  game.tick(16);
  assert.equal(game.state.right.y, y + 7, "ArrowUp follows Reverse J and moves down");
  game.press("ArrowUp", false);
  const jStart = game.state.right.y;
  game.press("KeyJ", true);
  game.tick(16);
  assert.equal(game.state.right.y, jStart + 7, "Reverse J still moves down");
  game.press("KeyJ", false);
  const downStart = game.state.right.y;
  game.press("ArrowDown", true);
  game.tick(16);
  assert.equal(game.state.right.y, downStart - 7, "ArrowDown follows Reverse K and moves up");
  game.press("ArrowDown", false);
  const both = game.state.right.y;
  game.press("ArrowUp", true);
  game.press("KeyJ", true);
  game.tick(16);
  assert.equal(game.state.right.y, both + 7, "Reverse ArrowUp and J are one down step");
  game.press("ArrowUp", false);
  game.press("KeyJ", false);
  const classic = loadGame().game;
  const classicY = classic.state.right.y;
  classic.press("ArrowUp", true);
  classic.tick(16);
  assert.equal(classic.state.right.y, classicY - 7, "Classic ArrowUp still moves up");
  classic.press("ArrowUp", false);
  classic.press("ArrowDown", true);
  const classicDown = classic.state.right.y;
  classic.tick(16);
  assert.equal(classic.state.right.y, classicDown + 7, "Classic ArrowDown still moves down");
  const rotated = loadGame().game;
  rotated.setChallenge("rotated");
  const x = rotated.state.right.x;
  rotated.press("ArrowUp", true);
  rotated.tick(16);
  assert.equal(rotated.state.right.x, x - 7, "Rotated ArrowUp follows J and moves left");
  rotated.press("ArrowUp", false);
  rotated.press("ArrowDown", true);
  const afterUp = rotated.state.right.x;
  rotated.tick(16);
  assert.equal(rotated.state.right.x, afterUp + 7, "Rotated ArrowDown follows K and moves right");
  rotated.press("ArrowDown", false);
  rotated.press("ArrowLeft", true);
  const leftStart = rotated.state.right.x;
  rotated.tick(16);
  assert.equal(rotated.state.right.x, leftStart - 7, "ArrowLeft still moves left");
  rotated.press("ArrowLeft", false);
  rotated.press("ArrowRight", true);
  const rightStart = rotated.state.right.x;
  rotated.tick(16);
  assert.equal(rotated.state.right.x, rightStart + 7, "ArrowRight still moves right");
});

test("physical KeyD replaces KeyS", () => {
  const game = loadGame().game;
  const y = game.state.left.y;
  game.onKeyDown({
    code: "KeyD",
    key: "s",
    repeat: false,
    target: { tagName: "DIV" },
    preventDefault() {}
  });
  game.tick(16);
  assert.ok(game.state.left.y > y, "KeyD moves down when the typed letter is s");
  game.onKeyUp({
    code: "KeyD",
    key: "s",
    target: { tagName: "DIV" }
  });
  const held = game.state.left.y;
  game.onKeyDown({
    code: "KeyS",
    key: "r",
    repeat: false,
    target: { tagName: "DIV" },
    preventDefault() {}
  });
  game.tick(16);
  assert.equal(game.state.left.y, held, "KeyS does not move a paddle");
  game.onKeyUp({
    code: "KeyS",
    key: "r",
    target: { tagName: "DIV" }
  });
  game.setChallenge("reverse");
  const reverseY = game.state.left.y;
  game.press("KeyD", true);
  game.tick(16);
  assert.ok(game.state.left.y < reverseY, "Reverse D moves up");
  game.press("KeyD", false);
  assert.match(game.controlLine(), /D up/);
  assert.match(game.diagramLine(), /D up/);
  game.setChallenge("rotated");
  const left = game.state.left.x;
  game.press("KeyD", true);
  game.tick(16);
  assert.ok(game.state.left.x < left, "Rotated D moves left");
  game.press("KeyD", false);
  assert.match(game.diagramLine(), /D left/);
  assert.match(game.controlLine(), /J left/);
  const right = game.state.right.x;
  game.press("KeyJ", true);
  game.tick(16);
  assert.ok(game.state.right.x < right, "Rotated J still moves left");
});

test("player-facing times use one decimal second", () => {
  const game = loadGame().game;
  game.state.phase = "play";
  game.state.rallyMs = 12345.678;
  assert.match(game.rallyLabel(), /Active time 12\.3 s/, "12345.678 ms reads as 12.3 s");
  assert.equal(game.state.rallyMs, 12345.678, "the clock stays exact");
  game.state.phase = "summary";
  game.state.longestMs = 12345.678;
  assert.match(game.rallyLabel(), /Longest 12\.3 s/, "the summary uses the same seconds");
  game.state.bests.push({
    challenge: "classic",
    preset: "scored-3",
    goals: 1,
    longestMs: 12345.678,
    bestHits: 1
  });
  assert.match(game.bestLine(), /Longest 12\.3 s/, "the personal best uses the same seconds");
  assert.equal(game.formatTime(12345.678), "12.3 s");
  assert.equal(loadGame().html.includes("formatTime(item.longestMs)"), true, "history uses the same formatter");
  const under = loadGame().game;
  under.state.phase = "play";
  under.state.rallyMs = 4997;
  under.state.targetMs = 5000;
  assert.match(under.rallyLabel(), /Active time 5\.0 s/, "4997 ms displays as 5.0 s");
  under.state.goalCleared = false;
  under.state.goalsCleared = 0;
  under.state.ball.vy = 0;
  under.state.ball.vx = 8;
  under.state.ball.y = 20;
  under.state.right.y = 300;
  under.state.ball.x = under.state.court.w + under.state.ball.r - 0.25;
  under.tick(16);
  assert.equal(under.state.goalsCleared, 0, "a rounded label does not clear the target");
  assert.ok(under.state.rallies[0].ms < 5000, "the saved miss stays under the target");
  const storage = memoryStorage();
  const seeded = loadGame(storage).game;
  assert.equal(seeded.importHistory(JSON.stringify({
    history: [],
    bests: [{ challenge: "classic", preset: "scored-3", goals: 7, longestMs: 5000, bestHits: 4 }]
  })), true);
  for (let i = 0; i < 6; i += 1) {
    if (seeded.state.phase === "ready" || seeded.state.phase === "summary") {
      seeded.press(" ", true);
      seeded.press(" ", false);
    }
    if (seeded.state.phase === "countdown") seeded.tick(3000);
    placeMiss(seeded);
    seeded.tick(16);
  }
  if (seeded.state.phase === "countdown") seeded.tick(3000);
  seeded.state.phase = "play";
  seeded.state.rallyMs = 5010;
  placeMiss(seeded);
  seeded.tick(16);
  assert.equal(seeded.state.phase, "summary");
  assert.match(seeded.state.bestNote, /Longest improved by less than 0\.1 s/);
  assert.ok(seeded.state.bests[0].longestMs > 5000, "the saved best keeps the exact longer time");
  assert.ok(seeded.state.bests[0].longestMs < 5100, "the exact gain stays below one displayed tenth");
});

test("a scored miss starts the next countdown", () => {
  const game = loadGame().game;
  launch(game);
  placeMiss(game);
  game.tick(16);
  assert.equal(game.state.phase, "countdown", "a non-final scored miss starts the countdown");
  assert.match(game.state.message, /Right serves\. 3/);
  assert.match(game.state.cue, /Right paddle/);
  assert.equal(game.state.ball.vx, 0, "the next ball waits for the count");
  game.tick(749);
  assert.equal(game.state.message, "Right serves. 3");
  game.tick(1);
  assert.equal(game.state.message, "Right serves. 2");
  game.press(" ", true);
  game.press(" ", false);
  assert.equal(game.state.phase, "countdown", "a key does not skip or restart the count");
  assert.equal(game.state.countdownMs, 750);
  game.tick(749);
  assert.equal(game.state.message, "Right serves. 2");
  game.tick(1);
  assert.equal(game.state.message, "Right serves. 1");
  game.tick(750);
  assert.equal(game.state.message, "Right serves. START!");
  game.pause();
  assert.equal(game.state.phase, "paused", "pause still stops the automatic count");
  game.tick(1000);
  assert.equal(game.state.countdownMs, 2250, "paused time stays out of the count");
  game.resume();
  assert.equal(game.state.phase, "countdown");
  game.tick(750);
  assert.equal(game.state.phase, "play", "launch needs no key");
  assert.equal(game.state.rallyMs, 0, "the rally clock starts at launch");
  assert.equal(game.state.cue, "", "the old cue clears when the ball launches");
  const practice = loadGame().game;
  practice.setMode("practice");
  launch(practice);
  placeMiss(practice);
  practice.tick(16);
  assert.equal(practice.state.phase, "ready", "practice stays manual");
  assert.match(practice.state.cue, /paddle/);
  practice.requestServe();
  assert.equal(practice.state.phase, "countdown", "practice still serves from the Serve control");
  const tuning = loadGame().game;
  tuning.setMode("tuning");
  launch(tuning);
  placeMiss(tuning);
  tuning.tick(16);
  assert.equal(tuning.state.phase, "countdown", "a tuning miss starts the countdown");
  assert.equal(tuning.state.history.length, 0);
  const full = loadGame().game;
  full.requestServe();
  let serves = 1;
  for (let i = 0; i < 6; i += 1) {
    full.tick(3000);
    assert.equal(full.state.phase, "play");
    placeMiss(full);
    full.tick(16);
    assert.equal(full.state.phase, "countdown", "rally " + (i + 1) + " starts the next count without a key");
    serves += 0;
  }
  full.tick(3000);
  placeMiss(full);
  full.tick(16);
  assert.equal(full.state.phase, "summary", "the seventh miss shows the summary");
  assert.equal(full.state.history.length, 1);
  assert.equal(serves, 1, "the session used one deliberate start");
});

test("a scoring wall keeps play moving", () => {
  const game = loadGame(undefined, "raw").game;
  game.requestServe();
  if (game.state.phase === "countdown") game.tick(3000);
  const speed = Math.hypot(game.state.ball.vx, game.state.ball.vy);
  placeMiss(game);
  game.tick(16);
  assert.equal(game.state.phase, "play", "a miss keeps play moving");
  assert.equal(game.state.left.punches, 1, "a right wall gives red one punch");
  assert.equal(game.state.right.punches, 0, "the missed side does not score");
  assert.equal(game.state.countdownMs, 0, "a punch does not start a countdown");
  assert.ok(game.state.ball.x < game.state.court.w, "the ball comes back inside");
  assert.ok(game.state.ball.vx < 0, "the ball reflects off the right wall");
  assert.ok(Math.abs(Math.hypot(game.state.ball.vx, game.state.ball.vy) - 12) < 0.001, "the wall keeps the incoming speed, actual " + Math.hypot(game.state.ball.vx, game.state.ball.vy));
  assert.notEqual(game.state.ball.x, game.state.court.w / 2, "the ball is not reset to center");
  const punches = game.state.left.punches;
  game.tick(16);
  assert.equal(game.state.left.punches, punches, "the same crossing does not score twice");
  assert.equal(game.state.phase, "play", "play continues after the punch");
  assert.match(game.state.cue, /Red landed a punch\./, "the cue names the boxer who scored");
  assert.doesNotMatch(game.scoreLine(), /Red \d/, "the score line hides the total");
  assert.doesNotMatch(game.rallyLabel(), /Red \d/, "the rally line hides the total");
  assert.doesNotMatch(game.state.message, /Red \d|Blue \d/, "the status hides the total");
  assert.equal(game.state.ringWinner, "", "the banner stays empty");
  assert.equal(game.state.ringRed, 0, "the red box hides the total");
  assert.equal(game.state.ringBlue, 0, "the blue box hides the total");
  assert.equal(game.state.punchEvents, 1, "one wall plays one punch");
  assert.equal(game.state.lastSound, "punch-landed", "the sound is the punch");
  assert.equal(game.state.ringRedPose, "jab", "the scorer jabs");
  assert.equal(game.state.ringBluePose, "grimace", "the other boxer grimaces");

  placeLeftMiss(game);
  game.tick(16);
  assert.equal(game.state.right.punches, 1, "a left wall gives blue one punch");
  assert.equal(game.state.left.punches, 1, "red keeps the earlier punch");
  assert.equal(game.state.phase, "play", "the second punch stays in play");
  assert.ok(game.state.ball.vx > 0, "the ball reflects off the left wall");
  assert.ok(Math.abs(Math.hypot(game.state.ball.vx, game.state.ball.vy) - 12) < 0.001, "the second wall keeps the incoming speed, actual " + Math.hypot(game.state.ball.vx, game.state.ball.vy));
  assert.match(game.state.cue, /Blue landed a punch/);
  assert.equal(game.state.ringRed, 0, "the totals stay hidden after blue scores");
  assert.equal(game.state.ringBlue, 0, "the blue total stays hidden");

  const quiet = loadGame(undefined, "raw").game;
  quiet.requestServe();
  quiet.tick(3000);
  quiet.state.ball.x = quiet.state.court.w / 2;
  quiet.state.ball.y = quiet.state.ball.r;
  quiet.state.ball.vx = 0;
  quiet.state.ball.vy = -6;
  quiet.tick(16);
  assert.equal(quiet.state.left.punches, 0, "a normal wall scores nothing");
  assert.equal(quiet.state.right.punches, 0, "a normal wall scores nothing for blue");
  assert.ok(quiet.state.ball.vy > 0, "a normal wall reflects");
  assert.equal(quiet.state.phase, "play", "a normal wall stays in play");
  assert.equal(quiet.state.punchEvents, 0, "a normal wall is quiet");

  const save = loadGame(undefined, "raw").game;
  save.requestServe();
  save.tick(3000);
  const before = save.state.left.punches + save.state.right.punches;
  const earned = Math.hypot(save.state.ball.vx, save.state.ball.vy);
  save.state.ball.vy = 0;
  save.state.ball.vx = earned;
  save.state.ball.y = save.state.right.y + save.state.paddleH / 2;
  save.state.ball.x = save.state.right.x - save.state.ball.r - 1;
  save.tick(16);
  assert.equal(save.state.phase, "play", "a save keeps the rally alive");
  assert.equal(save.state.left.punches, before, "a save scores nothing");
  assert.equal(save.state.right.punches, before, "a save scores nothing for blue");
  near(Math.hypot(save.state.ball.vx, save.state.ball.vy), earned * 1.03, "a save uses the 3 percent gain");
  assert.equal(speed > 0, true, "the opened rally had speed");
});

test("the round clock stops for the countdown and the horn wins a tie", () => {
  const game = loadGame(undefined, "raw").game;
  game.requestServe();
  game.tick(3000);
  assert.equal(game.roundLine(), "Round 1. 60.0 s", "the round opens at 60.0 s");
  assert.doesNotMatch(game.rallyLabel(), /\d+\.\d s/, "the rally line does not repeat the clock");
  near(Math.hypot(game.state.ball.vx, game.state.ball.vy), 6, "round one starts at six");
  game.state.ball.vx = 0;
  game.state.ball.vy = 0;
  game.tick(1000);
  assert.equal(game.state.matchMs, 1000, "play time is stored in milliseconds");
  assert.equal(game.state.round, 1, "the first round stays up");
  assert.equal(game.roundLine(), "Round 1. 59.0 s", "play spends the round clock");
  game.pause();
  game.tick(5000);
  assert.equal(game.state.matchMs, 1000, "pause stops the match clock");
  assert.equal(game.roundLine(), "Round 1. 59.0 s", "pause holds the round clock");
  game.resume();
  game.tick(1000);
  assert.equal(game.state.matchMs, 2000, "resume continues the match clock");
  game.state.roundMs = 59000;
  game.state.matchMs = 59000;
  game.state.ball.vx = 0;
  game.state.ball.vy = 0;
  game.tick(1000);
  assert.equal(game.state.phase, "countdown", "the horn opens the next round");
  assert.equal(game.state.round, 2, "the second round is next");
  assert.equal(game.state.matchMs, 60000, "the first round stores sixty seconds");
  assert.equal(game.roundLine(), "Round 2. 60.0 s", "the next round starts at 60.0 s");
  const held = game.state.matchMs;
  game.tick(2000);
  assert.equal(game.state.matchMs, held, "the countdown does not spend match time");
  assert.equal(game.roundLine(), "Round 2. 60.0 s", "the countdown holds 60.0 s");
  assert.equal(game.state.phase, "countdown", "the countdown is still running");
  game.tick(1000);
  assert.equal(game.state.phase, "play", "the next round starts by itself");
  assert.equal(game.state.matchMs, held, "launch waits to spend match time");
  assert.equal(game.state.baseSpeed, 6, "the new round resets base speed");
  assert.ok(Math.abs(Math.hypot(game.state.ball.vx, game.state.ball.vy) - 7.5) < 0.001, "round two starts at 7.5, actual " + Math.hypot(game.state.ball.vx, game.state.ball.vy));
  assert.equal(game.state.rallyHits, 0, "the new round clears the rally count");
  assert.equal(game.state.fight, "FIGHT!", "the first bell still owns FIGHT");

  const tied = loadGame(undefined, "raw").game;
  tied.requestServe();
  tied.tick(3000);
  tied.state.roundMs = 60000 - 16;
  tied.state.matchMs = 60000 - 16;
  tied.state.ball.y = 20;
  tied.state.ball.x = tied.state.court.w - tied.state.ball.r - 6;
  tied.state.ball.vx = 6;
  tied.state.ball.vy = 0;
  tied.tick(16);
  assert.equal(tied.state.left.punches, 0, "a hit on the horn does not score");
  assert.equal(tied.state.right.punches, 0, "the horn awards nothing");
  assert.equal(tied.state.right.guard, 3, "a horn hit does not spend guard, actual " + tied.state.right.guard);
  assert.equal(tied.state.phase, "countdown", "the horn ends the round");
  assert.equal(tied.state.round, 2, "the tie advances the round");

  const early = loadGame(undefined, "raw").game;
  early.requestServe();
  early.tick(3000);
  early.state.roundMs = 60000 - 17;
  early.state.matchMs = 60000 - 17;
  early.state.ball.y = 20;
  early.state.ball.x = early.state.court.w - early.state.ball.r - 6;
  early.state.ball.vx = 6;
  early.state.ball.vy = 0;
  early.tick(16);
  assert.equal(early.state.left.punches, 1, "a hit before the horn scores");
  assert.equal(early.state.phase, "play", "time still remains in the round");
});

test("a wall 12 ms into the tick scores on one clock", () => {
  function scored(game, side) {
    return side === "right" ? game.state.left.punches : game.state.right.punches;
  }
  function quiet(game, side) {
    return side === "right" ? game.state.right.punches : game.state.left.punches;
  }
  function play(side, round, msLeft, speed) {
    const game = openBoxing(round);
    placeTwelve(game, side, msLeft, speed);
    game.tick(16);
    return game;
  }

  const splitHorn = play("right", 3, 16, 40);
  assert.equal(scored(splitHorn, "right"), 1, "a split tick scores once with 16 ms left");
  assert.equal(quiet(splitHorn, "right"), 0, "the other corner stays at zero");
  assert.equal(splitHorn.state.phase, "won", "the same tick then reaches the final horn");
  assert.equal(splitHorn.state.round, 3, "the final horn stays in round three");
  assert.equal(splitHorn.state.ball.vx, 0, "the final horn freezes the ball");

  const splitStay = play("right", 3, 20, 40);
  assert.equal(scored(splitStay, "right"), 1, "a split tick scores once with 20 ms left");
  assert.equal(splitStay.state.phase, "play", "20 ms left keeps the round open");
  near(60000 - splitStay.state.roundMs, 4, "the tick leaves 4 ms before the horn");
  assert.ok(splitStay.state.ball.vx < 0, "the right wall reflects the ball");
  assert.ok(splitStay.state.ball.x < splitStay.state.court.w, "the ball comes back inside");
  assert.ok(Math.abs(Math.hypot(splitStay.state.ball.vx, splitStay.state.ball.vy) - 40) < 0.001, "the wall keeps speed 40, actual " + Math.hypot(splitStay.state.ball.vx, splitStay.state.ball.vy));

  const splitRoom = play("right", 3, 24, 40);
  assert.equal(scored(splitRoom, "right"), 1, "a split tick scores once with 24 ms left");
  assert.equal(splitRoom.state.phase, "play", "24 ms left stays in play");
  near(60000 - splitRoom.state.roundMs, 8, "the tick leaves 8 ms");

  const splitEqual = play("right", 3, 12, 40);
  assert.equal(scored(splitEqual, "right"), 0, "a split hit on the horn scores zero");
  assert.equal(splitEqual.state.phase, "won", "the equal horn still ends the round");

  const splitLate = play("right", 3, 8, 40);
  assert.equal(scored(splitLate, "right"), 0, "a split hit after the horn scores zero");
  assert.equal(splitLate.state.phase, "won", "a late hit still ends on the horn");

  const leftHorn = play("left", 3, 16, 40);
  assert.equal(scored(leftHorn, "left"), 1, "the left wall scores once with 16 ms left");
  assert.equal(leftHorn.state.phase, "won", "the left wall then reaches the horn");
  const leftStay = play("left", 3, 20, 40);
  assert.equal(scored(leftStay, "left"), 1, "the left wall scores once with 20 ms left");
  assert.equal(leftStay.state.phase, "play", "the left wall leaves the round open");
  near(60000 - leftStay.state.roundMs, 4, "the left wall leaves 4 ms");
  assert.ok(leftStay.state.ball.vx > 0, "the left wall reflects the ball");
  assert.ok(Math.abs(Math.hypot(leftStay.state.ball.vx, leftStay.state.ball.vy) - 40) < 0.001, "the left wall keeps speed 40, actual " + Math.hypot(leftStay.state.ball.vx, leftStay.state.ball.vy));
  const leftEqual = play("left", 3, 12, 40);
  assert.equal(scored(leftEqual, "left"), 0, "the left wall scores zero on the horn");
  const leftLate = play("left", 3, 8, 40);
  assert.equal(scored(leftLate, "left"), 0, "the left wall scores zero after the horn");

  const oneHorn = play("right", 3, 16, 4);
  assert.equal(scored(oneHorn, "right"), 1, "one step scores once with 16 ms left");
  assert.equal(oneHorn.state.phase, "won", "one step then reaches the horn");
  const oneStay = play("right", 3, 20, 4);
  assert.equal(scored(oneStay, "right"), 1, "one step scores once with 20 ms left");
  assert.equal(oneStay.state.phase, "play", "one step leaves the round open");
  near(60000 - oneStay.state.roundMs, 4, "one step leaves 4 ms");
  assert.ok(oneStay.state.ball.vx < 0, "one step still reflects");
  assert.ok(Math.abs(Math.hypot(oneStay.state.ball.vx, oneStay.state.ball.vy) - 4) < 0.001, "one step keeps speed 4, actual " + Math.hypot(oneStay.state.ball.vx, oneStay.state.ball.vy));
  const oneEqual = play("right", 3, 12, 4);
  assert.equal(scored(oneEqual, "right"), 0, "one step scores zero on the horn");
  const oneLate = play("right", 3, 8, 4);
  assert.equal(scored(oneLate, "right"), 0, "one step scores zero after the horn");
  const oneLeft = play("left", 1, 20, 4);
  assert.equal(scored(oneLeft, "left"), 1, "one left step scores with time left");
  assert.equal(oneLeft.state.phase, "play", "one left step stays in round one");
  assert.equal(oneLeft.state.round, 1, "the round does not change early");

  const intoTwo = play("right", 1, 16, 40);
  assert.equal(scored(intoTwo, "right"), 1, "round one keeps the punch");
  assert.equal(intoTwo.state.phase, "countdown", "the horn opens round two");
  assert.equal(intoTwo.state.round, 2, "play moves from round one to round two");
  near(intoTwo.state.matchMs, 60000, "round one stores sixty seconds");
  const held = intoTwo.state.matchMs;
  intoTwo.tick(3000);
  assert.equal(intoTwo.state.phase, "play", "round two starts by itself");
  assert.equal(intoTwo.state.matchMs, held, "the break does not spend match time");
  assert.equal(intoTwo.state.left.punches, 1, "the punch carries into round two");

  const intoThree = play("left", 2, 16, 40);
  assert.equal(scored(intoThree, "left"), 1, "round two keeps the blue punch");
  assert.equal(intoThree.state.phase, "countdown", "the horn opens round three");
  assert.equal(intoThree.state.round, 3, "play moves from round two to round three");
  intoThree.tick(3000);
  assert.equal(intoThree.state.phase, "play", "round three starts by itself");
  assert.equal(intoThree.state.right.punches, 1, "the punch carries into round three");

  const oneIntoTwo = play("right", 1, 16, 4);
  assert.equal(scored(oneIntoTwo, "right"), 1, "one step still scores in round one");
  assert.equal(oneIntoTwo.state.phase, "countdown", "one step still opens round two");
  assert.equal(oneIntoTwo.state.round, 2, "one step still advances the round");

  const redWin = play("right", 3, 16, 40);
  flushRing(redWin);
  assert.match(redWin.state.message, /Red wins\. Red 1\. Blue 0\./, "the final horn names red");
  const blueWin = play("left", 3, 16, 40);
  flushRing(blueWin);
  assert.match(blueWin.state.message, /Blue wins\. Red 0\. Blue 1\./, "the final horn names blue");
  const draw = play("right", 3, 12, 40);
  flushRing(draw);
  assert.match(draw.state.message, /Draw\. Red 0\. Blue 0\./, "a horn with no punch is a draw");
});

test("three rounds name both winners, a draw, and a rematch", () => {
  const red = loadGame(memoryStorage(), "raw").game;
  red.requestServe();
  red.tick(3000);
  placeMiss(red);
  red.tick(16);
  assert.equal(red.state.left.punches, 1, "red has the only punch");
  runOut(red);
  assert.equal(red.state.phase, "won", "the final horn ends the match");
  assert.equal(red.state.matchMs, 180000, "three rounds store three minutes");
  assert.equal(red.state.ball.vx, 0, "the final horn freezes the ball");
  assert.equal(namedWinner(red.state.message), false, "the winner waits for the glove");
  assert.doesNotMatch(red.scoreLine(), /Red \d/, "the totals wait for the tally");
  assert.equal(red.state.ringWinner, "", "the banner waits");
  flushRing(red);
  assert.match(red.state.message, /Red wins\. Red 1\. Blue 0\./, "red wins the match");
  assert.match(red.rallyLabel(), /Red wins\. Red 1\. Blue 0\./, "the rally uses the same result");
  assert.match(red.scoreLine(), /Red 1\. Blue 0\./, "the totals appear after the horn");
  assert.equal(red.state.ringWinner, "Red wins", "the banner names red");
  assert.equal(red.state.ringReferee, "lift-red", "the referee lifts red");
  assert.equal(red.state.ringLift, "raised", "the winning glove is up");
  assert.equal(red.state.ringRed, 1, "the overhead shows the red total");
  assert.equal(red.state.ringBlue, 0, "the overhead shows the blue total");
  const redNames = red.ringTrace().map((item) => item.name);
  const redPunch = redNames.lastIndexOf("punch");
  const redBell = redNames.lastIndexOf("bell");
  const redTally = redNames.lastIndexOf("tally-done");
  const redGlove = redNames.lastIndexOf("glove");
  const redText = redNames.lastIndexOf("winner-text");
  assert.ok(redPunch < redBell && redBell < redTally && redTally < redGlove && redGlove < redText, "the punch, bell, tally and lift finish first");
  assert.equal(red.ringTrace()[redGlove].winnerText, "", "winner text waits until the glove is up");
  assert.equal(red.state.history.length, 1, "a release match is stored");
  assert.equal(red.state.history[0].rules, "boxing", "a boxing result is marked boxing");
  assert.equal(red.state.history[0].preset, "boxing");
  assert.equal(red.state.history[0].red, 1, "the record keeps the red total");
  assert.equal(red.state.history[0].blue, 0, "the record keeps the blue total");
  red.requestServe();
  assert.equal(red.state.phase, "won", "the finished match waits for rematch");
  red.rematch();
  assert.equal(red.state.phase, "ready", "rematch returns to a ready match");
  assert.equal(red.state.round, 1, "rematch starts at round one");
  assert.equal(red.state.matchMs, 0, "rematch clears the match clock");
  assert.equal(red.state.roundMs, 0, "rematch clears the round clock");
  assert.equal(red.state.left.punches, 0, "rematch clears red");
  assert.equal(red.state.right.punches, 0, "rematch clears blue");
  assert.equal(red.state.ringWinner, "", "rematch clears the banner");
  assert.equal(red.state.ringReferee, "idle", "rematch lowers the glove");
  assert.equal(red.state.ringRed, 0, "rematch clears the red overhead");
  assert.equal(red.state.ringBlue, 0, "rematch clears the blue overhead");
  assert.equal(namedWinner(red.state.message), false, "rematch clears the winner words");
  assert.equal(red.state.ball.vx, 0, "rematch does not launch the ball");

  const blue = loadGame(undefined, "raw").game;
  blue.requestServe();
  blue.tick(3000);
  placeLeftMiss(blue);
  blue.tick(16);
  runOut(blue);
  flushRing(blue);
  assert.match(blue.state.message, /Blue wins\. Red 0\. Blue 1\./, "blue wins the match");
  assert.equal(blue.state.ringWinner, "Blue wins", "the banner names blue");
  assert.equal(blue.state.ringReferee, "lift-blue", "the referee lifts blue");
  assert.equal(blue.state.ringBlue, 1, "the overhead shows the blue total");
  assert.equal(blue.state.ringRed, 0, "the overhead shows the red total");

  const draw = loadGame(undefined, "raw").game;
  draw.requestServe();
  draw.tick(3000);
  placeMiss(draw);
  draw.tick(16);
  placeLeftMiss(draw);
  draw.tick(16);
  runOut(draw);
  flushRing(draw);
  assert.match(draw.state.message, /Draw\. Red 1\. Blue 1\./, "equal totals are a draw");
  assert.equal(draw.state.ringWinner, "Draw", "the banner says draw");
  assert.equal(draw.state.ringReferee, "idle", "a draw does not lift a glove");
  assert.equal(draw.state.ringLift, "down", "both gloves stay down");
  assert.equal(draw.ringTrace().some((item) => item.name === "glove"), false, "a draw skips the lift");
  assert.equal(draw.state.ringRed, 1, "a draw still shows the red total");
  assert.equal(draw.state.ringBlue, 1, "a draw still shows the blue total");
});

test("dev mode changes the next save and stays out of the records", () => {
  const game = loadGame(memoryStorage(), "raw").game;
  assert.equal(game.state.releaseSwitch, false, "the release switch starts off");
  game.setDev(true);
  game.setDevGain(10);
  assert.equal(game.state.devOn, false, "release ignores the dev switch");
  assert.equal(game.state.devPct, 3, "release ignores a dev gain");
  game.state.devOn = true;
  game.state.devPct = 10;
  game.state.pendingRate = 0.1;
  game.state.rallyRate = 0.1;
  game.requestServe();
  game.tick(3000);
  assert.equal(game.state.rallyRate, 0.03, "launch in release uses 3 percent");
  const earned = Math.hypot(game.state.ball.vx, game.state.ball.vy);
  game.state.ball.vy = 0;
  game.state.ball.vx = earned;
  game.state.ball.y = game.state.right.y + game.state.paddleH / 2;
  game.state.ball.x = game.state.right.x - game.state.ball.r - 1;
  game.tick(16);
  near(Math.hypot(game.state.ball.vx, game.state.ball.vy), earned * 1.03, "a release save uses 3 percent");
  const bestsBefore = game.state.bests.length;
  runOut(game);
  assert.equal(game.state.history.length, 1, "release still stores the match");
  assert.equal(game.state.bests.length, bestsBefore, "the match does not invent a best");

  const stale = memoryStorage();
  stale.setItem("paddle-rally-dev-v1", JSON.stringify({ on: true, pct: 10 }));
  const release = loadGame(stale, "raw").game;
  release.requestServe();
  release.tick(3000);
  assert.equal(release.state.devOn, false, "release ignores a stored dev preference");
  assert.equal(release.state.rallyRate, 0.03, "a stored dev gain does not change release");
  const releaseSpeed = Math.hypot(release.state.ball.vx, release.state.ball.vy);
  release.state.ball.vy = 0;
  release.state.ball.vx = releaseSpeed;
  release.state.ball.y = release.state.right.y + release.state.paddleH / 2;
  release.state.ball.x = release.state.right.x - release.state.ball.r - 1;
  release.tick(16);
  near(Math.hypot(release.state.ball.vx, release.state.ball.vy), releaseSpeed * 1.03, "the stored preference stays at 3 percent");

  const dev = loadGame(memoryStorage(), "raw").game;
  dev.setReleaseSwitch(true);
  dev.setDev(true);
  assert.equal(dev.state.devOn, true, "the test build can enter dev mode");
  dev.requestServe();
  dev.tick(3000);
  dev.setDev(false);
  assert.equal(dev.state.devOn, true, "dev mode stays on during play");
  assert.match(dev.state.message, /Finish the round/, "play refuses the dev switch");
  const base = dev.state.baseSpeed;
  dev.state.ball.vy = 0;
  dev.state.ball.vx = base;
  dev.state.ball.y = dev.state.right.y + dev.state.paddleH / 2;
  dev.state.ball.x = dev.state.right.x - dev.state.ball.r - 1;
  dev.tick(16);
  const afterThree = Math.hypot(dev.state.ball.vx, dev.state.ball.vy);
  near(afterThree, base * 1.03, "dev mode starts at 3 percent");
  dev.setDevGain(0.5);
  near(Math.hypot(dev.state.ball.vx, dev.state.ball.vy), afterThree, "the slider waits for the next save");
  dev.state.ball.vy = 0;
  dev.state.ball.vx = -afterThree;
  dev.state.ball.y = dev.state.left.y + dev.state.paddleH / 2;
  dev.state.ball.x = dev.state.left.x + dev.state.paddleW + dev.state.ball.r + 1;
  dev.tick(16);
  const afterHalf = Math.hypot(dev.state.ball.vx, dev.state.ball.vy);
  near(afterHalf, afterThree + base * 0.005, "the next save uses half a percent");
  const wallSpeed = afterHalf;
  dev.state.ball.y = 20;
  dev.state.ball.x = dev.state.court.w + 1;
  dev.state.ball.vx = wallSpeed;
  dev.state.ball.vy = 0;
  dev.tick(16);
  assert.ok(Math.abs(Math.hypot(dev.state.ball.vx, dev.state.ball.vy) - wallSpeed) < 0.001, "a scoring wall keeps its speed, actual " + Math.hypot(dev.state.ball.vx, dev.state.ball.vy));
  const afterWall = Math.hypot(dev.state.ball.vx, dev.state.ball.vy);
  dev.setDevGain(10);
  near(Math.hypot(dev.state.ball.vx, dev.state.ball.vy), afterWall, "ten percent waits for the next save");
  dev.state.ball.vy = 0;
  dev.state.ball.vx = -wallSpeed;
  dev.state.ball.y = dev.state.left.y + dev.state.paddleH / 2;
  dev.state.ball.x = dev.state.left.x + dev.state.paddleW + dev.state.ball.r + 1;
  dev.tick(16);
  near(Math.hypot(dev.state.ball.vx, dev.state.ball.vy), wallSpeed + base * 0.1, "the following save uses ten percent");
  const devBests = dev.state.bests.length;
  runOut(dev);
  assert.equal(dev.state.history.length, 0, "a dev match stays out of history");
  assert.equal(dev.state.bests.length, devBests, "a dev match stays out of personal bests");
  dev.rematch();
  dev.setDev(false);
  assert.equal(dev.state.devOn, false, "rematch can leave dev mode");
  runOut(dev);
  assert.equal(dev.state.history.length, 1, "leaving dev mode stores the next match");
});

test("the release file ignores the address", () => {
  const html = loadGame().html;
  assert.equal(addressOpensDev(html, "#contest", ""), false, "a contest hash leaves Dev Mode off");
  assert.equal(addressOpensDev(html, "", "?test"), false, "a test query leaves Dev Mode off");
  assert.equal(addressOpensDev(html, "#test", "?build=test"), false, "an address does not open Dev Mode");
  assert.match(html, /var DEV_BUILD = false;/, "the build switch ships off");
  const boot = html.slice(html.indexOf("if (typeof document"));
  assert.equal(/location\.(hash|search)/.test(boot), false, "the page boot does not read the address");
  const stale = memoryStorage();
  stale.setItem("paddle-rally-dev-v1", JSON.stringify({ on: true, pct: 10 }));
  const release = loadGame(stale, "raw").game;
  assert.equal(release.state.releaseSwitch, false, "the shipped game leaves the switch off");
  assert.equal(release.state.devOn, false, "a stale dev preference stays off");
  release.requestServe();
  release.tick(3000);
  const earned = Math.hypot(release.state.ball.vx, release.state.ball.vy);
  release.state.ball.vy = 0;
  release.state.ball.vx = earned;
  release.state.ball.y = release.state.right.y + release.state.paddleH / 2;
  release.state.ball.x = release.state.right.x - release.state.ball.r - 1;
  release.tick(16);
  near(Math.hypot(release.state.ball.vx, release.state.ball.vy), earned * 1.03, "a stale preference still uses 3 percent");
  runOut(release);
  assert.equal(release.state.history.length, 1, "a release match stays in the normal history");
});

function serveRally(game) {
  if (game.state.phase === "ready") game.requestServe();
  if (game.state.phase === "countdown") game.tick(3000);
}

test("ring plays one punch for one miss", () => {
  const game = loadGame(undefined, "raw").game;
  serveRally(game);
  const soundsBefore = game.state.soundStarts;
  placeMiss(game);
  game.tick(16);
  assert.equal(game.state.punchEvents, 1, "one miss plays one punch");
  assert.equal(game.state.left.punches, 1, "the miss scores one punch");
  assert.equal(game.state.right.punches, 0, "the missed side does not score");
  assert.equal(game.state.ringRed, 0, "the ring hides that punch");
  assert.equal(game.state.ringBlue, 0, "the ring hides the other total");
  assert.equal(game.state.ringRedPose, "jab", "the scorer jabs");
  assert.equal(game.state.ringBluePose, "grimace", "the other boxer grimaces");
  assert.equal(game.state.soundStarts, soundsBefore + 1, "one miss plays one sound");
  assert.equal(game.state.lastSound, "punch-landed", "the sound is the punch");
  game.tick(16);
  assert.equal(game.state.punchEvents, 1, "a later tick does not add a punch");
  assert.equal(game.state.soundStarts, soundsBefore + 1, "a later tick does not add a sound");
  placeLeftMiss(game);
  game.tick(16);
  assert.equal(game.state.punchEvents, 2, "the next miss plays one more punch");
  assert.equal(game.state.left.punches, 1, "red keeps the first punch");
  assert.equal(game.state.right.punches, 1, "the next wall scores one punch");
  assert.equal(game.state.phase, "play", "the next punch stays in play");

  const intro = loadGame(undefined, "raw").game;
  intro.startIntro();
  assert.equal(intro.state.intro, "conflict", "classic opens on one brain in conflict");
  assert.equal(intro.state.introLine, "Who is stronger?", "the question is on screen");
  assert.equal(intro.state.phase, "ready", "the intro still waits for serve");
  intro.tick(900);
  assert.equal(intro.state.intro, "corners", "the boxers take their corners");
  intro.tick(900);
  assert.equal(intro.state.intro, "reveal", "the ring is revealed");
  intro.tick(900);
  assert.equal(intro.state.intro, "ready", "the intro ends on the ready ring");
  assert.equal(intro.state.introLine, "", "the question leaves when the ring is ready");
  intro.startIntro();
  intro.skipIntro();
  assert.equal(intro.state.intro, "ready", "skip lands on the ready ring");
  assert.equal(intro.state.introLine, "", "skip clears the question");
  intro.requestServe();
  assert.equal(intro.state.phase, "countdown", "skip still leaves serve in charge");

  const opener = loadGame(undefined, "raw").game;
  opener.requestServe();
  assert.equal(opener.state.phase, "countdown", "serve starts the countdown");
  assert.equal(opener.state.fight, "", "the bell waits for launch");
  opener.tick(3000);
  assert.equal(opener.state.phase, "play", "the countdown launches the rally");
  assert.equal(opener.state.fight, "FIGHT!", "launch shows FIGHT!");
  assert.equal(opener.state.lastSound, "match-start", "launch plays the match start");
  assert.equal(opener.state.soundStarts, 1, "launch plays one match start");
  opener.tick(400);
  assert.equal(opener.state.soundStarts, 1, "the bell does not repeat");
  assert.equal(opener.state.fight, "FIGHT!", "FIGHT stays up until the next punch");
  assert.match(opener.roundLine(), /Round 1\./, "the clock is up during FIGHT");

  const mute = loadGame(undefined, "raw").game;
  mute.setMuted(true);
  serveRally(mute);
  const mutedBefore = mute.state.soundStarts;
  placeMiss(mute);
  mute.tick(16);
  assert.equal(mute.state.left.punches, 1, "mute still scores");
  assert.equal(mute.state.punchEvents, 1, "mute still plays one punch");
  assert.equal(mute.state.ringRed, 0, "mute still hides the punch");
  assert.equal(mute.state.ringRedPose, "jab", "mute still jabs");
  assert.equal(mute.state.ringBluePose, "grimace", "mute still shows the grimace");
  assert.equal(mute.state.soundStarts, mutedBefore, "mute plays no sound");

  const reduced = loadGame(undefined, "raw").game;
  reduced.setReduced(true);
  reduced.startIntro();
  assert.equal(reduced.state.intro, "ready", "reduced motion skips the intro");
  assert.equal(reduced.state.introLine, "", "reduced motion keeps the question off");
  reduced.requestServe();
  reduced.tick(3000);
  placeMiss(reduced);
  reduced.tick(16);
  runOut(reduced);
  assert.equal(reduced.state.left.punches, 1, "reduced motion still keeps the punch");
  assert.equal(reduced.state.phase, "won", "reduced motion still ends the match");
  assert.equal(namedWinner(reduced.state.message), false, "reduced motion still waits for the reveal tick");
  reduced.tick(16);
  assert.equal(reduced.state.ringReferee, "lift-red", "reduced motion still lifts the winner");
  assert.equal(reduced.state.ringWinner, "Red wins", "reduced motion still names the winner");
  assert.equal(reduced.state.ringRed, 1, "reduced motion settles the winning total");
  assert.equal(reduced.state.ringBlue, 0, "reduced motion settles the other total");
  const reducedNames = reduced.ringTrace().map((item) => item.name);
  const reducedGlove = reducedNames.lastIndexOf("glove");
  const reducedText = reducedNames.lastIndexOf("winner-text");
  assert.ok(reducedGlove >= 0 && reducedGlove < reducedText, "reduced motion contacts the glove before the winner text");
  assert.equal(reduced.ringTrace()[reducedGlove].winnerText, "", "reduced motion waits to name the winner");
});

test("the court stays inside the one ring", () => {
  const html = loadGame().html;
  const ringStart = html.indexOf('<section id="ring"');
  const ringEnd = html.indexOf("</section>", ringStart);
  const courtAt = html.indexOf('<canvas id="court"');
  assert.ok(courtAt > ringStart && courtAt < ringEnd, "the court stays inside the ring");
  const serveAt = html.indexOf('id="serve"');
  assert.ok(serveAt > ringStart && serveAt < ringEnd, "serve stays on the ring");
  const controlsAt = html.indexOf('id="controls"');
  assert.ok(controlsAt > ringStart && controlsAt < ringEnd, "the short instructions stay on the ring");
});

function travel(game, side) {
  return side === "left" ? game.state.left.y : game.state.right.y;
}

test("the header counts the current round", () => {
  const game = loadGame(undefined, "raw").game;
  assert.equal(game.roundLine(), "Round 1. 60.0 s", "the header counts the current round");
  assert.doesNotMatch(game.roundLine(), /left/, "the header is not the match total");
  game.state.roundMs = 60000;
  assert.equal(game.roundLine(), "Round 1. 0.0 s", "the round clock stops at zero");
  game.state.roundMs = 60050;
  assert.equal(game.roundLine(), "Round 1. 0.0 s", "the round clock never goes negative");
  const html = loadGame().html;
  assert.equal(html.includes("font-variant-numeric: tabular-nums"), true, "the round number uses tabular digits");
  assert.equal(html.includes("180000 - s.matchMs"), false, "the court no longer draws the match clock");
});

test("a classic hold integrates the ramp", () => {
  const game = loadGame(undefined, "raw").game;
  const start = travel(game, "left");
  game.press("KeyF", true);
  game.tick(200);
  const moved = start - travel(game, "left");
  assert.ok(Math.abs(moved - (7 / 16 * 225)) < 0.001, "a 200 ms hold travels the ramp, actual " + moved);
  const split = loadGame(undefined, "raw").game;
  const splitStart = travel(split, "left");
  split.press("KeyF", true);
  split.tick(100);
  split.tick(100);
  const splitMoved = splitStart - travel(split, "left");
  assert.ok(Math.abs(splitMoved - moved) < 0.001, "two frames match one frame, actual " + splitMoved);
  game.tick(1);
  const step = (start - travel(game, "left")) - moved;
  assert.ok(Math.abs(step - (7 / 16 * 1.5025)) < 0.001, "two hundred milliseconds is the 150 percent step, actual " + step);
  const base = loadGame(undefined, "raw").game;
  const baseStart = travel(base, "left");
  base.press("KeyD", true);
  base.tick(99);
  assert.ok(Math.abs(travel(base, "left") - baseStart - (7 / 16 * 99)) < 0.001, "ninety nine milliseconds stay at base speed");
  base.tick(1);
  assert.ok(Math.abs(travel(base, "left") - baseStart - (7 / 16 * 100)) < 0.001, "one hundred milliseconds stay at base speed");
  const fast = loadGame(undefined, "raw").game;
  fast.state.left.y = 40;
  const fastStart = travel(fast, "left");
  fast.press("KeyD", true);
  fast.tick(300);
  assert.ok(Math.abs(travel(fast, "left") - fastStart - (7 / 16 * 400)) < 0.001, "three hundred milliseconds reach double speed");
  const atCap = travel(fast, "left");
  fast.tick(16);
  assert.ok(Math.abs(travel(fast, "left") - atCap - 14) < 0.001, "the hold stays at double speed");
  fast.press("KeyD", false);
  fast.press("KeyD", true);
  const tapped = travel(fast, "left");
  fast.tick(16);
  assert.ok(Math.abs(travel(fast, "left") - tapped - 7) < 0.001, "a new tap starts at base speed");
  fast.press("KeyD", false);
  fast.press("KeyF", true);
  const reversed = travel(fast, "left");
  fast.tick(16);
  assert.ok(Math.abs(reversed - travel(fast, "left") - 7) < 0.001, "a reverse starts at base speed");
  const right = loadGame(undefined, "raw").game;
  right.state.right.y = 220;
  right.press("KeyJ", true);
  right.tick(300);
  const rightAt = travel(right, "right");
  right.press("ArrowUp", true);
  right.tick(16);
  assert.ok(Math.abs(rightAt - travel(right, "right") - 14) < 0.001, "an alias keeps the running hold");
  right.press("KeyK", true);
  const stopped = travel(right, "right");
  right.tick(16);
  assert.equal(travel(right, "right"), stopped, "both directions stop the paddle");
  right.press("KeyK", false);
  right.tick(16);
  assert.ok(Math.abs(stopped - travel(right, "right") - 7) < 0.001, "the remaining direction starts at base speed");
  const hands = loadGame(undefined, "raw").game;
  const leftAt = travel(hands, "left");
  const rightAtHands = travel(hands, "right");
  hands.press("KeyF", true);
  hands.press("KeyK", true);
  hands.tick(16);
  assert.ok(travel(hands, "left") < leftAt, "the left hand still moves");
  assert.ok(travel(hands, "right") > rightAtHands, "the right hand still moves");
  hands.tick(10000);
  assert.equal(travel(hands, "left"), 0, "the left paddle stays inside the court");
  assert.equal(travel(hands, "right"), hands.state.court.h - hands.state.paddleH, "the right paddle stays inside the court");
  const paused = loadGame(undefined, "raw").game;
  paused.requestServe();
  paused.press("KeyF", true);
  paused.tick(200);
  paused.pause();
  paused.press("KeyF", true);
  const pausedAt = travel(paused, "left");
  paused.resume();
  paused.tick(16);
  assert.ok(Math.abs(pausedAt - travel(paused, "left") - 7) < 0.001, "pause clears the boost");
  const focused = loadGame(undefined, "raw").game;
  focused.press("KeyF", true);
  focused.tick(300);
  focused.releaseKeys();
  focused.press("KeyF", true);
  const focusedAt = travel(focused, "left");
  focused.tick(16);
  assert.ok(Math.abs(focusedAt - travel(focused, "left") - 7) < 0.001, "a focus change clears the boost");
  const steady = loadGame().game;
  steady.setChallenge("reverse");
  const steadyAt = travel(steady, "left");
  steady.press("KeyD", true);
  steady.tick(300);
  assert.ok(Math.abs(steadyAt - travel(steady, "left") - (300 / 16 * 7)) < 0.001, "reverse keeps a steady speed");
  const remade = loadGame(undefined, "raw").game;
  runOut(remade);
  remade.state.leftHold = 500;
  remade.state.leftDir = -1;
  remade.rematch();
  remade.press("KeyF", true);
  const remadeAt = travel(remade, "left");
  remade.tick(16);
  assert.ok(Math.abs(remadeAt - travel(remade, "left") - 7) < 0.001, "rematch clears the boost");
});

test("round two launches at seven and a half", () => {
  const game = loadGame(undefined, "raw").game;
  game.requestServe();
  game.tick(3000);
  game.state.ball.vx = 0;
  game.state.ball.vy = 0;
  game.state.roundMs = 59000;
  game.tick(1000);
  game.tick(3000);
  const second = Math.hypot(game.state.ball.vx, game.state.ball.vy);
  assert.ok(Math.abs(second - 7.5) < 0.001, "round two launches at 7.5, actual " + second);
  game.state.ball.vy = 0;
  game.state.ball.vx = second;
  game.state.ball.y = game.state.right.y + game.state.paddleH / 2;
  game.state.ball.x = game.state.right.x - game.state.ball.r - 1;
  game.tick(16);
  const saved = Math.hypot(game.state.ball.vx, game.state.ball.vy);
  assert.ok(Math.abs(saved - 7.68) < 0.001, "a save adds 0.18 to the round, actual " + saved);
  game.state.ball.vx = 0;
  game.state.ball.vy = 0;
  game.state.roundMs = 59000;
  game.tick(1000);
  game.tick(3000);
  const third = Math.hypot(game.state.ball.vx, game.state.ball.vy);
  assert.ok(Math.abs(third - 9) < 0.001, "round three launches at 9, actual " + third);
});

test("a scoring wall keeps its speed", () => {
  const game = loadGame(undefined, "raw").game;
  game.requestServe();
  game.tick(3000);
  game.state.ball.vy = 0;
  game.state.ball.vx = 6;
  game.state.ball.y = 20;
  game.state.right.y = 300;
  game.state.ball.x = game.state.court.w + 1;
  game.tick(16);
  const once = Math.hypot(game.state.ball.vx, game.state.ball.vy);
  assert.ok(Math.abs(once - 6) < 0.001, "one scoring wall keeps speed 6, actual " + once);
  assert.equal(game.state.left.punches, 1, "the wall still lands one punch");
  let speed = once;
  for (let n = 1; n < 5; n += 1) {
    game.state.ball.vy = 0;
    game.state.ball.vx = speed;
    game.state.ball.y = 20;
    game.state.right.y = 300;
    game.state.ball.x = game.state.court.w + 1;
    game.tick(16);
    speed = Math.hypot(game.state.ball.vx, game.state.ball.vy);
  }
  assert.ok(Math.abs(speed - 6) < 0.001, "five scoring walls stay at 6, actual " + speed);
  assert.equal(game.state.left.punches, 5, "five walls land five punches");
  const quiet = loadGame(undefined, "raw").game;
  quiet.requestServe();
  quiet.tick(3000);
  quiet.state.ball.x = quiet.state.court.w / 2;
  quiet.state.ball.y = quiet.state.ball.r;
  quiet.state.ball.vx = 0;
  quiet.state.ball.vy = -6;
  const before = Math.hypot(quiet.state.ball.vx, quiet.state.ball.vy);
  quiet.tick(16);
  assert.ok(Math.abs(Math.hypot(quiet.state.ball.vx, quiet.state.ball.vy) - before) < 0.001, "a normal wall adds no speed");
  assert.equal(quiet.state.left.punches, 0, "a normal wall scores nothing");
});

test("the release page hides the referee until the decision", () => {
  const html = loadGame().html;
  assert.equal(html.includes('#ring[data-decision="show"] #referee'), true, "the referee stays hidden until the decision");
  assert.equal(html.includes('#ring[data-decision="show"] #reach-line'), false, "the reach line is gone");
  assert.equal(html.includes('data-spirit="v2"'), true, "the v2 spirit is in the page");
  assert.equal(html.includes('#ring[data-decision="show"] #score-red'), true, "the empty result boxes stay hidden until the decision");
  assert.equal(html.includes("Round-start increase per round"), true, "the dev copy can label the round slider");
  assert.equal(html.includes('input.min = "0"'), true, "the save slider can reach zero");
});

test("the round clock sits in the painted header", () => {
  const html = loadGame().html;
  const floorAt = html.indexOf('id="ring-floor"');
  const clockAt = html.indexOf('id="fight-line"');
  const courtAt = html.indexOf('id="court"');
  assert.ok(clockAt > floorAt && clockAt < courtAt, "the clock is in the ring-floor header above the court, floor " + floorAt + " clock " + clockAt + " court " + courtAt);
  assert.equal(html.includes("#ring-floor #fight-line"), true, "the header slot styles the clock");
  const winnerAt = html.indexOf("#ring-winner {");
  const winnerEnd = html.indexOf("}", winnerAt);
  const winnerTop = html.indexOf("top: 46px;", winnerAt);
  assert.ok(winnerTop > winnerAt && winnerTop < winnerEnd, "the verdict starts below the clock slot");
});

test("a save gain of zero is allowed", () => {
  const dev = loadGame(memoryStorage(), "raw").game;
  dev.setReleaseSwitch(true);
  dev.setDev(true);
  dev.setDevGain(0);
  assert.equal(dev.state.devPct, 0, "a save gain of zero is allowed");
  dev.requestServe();
  dev.tick(3000);
  const earned = Math.hypot(dev.state.ball.vx, dev.state.ball.vy);
  dev.state.ball.vy = 0;
  dev.state.ball.vx = earned;
  dev.state.ball.y = dev.state.right.y + dev.state.paddleH / 2;
  dev.state.ball.x = dev.state.right.x - dev.state.ball.r - 1;
  dev.tick(16);
  const saved = Math.hypot(dev.state.ball.vx, dev.state.ball.vy);
  assert.ok(Math.abs(saved - earned) < 0.001, "zero gain adds no speed, actual " + saved);
  dev.setDevGain(10);
  dev.state.ball.y = 20;
  dev.state.ball.x = dev.state.court.w + 1;
  dev.state.ball.vx = saved;
  dev.state.ball.vy = 0;
  dev.tick(16);
  const punched = Math.hypot(dev.state.ball.vx, dev.state.ball.vy);
  assert.ok(Math.abs(punched - saved) < 0.001, "a wall keeps the speed before the pending save, actual " + punched);
  assert.equal(dev.state.pendingRate, 0.1, "a wall leaves the pending save gain, actual " + dev.state.pendingRate);
  dev.setDevRound(0);
  dev.state.ball.vx = 0;
  dev.state.ball.vy = 0;
  dev.state.roundMs = 59000;
  dev.tick(1000);
  dev.tick(3000);
  const flat = Math.hypot(dev.state.ball.vx, dev.state.ball.vy);
  assert.ok(Math.abs(flat - 6) < 0.001, "zero round increase keeps the next round at six, actual " + flat);
  dev.setDevRound(200);
  const held = Math.hypot(dev.state.ball.vx, dev.state.ball.vy);
  assert.ok(Math.abs(held - flat) < 0.001, "the round slider waits for the next launch");
  dev.state.ball.vx = 0;
  dev.state.ball.vy = 0;
  dev.state.roundMs = 59000;
  dev.tick(1000);
  dev.tick(3000);
  const last = Math.hypot(dev.state.ball.vx, dev.state.ball.vy);
  assert.ok(Math.abs(last - 30) < 0.001, "two hundred percent starts the last round at thirty, actual " + last);
  assert.equal(dev.state.history.length, 0, "the dev match is not stored yet");
});

function savePaddle(game, side) {
  const state = game.state;
  const earned = Math.hypot(state.ball.vx, state.ball.vy) || 6;
  state.ball.vy = 0;
  state.ball.vx = side === "right" ? Math.abs(earned) : -Math.abs(earned);
  if (side === "right") {
    state.ball.y = state.right.y + state.paddleH / 2;
    state.ball.x = state.right.x - state.ball.r - 1;
  } else {
    state.ball.y = state.left.y + state.paddleH / 2;
    state.ball.x = state.left.x + state.paddleW + state.ball.r + 1;
  }
  game.tick(16);
}

function spaceKey(target, repeat) {
  return {
    key: " ",
    code: "Space",
    repeat: !!repeat,
    defaulted: false,
    preventDefault() { this.defaulted = true; },
    target
  };
}

function finishRound(game) {
  game.state.ball.vx = 0;
  game.state.ball.vy = 0;
  game.state.roundMs = 59000;
  game.tick(1000);
  game.tick(3000);
}

test("guard spends on a miss and returns on three blocks", () => {
  const game = loadGame(undefined, "raw").game;
  assert.equal(game.state.left.guard, 3, "red starts with three guard, actual " + game.state.left.guard);
  assert.equal(game.state.right.guard, 3, "blue starts with three guard, actual " + game.state.right.guard);
  game.requestServe();
  game.tick(3000);
  savePaddle(game, "right");
  assert.equal(game.state.lastPunch, null, "a block does not land a punch event");
  assert.equal(game.state.right.streak, 1, "one block starts the streak");
  assert.equal(game.state.right.guard, 3, "one block does not change guard");
  assert.equal(game.state.left.punches + game.state.right.punches, 0, "a block scores no punch");
  savePaddle(game, "right");
  savePaddle(game, "right");
  assert.equal(game.state.right.guard, 3, "three blocks at full guard stay at three");
  assert.equal(game.state.right.streak, 0, "the third block clears the streak");
  const attacks = [];
  for (let n = 0; n < 4; n += 1) {
    placeMiss(game);
    game.tick(16);
    attacks.push(game.state.lastPunch.attack);
  }
  assert.deepEqual(attacks, ["jab", "jab", "jab", "uppercut"], "four misses are three jabs then an uppercut");
  assert.equal(game.state.right.guard, 0, "blue guard is empty");
  assert.equal(game.state.left.guard, 3, "red guard is unchanged");
  assert.equal(game.state.left.punches, 4, "each miss scores one punch");
  assert.equal(game.state.lastPunch.type, "punch", "the event type is punch");
  assert.equal(game.state.lastPunch.attacker, "left", "red is the attacker on a right-wall miss");
  assert.equal(game.state.lastPunch.defender, "right", "blue is the defender on a right-wall miss");
  placeMiss(game);
  game.tick(16);
  assert.equal(game.state.lastPunch.attack, "uppercut", "zero guard stays an uppercut");
  assert.equal(game.state.right.guard, 0, "an uppercut does not go below zero");
  savePaddle(game, "right");
  savePaddle(game, "right");
  assert.equal(game.state.right.streak, 2, "two blocks are a partial streak");
  assert.equal(game.state.right.guard, 0, "two blocks do not restore guard");
  placeMiss(game);
  game.tick(16);
  assert.equal(game.state.right.streak, 0, "the miss clears the partial streak");
  assert.equal(game.state.lastPunch.attack, "uppercut", "the cancelled recovery is still an uppercut");
  assert.equal(game.state.left.guard, 3, "red still has full guard");
  savePaddle(game, "right");
  savePaddle(game, "right");
  savePaddle(game, "right");
  assert.equal(game.state.right.guard, 1, "three blocks restore one guard");
  assert.equal(game.state.right.streak, 0, "the restoring set clears the streak");
  placeMiss(game);
  game.tick(16);
  assert.equal(game.state.lastPunch.attack, "jab", "the restored point is a jab");
  assert.equal(game.state.right.guard, 0, "the jab spends the restored point");

  const other = loadGame(undefined, "raw").game;
  assert.equal(other.state.right.guard, 3, "the mirror starts blue at three, actual " + other.state.right.guard);
  other.requestServe();
  other.tick(3000);
  const blueAttacks = [];
  for (let n = 0; n < 4; n += 1) {
    placeLeftMiss(other);
    other.tick(16);
    blueAttacks.push(other.state.lastPunch.attack);
  }
  assert.deepEqual(blueAttacks, ["jab", "jab", "jab", "uppercut"], "the left wall mirrors the four misses");
  assert.equal(other.state.left.guard, 0, "red guard is empty");
  assert.equal(other.state.right.guard, 3, "blue guard stays full");
  assert.equal(other.state.lastPunch.attacker, "right", "blue is the attacker on a left-wall miss");
  assert.equal(other.state.lastPunch.defender, "left", "red is the defender on a left-wall miss");
  assert.equal(other.state.right.punches, 4, "each left-wall miss scores one punch");
  other.state.left.streak = 2;
  savePaddle(other, "right");
  assert.equal(other.state.left.streak, 2, "the other boxer's save leaves the streak");
  assert.equal(other.state.left.guard, 0, "the other boxer's save leaves the guard");
  other.state.ball.x = other.state.court.w / 2;
  other.state.ball.y = other.state.ball.r;
  other.state.ball.vx = 0;
  other.state.ball.vy = -6;
  other.tick(16);
  assert.equal(other.state.left.guard, 0, "a normal wall does not spend guard");
  assert.equal(other.state.left.streak, 2, "a normal wall leaves the streak");
  assert.equal(other.state.right.punches, 4, "a normal wall scores nothing");
});

test("guard carries across rounds and resets on rematch", () => {
  const game = loadGame(undefined, "raw").game;
  assert.equal(game.state.left.guard, 3, "red opens at three, actual " + game.state.left.guard);
  game.requestServe();
  game.tick(3000);
  placeMiss(game);
  game.tick(16);
  placeMiss(game);
  game.tick(16);
  savePaddle(game, "right");
  savePaddle(game, "right");
  assert.equal(game.state.right.guard, 1, "two misses leave one guard");
  assert.equal(game.state.right.streak, 2, "two saves leave a streak of two");
  const misses = game.state.roundMisses.slice();
  finishRound(game);
  assert.equal(game.state.phase, "play", "the next round starts");
  assert.equal(game.state.round, 2, "play is in round two");
  assert.equal(game.state.right.guard, 1, "guard carries across the round");
  assert.equal(game.state.right.streak, 2, "an unfinished streak carries");
  assert.deepEqual(game.state.roundMisses, misses, "a round break keeps the miss counts");
  savePaddle(game, "right");
  assert.equal(game.state.right.guard, 2, "the carried streak finishes in the next round");
  assert.equal(game.state.right.streak, 0, "the finished set clears the streak");
  assert.equal(game.state.roundSaves[1], 1, "the later save counts in round two");
  runOut(game);
  assert.equal(game.state.phase, "won", "the match can still end");
  game.rematch();
  assert.equal(game.state.phase, "ready", "rematch returns to ready");
  assert.equal(game.state.left.guard, 3, "rematch restores red guard");
  assert.equal(game.state.right.guard, 3, "rematch restores blue guard");
  assert.equal(game.state.left.streak, 0, "rematch clears red streak");
  assert.equal(game.state.right.streak, 0, "rematch clears blue streak");
  assert.equal(game.state.left.punches, 0, "rematch clears punches");
  assert.deepEqual(game.state.roundMisses, [0, 0, 0], "rematch clears the miss counts");
  assert.equal(game.state.round, 1, "rematch returns to round one");
  assert.equal(game.roundLine(), "Round 1. 60.0 s", "rematch shows 60.0 s");
});

test("space after the decision returns to ready", () => {
  const red = loadGame(undefined, "raw").game;
  red.requestServe();
  red.tick(3000);
  placeMiss(red);
  red.tick(16);
  runOut(red);
  assert.equal(red.state.phase, "won", "the match ends before the space check");
  red.press("Space", true);
  assert.equal(red.state.phase, "ready", "space after a red win returns to ready, actual " + red.state.phase);
  assert.equal(red.state.round, 1, "space returns to round one");
  assert.equal(red.roundLine(), "Round 1. 60.0 s", "space shows 60.0 s");
  assert.equal(red.state.left.punches, 0, "space clears red punches");
  assert.equal(red.state.right.punches, 0, "space clears blue punches");
  assert.equal(red.state.left.guard, 3, "space restores red guard");
  assert.equal(red.state.right.guard, 3, "space restores blue guard");
  red.press("Space", true);
  assert.equal(red.state.phase, "ready", "a held space does not also serve");
  red.press("Space", false);
  red.press("Space", true);
  assert.equal(red.state.phase, "countdown", "a released space can serve");

  const blue = loadGame(undefined, "raw").game;
  blue.requestServe();
  blue.tick(3000);
  placeLeftMiss(blue);
  blue.tick(16);
  runOut(blue);
  blue.press("Space", true);
  assert.equal(blue.state.phase, "ready", "space after a blue win returns to ready, actual " + blue.state.phase);
  assert.equal(blue.state.right.punches, 0, "space clears the blue win");

  const draw = loadGame(undefined, "raw").game;
  runOut(draw);
  assert.equal(draw.state.winner, "draw", "a scoreless match is a draw");
  draw.press("Space", true);
  assert.equal(draw.state.phase, "ready", "space after a draw returns to ready, actual " + draw.state.phase);
  assert.equal(draw.state.left.guard, 3, "a draw restores red guard");
  assert.equal(draw.state.right.guard, 3, "a draw restores blue guard");
  draw.press("Space", false);

  const live = loadGame(undefined, "raw").game;
  live.requestServe();
  live.tick(3000);
  live.press("Space", true);
  assert.equal(live.state.phase, "play", "space during play does not reset the match");
  assert.equal(live.state.round, 1, "space during play stays in the round");

  const mouse = loadGame(undefined, "raw").game;
  runOut(mouse);
  mouse.rematch();
  assert.equal(mouse.state.phase, "ready", "the mouse rematch returns to ready");
  mouse.press("Space", true);
  assert.equal(mouse.state.phase, "countdown", "the mouse rematch leaves the next space free");

  const focused = loadGame(undefined, "raw").game;
  focused.requestServe();
  focused.tick(3000);
  placeMiss(focused);
  focused.tick(16);
  runOut(focused);
  const down = spaceKey({ tagName: "BUTTON", id: "serve" }, false);
  focused.onKeyDown(down);
  assert.equal(focused.state.phase, "ready", "space on a focused Serve returns to ready, actual " + focused.state.phase);
  assert.equal(down.defaulted, true, "that space does not also click Serve");
  const repeat = spaceKey({ tagName: "BUTTON", id: "serve" }, true);
  focused.onKeyDown(repeat);
  assert.equal(focused.state.phase, "ready", "a repeated space does not serve");
  focused.onKeyUp(spaceKey({ tagName: "BUTTON", id: "serve" }, false));
  const next = spaceKey({ tagName: "BUTTON", id: "serve" }, false);
  focused.onKeyDown(next);
  assert.equal(focused.state.phase, "ready", "Serve keeps the click for the next space");
  assert.equal(next.defaulted, false, "the released space can reach the Serve button");
  focused.requestServe();
  assert.equal(focused.state.phase, "countdown", "the Serve button still starts the count");

  const field = loadGame(undefined, "raw").game;
  runOut(field);
  const typed = spaceKey({ tagName: "INPUT", id: "tune" }, false);
  field.onKeyDown(typed);
  assert.equal(field.state.phase, "won", "a settings field keeps its space key");
  const otherButton = spaceKey({ tagName: "BUTTON", id: "mute" }, false);
  field.onKeyDown(otherButton);
  assert.equal(field.state.phase, "won", "another button keeps its space key");
});

test("the pace block feeds launches and the dev cap", () => {
  const html = loadGame().html;
  assert.equal(html.includes("CLASSIC_PACE"), true, "the tuning block is named");
  assert.equal(html.includes("Max ball speed"), true, "dev mode can label the max speed slider");
  assert.equal(html.includes("A back-wall punch adds twice the save gain"), false, "the wall gain sentence is gone");
  const release = loadGame(undefined, "raw").game;
  release.setDevMax(100);
  assert.equal(release.state.devMaxPct, 1000, "release ignores the max slider, actual " + release.state.devMaxPct);
  release.requestServe();
  release.tick(3000);
  const first = Math.hypot(release.state.ball.vx, release.state.ball.vy);
  assert.ok(Math.abs(first - 6) < 0.001, "round one launches at 6, actual " + first);
  release.state.ball.x = 400;
  release.state.ball.y = 225;
  release.state.ball.vx = 40;
  release.state.ball.vy = 0;
  release.tick(16);
  assert.ok(Math.abs(Math.hypot(release.state.ball.vx, release.state.ball.vy) - 40) < 0.001, "release has no speed cap, actual " + Math.hypot(release.state.ball.vx, release.state.ball.vy));

  const dev = loadGame(memoryStorage(), "raw").game;
  dev.setReleaseSwitch(true);
  dev.setDev(true);
  assert.equal(dev.state.devRoundPct, 25, "the comparison setting is plus 25, actual " + dev.state.devRoundPct);
  assert.equal(dev.state.devMaxPct, 1000, "the cap starts at 1000 percent");
  assert.equal(dev.pacePercents(), "100%, 125%, 150%", "the readout percents come from the block");
  dev.requestServe();
  dev.tick(3000);
  assert.match(dev.devPaceLine(), /Speed 6\. Cap 60 \(1000%\)\. Launches 6, 7\.5, 9\. Saves 0, 0, 0\. Misses 0, 0, 0\./, "the dev line shows speed, cap, launches, saves, and misses");
  dev.state.ball.vx = 0;
  dev.state.ball.vy = 0;
  dev.setDevRound(50);
  dev.tick(16);
  assert.equal(Math.hypot(dev.state.ball.vx, dev.state.ball.vy), 0, "the round slider does not boost the live ball");
  assert.equal(dev.pacePercents(), "100%, 150%, 200%", "another round setting is an override");
  finishRound(dev);
  const overrideTwo = Math.hypot(dev.state.ball.vx, dev.state.ball.vy);
  assert.ok(Math.abs(overrideTwo - 9) < 0.001, "an override of 50 launches round two at 9, actual " + overrideTwo);
  dev.setReleaseSwitch(false);
  assert.equal(dev.state.devRoundPct, 25, "turning the build off restores the comparison setting");
  assert.equal(dev.state.devMaxPct, 1000, "turning the build off restores the open cap");

  const stored = memoryStorage();
  stored.setItem("paddle-rally-dev-v1", JSON.stringify({ on: true, pct: 3, roundPct: 25, maxPct: 140 }));
  const loaded = loadGame(stored, "raw").game;
  loaded.setReleaseSwitch(true);
  assert.equal(loaded.state.devOn, true, "a stored dev preference can open dev mode");
  assert.equal(loaded.state.devMaxPct, 140, "a stored cap loads, actual " + loaded.state.devMaxPct);
  assert.match(loaded.devPaceLine(), /Cap 8\.4 \(140%\)\. Launches 6, 7\.5, 8\.4\./, "the loaded cap shows the effective launches");

  const capped = loadGame(memoryStorage(), "raw").game;
  capped.setReleaseSwitch(true);
  capped.setDev(true);
  capped.setDevMax(100);
  assert.equal(capped.state.devMaxPct, 100, "the max slider can sit at 100 percent");
  capped.requestServe();
  capped.tick(3000);
  finishRound(capped);
  finishRound(capped);
  const third = Math.hypot(capped.state.ball.vx, capped.state.ball.vy);
  assert.ok(Math.abs(third - 6) < 0.001, "a cap of 6 holds the round-three launch, actual " + third);
  assert.match(capped.devPaceLine(), /Cap 6 \(100%\)\. Launches 6, 6, 6\./, "the readout shows the capped launches");
  capped.state.ball.x = 400;
  capped.state.ball.y = 225;
  capped.state.ball.vx = 12;
  capped.state.ball.vy = 5;
  capped.tick(16);
  const clamped = Math.hypot(capped.state.ball.vx, capped.state.ball.vy);
  assert.ok(Math.abs(clamped - 6) < 0.001, "the next update clamps to the cap, actual " + clamped);
  assert.ok(capped.state.ball.vx > 0 && capped.state.ball.vy > 0, "the clamp keeps the direction");
  assert.ok(Math.abs(capped.state.ball.vx / capped.state.ball.vy - 12 / 5) < 0.001, "the clamp keeps the same slope");
  const raisedFrom = Math.hypot(capped.state.ball.vx, capped.state.ball.vy);
  capped.setDevMax(1000);
  capped.state.ball.x = 400;
  capped.state.ball.y = 225;
  capped.tick(16);
  assert.ok(Math.abs(Math.hypot(capped.state.ball.vx, capped.state.ball.vy) - raisedFrom) < 0.001, "raising the cap does not add speed");
  capped.setDevMax(100);
  capped.setDevGain(10);
  capped.state.ball.vy = 0;
  capped.state.ball.vx = 6;
  capped.state.ball.y = capped.state.right.y + capped.state.paddleH / 2;
  capped.state.ball.x = capped.state.right.x - capped.state.ball.r - 1;
  capped.tick(16);
  const saved = Math.hypot(capped.state.ball.vx, capped.state.ball.vy);
  assert.ok(Math.abs(saved - 6) < 0.001, "a save stops at the cap, actual " + saved);
  assert.ok(capped.state.ball.vx < 0, "the save still sends the ball back");

  const tally = loadGame(memoryStorage(), "raw").game;
  tally.setReleaseSwitch(true);
  tally.setDev(true);
  tally.requestServe();
  tally.tick(3000);
  placeMiss(tally);
  tally.tick(16);
  savePaddle(tally, "left");
  assert.match(tally.devPaceLine(), /Saves 1, 0, 0\. Misses 1, 0, 0\./, "round one records the save and the miss");
  finishRound(tally);
  placeLeftMiss(tally);
  tally.tick(16);
  assert.match(tally.devPaceLine(), /Saves 1, 0, 0\. Misses 1, 1, 0\./, "round two records its own miss");
});

function namedWinner(text) {
  return /Red wins|Blue wins|Draw/.test(text);
}

function reachLift(game) {
  let steps = 0;
  while (game.state.ringPhase !== "lift" && steps < 80) {
    game.tick(16);
    steps += 1;
  }
  return game.state.ringPhase === "lift";
}

test("poses, spirit, and cues follow the match", () => {
  const html = loadGame().html;
  assert.equal(html.includes('data-spirit="v2"'), true, "the v2 spirit is in the page");
  assert.equal(html.includes("data-spirit-sha=\"c5643024e11dff846999b2ad1ba6d770bf3e82b23a2d0ff7d8fdb1d20154b54e\""), true, "the spirit hash is the approved v2 file");
  assert.equal(html.includes("data-pose-pin=\"c4f2a47a54a11002ea318c60dd1576908caec39a\""), true, "the pose pin is the checked animation");
  assert.equal(html.includes("data-sound-pin=\"120dd54e5dd41aac8ac677aded4130e0bfaf421b\""), true, "the sound pin is the checked cue page");
  assert.equal(html.includes("freq: 988"), true, "match start keeps the checked ding");
  assert.equal(html.includes("freq: 1400"), true, "a block keeps the checked snap");
  assert.equal(html.includes("freq: 98"), true, "a punch keeps the checked thud");
  assert.equal(html.includes("freq: 523.25"), true, "the winner keeps the checked stinger");
  assert.equal(html.includes("function cleanFlecks"), true, "pose drawing can drop cutout specks");
  assert.equal(html.includes("--spirit-y: -2px"), true, "the hover moves two pixels");
  assert.equal(html.includes("spirit-hover 3s"), true, "the hover cycle is three seconds");
  assert.equal(html.includes('data-guard-feet="863"'), true, "the planted feet row is recorded");
  assert.equal(/https?:\/\//.test(html), false, "the page stays offline");

  const specks = new Uint8ClampedArray(16);
  specks[3] = 255;
  loadGame().game.cleanFlecks(specks, 2, 2);
  assert.equal(specks[3], 0, "a lone speck is cleared");
  const body = new Uint8ClampedArray(20 * 4);
  for (let i = 0; i < 20; i += 1) body[i * 4 + 3] = 255;
  loadGame().game.cleanFlecks(body, 20, 1);
  assert.equal(body[3], 255, "a connected arm stays");

  const game = loadGame(undefined, "raw").game;
  game.requestServe();
  game.tick(3000);
  const launchSpeed = Math.hypot(game.state.ball.vx, game.state.ball.vy);
  assert.ok(Math.abs(launchSpeed - 6) < 0.001, "round one still launches at 6, actual " + launchSpeed);
  assert.equal(game.state.lastSound, "match-start", "the first launch plays the match start");
  game.tick(400);
  assert.equal(game.state.soundStarts, 1, "later frames do not replay the match start");
  savePaddle(game, "right");
  assert.equal(game.state.lastPunch, null, "a block does not become a punch");
  assert.equal(game.state.lastSound, "paddle-block", "a block plays the block cue");
  assert.equal(game.state.soundStarts, 2, "the block adds one cue");
  const blocked = Math.hypot(game.state.ball.vx, game.state.ball.vy);
  assert.ok(Math.abs(blocked - 6.18) < 0.001, "the block still adds 0.18, actual " + blocked);
  placeMiss(game);
  game.tick(16);
  assert.equal(game.state.ringRedPose, "jab", "the first miss is a jab");
  assert.equal(game.state.ringRedFrame, "jab-mid", "the jab starts on the moving glove");
  assert.equal(game.state.ringBluePose, "grimace", "the defender grimaces");
  assert.equal(game.state.ringBlueFrame, "hit-light", "the grimace starts on the light recoil");
  assert.equal(game.state.ringRedFeet, 863, "the jab keeps the feet planted");
  assert.equal(game.state.lastSound, "punch-landed", "the scoring wall plays the punch cue");
  game.tick(140);
  assert.equal(game.state.ringRedFrame, "jab-mid", "140 ms is still the jab preparation");
  assert.equal(game.state.ringBlueFrame, "hit-light", "140 ms is still the light recoil");
  game.tick(140);
  assert.equal(game.state.ringRedFrame, "jab-hit", "the jab reaches the checked contact");
  assert.equal(game.state.ringRedAnchorX, 596, "the jab contact is the checked glove point");
  assert.equal(game.state.ringRedAnchorY, 429, "the jab contact height is the checked point");
  assert.equal(game.state.ringBlueFrame, "hit", "the strong recoil lands on the jab contact");
  assert.equal(game.state.soundStarts, 3, "the contact frame does not add a cue");
  const quiet = game.state.soundStarts;
  game.state.ball.x = game.state.court.w / 2;
  game.state.ball.y = game.state.ball.r;
  game.state.ball.vx = 0;
  game.state.ball.vy = -6;
  game.tick(16);
  assert.equal(game.state.soundStarts, quiet, "a normal wall stays silent");

  for (let n = 0; n < 3; n += 1) {
    placeMiss(game);
    game.tick(16);
  }
  assert.equal(game.state.lastPunch.attack, "uppercut", "the fourth miss is an uppercut");
  assert.equal(game.state.ringRedPose, "uppercut", "the uppercut uses the uppercut pose");
  assert.equal(game.state.ringRedFrame, "upper-dip", "the uppercut starts at the dip");
  assert.equal(game.state.left.punches, 4, "the poses do not add punches");
  game.tick(200);
  assert.equal(game.state.ringRedFrame, "upper-dip", "200 ms is still the uppercut dip");
  assert.equal(game.state.ringBlueFrame, "hit-light", "200 ms is still the light uppercut recoil");
  game.tick(200);
  assert.equal(game.state.ringRedFrame, "upper-hit", "the uppercut reaches the checked contact");
  assert.equal(game.state.ringRedAnchorX, 486, "the uppercut contact is the checked glove point");
  assert.equal(game.state.ringRedAnchorY, 222, "the uppercut contact height is the checked point");
  assert.equal(game.state.ringBlueFrame, "hit", "the strong recoil lands on the uppercut contact");

  game.state.ball.vx = 0;
  game.state.ball.vy = 0;
  game.state.roundMs = 59000;
  game.tick(1000);
  game.tick(3000);
  const second = Math.hypot(game.state.ball.vx, game.state.ball.vy);
  assert.ok(Math.abs(second - 7.5) < 0.001, "round two still launches at 7.5, actual " + second);
  game.state.ball.vx = 0;
  game.state.ball.vy = 0;
  game.state.roundMs = 59000;
  game.tick(1000);
  game.tick(3000);
  const third = Math.hypot(game.state.ball.vx, game.state.ball.vy);
  assert.ok(Math.abs(third - 9) < 0.001, "round three still launches at 9, actual " + third);
  game.state.ball.vx = 0;
  game.state.ball.vy = 0;
  game.state.roundMs = 59000;
  game.tick(1000);
  assert.equal(game.state.phase, "won", "the third horn ends the match");
  assert.equal(reachLift(game), true, "the spirit lift starts before the winner words");
  assert.equal(game.state.ringWinner, "", "the winner words wait during the lift");
  assert.equal(game.state.spiritPose, "reach", "the spirit reaches before the raise");
  assert.equal(game.state.ringRedFrame, "victory-prep", "the lift starts in the victory preparation");
  game.tick(200);
  assert.equal(game.state.ringLift, "contact", "200 ms is still the reach");
  assert.equal(game.state.ringWinner, "", "the winner words still wait at 200 ms");
  assert.equal(game.state.winnerParts, 0, "the winner cue waits for the lift picture");
  game.setMuted(true);
  game.setMuted(false);
  flushRing(game);
  assert.equal(game.state.ringWinner, "Red wins", "the words still arrive after a cancelled cue");
  assert.equal(game.state.winnerParts, 0, "unmute does not restore the cancelled winner cue");
  assert.equal(game.state.ringReferee, "lift-red", "red still gets the lift");
  assert.equal(game.state.ringLift, "raised", "the winning glove is up");
  assert.equal(game.state.ringRedFeet, 863, "the victory keeps the feet planted");
  assert.equal(game.state.ringRedAnchorX, 486, "the raised glove uses the checked anchor");
  assert.equal(game.state.ringRedAnchorY, 169, "the raised glove sits on the painted hand");
  assert.equal(game.state.ringRedFrame, "victory", "the winner holds the victory pose");
  assert.equal(game.state.ringRedPose, "victory", "the winner holds the victory pose");

  const again = loadGame(undefined, "raw").game;
  again.requestServe();
  again.tick(3000);
  placeLeftMiss(again);
  again.tick(16);
  again.state.ball.vx = 0;
  again.state.ball.vy = 0;
  runOut(again);
  assert.equal(reachLift(again), true, "the blue lift starts before the words");
  flushRing(again);
  assert.equal(again.state.ringWinner, "Blue wins", "blue gets the words after the lift");
  assert.equal(again.state.winnerParts, 5, "one blue lift plays the five winner parts");
  assert.equal(again.state.ringReferee, "lift-blue", "the spirit lifts blue");
  assert.equal(again.state.ringBlueFeet, 863, "blue's feet stay planted");
  assert.equal(again.state.ringBlueAnchorX, 164, "blue uses its own inside-glove anchor");
  assert.equal(again.state.ringBlueAnchorY, 181, "blue's raised glove is the painted hand");
  assert.equal(again.state.ringBlueFrame, "victory", "blue holds the victory pose");
  const parts = again.state.winnerParts;
  again.tick(400);
  assert.equal(again.state.winnerParts, parts, "the held result does not replay the winner");
  again.rematch();
  assert.equal(again.state.phase, "ready", "rematch returns to ready");
  assert.equal(again.state.ringRedPose, "idle", "rematch clears the red pose");
  assert.equal(again.state.ringBluePose, "idle", "rematch clears the blue pose");
  assert.equal(again.state.ringReferee, "idle", "rematch clears the spirit pose");
  assert.equal(again.state.lastSound, "", "rematch clears the last cue");

  const drawn = loadGame(undefined, "raw").game;
  drawn.requestServe();
  drawn.tick(3000);
  drawn.state.ball.vx = 0;
  drawn.state.ball.vy = 0;
  runOut(drawn);
  flushRing(drawn);
  assert.equal(drawn.state.ringWinner, "Draw", "a draw stays a draw");
  assert.equal(drawn.state.ringReferee, "idle", "a draw does not lift");
  assert.equal(drawn.state.ringLift, "down", "a draw keeps both gloves down");
  assert.equal(drawn.state.winnerParts, 0, "a draw plays no winner cue");
  assert.equal(drawn.state.spiritPose, "neutral", "a draw keeps the spirit neutral");

  const reduced = loadGame(undefined, "raw").game;
  reduced.setReduced(true);
  reduced.requestServe();
  reduced.tick(3000);
  placeMiss(reduced);
  reduced.tick(16);
  assert.equal(reduced.state.ringRedFrame, "jab-hit", "reduced motion snaps to the jab contact");
  assert.equal(reduced.state.ringBlueFrame, "hit", "reduced motion snaps to the grimace");
  reduced.state.ball.vx = 0;
  reduced.state.ball.vy = 0;
  runOut(reduced);
  reduced.tick(16);
  assert.equal(reduced.state.ringWinner, "Red wins", "reduced motion still names the winner");
  flushRing(reduced);
  assert.equal(reduced.state.winnerParts, 5, "reduced motion plays the winner when the snap finishes");
  assert.equal(reduced.state.ringRedFeet, 863, "reduced motion keeps the feet planted");
});

test("the court border stays on the gameplay canvas", () => {
  const html = loadGame().html;
  assert.equal(
    /canvas \{\r?\n    display: block;\r?\n    width: 100%;\r?\n    height: auto;\r?\n    background: #123056;\r?\n    border: 4px solid #2ec4b6;\r?\n  \}/.test(html),
    false,
    "the court border is not a rule for every canvas"
  );
  assert.match(html, /#court \{\r?\n    background: #123056;\r?\n    border: 4px solid #2ec4b6;\r?\n  \}/, "the gameplay court keeps its fill and border");
  assert.match(html, /#ring \.pose-canvas \{[^}]*background: transparent;[^}]*border: 0;/, "pose layers stay transparent and borderless");
  const width = 15;
  const height = 10;
  const fleck = new Uint8ClampedArray(width * height * 4);
  for (let x = 0; x < width; x += 1) fleck[x * 4 + 3] = 255;
  for (let y = 1; y < height; y += 1) fleck[(y * width) * 4 + 3] = 255;
  loadGame().game.cleanFlecks(fleck, width, height);
  assert.equal(fleck[3], 0, "a sparse cutout fleck is cleared");
  const arm = new Uint8ClampedArray(20 * 4);
  for (let i = 0; i < 20; i += 1) arm[i * 4 + 3] = 255;
  loadGame().game.cleanFlecks(arm, 20, 1);
  assert.equal(arm[3], 255, "a connected arm stays");
});

test("a stopped ball at the horn adds no punch", () => {
  function stopped(side) {
    const game = loadGame(undefined, "raw").game;
    game.requestServe();
    game.tick(3000);
    if (side === "right") placeMiss(game);
    else placeLeftMiss(game);
    game.tick(16);
    const scorer = side === "right" ? game.state.left : game.state.right;
    const defender = side === "right" ? game.state.right : game.state.left;
    assert.equal(scorer.punches, 1, side + " scores the real hit once");
    assert.equal(game.state.punchEvents, 1, side + " records one punch event");
    const guard = defender.guard;
    const sounds = game.state.soundStarts;
    const traced = game.ringTrace().length;
    game.state.ball.vx = 0;
    game.state.ball.vy = 0;
    runOut(game);
    assert.equal(game.state.phase, "won", side + " reaches the final horn");
    assert.equal(game.state.punchEvents, 1, "a stopped ball at the horn adds no punch");
    assert.equal(scorer.punches, 1, "the horn does not change the score");
    assert.equal(defender.guard, guard, "the horn does not change guard");
    assert.equal(game.state.soundStarts, sounds, "the horn adds no punch cue");
    assert.equal(game.ringTrace().slice(traced).some((item) => item.name === "punch"), false, "the horn adds no punch pose");
    assert.equal(reachLift(game), true, "the spirit lift still starts");
    flushRing(game);
    const winner = side === "right" ? "Red wins" : "Blue wins";
    assert.equal(game.state.ringWinner, winner, "the winner words still follow the lift");
    assert.equal(game.state.punchEvents, 1, "the result sequence adds no punch");
    return game;
  }
  const red = stopped("right");
  assert.equal(red.state.winnerParts, 5, "the delayed winner cue still plays");
  stopped("left");

  const early = openBoxing(3);
  placeTwelve(early, "right", 16, 40);
  early.tick(16);
  assert.equal(early.state.left.punches, 1, "a real hit just before the horn scores once");
  assert.equal(early.state.punchEvents, 1, "that hit adds one punch event");
  assert.equal(early.state.right.punches, 0, "the other corner stays at zero");
  assert.equal(early.state.phase, "won", "the horn still ends the match");
  assert.equal(early.state.lastSound, "punch-landed", "that hit keeps its one punch cue");
  flushRing(early);
  assert.equal(early.state.ringWinner, "Red wins", "the early hit still reaches the winner words");
  assert.equal(early.state.punchEvents, 1, "the horn does not add a second punch");
});

function decodePng(buf) {
  const zlib = require("node:zlib");
  let off = 8;
  let width = 0;
  let height = 0;
  const idat = [];
  while (off < buf.length) {
    const len = buf.readUInt32BE(off);
    off += 4;
    const type = buf.toString("ascii", off, off + 4);
    off += 4;
    const data = buf.subarray(off, off + len);
    off += len;
    off += 4;
    if (type === "IHDR") {
      width = data.readUInt32BE(0);
      height = data.readUInt32BE(4);
    } else if (type === "IDAT") idat.push(data);
    else if (type === "IEND") break;
  }
  const raw = zlib.inflateSync(Buffer.concat(idat));
  const bpp = 4;
  const stride = width * bpp;
  const out = Buffer.alloc(width * height * 4);
  let prev = Buffer.alloc(stride);
  let pos = 0;
  function paeth(a, b, c) {
    const p = a + b - c;
    const pa = Math.abs(p - a);
    const pb = Math.abs(p - b);
    const pc = Math.abs(p - c);
    if (pa <= pb && pa <= pc) return a;
    if (pb <= pc) return b;
    return c;
  }
  for (let y = 0; y < height; y += 1) {
    const filter = raw[pos];
    pos += 1;
    const row = Buffer.alloc(stride);
    for (let x = 0; x < stride; x += 1) {
      const left = x >= bpp ? row[x - bpp] : 0;
      const up = prev[x];
      const ul = x >= bpp ? prev[x - bpp] : 0;
      const v = raw[pos];
      pos += 1;
      if (filter === 0) row[x] = v;
      else if (filter === 1) row[x] = (v + left) & 255;
      else if (filter === 2) row[x] = (v + up) & 255;
      else if (filter === 3) row[x] = (v + ((left + up) >> 1)) & 255;
      else row[x] = (v + paeth(left, up, ul)) & 255;
    }
    prev = row;
    row.copy(out, y * stride);
  }
  return { width, height, data: out };
}

function victoryImage(html) {
  const key = '"victory":"data:image/png;base64,';
  const start = html.indexOf(key);
  assert.ok(start >= 0, "the victory frame is in the page");
  const b64start = start + key.length;
  const b64end = html.indexOf('"', b64start);
  return decodePng(Buffer.from(html.slice(b64start, b64end), "base64"));
}

test("the victory pose keeps a clear surround and a connected arm", () => {
  const html = loadGame().html;
  const img = victoryImage(html);
  assert.equal(img.width, 960, "the victory frame keeps its width");
  assert.equal(img.height, 1047, "the victory frame keeps its height");
  assert.equal(img.data[3], 0, "the victory corner stays clear");
  assert.equal(img.data[(400 * img.width + 20) * 4 + 3], 0, "the court can show through the side margin");
  const glove = (329 * img.width + 626) * 4;
  assert.ok(img.data[glove + 3] >= 200 && img.data[glove] > 160 && img.data[glove + 2] < 80, "the raised glove stays painted");
  const seen = new Uint8Array(img.width * img.height);
  const stack = [329 * img.width + 626];
  seen[stack[0]] = 1;
  let feet = false;
  while (stack.length) {
    const cur = stack.pop();
    const y = (cur / img.width) | 0;
    if (y >= 1000) feet = true;
    const x = cur % img.width;
    for (let k = 0; k < 4; k += 1) {
      const nx = x + (k === 0 ? 1 : k === 1 ? -1 : 0);
      const ny = y + (k === 2 ? 1 : k === 3 ? -1 : 0);
      if (nx < 0 || ny < 0 || nx >= img.width || ny >= img.height) continue;
      const ni = ny * img.width + nx;
      if (seen[ni] || img.data[ni * 4 + 3] < 40) continue;
      seen[ni] = 1;
      stack.push(ni);
    }
  }
  assert.equal(feet, true, "the arm still reaches the planted feet");
  assert.match(html, /#court \{\r?\n    background: #123056;\r?\n    border: 4px solid #2ec4b6;\r?\n  \}/, "the gameplay court keeps its fill and border");
  assert.match(html, /#ring \.pose-canvas \{[^}]*background: transparent;[^}]*border: 0;/, "pose layers stay transparent and borderless");
  assert.equal(html.includes("function bellThenDecision"), true, "the horn still schedules the decision");
  assert.equal(html.includes("var DEV_BUILD = false;"), true, "the release build stays off");
  assert.equal(html.includes("data-guard-feet=\"863\""), true, "the planted feet row stays recorded");
  assert.equal(html.includes("data-sound-pin=\"120dd54e5dd41aac8ac677aded4130e0bfaf421b\""), true, "the sound pin stays");
});

function frameImage(html, variable, name) {
  const at = html.indexOf("var " + variable + " = ");
  assert.ok(at >= 0, variable + " is in the page");
  const mark = '"' + name + '":"data:image/png;base64,';
  const start = html.indexOf(mark, at);
  assert.ok(start >= 0, name + " is in " + variable);
  const b64start = start + mark.length;
  const b64end = html.indexOf('"', b64start);
  return decodePng(Buffer.from(html.slice(b64start, b64end), "base64"));
}

test("the jab contact waits until the longer beat", () => {
  const game = loadGame(undefined, "raw").game;
  game.requestServe();
  game.tick(3000);
  placeMiss(game);
  game.tick(16);
  assert.equal(game.state.ringRedFrame, "jab-mid", "the jab starts in preparation");
  game.tick(140);
  assert.equal(game.state.ringRedFrame, "jab-mid", "140 ms is still the jab preparation");
  game.tick(140);
  assert.equal(game.state.ringRedFrame, "jab-hit", "the jab contact lands at 280 ms");
  assert.equal(game.state.ringBlueFrame, "hit", "the strong recoil lands on the jab contact");
  game.tick(280);
  assert.equal(game.state.ringRedFrame, "guard", "the jab recovers at 560 ms");
  assert.equal(game.state.ringBlueFrame, "guard", "the recoil recovers with the jab");
  assert.equal(game.state.ringRedFeet, 863, "recovery keeps the feet planted");
  placeMiss(game);
  game.tick(16);
  assert.equal(game.state.ringRedFrame, "jab-mid", "a new jab replaces the previous motion");
  assert.equal(game.state.ringPhase, "punch", "the replacement is a live punch");
});

test("the uppercut contact waits until the longer beat", () => {
  const game = loadGame(undefined, "raw").game;
  game.requestServe();
  game.tick(3000);
  for (let n = 0; n < 4; n += 1) {
    placeMiss(game);
    game.tick(16);
  }
  assert.equal(game.state.lastPunch.attack, "uppercut", "the fourth miss is an uppercut");
  assert.equal(game.state.ringRedFrame, "upper-dip", "the uppercut starts at the dip");
  game.tick(200);
  assert.equal(game.state.ringRedFrame, "upper-dip", "200 ms is still the uppercut dip");
  game.tick(200);
  assert.equal(game.state.ringRedFrame, "upper-hit", "the uppercut contact lands at 400 ms");
  assert.equal(game.state.ringBlueFrame, "hit", "the strong recoil lands on the uppercut contact");
  game.tick(440);
  assert.equal(game.state.ringRedFrame, "guard", "the uppercut recovers at 840 ms");
  assert.equal(game.state.ringBlueFrame, "guard", "the recoil recovers with the uppercut");
});

test("the referee result waits through the longer lift", () => {
  const game = loadGame(undefined, "raw").game;
  game.requestServe();
  game.tick(3000);
  placeMiss(game);
  game.tick(16);
  game.state.ball.vx = 0;
  game.state.ball.vy = 0;
  runOut(game);
  assert.equal(reachLift(game), true, "the lift starts before the words");
  assert.equal(game.state.ringWinner, "", "the words wait at the start of the lift");
  game.tick(200);
  assert.equal(game.state.ringLift, "contact", "200 ms is still the reach");
  game.tick(200);
  assert.equal(game.state.ringLift, "raised", "the glove is up at about 400 ms");
  assert.equal(game.state.ringWinner, "", "the result still waits at 400 ms");
  assert.equal(game.state.ringRedFrame, "victory", "the held victory pose is up");
  game.tick(440);
  assert.equal(game.state.ringWinner, "Red wins", "the result lands at 840 ms");
  assert.equal(game.state.winnerParts, 1, "the winner cue starts when the lift picture finishes");
  game.tick(400);
  assert.equal(game.state.winnerParts, 5, "the winner cue still plays its five parts");
});

test("the hit reaction is drawn recoil with a clear surround", () => {
  const html = loadGame().html;
  assert.equal(html.includes("translateX(-14px)"), false, "recoil is drawn instead of a slide block");
  const img = frameImage(html, "POSE_FRAMES", "hit");
  assert.equal(img.width, 960, "the recoil frame is the supplied cell");
  assert.equal(img.height, 1047, "the recoil frame keeps the stage height");
  assert.equal(img.data[3], 0, "the recoil corner is transparent");
  assert.equal(img.data[(200 * img.width + 30) * 4 + 3], 0, "the court shows through the recoil margin");
  let painted = 0;
  for (let i = 3; i < img.data.length; i += 4) if (img.data[i] > 200) painted += 1;
  assert.ok(painted > 10000, "the recoil body is painted, actual " + painted);
});

test("blue's open mouth keeps a pink tongue", () => {
  const html = loadGame().html;
  assert.equal(html.includes("return [6, 85, 232, a]"), false, "the color swap that can turn the tongue blue is gone");
  const img = frameImage(html, "POSE_BLUE", "jab-hit");
  const o = (564 * img.width + 464) * 4;
  const r = img.data[o];
  const g = img.data[o + 1];
  const b = img.data[o + 2];
  assert.ok(
    img.data[o + 3] > 180 && r > 180 && g < 100 && b < 110 && r > b + 80,
    "blue's open mouth keeps a pink tongue, actual " + [r, g, b].join(",")
  );
});
