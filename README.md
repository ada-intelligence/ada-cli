# Ada CLI

**PUBLIC REPOSITORY** - Command-line interface for Ada browser automation.

## Installation

### From crates.io (when published)

```bash
cargo install ada-cli
```

### From source

```bash
git clone https://github.com/ada-intelligence/ada-cli.git
cd ada-cli
cargo install --path .
```

## Usage

### Analyze a Website

```bash
ada analyze https://example.com
```

### Run Automation

```bash
# Run saved pattern
ada run pattern-123

# Run with parameters
ada run pattern-123 --param username=user --param password=pass
```

### Network Commands

```bash
# Join Ada Network
ada network join

# Share pattern
ada network share pattern-123

# Check earnings
ada network earnings
```

## Commands

- `ada analyze <url>` - Analyze a website for patterns
- `ada run <pattern-id>` - Execute saved automation pattern
- `ada network join` - Connect to Ada P2P network
- `ada network share <pattern>` - Share pattern with network
- `ada network earnings` - Check token earnings
- `ada patterns list` - List saved patterns
- `ada patterns export <id>` - Export pattern as JSON
- `ada config` - Configure Ada settings

## Configuration

Config file: `~/.ada/config.toml`

```toml
[api]
url = "http://localhost:8080"

[network]
enabled = true
node_id = "auto"

[patterns]
storage = "~/.ada/patterns"
```

## Examples

```bash
# Analyze and save pattern
ada analyze https://github.com/login --save login-github

# Run headless automation
ada run login-github --headless --param user=myuser

# Export pattern for sharing
ada patterns export login-github > pattern.json

# Join network and share
ada network join
ada network share login-github
```

## License

MIT License
