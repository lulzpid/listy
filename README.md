# listy

A current-events wordlist generator for ffuf content discovery, in Rust.

`listy` merges three live sources into one recency-ranked wordlist:

- **News headlines** from any RSS or Atom feeds you configure.
- **X / Twitter trends** scraped from getdaytrends.com (trends24.in fallback).
- **AssetNote** curated content-discovery corpora (wordlists.assetnote.io).

Fresh, trending terms rank at the top; the large AssetNote corpus follows as a
deduplicated base layer. ffuf tries words top-down, so the terms most likely to
appear in today's URLs get fuzzed first.

## Build

```sh
cargo build --release
```

## Use

```sh
# one-shot: read config, write the wordlist
listy generate -c listy.toml -o wordlist.txt

# stay current: re-run on a timer
listy generate -c listy.toml --watch 1h

# run a command after each successful write (e.g. commit the list)
listy generate -c listy.toml --watch 1h --on-update "git add wordlist.txt && git commit -m wl && git push"

# list the source kinds
listy sources list
```

Then fuzz:

```sh
ffuf -w wordlist.txt -u https://target/FUZZ
```

## Configure

`listy.toml`:

```toml
[output]
path = "wordlist.txt"

[state]
retain_days = 30              # dynamic terms unseen this long roll off
path = ".listy-state.json"

[tokenize]
min_len = 3                   # drop tokens shorter than this
keep_case = false             # also emit original-case variants when true

[rss]
enabled = true
feeds = [
    "https://feeds.bbci.co.uk/news/rss.xml",
    "https://hnrss.org/frontpage",
]

[assetnote]
enabled = true
lists = ["httparchive_parameters_top_1m"]   # filename stems; newest dated file wins
max_bytes = 52428800                          # per-list download cap
cache_dir = ".listy-cache"

[x_trends]
enabled = true
locations = ["united-states", "worldwide"]    # getdaytrends/trends24 URL slugs
```

## How it works

- Each source runs behind a `Source` trait and fetches concurrently. One source
  failing is logged and skipped; it never aborts a run.
- Headlines and trends are tokenized for ffuf: lowercased, stripped to
  `[a-z0-9-]`, split on whitespace, with a hyphenated whole-phrase slug added as
  a path candidate. Stopwords and short tokens drop out; the slug is exempt.
- A small JSON state file tracks each dynamic term's first-seen time, last-seen
  time, and hit count. Terms sort by recency, then frequency, then alphabetically.
- AssetNote lists download once and cache on disk. They are not tokenized; they
  form the base layer, deduplicated against the dynamic terms.
- The output file is rewritten atomically each run.

## License

The Unlicense. See [LICENSE.md](LICENSE.md).
