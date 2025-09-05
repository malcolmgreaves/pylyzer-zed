# Pylyzer Extension for Zed

## Pre-requisites

* `cargo install pylyzer`

## Installation

Search `pylyzer` in the zed extensions. Click to install.

## Enable

Disable `pyright` and enable `pylyzer` in your settings.

```jsonc
{
  "languages": {
    "Python": {
      "language_servers": ["pylyzer", "!pyright"]
  },
}
```

## Configure

Configure under `lsp.pylyzer.settings` as required.

The "binary" setting is optional, if not set, `pylyzer` will be searched for in your `PATH`.

```jsonc
{
  "lsp": {
    "pylyzer": {
      "binary": {
        "path": "$HOME/.cargo/bin/pylyzer",
      },
      "settings": {
        "python": {
          "pythonPath": ".venv/bin/python"
        }
      }
    }
  }
}
```
