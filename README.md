# ratizza_chart

An interactive terminal pizza chart built with [Ratatui](https://ratatui.rs/).

![Ratizza interactive pizza chart demo](assets/ratizza-demo.gif)

## Run

```bash
cargo run
```

## Controls

- Type a label, press `Tab`, type a percentage, then press `Enter` to add a slice.
- `Tab` / `Shift-Tab`: switch input fields.
- `Up` / `Down`: select a slice.
- `e`: edit the selected slice.
- `d`: delete the selected slice.
- `q`, `Esc`, or `Ctrl-C`: quit.

The chart rejects entries that would exceed 100%. Any remaining amount is rendered as a gray
`Unfilled (N%)` segment so the gap is always visible.

## Reproduce the demo

The terminal recording is generated with [Betamax](https://github.com/joshka/betamax):

```bash
betamax run tapes/demo.tape
```
