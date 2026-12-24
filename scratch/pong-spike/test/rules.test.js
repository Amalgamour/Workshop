"use strict";

const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const assert = require("node:assert/strict");
const { describe, test, after } = require("node:test");

const htmlPath = path.join(__dirname, "..", "pong.html");
const html = fs.readFileSync(htmlPath, "utf8");
const scriptMatch = html.match(/<script id="pong-engine">([\s\S]*?)<\/script>/);
if (!scriptMatch) throw new Error("pong-engine script missing");

const sandbox = { module: { exports: {} }, console, Date, Math, Object, JSON, Number, String, isFinite, Math };
vm.createContext(sandbox);
vm.runInContext(scriptMatch[1], sandbox, { filename: "pong.html" });
const { createPaddleRally, capFrameDt, PONG } = sandbox.module.exports;

let assertions = 0;
function eq(actual, expected, msg) {
  assertions += 1;
  assert.strictEqual(actual, expected, msg);
}
function near(actual, expected, msg) {
  assertions += 1;
  const diff = Math.abs(actual - expected);
  assert.ok(diff <= 1e-6, (msg ? msg + ": " : "") + actual + " vs " + expected + " (diff " + diff + ")");
}
function ok(value, msg) {
  assertions += 1;
  assert.ok(value, msg);
}

after(function () {
  console.log("ASSERTION_COUNT " + assertions);
});

function memoryStore(seed) {
  const data = Object.assign({}, seed || {});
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

function fixedOptions() {
  return { now: function () { return 5000; }, random: function () { return 0.25; } };
}

function fresh(options) {
  return createPaddleRally(null, options || fixedOptions());
}

function session(id, extra) {
  return Object.assign({
    id: id,
    hits: 1,
    bestHits: 1,
    longestMs: 10,
    completedAt: 1,
    preset: "scored-3",
    challenge: "classic",
    goalsCleared: 0,
    left: { saves: 0, opportunities: 1 },
    right: { saves: 0, opportunities: 0 }
  }, extra || {});
}

function launch(game) {
  game.requestServe();
  game.tick(3000);
}

function missRight(game) {
  game.state.phase = "play";
  game.state.ball.x = 820;
  game.state.ball.y = 10;
  game.state.ball.vx = 5;
  game.state.ball.vy = 0;
  game.state.right.y = 400;
  game.tick(16);
}

describe("page file", function () {
  test("one engine script, no network, no sound", function () {
    const scripts = html.match(/<script/g) || [];
    eq(scripts.length, 1);
    ok(html.indexOf("<script src") === -1);
    ok(html.indexOf("<audio") === -1);
    ok(html.indexOf("http://") === -1);
    ok(html.indexOf("https://") === -1);
    ok(html.indexOf("Practice spike. Plain shapes. No sound.") !== -1);
  });
});

describe("filed numbers", function () {
  test("court, paddles, ball, speeds, targets, and paths", function () {
    eq(PONG.source, "docs/plan/hemi-wars-design-2026-11-30.html");
    eq(PONG.courtW, 800);
    eq(PONG.courtH, 450);
    eq(PONG.paddleW, 14);
    eq(PONG.paddleH, 80);
    eq(PONG.rotatedW, 80);
    eq(PONG.rotatedH, 14);
    eq(PONG.ballR, 8);
    eq(PONG.inset, 28);
    eq(PONG.scoredBase, 6);
    eq(PONG.practiceBase, 3);
    eq(PONG.scoredRate, 0.03);
    eq(PONG.practiceRate, 0.005);
    eq(PONG.tuneMin, 0.5);
    eq(PONG.tuneMax, 10);
    eq(PONG.tuneStart, 3);
    eq(PONG.preset, "scored-3");
    eq(PONG.paddleSpeed, 7);
    eq(PONG.frameMs, 16);
    eq(PONG.countdownMs, 3000);
    eq(PONG.separate, 0.1);
    eq(PONG.angleDiv, 20);
    eq(PONG.historyLimit, 10);
    eq(PONG.rallyCount, 7);
    eq(PONG.pageDtCap, 100);
    eq(PONG.landingSteps, 20);
    eq(PONG.targets.join(","), "5000,10000,15000,20000,25000,30000,35000");
    eq(PONG.paths.map(function (p) { return p.vy; }).join(","), "3,-2,1.5");
  });
});

describe("opening state", function () {
  test("left serves, ball is still, paddles sit on the sides", function () {
    const game = fresh();
    const s = game.state;
    eq(s.phase, "ready");
    eq(s.mode, "scored");
    eq(s.challenge, "classic");
    eq(s.server, "left");
    eq(s.ball.x, 400);
    eq(s.ball.y, 225);
    eq(s.ball.vx, 0);
    eq(s.ball.vy, 0);
    eq(s.ball.r, 8);
    eq(s.left.x, 28);
    eq(s.left.y, 185);
    eq(s.right.x, 758);
    eq(s.right.y, 185);
    eq(s.left.saves, 0);
    eq(s.right.saves, 0);
    eq(s.paddleW, 14);
    eq(s.paddleH, 80);
    eq(s.targetMs, 5000);
    eq(game.scoreLine(), "Left saves 0. Right saves 0.");
    eq(game.rallyLabel(), "Rally 1 of 7. Target 5 seconds. Left serves.");
    eq(game.handLine(), "In-game hand performance. Left saves unavailable. Right saves unavailable.");
    eq(game.bestLine(), "No personal best yet.");
    eq(s.message, "Left serves. Space starts the count.");
    eq(game.controlLine(), "Classic. Left hand: S down, F up. Right hand: J up, K down.");
    eq(s.sessionId, "s-1-5000-" + (0.25).toString(36).slice(2));
  });
});

describe("serve and launch", function () {
  test("count words step every 750 ms and launch at 3000", function () {
    const game = fresh();
    game.requestServe();
    eq(game.state.phase, "countdown");
    eq(game.state.ball.x, 200);
    eq(game.state.ball.y, 225);
    eq(game.state.ball.vx, 0);
    game.tick(749);
    eq(game.state.phase, "countdown");
    eq(game.state.message, "Left serves. 3");
    game.tick(1);
    eq(game.state.message, "Left serves. 2");
    game.tick(750);
    eq(game.state.message, "Left serves. 1");
    game.tick(750);
    eq(game.state.message, "Left serves. START!");
    game.tick(749);
    eq(game.state.phase, "countdown");
    eq(game.state.countdownMs, 2999);
    game.tick(1);
    eq(game.state.phase, "play");
    eq(game.state.countdownMs, 3000);
    eq(game.state.message, "Rally in play.");
  });

  test("a 3000 ms tick launches, and 2999 does not", function () {
    const early = fresh();
    early.requestServe();
    early.tick(2999);
    eq(early.state.phase, "countdown");
    const gone = fresh();
    gone.requestServe();
    gone.tick(3000);
    eq(gone.state.phase, "play");
    near(Math.hypot(gone.state.ball.vx, gone.state.ball.vy), 6);
    near(gone.state.ball.vy, 3);
    ok(gone.state.ball.vx > 0);
  });

  test("two 1500 ms ticks also launch", function () {
    const game = fresh();
    game.requestServe();
    game.tick(1500);
    eq(game.state.phase, "countdown");
    game.tick(1500);
    eq(game.state.phase, "play");
  });

  test("seven launch angles follow the filed path list", function () {
    const game = fresh();
    const vys = [];
    const vxs = [];
    let i;
    for (i = 0; i < 7; i++) {
      launch(game);
      vys.push(game.state.ball.vy);
      vxs.push(game.state.ball.vx);
      if (i === 0) eq(game.state.ball.x, 200);
      if (i === 1) eq(game.state.ball.x, 600);
      if (i < 6) missRight(game);
    }
    near(vys[0], 3);
    near(vys[1], 3);
    near(vys[2], -2);
    near(vys[3], -2);
    near(vys[4], 1.5);
    near(vys[5], 1.5);
    near(vys[6], 3);
    ok(vxs[0] > 0);
    ok(vxs[1] < 0);
    ok(vxs[6] < 0);
    eq(game.state.rallyIndex, 7);
  });

  test("practice speed is half the path and a lower base", function () {
    const game = fresh();
    game.setMode("practice");
    launch(game);
    eq(game.state.baseSpeed, 3);
    near(game.state.ball.vy, 1.5);
    near(Math.hypot(game.state.ball.vx, game.state.ball.vy), 3);
    eq(game.state.rallyRate, 0.005);
    eq(game.state.message, "Practice rally.");
  });

  test("tuning uses the slider and the scored base", function () {
    const game = fresh();
    game.setTune(5);
    game.setMode("tuning");
    launch(game);
    eq(game.state.baseSpeed, 6);
    eq(game.state.rallyRate, 0.05);
    eq(game.state.message, "Tuning rally.");
  });

  test("rotated launch swaps the axes", function () {
    const game = fresh();
    game.setChallenge("rotated");
    launch(game);
    eq(game.state.ball.x, 400);
    eq(game.state.ball.y, 112.5);
    near(game.state.ball.vx, 3);
    ok(game.state.ball.vy > 0);
    near(Math.hypot(game.state.ball.vx, game.state.ball.vy), 6);
    eq(game.state.phase, "play");
    eq(game.state.message, "Rally in play.");
  });

  test("rotated right-hand serve starts low and travels up", function () {
    const game = fresh();
    game.setChallenge("rotated");
    game.state.phase = "play";
    game.state.ball.y = 500;
    game.state.ball.vy = 10;
    game.state.ball.x = 400;
    game.tick(16);
    eq(game.state.server, "right");
    launch(game);
    eq(game.state.ball.y, 337.5);
    ok(game.state.ball.vy < 0);
  });

  test("space during the count does not restart it", function () {
    const game = fresh();
    game.requestServe();
    game.tick(400);
    game.press(" ", true);
    eq(game.state.countdownMs, 400);
    eq(game.state.phase, "countdown");
  });
});

describe("paddles and keys", function () {
  test("classic hands and arrows", function () {
    const game = fresh();
    const left = game.state.left.y;
    const right = game.state.right.y;
    game.press("f", true);
    game.tick(16);
    eq(game.state.left.y, left - 7);
    game.press("f", false);
    game.press("s", true);
    game.tick(16);
    eq(game.state.left.y, left);
    game.press("s", false);
    game.press("j", true);
    game.tick(16);
    eq(game.state.right.y, right - 7);
    game.press("j", false);
    game.press("ArrowUp", true);
    game.tick(16);
    eq(game.state.right.y, right - 14);
    game.press("ArrowUp", false);
    game.press("k", true);
    game.tick(16);
    eq(game.state.right.y, right - 7);
    game.press("k", false);
    game.press("ArrowDown", true);
    game.tick(16);
    eq(game.state.right.y, right);
    game.press("ArrowDown", false);
    const x = game.state.right.x;
    const y = game.state.right.y;
    game.press("ArrowLeft", true);
    game.tick(16);
    eq(game.state.right.x, x);
    eq(game.state.right.y, y);
  });

  test("reverse flips the hands", function () {
    const game = fresh();
    game.setChallenge("reverse");
    eq(game.controlLine(), "Reverse. Left hand: S up, F down. Right hand: J down, K up.");
    eq(game.diagramLine(), "Left hand          Right hand\nF down             J down\nS up               K up");
    const left = game.state.left.y;
    const right = game.state.right.y;
    game.press("s", true);
    game.tick(16);
    eq(game.state.left.y, left - 7);
    game.press("s", false);
    game.press("f", true);
    game.tick(16);
    eq(game.state.left.y, left);
    game.press("f", false);
    game.press("j", true);
    game.tick(16);
    eq(game.state.right.y, right + 7);
    game.press("j", false);
    game.press("ArrowDown", true);
    game.tick(16);
    eq(game.state.right.y, right);
  });

  test("rotated paddles move on x and use both arrow pairs", function () {
    const game = fresh();
    game.setChallenge("rotated");
    eq(game.state.paddleW, 80);
    eq(game.state.paddleH, 14);
    eq(game.state.left.y, 28);
    eq(game.state.right.y, 408);
    eq(game.state.left.x, 360);
    eq(game.controlLine(), "Rotated. Left hand on the top paddle: S left, F right. Right hand on the bottom paddle: J left, K right.");
    game.press("s", true);
    game.tick(16);
    eq(game.state.left.x, 353);
    game.press("s", false);
    game.press("ArrowLeft", true);
    game.tick(16);
    eq(game.state.right.x, 353);
    game.press("ArrowLeft", false);
    game.press("k", true);
    game.tick(16);
    eq(game.state.right.x, 360);
  });

  test("paddles stop at the court edge", function () {
    const game = fresh();
    game.state.left.y = 3;
    game.press("f", true);
    game.tick(16);
    eq(game.state.left.y, 0);
    game.press("f", false);
    game.state.left.y = 367;
    game.press("s", true);
    game.tick(16);
    eq(game.state.left.y, 370);
  });

  test("paddles move while waiting and counting, and freeze while paused", function () {
    const game = fresh();
    game.press("f", true);
    const y = game.state.left.y;
    game.tick(16);
    eq(game.state.phase, "ready");
    eq(game.state.left.y, y - 7);
    game.requestServe();
    game.tick(16);
    eq(game.state.phase, "countdown");
    eq(game.state.left.y, y - 14);
    game.press("f", false);
    launch(fresh());
    const playing = fresh();
    launch(playing);
    playing.press("f", true);
    playing.pause();
    const frozen = playing.state.left.y;
    const ball = playing.state.ball.x;
    playing.tick(160);
    eq(playing.state.phase, "paused");
    eq(playing.state.left.y, frozen);
    eq(playing.state.ball.x, ball);
    eq(playing.state.keys.f, undefined);
  });

  test("a repeated key and a text field do not press", function () {
    const game = fresh();
    let prevented = 0;
    game.onKeyDown({
      key: " ",
      code: "Space",
      repeat: true,
      preventDefault: function () { prevented += 1; }
    });
    eq(game.state.phase, "ready");
    eq(prevented, 1);
    game.onKeyDown({
      key: " ",
      code: "Space",
      target: { tagName: "TEXTAREA" }
    });
    eq(game.state.phase, "ready");
    game.onKeyDown({
      key: " ",
      code: "Space",
      target: { tagName: "BUTTON" },
      preventDefault: function () {}
    });
    eq(game.state.phase, "ready");
    game.onKeyDown({ key: "s", code: "KeyS", target: { tagName: "BUTTON" } });
    eq(game.state.keys.s, true);
  });

  test("key up clears the hold", function () {
    const game = fresh();
    game.onKeyDown({ key: "f", code: "KeyF" });
    eq(game.state.keys.f, true);
    game.onKeyUp({ key: "f", code: "KeyF" });
    eq(game.state.keys.f, false);
  });

  test("a bad dt still steps one filed frame", function () {
    const game = fresh();
    game.press("f", true);
    const y = game.state.left.y;
    game.tick(0);
    eq(game.state.left.y, y - 7);
    game.tick(undefined);
    eq(game.state.left.y, y - 14);
    game.tick(-4);
    eq(game.state.left.y, y - 21);
  });
});

describe("walls, hits, and misses", function () {
  test("classic top and bottom walls flip vy", function () {
    const game = fresh();
    game.state.phase = "play";
    game.state.ball.x = 100;
    game.state.ball.y = 10;
    game.state.ball.vx = 2;
    game.state.ball.vy = -6;
    game.tick(16);
    eq(game.state.ball.y, 8);
    eq(game.state.ball.vy, 6);
    eq(game.state.ball.x, 102);
    game.state.ball.y = 440;
    game.state.ball.vy = 6;
    game.state.ball.vx = 0;
    game.tick(16);
    eq(game.state.ball.y, 442);
    eq(game.state.ball.vy, -6);
  });

  test("rotated walls are the sides, and a miss is the top or bottom", function () {
    const game = fresh();
    game.setChallenge("rotated");
    game.state.phase = "play";
    game.state.ball.x = 5;
    game.state.ball.y = 200;
    game.state.ball.vx = -4;
    game.state.ball.vy = 0;
    game.tick(16);
    eq(game.state.ball.x, 8);
    eq(game.state.ball.vx, 4);
    eq(game.state.phase, "play");
    game.state.ball.y = 500;
    game.state.ball.vy = 10;
    game.state.ball.x = 400;
    game.tick(16);
    eq(game.state.phase, "ready");
    eq(game.state.server, "right");
    eq(game.state.right.saves, 0);
    eq(game.state.right.opportunities, 1);
    eq(game.scoreLine(), "Top saves 0. Bottom saves 0.");
  });

  test("a hit uses the compound speed and shoves the ball back out", function () {
    const game = fresh();
    game.state.phase = "play";
    game.state.ball.x = 752;
    game.state.ball.y = 225;
    game.state.ball.vx = 1;
    game.state.ball.vy = 0;
    game.tick(16);
    eq(game.state.rallyHits, 1);
    eq(game.state.right.saves, 1);
    eq(game.state.right.opportunities, 1);
    eq(game.state.left.saves, 0);
    near(Math.hypot(game.state.ball.vx, game.state.ball.vy), 6 * 1.03);
    ok(game.state.ball.vx < 0);
    eq(game.state.ball.x, 758 - 8 - 0.1);
    eq(game.scoreLine(), "Left saves 0. Right saves 1.");
  });

  test("the second hit compounds on the new hit count", function () {
    const game = fresh();
    function drive(side) {
      game.state.phase = "play";
      game.state.ball.y = 225;
      game.state.ball.vy = 0;
      if (side === "right") {
        game.state.ball.x = 752;
        game.state.ball.vx = 1;
      } else {
        game.state.ball.x = 36;
        game.state.ball.vx = -1;
      }
      game.tick(16);
    }
    drive("right");
    drive("left");
    eq(game.state.rallyHits, 2);
    eq(game.state.left.saves, 1);
    near(Math.hypot(game.state.ball.vx, game.state.ball.vy), 6 * (1 + 0.03 * 2));
    ok(game.state.ball.vx > 0);
  });

  test("aim follows the contact point on the paddle", function () {
    const game = fresh();
    game.state.phase = "play";
    game.state.ball.x = 752;
    game.state.ball.y = 265;
    game.state.ball.vx = 1;
    game.state.ball.vy = 0;
    game.tick(16);
    ok(game.state.ball.vy > 0);
    ok(game.state.ball.vx < 0);
    const speed = 6 * 1.03;
    const mag = Math.hypot(1, 2);
    near(game.state.ball.vy, (2 / mag) * speed);
    near(game.state.ball.vx, -Math.abs((1 / mag) * speed));
  });

  test("the filed hit box is the ball square, so a near corner still counts", function () {
    const game = fresh();
    game.state.phase = "play";
    game.state.ball.x = 752;
    game.state.ball.y = 179;
    game.state.ball.vx = 0.01;
    game.state.ball.vy = 0;
    const closest = Math.hypot(758 - 752, 185 - 179);
    ok(closest > 8);
    game.tick(16);
    eq(game.state.right.saves, 1);
    eq(game.state.phase, "play");
  });

  test("a fast ball still meets the paddle in one frame", function () {
    const game = fresh();
    game.state.phase = "play";
    game.state.ball.x = 700;
    game.state.ball.y = 225;
    game.state.ball.vx = 400;
    game.state.ball.vy = 0;
    game.tick(16);
    eq(game.state.right.saves, 1);
    eq(game.state.right.opportunities, 1);
    eq(game.state.phase, "play");
    ok(game.state.ball.vx < 0);
    ok(game.state.ball.x < 758);
  });

  test("there is no speed cap in the filed formula", function () {
    const game = fresh();
    let n;
    for (n = 0; n < 40; n++) {
      game.state.phase = "play";
      game.state.ball.y = 225;
      game.state.ball.vy = 0;
      if (n % 2 === 0) {
        game.state.ball.x = 752;
        game.state.ball.vx = 1;
      } else {
        game.state.ball.x = 36;
        game.state.ball.vx = -1;
      }
      game.tick(16);
    }
    eq(game.state.rallyHits, 40);
    near(Math.hypot(game.state.ball.vx, game.state.ball.vy), 6 * (1 + 0.03 * 40));
    ok(Math.hypot(game.state.ball.vx, game.state.ball.vy) > 12);
  });

  test("a miss charges that side and names the early or late cue", function () {
    const high = fresh();
    high.state.phase = "play";
    high.state.ball.x = 740;
    high.state.ball.y = 50;
    high.state.ball.vx = 80;
    high.state.ball.vy = 0;
    high.tick(16);
    eq(high.state.phase, "ready");
    eq(high.state.server, "right");
    eq(high.state.right.saves, 0);
    eq(high.state.right.opportunities, 1);
    eq(high.state.rallies.length, 1);
    eq(high.state.rallies[0].side, "right");
    eq(high.state.rallies[0].hits, 0);
    ok(high.state.cue.indexOf("move up earlier") !== -1);
    eq(high.handLine(), "In-game hand performance. Left saves unavailable. Right 0 of 1.");

    const low = fresh();
    low.state.phase = "play";
    low.state.ball.x = 740;
    low.state.ball.y = 400;
    low.state.ball.vx = 80;
    low.state.ball.vy = 0;
    low.tick(16);
    ok(low.state.cue.indexOf("move down earlier") !== -1);
  });

  test("miss time is the fraction of the frame, not the frame twice", function () {
    const game = fresh();
    game.state.phase = "play";
    game.state.ball.x = 790;
    game.state.ball.y = 20;
    game.state.ball.vx = 20;
    game.state.ball.vy = 0;
    game.state.right.y = 300;
    game.tick(16);
    const from = 790 + 40 / 3;
    const to = 810;
    const frac = (808 - from) / (to - from);
    const expected = 16 * (2 + frac) / 3;
    near(game.state.rallies[0].ms, expected);
    ok(game.state.rallies[0].ms < 16);
    ok(game.state.rallies[0].ms > 14);
    eq(game.state.goalsCleared, 0);
    eq(game.state.rallies[0].cleared, false);
  });

  test("crossing the target on the miss counts one goal, not two", function () {
    const game = fresh();
    game.state.phase = "play";
    game.state.rallyMs = 4990;
    game.state.ball.x = 790;
    game.state.ball.y = 20;
    game.state.ball.vx = 20;
    game.state.ball.vy = 0;
    game.state.right.y = 300;
    game.tick(16);
    eq(game.state.goalsCleared, 1);
    eq(game.state.rallies[0].cleared, true);
    eq(game.state.goalCleared, false);
    const from = 790 + 40 / 3;
    const expected = 4990 + 16 * (2 + (808 - from) / (810 - from)) / 3;
    near(game.state.rallies[0].ms, expected);
  });

  test("the on-screen rally time is a whole millisecond and the stored time is not", function () {
    const game = fresh();
    launch(game);
    game.state.rallyMs = 16.6;
    game.state.rallyHits = 2;
    ok(game.rallyLabel().indexOf("Active time 17 ms.") !== -1);
    eq(game.state.rallyMs, 16.6);
  });

  test("a goal reached in open play does not tick up again", function () {
    const game = fresh();
    game.state.phase = "play";
    game.state.ball.x = 400;
    game.state.ball.y = 225;
    game.state.ball.vx = 1;
    game.state.ball.vy = 0;
    game.tick(5000);
    eq(game.state.phase, "play");
    eq(game.state.goalsCleared, 1);
    eq(game.state.goalCleared, true);
    near(game.state.rallyMs, 5000);
    game.tick(16);
    eq(game.state.goalsCleared, 1);
    ok(game.state.rallyMs > 5000);
  });
});

describe("sessions, modes, and pause", function () {
  test("seven scored misses close the session once", function () {
    const game = fresh();
    let i;
    for (i = 0; i < 6; i++) {
      game.state.phase = "play";
      missRight(game);
      eq(game.state.phase, "ready");
      eq(game.state.targetMs, PONG.targets[i + 1]);
    }
    eq(game.rallyLabel().indexOf("Rally 7 of 7."), 0);
    missRight(game);
    eq(game.state.phase, "summary");
    eq(game.state.goalsCleared, 0);
    eq(game.state.history.length, 1);
    eq(game.state.sessionsDone, 1);
    eq(game.state.history[0].preset, "scored-3");
    eq(game.state.history[0].challenge, "classic");
    eq(game.state.history[0].completedAt, 5001);
    ok(game.state.message.indexOf("Seven rallies complete. Goals 0 of 7.") === 0);
    ok(game.state.message.indexOf("Initial record.") !== -1);
    eq(game.state.bests.length, 1);
    eq(game.state.bests[0].goals, 0);
    eq(game.bestLine().indexOf("Personal best. classic. scored-3. Goals 0."), 0);
  });

  test("the next session starts on the other hand and can raise the best", function () {
    const game = fresh();
    let i;
    for (i = 0; i < 7; i++) missRight(game);
    const firstId = game.state.sessionId;
    game.requestServe();
    eq(game.state.phase, "countdown");
    eq(game.state.server, "right");
    ok(game.state.sessionId !== firstId);
    game.tick(3000);
    game.state.rallyHits = 4;
    game.state.rallyMs = 100;
    missRight(game);
    for (i = 0; i < 6; i++) missRight(game);
    eq(game.state.phase, "summary");
    eq(game.state.history.length, 2);
    eq(game.state.bests[0].bestHits, 4);
    eq(game.state.bests[0].goals, 0);
    ok(game.state.message.indexOf("Best rally improved by 4.") !== -1);
    eq(game.state.sessionsDone, 2);
  });

  test("practice keeps going after seven rallies", function () {
    const game = fresh();
    game.setMode("practice");
    let i;
    for (i = 0; i < 8; i++) missRight(game);
    eq(game.state.phase, "ready");
    eq(game.state.history.length, 0);
    eq(game.state.goalsPlayed, 8);
    eq(game.state.targetMs, 35000);
    ok(game.rallyLabel().indexOf("Practice. Rally 7 of 7.") === 0);
    eq(game.state.sessionsDone, 0);
  });

  test("mode and challenge stay put while a rally or a scored set is open", function () {
    const game = fresh();
    const id = game.state.sessionId;
    game.setMode("scored");
    eq(game.state.sessionId, id);
    launch(game);
    game.setMode("practice");
    eq(game.state.mode, "scored");
    eq(game.state.message, "Finish the rally before changing mode.");
    game.setChallenge("reverse");
    eq(game.state.challenge, "classic");
    eq(game.state.message, "Finish the rally before changing the challenge.");
    missRight(game);
    game.setChallenge("reverse");
    eq(game.state.challenge, "classic");
    eq(game.state.message, "The challenge stays fixed for this scored session.");
    game.setMode("nope");
    eq(game.state.mode, "scored");
    game.setChallenge("nope");
    eq(game.state.challenge, "classic");
  });

  test("practice may change challenge, and summary may start over", function () {
    const game = fresh();
    game.setMode("practice");
    missRight(game);
    game.setChallenge("rotated");
    eq(game.state.challenge, "rotated");
    eq(game.state.phase, "ready");
    eq(game.state.paddleW, 80);
    const scored = fresh();
    let i;
    for (i = 0; i < 7; i++) missRight(scored);
    scored.setChallenge("reverse");
    eq(scored.state.challenge, "reverse");
    eq(scored.state.phase, "ready");
    eq(scored.diagramLine(), "Left hand          Right hand\nF down             J down\nS up               K up");
  });

  test("pause holds the count, and space does not resume", function () {
    const game = fresh();
    game.requestServe();
    game.tick(800);
    game.pause();
    eq(game.state.phase, "paused");
    eq(game.state.message, "Paused. Choose Resume to continue.");
    game.press(" ", true);
    game.tick(500);
    eq(game.state.phase, "paused");
    eq(game.state.countdownMs, 800);
    game.resume();
    eq(game.state.phase, "countdown");
    eq(game.state.message, "Left serves. 2");
    const playing = fresh();
    launch(playing);
    playing.pause();
    playing.resume();
    eq(playing.state.message, "Rally in play.");
    const waiting = fresh();
    waiting.pause();
    eq(waiting.state.phase, "ready");
  });

  test("tune steps clamp to the filed range", function () {
    const game = fresh();
    game.setTune(0.1);
    eq(game.state.tunePct, 0.5);
    game.setTune(10.4);
    eq(game.state.tunePct, 10);
    game.setTune(3.24);
    eq(game.state.tunePct, 3);
    game.setTune(3.25);
    eq(game.state.tunePct, 3.5);
    game.setTune("nope");
    eq(game.state.tunePct, 3.5);
  });
});

describe("records", function () {
  test("export, bad import, duplicate id, and the last ten", function () {
    const game = fresh();
    const rows = [];
    let i;
    for (i = 1; i <= 11; i++) rows.push(session("id-" + i, { completedAt: i, hits: i }));
    ok(game.importHistory(JSON.stringify({ history: rows })));
    eq(game.state.history.length, 10);
    eq(game.state.history[0].id, "id-2");
    eq(game.state.history[9].id, "id-11");
    const before = game.exportHistory();
    eq(game.importHistory("{bad"), false);
    eq(game.exportHistory(), before);
    eq(game.state.message, "Import did not change the saved sessions.");
    eq(game.importHistory(JSON.stringify([{ id: "", hits: 1 }])), false);
    eq(game.exportHistory(), before);
    ok(game.importHistory(JSON.stringify({ history: [session("id-11", { hits: 99, completedAt: 11 })] })));
    const kept = game.state.history.filter(function (item) { return item.id === "id-11"; })[0];
    eq(kept.hits, 11);
    ok(game.importHistory("[]"));
    eq(game.state.message, "Imported the newest scored sessions.");
  });

  test("bests arrive from a record or from a best row, and odd labels stay", function () {
    const game = fresh();
    ok(game.importHistory(JSON.stringify({
      history: [],
      bests: [{ challenge: "reverse", preset: "scored-3", goals: 4, longestMs: 20, bestHits: 6 }]
    })));
    eq(game.state.bests.length, 1);
    eq(game.state.bests[0].goals, 4);
    ok(game.importHistory(JSON.stringify([
      session("hand-1", { challenge: "rotated", goalsCleared: 5, longestMs: 30, bestHits: 7, completedAt: 4 })
    ])));
    const rotated = game.state.bests.filter(function (item) { return item.challenge === "rotated"; })[0];
    eq(rotated.goals, 5);
    eq(game.sessionLabel({ challenge: "classic" }), "classic");
    eq(game.sessionLabel({ challenge: "nope" }), "Earlier rules");
    eq(game.sessionLabel({}), "Earlier rules");
  });

  test("storage loads, and a failed write does not drop the memory copy", function () {
    const store = memoryStore();
    store.setItem(PONG.storageKey, JSON.stringify({
      sessionsDone: 2,
      history: [session("session-9", { completedAt: 9 }), session("keep", { completedAt: 8 })],
      bests: [{ challenge: "classic", preset: "scored-3", goals: 3, longestMs: 80, bestHits: 2 }]
    }));
    const game = createPaddleRally(store, fixedOptions());
    eq(game.state.history.length, 2);
    eq(game.state.sessionsDone, 9);
    eq(game.state.server, "right");
    eq(game.state.bests[0].goals, 3);
    eq(game.state.storageOk, true);

    const broken = {
      getItem: function () { return "{{{"; },
      setItem: function () { throw new Error("full"); }
    };
    const bad = createPaddleRally(broken, fixedOptions());
    eq(bad.state.storageOk, false);
    eq(bad.state.history.length, 0);

    const full = {
      getItem: function () { return null; },
      setItem: function () { throw new Error("full"); }
    };
    const held = createPaddleRally(full, fixedOptions());
    ok(held.importHistory(JSON.stringify([session("mem-1")])));
    eq(held.state.history.length, 1);
    eq(held.state.storageOk, false);

    const none = fresh();
    eq(none.state.storageOk, false);
  });
});

describe("tick determinism", function () {
  test("the page cap stops at 100 ms and leaves shorter frames alone", function () {
    eq(capFrameDt(150), 100);
    eq(capFrameDt(100), 100);
    eq(capFrameDt(99), 99);
    eq(capFrameDt(0), 0);
    eq(capFrameDt(-5), -5);
  });

  test("the same keys and the same dt match, and a skipped tick does not", function () {
    function play(skip) {
      const game = fresh();
      game.press("s", true);
      game.tick(16);
      game.press("s", false);
      game.press("j", true);
      game.requestServe();
      game.tick(1000);
      game.tick(1000);
      if (!skip) game.tick(1000);
      game.press("j", false);
      game.tick(16);
      game.tick(16);
      return game.digest();
    }
    eq(play(false), play(false));
    ok(play(false) !== play(true));
  });

  test("free flight matches across a split frame", function () {
    function place() {
      const game = fresh();
      game.state.phase = "play";
      game.state.ball.x = 200;
      game.state.ball.y = 200;
      game.state.ball.vx = 6;
      game.state.ball.vy = 3;
      game.state.rallyMs = 0;
      return game;
    }
    const one = place();
    one.tick(32);
    const two = place();
    two.tick(16);
    two.tick(16);
    eq(one.state.ball.x, two.state.ball.x);
    eq(one.state.ball.y, two.state.ball.y);
    eq(one.state.ball.vx, two.state.ball.vx);
    eq(one.state.ball.vy, two.state.ball.vy);
    eq(one.state.rallyMs, two.state.rallyMs);
    eq(one.state.rallyMs, 32);
    eq(one.state.ball.x, 212);
    eq(one.state.ball.y, 206);
  });

  test("a wall bounce is not the same on two half frames", function () {
    function place() {
      const game = fresh();
      game.state.phase = "play";
      game.state.ball.x = 400;
      game.state.ball.y = 10;
      game.state.ball.vx = 0;
      game.state.ball.vy = -20;
      return game;
    }
    const one = place();
    one.tick(16);
    const two = place();
    two.tick(8);
    two.tick(8);
    near(one.state.ball.y, 64 / 3);
    eq(one.state.ball.vy, 20);
    near(two.state.ball.y, 23);
    eq(two.state.ball.vy, 20);
    ok(one.state.ball.y !== two.state.ball.y);
  });

  test("practice landing mark sits on the far paddle for a straight shot", function () {
    const game = fresh();
    game.setMode("practice");
    game.state.phase = "play";
    game.state.ball.x = 400;
    game.state.ball.y = 225;
    game.state.ball.vx = 6;
    game.state.ball.vy = 0;
    game.setMarker(true);
    eq(game.state.landingX, 758);
    eq(game.state.landingY, 225);
    game.state.ball.vx = 0;
    game.setMarker(true);
    eq(game.state.landingX, null);
    eq(game.state.landingY, null);

    const turned = fresh();
    turned.setMode("practice");
    turned.setChallenge("rotated");
    turned.state.phase = "play";
    turned.state.ball.x = 400;
    turned.state.ball.y = 200;
    turned.state.ball.vx = 0;
    turned.state.ball.vy = 3;
    turned.setMarker(true);
    eq(turned.state.landingX, 400);
    eq(turned.state.landingY, 408);

    const scored = fresh();
    scored.state.phase = "play";
    scored.state.ball.vx = 6;
    scored.setMarker(true);
    eq(scored.state.markerOn, false);
    eq(scored.state.landingX, null);
  });
});
