#!/usr/bin/env python3
"""Throwaway tic-tac-toe — practice warm-up only (stdlib)."""
from __future__ import annotations

import sys

Board = list[list[str]]


def empty_board() -> Board:
    return [[" "] * 3 for _ in range(3)]


def print_board(board: Board) -> None:
    for row in board:
        print("|".join(row))
        print("-" * 5)


def winner(board: Board) -> str | None:
    lines = (
        [board[r][c] for c in range(3)] for r in range(3)
    )
    lines = list(lines)
    lines += [[board[r][c] for r in range(3)] for c in range(3)]
    lines += [[board[i][i] for i in range(3)], [board[i][2 - i] for i in range(3)]]
    for line in lines:
        if line[0] != " " and line[0] == line[1] == line[2]:
            return line[0]
    if all(board[r][c] != " " for r in range(3) for c in range(3)):
        return "draw"
    return None


def play_interactive() -> None:
    board = empty_board()
    turn = "X"
    print_board(board)
    while True:
        w = winner(board)
        if w:
            print(f"Game over: {w}")
            return
        raw = input(f"Player {turn} (row col 0-2): ").strip()
        parts = raw.split()
        if len(parts) != 2:
            print("Enter row and column.")
            continue
        try:
            r, c = int(parts[0]), int(parts[1])
        except ValueError:
            print("Numbers only.")
            continue
        if r not in range(3) or c not in range(3) or board[r][c] != " ":
            print("Illegal move.")
            continue
        board[r][c] = turn
        turn = "O" if turn == "X" else "X"
        print_board(board)


def run_smoke() -> None:
    """Predetermined moves: X wins top row."""
    board = empty_board()
    moves = [("X", 0, 0), ("O", 1, 0), ("X", 0, 1), ("O", 1, 1), ("X", 0, 2)]
    for who, r, c in moves:
        assert board[r][c] == " "
        board[r][c] = who
    assert winner(board) == "X"
    print("SMOKE OK")


def main() -> None:
    if "--smoke" in sys.argv:
        run_smoke()
        return
    play_interactive()


if __name__ == "__main__":
    main()