"use strict";

// Extra check. A fixed follower moves both paddles toward the ball.
// It is not a player model. It makes a long rally repeatable.
// Dead zone is 4 pixels. Every step is 16 ms.
// Reverse uses the reversed keys, so the paddles still follow the ball.
// Rotated follows on x.

const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const { describe, test, after } = require("node:test");

const htmlPath = path.join(__dirname, "..", "pong.html");
const html = fs.readFileSync(htmlPath, "utf8");
const scriptMatch = html.match(/<script id="pong-engine">([\s\S]*?)<\/script>/);
if (!scriptMatch) throw new Error("pong-engine script missing");

const sandbox = { module: { exports: {} }, console, Date, Math, Object, JSON, Number, String, isFinite };
vm.createContext(sandbox);
vm.runInContext(scriptMatch[1], sandbox, { filename: "pong.html" });
const { createPaddleRally } = sandbox.module.exports;

let assertions = 0;
function eq(actual, expected, msg) {
  assertions += 1;
  assert.strictEqual(actual, expected, msg);
}
function near(actual, expected, msg) {
  assertions += 1;
  const diff = Math.abs(actual - expected);
  assert.ok(diff <= 1e-6, (msg ? msg + ": " : "") + actual + " vs " + expected);
}
function ok(value, msg) {
  assertions += 1;
  assert.ok(value, msg);
}

after(function () {
  console.log("REPLAY_ASSERTION_COUNT " + assertions);
});

function track(game) {
  const state = game.state;
  const rotated = state.challenge === "rotated";
  const ballAt = rotated ? state.ball.x : state.ball.y;
  const leftMid = rotated ? state.left.x + state.paddleW / 2 : state.left.y + state.paddleH / 2;
  const rightMid = rotated ? state.right.x + state.paddleW / 2 : state.right.y + state.paddleH / 2;
  game.releaseKeys();
  if (rotated) {
    if (leftMid > ballAt + 4) game.press("s", true);
    else if (leftMid < ballAt - 4) game.press("f", true);
    if (rightMid > ballAt + 4) game.press("j", true);
    else if (rightMid < ballAt - 4) game.press("k", true);
    return;
  }
  if (state.challenge === "reverse") {
    if (leftMid > ballAt + 4) game.press("s", true);
    else if (leftMid < ballAt - 4) game.press("f", true);
    if (rightMid > ballAt + 4) game.press("k", true);
    else if (rightMid < ballAt - 4) game.press("j", true);
    return;
  }
  if (leftMid > ballAt + 4) game.press("f", true);
  else if (leftMid < ballAt - 4) game.press("s", true);
  if (rightMid > ballAt + 4) game.press("j", true);
  else if (rightMid < ballAt - 4) game.press("k", true);
}

function run(challenge, cap) {
  const game = createPaddleRally(null, {
    now: function () { return 5000; },
    random: function () { return 0.25; }
  });
  game.setChallenge(challenge);
  let ticks = 0;
  while (game.state.phase !== "summary" && ticks < cap) {
    if (game.state.phase === "ready") game.requestServe();
    track(game);
    game.tick(16);
    ticks += 1;
    if (!Number.isFinite(game.state.ball.x) || !Number.isFinite(game.state.ball.y)) {
      throw new Error("ball left the numbers at tick " + ticks);
    }
  }
  return { game: game, ticks: ticks };
}

describe("tracked rally", function () {
  test("two classic runs match at 2000 ticks", function () {
    const a = run("classic", 2000);
    const b = run("classic", 2000);
    eq(a.ticks, 2000);
    eq(b.ticks, 2000);
    eq(a.game.state.phase, "play");
    eq(a.game.digest(), b.game.digest());
    ok(a.game.state.left.saves > 0);
    ok(a.game.state.right.saves > 0);
  });

  test("classic is still in a long rally at 12000 ticks", function () {
    const runout = run("classic", 12000);
    const state = runout.game.state;
    eq(runout.ticks, 12000);
    eq(state.phase, "play");
    eq(state.goalsCleared, 4);
    eq(state.goalCleared, true);
    eq(state.left.saves, 41);
    eq(state.right.saves, 45);
    eq(state.left.opportunities, 44);
    eq(state.right.opportunities, 45);
    eq(state.totalHits, 63);
    eq(state.bestHits, 25);
    eq(state.rallies.length, 3);
    eq(state.rallyHits, 23);
    eq(state.rallyIndex, 4);
    eq(state.targetMs, 20000);
    eq(state.server, "left");
    near(state.longestMs, 49734.16540121299);
    near(state.ball.x, 174.07372345701134);
    near(state.ball.y, 420.9421096204242);
  });

  test("reverse keys follow the same ball as classic", function () {
    const classic = run("classic", 12000);
    const reverse = run("reverse", 12000);
    eq(reverse.game.state.challenge, "reverse");
    eq(reverse.game.state.left.saves, classic.game.state.left.saves);
    eq(reverse.game.state.right.saves, classic.game.state.right.saves);
    eq(reverse.game.state.goalsCleared, classic.game.state.goalsCleared);
    eq(reverse.game.state.totalHits, classic.game.state.totalHits);
    near(reverse.game.state.ball.x, classic.game.state.ball.x);
    near(reverse.game.state.ball.y, classic.game.state.ball.y);
    near(reverse.game.state.ball.vx, classic.game.state.ball.vx);
    near(reverse.game.state.ball.vy, classic.game.state.ball.vy);
    near(reverse.game.state.left.y, classic.game.state.left.y);
    near(reverse.game.state.right.y, classic.game.state.right.y);
  });

  test("rotated follower closes a scored session", function () {
    const runout = run("rotated", 20000);
    const state = runout.game.state;
    eq(state.phase, "summary");
    eq(runout.ticks, 11480);
    eq(state.goalsCleared, 5);
    eq(state.left.saves, 96);
    eq(state.right.saves, 93);
    eq(state.left.opportunities, 98);
    eq(state.right.opportunities, 98);
    eq(state.totalHits, 189);
    eq(state.bestHits, 39);
    eq(state.rallies.length, 7);
    eq(state.sessionsDone, 1);
    eq(state.history.length, 1);
    eq(state.history[0].goalsCleared, 5);
    eq(state.history[0].challenge, "rotated");
    near(state.longestMs, 26638.13064933175);
    ok(runout.game.state.message.indexOf("Seven rallies complete. Goals 5 of 7.") === 0);
  });
});
