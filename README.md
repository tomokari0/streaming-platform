# Streaming Platform

A native desktop streaming platform built with Rust, Slint, GStreamer, and Firebase.

## Features

- **Native Performance**: Built entirely in Rust - no Electron, no WebView
- **Cross-Platform**: Windows 10/11, Linux (Ubuntu, Debian, Fedora)
- **Modern UI**: Slint declarative UI with dark theme, smooth animations
- **Streaming Engine**: GStreamer for HLS, DASH, MP4, MKV, WebM playback
- **Authentication**: Firebase Auth (Email/Password + Google OAuth 2.0 PKCE)
- **Database**: Cloud Firestore for categories, user data, watch history
- **Secure Storage**: System keyring for token storage (Windows Credential Manager / Linux Secret Service)

## Tech Stack

| Component | Technology |
|-----------|------------|
| Language | Rust (stable) |
| GUI | Slint 1.19 (declarative .slint DSL) |
| Multimedia | GStreamer 0.25 (HLS, DASH, adaptive streaming) |
| Auth | Firebase Authentication REST API |
| Database | Cloud Firestore REST API |
| Async | Tokio 1.40 |
| HTTP | reqwest 0.12 (rustls-tls) |
| Storage | keyring 3.0 (system credential manager) |

## Requirements

### Windows
- Windows 10/11
- GStreamer 1.20+ (install from [gstreamer.freedesktop.org](https://gstreamer.freedesktop.org/download/))
- Visual Studio 2022 Build Tools or Rust MSVC toolchain

### Linux
- Ubuntu 22.04+, Debian 12+, Fedora 38+
- GStreamer 1.20+ (`libgstreamer1.0-dev`, `libgstreamer-plugins-base1.0-dev`, `gstreamer1.0-plugins-*`)
- Wayland or X11
- `libssl-dev`, `pkg-config`

### Development
- Rust 1.75+ (stable)
- Cargo

## Quick Start

### 1. Clone and Configure

```bash
git clone <repository>
cd streaming-platform

# Copy example config
cp .env.example .env
cp config/app.toml config/local.toml
```

### 2. Configure Firebase

1. Create a Firebase project at [console.firebase.google.com](https://console.firebase.google.com)
2. Enable Authentication → Email/Password and Google sign-in
3. Create Firestore database in production mode
4. Set Security Rules (see `docs/firebase_setup.md`)
5. Copy credentials to `.env`:
   ```env
   FIREBASE_API_KEY=your_api_key
   FIREBASE_PROJECT_ID=your_project_id
   FIREBASE_AUTH_DOMAIN=your_project.firebaseapp.com
   FIREBASE_STORAGE_BUCKET=your_project.appspot.com
   GOOGLE_CLIENT_ID=your_google_client_id
   GOOGLE_CLIENT_SECRET=your_google_client_secret
   ```

### 3. Install GStreamer

**Windows:**
- Download from [gstreamer.freedesktop.org](https://gstreamer.freedesktop.org/download/)
- Run installer (select "Complete" installation)
- Add `C:\gstreamer\1.0\msvc_x86_64\bin` to PATH

**Linux (Ubuntu/Debian):**
```bash
sudo apt update
sudo apt install libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev \
    gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
    gstreamer1.0-plugins-bad gstreamer1.0-plugins-ugly \
    gstreamer1.0-libav pkg-config libssl-dev
```

**Linux (Fedora):**
```bash
sudo dnf install gstreamer1-devel gstreamer1-plugins-base-devel \
    gstreamer1-plugins-good gstreamer1-plugins-bad-free \
    gstreamer1-plugins-ugly-free gstreamer1-libav pkg-config openssl-devel
```

### 4. Build and Run

```bash
# Development
cargo run

# Release
cargo build --release
./target/release/streaming-platform
```

## Project Structure

```
streaming-platform/
├── src/
│   ├── main.rs              # Entry point
│   ├── app.rs               # Application initialization
│   ├── core/                # Core infrastructure
│   │   ├── config.rs        # Configuration management
│   │   ├── errors.rs        # Error types
│   │   ├── state.rs         # Global state management
│   │   └── async_runtime.rs # Async utilities
│   ├── auth/                # Authentication
│   │   ├── firebase_rest.rs # Firebase Auth REST API
│   │   ├── google_oauth.rs  # Google OAuth 2.0 PKCE
│   │   ├── email_password.rs# Email/password auth
│   │   ├── token_manager.rs # Secure token storage
│   │   └── session.rs       # Session management
│   ├── database/            # Firestore integration
│   │   ├── firestore_rest.rs# Firestore REST API
│   │   ├── categories.rs    # Categories management
│   │   └── users.rs         # Users management
│   ├── streaming/           # Media playback
│   │   ├── player.rs        # High-level player
│   │   ├── subtitles.rs     # Subtitle handling
│   │   ├── audio_tracks.rs  # Audio track selection
│   │   ├── playback.rs      # Playback state
│   │   └── gstreamer_bridge.rs # GStreamer integration
│   ├── services/            # Background services
│   │   ├── api_client.rs    # HTTP client with retry
│   │   ├── cache.rs         # Multi-level caching
│   │   └── image_loader.rs  # Image loading
│   ├── models/              # Data models
│   └── ui/                  # Slint UI
│       ├── main.slint       # Components & theme
│       ├── app.slint        # Main window & screens
│       ├── themes/          # Theme system
│       ├── screens/         # Screen controllers
│       └── components/      # Reusable components
├── config/
│   ├── app.toml             # Default configuration
│   └── local.toml           # Local overrides (gitignored)
├── assets/                  # Icons, images, fonts
├── build.rs                 # Slint compilation
├── Cargo.toml
└── .env.example
```

## Configuration

### config/app.toml

Main configuration file. Copy to `config/local.toml` for local overrides.

```toml
[app]
environment = "development"
log_level = "debug"

[window]
width = 1280
height = 720
theme = "dark"

[firebase]
# Set via environment variables

[gstreamer]
hw_accel = "auto"
buffer_duration_ms = 5000

[player]
default_volume = 0.8
remember_position = true
```

### Environment Variables (.env)

```env
FIREBASE_API_KEY=...
FIREBASE_PROJECT_ID=...
FIREBASE_AUTH_DOMAIN=...
FIREBASE_STORAGE_BUCKET=...
GOOGLE_CLIENT_ID=...
GOOGLE_CLIENT_SECRET=...
```

## Firestore Security Rules

```javascript
rules_version = '2';
service cloud.firestore {
  match /databases/{database}/documents {
    // Categories - public read, admin write
    match /categories/{categoryId} {
      allow read: if true;
      allow write: if request.auth != null && 
        get(/databases/$(database)/documents/users/$(request.auth.uid)).data.role == 'admin';
    }
    
    // Users - own data only
    match /users/{userId} {
      allow read, write: if request.auth != null && request.auth.uid == userId;
    }
    
    // User subcollections
    match /users/{userId}/{collection}/{docId} {
      allow read, write: if request.auth != null && request.auth.uid == userId;
    }
  }
}
```

## Building for Distribution

### Windows (MSI)

```bash
# Install cargo-wix
cargo install cargo-wix

# Build MSI
cargo wix
```

### Linux (AppImage)

```bash
# Install cargo-appimage
cargo install cargo-appimage

# Build AppImage
cargo appimage
```

### Linux (DEB/RPM)

```bash
# Install cargo-deb and cargo-rpm
cargo install cargo-deb cargo-rpm

# Build packages
cargo deb
cargo rpm
```

## Development

### Running Tests

```bash
# Unit tests
cargo test

# Integration tests (requires Firebase emulator)
cargo test --test integration_tests
```

### Code Style

```bash
# Format
cargo fmt

# Lint
cargo clippy -- -D warnings
```

### UI Development

Slint files support hot-reload in development. Modify `.slint` files and see changes immediately.

## Troubleshooting

### GStreamer not found (Windows)
- Ensure GStreamer is installed and in PATH
- Check `GSTREAMER_ROOT_X86_64` environment variable
- Verify `gst-inspect-1.0.exe` works in terminal

### GStreamer not found (Linux)
- Install development packages: `libgstreamer1.0-dev`, `libgstreamer-plugins-base1.0-dev`
- Run `pkg-config --libs gstreamer-1.0` to verify

### Firebase Authentication fails
- Verify API Key in `.env`
- Check Firebase Console → Authentication → Sign-in methods
- Ensure authorized domains include `localhost`

### Slint compilation errors
- Run `cargo clean` and rebuild
- Check Slint version compatibility in `Cargo.toml`

## License

MIT OR Apache-2.0

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests and linting
5. Submit a pull request

## Acknowledgments

- [Slint](https://slint.dev) - Native GUI toolkit
- [GStreamer](https://gstreamer.freedesktop.org) - Multimedia framework
- [Firebase](https://firebase.google.com) - Backend services
- [Tokio](https://tokio.rs) - Async runtime