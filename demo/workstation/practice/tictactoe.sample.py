#!/usr/bin/env python3
"""Practice tic-tac-toe (ASSUME-PRAC-1). Stdlib only."""

from __future__ import annotations

import sys


def print_board(cells: list[str]) -> None:
    for r in range(3):
        row = cells[r * 3 : r * 3 + 3]
        print("|".join(c if c else "." for c in row))
        if r < 2:
            print("-+-+-")


def winner(cells: list[str]) -> str | None:
    lines = [
        (0, 1, 2),
        (3, 4, 5),
        (6, 7, 8),
        (0, 3, 6),
        (1, 4, 7),
        (2, 5, 8),
        (0, 4, 8),
        (2, 4, 6),
    ]
    for a, b, c in lines:
        if cells[a] and cells[a] == cells[b] == cells[c]:
            return cells[a]
    if all(cells):
        return "draw"
    return None


def play() -> None:
    cells = [""] * 9
    turn = "X"
    while True:
        print_board(cells)
        w = winner(cells)
        if w == "draw":
            print("draw")
            return
        if w:
            print(f"{w} wins")
            return
        raw = input(f"{turn} move 0-8: ").strip()
        if not raw.isdigit() or not (0 <= int(raw) < 9) or cells[int(raw)]:
            print("illegal")
            continue
        cells[int(raw)] = turn
        turn = "O" if turn == "X" else "X"


def smoke() -> None:
    cells = ["X", "X", "X", "", "", "", "", "", ""]
    assert winner(cells) == "X"
    print_board(["X", "O", "", "", "X", "", "", "", "O"])
    print("SMOKE OK")


if __name__ == "__main__":
    if "--smoke" in sys.argv:
        smoke()
    else:
        play()
