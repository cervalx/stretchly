# Development Notes

## Compile on GitHub (Rust / Tauri macOS Apple Silicon)

Push `alternating-message-groups` to GitHub — [custom-macos.yml](.github/workflows/custom-macos.yml) runs `cargo test` and builds the lightweight Rust/Tauri `.dmg` automatically on `macos-latest`:

```sh
git push
```

Or trigger it manually from [Custom macOS build](https://github.com/cervalx/stretchly/actions/workflows/custom-macos.yml) via **Run workflow**, then download the `Stretchly-alternating-groups-macOS-arm64` `.dmg` artifact from the completed run.
