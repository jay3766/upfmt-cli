# upfmt-cli

`upfmt` turns a raw uptime value in seconds into something readable, so you can
stop doing division in your head when you check how long a box has been up.

```console
$ upfmt 93784
1d 2h 3m
```

That is the whole idea: one number in, a short day/hour/minute string out.

## Quick start

Build it with Cargo and run the binary directly:

```console
$ cargo build --release
$ ./target/release/upfmt 93784
1d 2h 3m
```

If you leave the argument off, `upfmt` reads the first column of
`/proc/uptime`, which is handy on a Linux host:

```console
$ upfmt
12d 4h 51m
```

## How it works

1. The argument (or the first field of `/proc/uptime`) is parsed as a whole
   number of seconds.
2. The value is split into days, hours, minutes and leftover seconds using
   plain integer division.
3. Zero units at the front are dropped, and anything under a minute is shown
   as seconds instead: `upfmt 45` prints `45s`.

The splitting lives in `src/lib.rs` so the tests can call it without going
through the command line.

## Output rules

| Input    | Output     | Why                                   |
|----------|------------|---------------------------------------|
| `93784`  | `1d 2h 3m` | days, hours and minutes all present   |
| `3600`   | `1h 0m`    | no days, but hours stay               |
| `45`     | `45s`      | below one minute, seconds are clearer |
| `--help` | usage text | prints help and exits with 0          |

Exit codes are boring on purpose: `0` on success, `1` when the value cannot be
parsed or `/proc/uptime` cannot be read.

## Development

```console
$ cargo test
$ cargo check --all-targets
```

The crate uses only the standard library, so there is nothing to install
beyond a Rust toolchain.

## Limitations

- Seconds are truncated, not rounded, when read from `/proc/uptime`.
- The no-argument mode assumes a Linux host with `/proc/uptime` present.
- Very large values are fine, but anything past `u64::MAX` is rejected.
