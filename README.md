# World Clock implementation for iDot Matrix

World Clock implementation for iDot Matrix that displays up to 4 separate timezones.

The default timezones I picked are:

- Europe/Athens
- BER=Europe/Berlin
- Vancouver
- Asia/Singapore

You can supply your own like this:

```
cargo run --release -- \
  --city NYC=America/New_York \
  --city LON=Europe/London \
  --city TOK=Asia/Tokyo \
  --city SYD=Australia/Sydney \
  --brightness 40
```

The command line above also shows you how to set the matrix brightness, which
defaults to 40%.

## Build

```sh
cargo build --release

```

