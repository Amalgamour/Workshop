"use strict";

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");

function loadGame() {
  const htmlPath = path.join(__dirname, "..", "game", "index.html");
  const html = fs.readFileSync(htmlPath, "utf8");
  const open = '<script id="paddle-rally">';
  const start = html.indexOf(open);
  const end = html.indexOf("</script>", start);
  assert.ok(start >= 0 && end > start, "the game script is inside the html file");
  const code = html.slice(start + open.length, end);
  const create = new Function(`"use strict";\n${code}\nreturn createPaddleRally;`)();
  return { html, game: create() };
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

test("the html file is offline", () => {
  const html = loadGame().html;
  assert.equal(html.includes("fetch("), false, "the file does not fetch");
  assert.equal(/https?:\/\//.test(html), false, "the file has no network address");
  assert.equal(/<script\s+src=/i.test(html), false, "the file has no external script");
  assert.equal(/<link\b/i.test(html), false, "the file has no external style");
  assert.equal(html.includes("W and S"), true, "the left keys are visible");
  assert.equal(html.includes("Up and Down"), true, "the right keys are visible");
  assert.equal(html.includes("First to seven"), true, "the winning score is visible");
});

test("paddle hit reverses the ball", () => {
  const game = loadGame().game;
  const state = game.state;
  state.phase = "play";
  state.ball.y = state.right.y + 40;
  state.ball.vy = 0;
  state.ball.vx = 6;
  state.ball.x = state.right.x - state.ball.r - 1;
  game.tick();
  assert.ok(state.ball.vx < 0, "paddle hit reverses the ball");
  assert.equal(state.left.score, 0);
  assert.equal(state.right.score, 0);
});

test("point on a miss", () => {
  const game = loadGame().game;
  placeMiss(game);
  game.tick();
  assert.equal(game.state.left.score, 1, "point on a miss");
  assert.equal(game.state.right.score, 0);
  assert.equal(game.state.phase, "ready");
});

test("seventh point ends the match", () => {
  const game = loadGame().game;
  game.state.left.score = 6;
  placeMiss(game);
  game.tick();
  assert.equal(game.state.left.score, 7, "seventh point is scored");
  assert.equal(game.state.phase, "won", "seventh point ends the match");
  assert.equal(game.state.winner, "left");
});

test("restart clears a finished match", () => {
  const game = loadGame().game;
  const state = game.state;
  state.phase = "won";
  state.winner = "left";
  state.left.score = 7;
  state.right.score = 3;
  game.press(" ", true);
  assert.equal(state.left.score, 0, "restart clears the score");
  assert.equal(state.right.score, 0, "restart clears the other score");
  assert.equal(state.winner, "");
  assert.notEqual(state.phase, "won");
});
