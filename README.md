# Skalnix

**A Nix-based game library manager for Linux**

Skalnix is a modern, declarative game library manager that leverages Nix's reproducibility and immutability to provide a superior gaming experience on Linux. Built with Rust and the iced GUI framework.

## Features (Planned)

- **Declarative Game Management**: Manage your game library using Nix's declarative approach
- **Browse & Install**: Discover and install games from nixpkgs
- **Play Time Tracking**: Automatically track how long you play each game
- **Wine Integration**: Run Windows games with Wine-GE support
- **Custom Derivations**: Package games not in nixpkgs with a GUI wizard
- **Metadata & Cover Art**: Beautiful UI with automatically fetched game metadata
- **Collections**: Organize games into custom collections
- **GOG & Epic Games**: Integrate with your existing game libraries
- **Mod Management**: Install and manage mods for your games

## Current Status

🚧 **Phase 0: Foundation** - Complete!

The project is currently in early development. Phase 0 (project foundation) is complete, which includes:

- ✅ Rust project structure with iced framework
- ✅ Nix development environment
- ✅ Database schema (SQLite)
- ✅ Basic Nix integration layer
- ✅ Core data models
- ✅ CI/CD pipeline

**Next up**: Phase 1 - MVP (Nixpkgs game browser and launcher)

See [roadmap.md](./roadmap.md) for the complete development plan.

## Requirements

- **Nix** (2.18 or later) with flakes enabled
- **Linux** (X11 or Wayland)
- **Vulkan** support (for iced renderer)

## Development Setup

### Using Nix (Recommended)

1. Clone the repository:
   ```bash
   git clone https://github.com/ekala-project/skalnix.git
   cd skalnix
   ```

2. Enter the development environment:
   ```bash
   nix develop
   ```

3. Build the project:
   ```bash
   cargo build
   ```

4. Run Skalnix:
   ```bash
   cargo run
   ```

### Enable Nix Flakes

If you haven't enabled flakes yet, add this to `~/.config/nix/nix.conf`:

```
experimental-features = nix-command flakes
```

## Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Using Nix
nix build
```

## Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

## Code Quality

```bash
# Format code
cargo fmt

# Lint with clippy
cargo clippy

# Run all checks
cargo fmt --check && cargo clippy -- -D warnings && cargo test
```

## Project Structure

```
skalnix/
├── src/
│   ├── main.rs           # Application entry point
│   ├── ui/               # iced GUI components
│   ├── nix/              # Nix integration layer
│   ├── db/               # Database operations
│   ├── models/           # Data structures
│   └── utils/            # Utility functions
├── assets/               # Icons, fonts, etc.
├── tests/                # Integration tests
├── flake.nix            # Nix flake definition
├── Cargo.toml           # Rust dependencies
└── roadmap.md           # Development roadmap
```

## Architecture

Skalnix uses the **Elm architecture** (Model-View-Update) via the iced framework:

- **Model**: Application state (game library, UI state, settings)
- **Message**: Events (user actions, async results)
- **update()**: State transitions based on messages
- **view()**: Renders UI from current state

### Key Components

- **Nix Integration**: Executes Nix commands to query, install, and manage packages
- **Database**: SQLite for storing game metadata, play time, and collections
- **UI**: iced-based GUI with dark/light theme support
- **Async Runtime**: tokio for non-blocking operations

## Data Storage

- **Database**: `~/.local/share/skalnix/skalnix.db`
- **Config**: `~/.config/skalnix/`
- **Cache**: `~/.cache/skalnix/`
- **Cover Art**: `~/.cache/skalnix/covers/`

## Contributing

Contributions are welcome! This project is in early development, so there are many opportunities to help.

### How to Contribute

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Run tests and linting (`cargo test && cargo clippy`)
5. Commit your changes (`git commit -m 'Add amazing feature'`)
6. Push to the branch (`git push origin feature/amazing-feature`)
7. Open a Pull Request

### Development Guidelines

- Follow Rust best practices and idioms
- Write tests for new functionality
- Update documentation for user-facing changes
- Run `cargo fmt` and `cargo clippy` before committing
- Keep commits atomic and well-described

## Roadmap

See [roadmap.md](./roadmap.md) for the complete multi-phase development plan.

**Phases:**
- **Phase 0**: Foundation (Complete ✅)
- **Phase 1**: MVP - Nixpkgs game browser & launcher
- **Phase 2**: Enhanced UX & metadata
- **Phase 3**: Wine & Windows games
- **Phase 4**: Custom game derivations
- **Phase 5**: Advanced features (GOG, Epic, mods)
- **Phase 6**: Polish & distribution

## License

MIT License - see [LICENSE](LICENSE) for details

## Acknowledgments

- **Lutris**: Inspiration for the game library manager concept
- **nix-gaming**: Wine and gaming-related Nix packages
- **iced**: Modern Rust GUI framework
- **NixOS community**: For the amazing package manager

## Contact

- **Issues**: [GitHub Issues](https://github.com/ekala-project/skalnix/issues)
- **Discussions**: [GitHub Discussions](https://github.com/ekala-project/skalnix/discussions)

---

**Note**: Skalnix is in early development. Features and APIs may change significantly.
