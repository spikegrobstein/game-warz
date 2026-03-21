# game-warz

`game-warz` is a terminal app for ranking a list of items with the Elo rating system.

You provide a text file with one item per line. The app then shows two items side by side, you pick the winner with the arrow keys, and the rankings keep updating until you quit. When you exit, the program prints the current full ranking in descending Elo order.

You can also feed the app one of its own prior outputs to resume from those saved Elo ratings. Each new run starts its on-screen comparison counter from zero.

## What It Does

- Loads either a plain text file of items or a previous ranking export
- Uses Elo to maintain a live ranking as you make pairwise choices
- Displays items in a split-screen terminal UI built with `ratatui`
- Lets you choose the left or right item with the arrow keys
- Lets you skip a matchup with `Esc`
- Supports undo with `Backspace` or `Delete`
- Shows a running comparison counter while you rank
- Prints final output as `#. item (rating)` when you quit

The app keeps everything in memory for the current session. There is no save or resume support yet.

## Input Format

Create a text file with one item per line:

```text
Half-Life 2
Portal 2
Disco Elysium
Hades
Outer Wilds
```

Blank lines are ignored. Duplicate names are allowed and are treated as separate entries.

You can also resume from a previously exported ranking file in this format:

```text
1. Outer Wilds (1534)
2. Hades (1518)
3. Portal 2 (1499)
```

When you load a ranking export, the item names and rounded Elo ratings are imported as the new starting state for the session.

## Running It

Build and run with Cargo:

```bash
cargo run -- path/to/items.txt
```

You can also build first and run the binary directly:

```bash
cargo build
./target/debug/game-warz path/to/items.txt
```

## Controls

- `Left Arrow` - choose the item on the left
- `Right Arrow` - choose the item on the right
- `Esc` - skip the current matchup and move on
- `Backspace` or `Delete` - undo the previous choice
- `q` - quit and print the current rankings

Each selection triggers a quick fill animation so you get immediate visual confirmation before the next matchup appears.

## Example Output

```text
1. Outer Wilds (1534)
2. Hades (1518)
3. Portal 2 (1499)
4. Disco Elysium (1487)
5. Half-Life 2 (1462)
```

## Development

Useful commands:

```bash
cargo fmt
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## Built With OpenCode / Codex

This project was written entirely using OpenCode / Codex in about 15 minutes: idea, scaffolding, TUI flow, Elo logic, undo support, docs, and polish.
