<div align="center">

<!-- Social preview -->
<img src="og-preview.png" alt="TeleSpotter — Phone Number OSINT in Rust" width="100%" />

<!-- Animated Typing Header -->
<a href="https://github.com/thumpersecure/telespotter">
  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=700&size=28&duration=3000&pause=1000&color=00D4FF&center=true&vCenter=true&multiline=true&repeat=true&width=600&height=100&lines=%F0%9F%93%9E+TELESPOTTER+%F0%9F%94%8D;Phone+Number+OSINT+Tool;Written+in+Rust+%F0%9F%A6%80" alt="TeleSpotter" />
</a>

<!-- Compact ASCII Logo -->
```
  ______     __     ____                  __  __
 /_  __/__  / /__  / __/__  ___  ______  / /_/ /____  _____
  / / / _ \/ / _ \_\ \/ _ \/ _ \/ __/ / / __/ __/ _ \/ ___/
 / / /  __/ /  __/___/ .__/\___/\__/\__/\__/\__/\___/_/
/_/  \___/_/\___/   /_/                           v3.0.0
```

<!-- Blue Gradient Line -->
<img src="https://capsule-render.vercel.app/api?type=rect&color=gradient&customColorList=0,2,2,5,30&height=2&section=header" width="100%"/>

<!-- Badges -->
[![License](https://img.shields.io/badge/License-MIT-00d4ff?style=for-the-badge)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.85+-ff6b35?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Version](https://img.shields.io/badge/Version-3.0.0_beta-7c3aed?style=for-the-badge)](https://github.com/thumpersecure/telespotter)
[![Stars](https://img.shields.io/github/stars/thumpersecure/telespotter?style=for-the-badge&color=fbbf24)](https://github.com/thumpersecure/telespotter)

**A blazingly fast phone number OSINT tool** — Search across multiple engines to gather intelligence on any US phone number. Every number is searched in **10 format variations** (dashed, parenthesized, quoted exact-match, E.164 and international) to maximize hits.

<img src="https://capsule-render.vercel.app/api?type=rect&color=gradient&customColorList=0,2,2,5,30&height=2&section=header" width="100%"/>

</div>

> [!WARNING]
> **3.0.0 is a BETA release.** What changed:
> - **HTTP client switched from `reqwest` to [`wreq`](https://crates.io/crates/wreq)** with Chrome browser emulation (TLS, HTTP/2 and headers all come from one Chrome profile). The `--random-ua` flag is gone — a hand-set User-Agent would contradict the emulated fingerprint.
> - **People-search sites removed** (Whitepages, TruePeopleSearch, FastPeopleSearch, ThatsThem, USPhoneBook, and the `-p` / `--people-search` flags). All five now sit behind Cloudflare/CloudFront bot challenges, so the scrapers returned nothing useful.
> - **Google = Custom Search API only.** Google's HTML results page now requires JavaScript, so scraping was removed. Set `GOOGLE_API_KEY` and `GOOGLE_SEARCH_ENGINE_ID` to use Google; without them Google is skipped with a one-line notice. See [GOOGLE_API_SETUP.md](GOOGLE_API_SETUP.md).
> - Results now include a `url` field (Bing redirect links are unwrapped to the real destination).
>
> See [MIGRATION.md](MIGRATION.md) for details.

## ⚡ Quick Start

```bash
git clone https://github.com/thumpersecure/telespotter.git && cd telespotter
cargo build --release
./target/release/telespotter 5551234567 -c -s
```

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## 🌟 Features Overview

### 🔍 Smart Search Technology
- **10 phone format variations** (example `555-123-4567`):
  - `555-123-4567`, `5551234567`, `(555) 123-4567`, `+15551234567` (E.164)
  - `"555-123-4567"`, `"5551234567"`, `"(555) 123-4567"`, `"+1 555-123-4567"` (quoted exact-match)
  - `+1 555-123-4567` (international), `"555.123.4567"`
- **No double quoting** — quoted formats are sent unchanged; Google/Bing wrap unquoted formats in quotes for exact-match
- **DuckDuckGo gets unquoted formats only** (it challenges quoted queries); Bing handles both
- **Google = Custom Search API only** — needs `GOOGLE_API_KEY` and `GOOGLE_SEARCH_ENGINE_ID`; Google HTML scraping needs JavaScript now and was removed

### 🎭 Anti-Detection
- **Chrome browser emulation** via `wreq` — TLS (JA3/JA4), HTTP/2 settings and headers from one Chrome profile
- **Configurable rate limiting** — Adjustable delays between requests
- **Backoff retries** — on network errors only; block/CAPTCHA pages are logged once and that engine is skipped for the remaining formats

### 📊 Pattern Analysis Engine
| Data Type | Extraction Details |
|-----------|-------------------|
| 📛 **Names** | 2-3 word capitalized names with smart filtering |
| 📍 **Locations** | All 50 US states + DC, city-state combos, ZIP codes |
| 📧 **Emails** | Filtered for false positives (excludes example.com, noreply@, etc.) |
| 👤 **Usernames** | @mentions and social profile URLs |
| 🔗 **Social URLs** | Facebook, Twitter/X, Instagram, LinkedIn, TikTok, Snapchat, YouTube, Pinterest |

### 🔧 OSINT Tool Integration
| Tool | Purpose | Command |
|------|---------|---------|
| 🔎 **Sherlock** | Username search across 400+ sites | `--sherlock` |
| 🐦 **Blackbird** | Email account discovery | `--blackbird` |
| 📱 **email2phonenumber** | Reverse email-to-phone lookup | `--email2phone` |

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## 🔍 Search Sources

| Engine | Method | Formats |
|--------|--------|---------|
| Google | Custom Search JSON API (keys required) | all 10 |
| Bing | HTML (Chrome emulation) | all 10 |
| DuckDuckGo | Lite HTML (Chrome emulation) | unquoted only |
| Dehashed | v2 API (`DEHASHED_API_KEY`, only with `-e dehashed`) | all 10 |

People-search sites (Whitepages, TruePeopleSearch, FastPeopleSearch, ThatsThem, USPhoneBook) were **removed in 3.0.0** because they all sit behind Cloudflare/CloudFront bot challenges.

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## 🔎 OSINT Tool Integration

TeleSpotter automatically detects found usernames and emails, then offers to run external OSINT tools:

### Sherlock — Username Search
Searches 400+ social networks for matching usernames.
```bash
# Auto-run on found usernames
telespotter 5551234567 --sherlock

# Or get prompted after scan finds usernames
telespotter 5551234567
# Output: "Found 3 username(s). Run Sherlock to find social media profiles? (y/n)"
```
**Install:** `pip install sherlock-project`

### Blackbird — Email Search
Searches for accounts associated with found email addresses.
```bash
# Auto-run on found emails
telespotter 5551234567 --blackbird

# Or get prompted after scan finds emails
telespotter 5551234567
# Output: "Found 2 email(s). Run Blackbird to search for accounts? (y/n)"
```
**Install:** `pip install blackbird`

### email2phonenumber — Reverse Lookup
Attempts to find phone numbers associated with email addresses.
```bash
# Auto-run reverse lookup
telespotter 5551234567 --email2phone
```
**Install:** `pip install email2phonenumber`

### Skip All Prompts
```bash
# For scripting - no interactive prompts
telespotter 5551234567 --no-osint-prompts -s

# Auto-run all tools without prompts
telespotter 5551234567 --sherlock --blackbird --email2phone
```

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## 🚀 Usage

### Interactive Mode
```bash
# Prompts for phone number, save options, and OSINT tools
telespotter
```

### Direct Input
```bash
# Accepts multiple input formats
telespotter 5551234567
telespotter "(555) 123-4567"
telespotter 1-555-123-4567
telespotter 15551234567
```

### Common Workflows

```bash
# Full OSINT scan with all features
telespotter 5551234567 -c -s --sherlock --blackbird

# Automated scripting (no prompts)
telespotter 5551234567 -q --no-osint-prompts -s -f json

# Specific search engines only
telespotter 5551234567 -e google -e bing

# High-volume with rate limiting
telespotter 5551234567 --delay 3 --retries 3
```

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## 📋 Complete CLI Reference

```
USAGE: telespotter [OPTIONS] [PHONE_NUMBER]

ARGUMENTS:
  [PHONE_NUMBER]              10 or 11 digit US phone number (any format)

CORE OPTIONS:
  -d, --debug                 Show errors and sample results
  -q, --quiet                 Minimal output (for scripting)
  -s, --save                  Auto-save results to file
  -c, --concurrent            Parallel engine searches (faster)

SEARCH CONFIGURATION:
  -n, --num-results <N>       Results per engine [default: 5]
  -e, --engines <ENGINE>      google, bing, duckduckgo, dehashed, all [default: all]
  -t, --timeout <SECS>        HTTP request timeout [default: 10]
      --delay <SECS>          Delay between requests [default: 1]
      --retries <N>           Retry attempts on network errors [default: 2]

OUTPUT OPTIONS:
  -o, --output <FILE>         Custom output file path
  -f, --format <FMT>          json, csv, txt [default: json]
      --no-color              Disable colored terminal output
      --max-names <N>         Max names to show [default: 10]
      --max-locations <N>     Max locations to show [default: 10]
      --max-emails <N>        Max emails to show [default: 10]
      --max-usernames <N>     Max usernames to show [default: 10]

OSINT TOOL INTEGRATION:
      --sherlock              Auto-run Sherlock on found usernames
      --blackbird             Auto-run Blackbird on found emails
      --email2phone           Auto-run email2phonenumber
      --no-osint-prompts      Skip all OSINT tool prompts

HELP:
  -h, --help                  Print help
  -V, --version               Print version
```

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## 📁 Output Formats

### JSON (default)
Includes version, timestamp, all results (each with `title`, `snippet`, `source`, `url`), and pattern analysis:
```json
{
  "version": "3.0.0",
  "timestamp": "2024-01-15T10:30:00Z",
  "phone_number": "5551234567",
  "search_formats": ["555-123-4567", "(555) 123-4567", ...],
  "results": { ... },
  "pattern_analysis": { ... }
}
```

### CSV
Properly escaped with quote handling and newline sanitization:
```
Source,Title,Snippet,URL
"Bing","John Smith - Phone","Located in Philadelphia, PA...","https://example.com/listing"
```

### TXT
Human-readable report with sections for names, locations, emails, usernames, and each result's URL.

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## ⚡ Performance

| Metric | Python | Rust | Improvement |
|--------|--------|------|-------------|
| Execution | 65s | 18s | **3.6x faster** |
| Memory | 48MB | 8MB | **6x less** |
| Startup | 800ms | 2ms | **400x faster** |
| Binary | Interpreter | 4.2MB | Single file |

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## 🛠️ Installation

### From Source
```bash
# Prerequisites: Rust 1.85+, plus cmake, clang and perl (wreq builds BoringSSL)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build
git clone https://github.com/thumpersecure/telespotter.git
cd telespotter
cargo build --release

# Install system-wide (optional)
cargo install --path .
```

### Environment Variables (Optional)
```bash
# Required for Google (Custom Search API; Google HTML scraping needs JavaScript now)
export GOOGLE_API_KEY="your-api-key"
export GOOGLE_SEARCH_ENGINE_ID="your-cx-id"
```

### Optional OSINT Tools
```bash
pip install sherlock-project    # Username search
pip install blackbird           # Email search
pip install email2phonenumber   # Reverse lookup
```

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## 📁 Project Structure

```
telespotter/
├── main.rs              # CLI, orchestration, OSINT integration
├── phone.rs             # Phone number parsing & format generation
├── search.rs            # wreq client (Chrome emulation), SearchResult, quoting/truncation helpers
├── parser.rs            # Regex patterns for names, locations, emails, usernames
├── analysis.rs          # Pattern counting & result aggregation
├── google.rs            # Google Custom Search API
├── bing.rs              # Bing scraper (+ redirect URL unwrapping)
├── duckduckgo.rs        # DuckDuckGo lite scraper (unquoted formats)
└── dehashed.rs          # Dehashed v2 API
```

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## 🆘 Troubleshooting

| Issue | Solution |
|-------|----------|
| 0 results | Use `-d` to see errors; wait 10-15 min if rate limited |
| Google skipped | Set `GOOGLE_API_KEY` and `GOOGLE_SEARCH_ENGINE_ID` (see GOOGLE_API_SETUP.md) |
| Timeouts | Increase with `-t 30`; check firewall/proxy settings |
| Rate limited / blocked | Use `--delay 3`; a blocked engine is skipped for the rest of the run |
| Build errors | Run `rustup update && cargo clean && cargo build --release`; make sure cmake, clang and perl are installed |
| UTF-8 errors | Fixed in v2.1 - update to latest version |

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## 🔒 Legal Notice

> **For legitimate investigative purposes only.**

- ✅ Uses publicly available search data
- ✅ Respects rate limits with configurable delays
- ❌ Do not use for harassment or stalking
- ❌ Do not violate terms of service
- ❌ Verify compliance with local laws

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

## 📦 Dependencies

| Crate | Purpose |
|-------|---------|
| `tokio` | Async runtime |
| `wreq` / `wreq-util` | HTTP client with Chrome browser emulation |
| `scraper` | HTML parsing |
| `clap` | CLI argument parsing |
| `colored` | Terminal colors |
| `serde` / `serde_json` | JSON serialization |
| `regex` / `lazy_static` | Pattern matching |
| `base64` | Bing redirect URL decoding |
| `chrono` | Timestamps |
| `anyhow` | Error handling |

<img src="https://capsule-render.vercel.app/api?type=rect&color=0:00d4ff,100:7c3aed&height=1" width="100%"/>

<div align="center">

**Created by [Spin Apin](https://github.com/thumpersecure)**

[![GitHub](https://img.shields.io/badge/GitHub-thumpersecure-181717?style=for-the-badge&logo=github)](https://github.com/thumpersecure)

<sub>Made with 🦀 Rust for OSINT professionals</sub>

**⚡ Fast • 🔒 Safe • 🎯 Effective**

<img src="https://capsule-render.vercel.app/api?type=waving&color=gradient&customColorList=0,2,2,5,30&height=100&section=footer"/>

</div>

Made by [justinhorn.pro](https://justinhorn.pro)
