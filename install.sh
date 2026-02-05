#!/usr/bin/env bash
set -euo pipefail

INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/bin}"

echo "Building rtsh..."
cargo build --release

echo "Installing binary to $INSTALL_DIR..."
mkdir -p "$INSTALL_DIR"
cp target/release/rtsh "$INSTALL_DIR/"

# Detect shell and install completions
install_bash_completions() {
    local dir="${XDG_DATA_HOME:-$HOME/.local/share}/bash-completion/completions"
    mkdir -p "$dir"
    "$INSTALL_DIR/rtsh" --completions bash > "$dir/rtsh"
    echo "Installed bash completions to $dir/rtsh"
}

install_zsh_completions() {
    local dir="${XDG_DATA_HOME:-$HOME/.local/share}/zsh/site-functions"
    mkdir -p "$dir"
    "$INSTALL_DIR/rtsh" --completions zsh > "$dir/_rtsh"
    echo "Installed zsh completions to $dir/_rtsh"
    echo "Note: ensure $dir is in your \$fpath"
}

install_fish_completions() {
    local dir="${XDG_CONFIG_HOME:-$HOME/.config}/fish/completions"
    mkdir -p "$dir"
    "$INSTALL_DIR/rtsh" --completions fish > "$dir/rtsh.fish"
    echo "Installed fish completions to $dir/rtsh.fish"
}

case "${SHELL##*/}" in
    bash) install_bash_completions ;;
    zsh)  install_zsh_completions ;;
    fish) install_fish_completions ;;
    *)    echo "Unknown shell, skipping completions" ;;
esac

echo "Done. Ensure $INSTALL_DIR is in your PATH."
