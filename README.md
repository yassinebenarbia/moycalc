# Score calculator
This is a program I use to calculate my **ESTIMATED** final score on a give semester of my studying period, as of why I've written such thing, I just thought It would be cool to know/estimate my final score with some "good enough" estimates of my scores, but I didn't want to redo the same calculation over and over again, so here we are.

# Usage
First, you need have [cargo](https://crates.io/crates/cargo) installed, then clone this repo, cd into it and run:
```shell
cargo install --path ./ --locked
```
and you'll have the `moycalc` binary installed in `~/.cargo/bin/`, make sure that the `PATH` environement variable includes that path, and then you're good to go.
```
Calculate your final score

Usage: moycalc <COMMAND>

Commands:
  calculate  Calculate final score using concrete estimate of your scores
  predict    Estimate final score using prbablistic description of your scores
  help       Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```
check ./examples folder for config examples
