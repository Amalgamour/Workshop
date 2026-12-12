# Face 01 — tic-tac-toe rules (practice only)

This file stands in for face 01 content after a `face` request (D169).

- Board is 3×3.
- X moves first, then O alternates.
- A player wins with three of their mark in a row (row, column, or diagonal).
- If the board is full with no winner, the game is a **draw**.
- Illegal moves (occupied cell or out of range) are rejected; the same player tries again.

Implement `winner(board)` to return `"X"`, `"O"`, `"draw"`, or `None` while the game continues.