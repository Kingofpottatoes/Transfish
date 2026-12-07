# Traversal — rules reference

This file is the **reference** for the engine: every rule implemented in the code must match a line here.
When a test fails, check this file first to know whether the bug is in the code or in the rule.

Source: the official rules of [Traversal](https://www.traversalgame.com/), rewritten as a precise specification.
The last section lists the questions that are still **open**.

---

## 1. Overview

| | |
|---|---|
| Players | 2 (Player 1 = Red, Player 2 = Blue). **Player 1 plays first** |
| Board | 10 × 10 grid, each square has a height |
| Pieces | 6 per player: 2 Explorers, 2 Vanguards, 2 Sentinels |
| Randomness | only the terrain, generated before the game. No randomness during play, no hidden information |
| Goal | move pieces off the opposite edge of the board to score points |

---

## 2. Board

### 2.1 Coordinates used by the engine

The official rules number rows and columns from 1. **This engine uses 0-based coordinates**, like the code:

- rows **0 to 9**: row 0 is Player 1's starting row, row 9 is Player 2's starting row;
- columns **0 to 9**, from left to right as seen by Player 1;
- a square is stored as a single index: `square = row × 10 + column` (0 to 99).

### 2.2 Terrain

- Each square has an integer **height**.
- Two **orthogonally** adjacent squares differ in height by **at most 2**.
- A new terrain is generated for every game. Terrains are balanced between the players, but **rarely symmetric**.
- Terrain modes (generation styles): Random, Mountains, Valleys, Highlands, Woodlands, Desert. How each mode is generated is not documented.

---

## 3. Pieces

Movement + Strength = 6 for every piece.

| Type | Movement | Strength | Points when finished |
|---|---|---|---|
| Explorer | 5 | 1 | 1 |
| Vanguard | 4 | 2 | 2 |
| Sentinel | 3 | 3 | 3 |

### 3.1 Starting setup

Pieces are **centered** on columns **2 to 7** (0-based), in this order from column 2 to column 7:

```
column:  2  3  4  5  6  7
piece:   S  V  E  E  V  S
```

- Player 1: on **row 0**, exits through the **top edge** (beyond row 9).
- Player 2: on **row 9**, same order (the setup is symmetric), exits through the **bottom edge** (beyond row 0).

---

## 4. Turn

On their turn, a player chooses **exactly one** of their pieces and does **one** of these actions:

1. **Move** it to an empty square (section 5);
2. **Attack**: move it onto an enemy's square and capture it (section 6);
3. **Finish**: move it off the board (section 7).

Then the turn passes to the opponent.

---

## 5. Movement

### 5.1 Normal movement

- A piece moves **orthogonally** (up, down, left, right), one square at a time, and may change direction during its move.
- Each step costs Movement points:
  - same height: **1**;
  - different height: **|height difference| + 1** (going up or down costs the same).
- The total cost of the path must be **≤ the piece's Movement**.
- A piece **cannot pass through** any other piece (friend or foe).
- A piece **cannot end** its move on the square it started from.
- A piece may stop before using all its Movement.

### 5.2 Explorer special moves

Instead of its normal movement, an Explorer may do **one** of these, from the square where it starts the turn:

- **Diagonal step**: move 1 square diagonally, whatever the height difference;
- **Orthogonal leap**: move exactly 2 squares in one cardinal direction, whatever the heights.

These special moves are standalone actions: each one **consumes all the Explorer's Movement**, so it cannot be combined with normal movement (and the Explorer cannot finish in the same turn).
An Explorer **can capture** with its diagonal step (the target square holds an enemy, see section 6).
The diagonal step ignores heights for its **Movement cost** only. For **combat**, a diagonal capture is resolved like any normal attack: the height modifier of section 6.2 applies.

---

## 6. Combat

### 6.1 How an attack works

An attack works **like a capture in chess**: the attacker **moves onto the enemy's square** and the enemy is removed.

- The **enemy's square** is the **last square** of a legal move (section 5): for a normal move, the total path cost **including the last step onto the enemy's square** must be ≤ the attacker's Movement.
- All the **other** squares of the path must be empty.
- The only difference with chess: if the attacker is **not strong enough** (section 6.2), it **cannot** move onto that square at all.
- The attacker ends its turn **on the captured piece's square**. The captured piece is removed from the game for good.

### 6.2 Strength comparison

```
Attacker = base Strength + height modifier + allies + Vanguard bonus
Defender = base Strength + reinforcements
```

- **Height modifier**, comparing the square where the attacker **started the turn** with the target's square:
  - attacker higher: **+1** (whatever the difference);
  - attacker lower: **−1** (whatever the difference);
  - same height: **0**.
- **Allies**: each **other** friendly piece adjacent to the target adds **its base Strength** to the attack.
- **Reinforcements**: each friendly piece adjacent to the defender adds **+1** to the defense.
- **"Adjacent"** means the 4 **orthogonal** neighbours (forward, backward, left, right), as stated in the official tutorial.
- Allies and reinforcements are counted with the attacker **already on the target's square**, as if the move had been made (in practice it is a single move).
- If **Attacker ≥ Defender**, the capture is legal (**the attacker wins ties**). If **Attacker < Defender**, the move is **not legal**.
- The modifiers only apply in their own role: a piece's **attack** is always its base Strength plus the attack modifiers, and only its **defense** is increased by reinforcements.

### 6.3 Vanguard bonus

A Vanguard gets **+1** attack strength when the **cheapest path cost to the target's square** is **exactly 4** (it uses all its Movement on the shortest path).

### 6.4 Examples (from the official rules)

1. Red Vanguard (2) attacks downhill (+1) → **3**. Blue Vanguard (2) with one adjacent friend (+1) → **3**. 3 ≥ 3: Blue is captured.
2. Red Explorer (1) with an allied Vanguard adjacent to the target (+2) → **3**. Blue Sentinel (3) alone → **3**. 3 ≥ 3: Blue is captured.

---

## 7. Finishing and scoring

- To **finish**, a piece steps off the board beyond its **last row** (row 9 for Player 1, row 0 for Player 2).
- Stepping off costs **exactly 1** Movement point, whatever the height of the last square.
- A piece can **reach** its last row **and** step off in the **same turn**, as long as the total cost (path + 1) is ≤ its Movement.
- A finished piece is removed from the board and its owner scores **its Strength** (1, 2 or 3).

---

## 8. End of the game

Checked after every move, in this order:

1. **Sentinel victory**: if the **very first** piece to finish (of either player) is a **Sentinel**, its owner **wins immediately**.
2. **Standard end**: the game ends as soon as **two pieces in total** have finished (of either player). The higher score wins; equal scores are a draw.
3. **No pieces left**: a player who has **no piece left on the board** (all captured) loses. A player cannot run out of pieces by finishing them, since the game ends after two pieces have finished.
4. **Move limit**: when **200 moves in total** (both players together) have been played, the game ends:
   - the higher score wins (even if only one player has scored);
   - if neither player has scored: the player whose piece is **closest to finishing** (fewest rows left to cross) wins;
   - if both closest pieces are equally close: the piece with the higher **Strength** wins;
   - if they are also equally strong: draw.

---

## 9. Open questions

- **Heights**: minimum and maximum value of a square's height?
- **No legal move**: can a player pass? What happens if a player has no legal move?
- **Explorer leap**: can it jump **over** a piece? Can it **capture** (land on an enemy)?