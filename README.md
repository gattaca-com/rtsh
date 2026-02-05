# rtsh

Fuzzy-matching SSH connections via Teleport's `tsh`.

## Install

```bash
./install.sh
```

Installs binary to `~/.local/bin` and shell completions for your current shell.

## Usage

```bash
# Interactive mode - fuzzy select from all machines
rtsh

# Direct connection (fuzzy matched)
rtsh example-machine

# Override username
rtsh -u admin example-machine
```

## Config

Location: `~/.config/rtsh/config.toml`

```toml
username = "example"
```

On first run without config, prompts for username and saves it.

## License

GPL-3.0
