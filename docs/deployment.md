# Deployment Guide

This guide covers building and distributing the Streaming Platform for Windows and Linux.

## Prerequisites

- Rust 1.75+ (stable)
- GStreamer 1.20+ installed on build machine
- GitHub account for CI/CD

## Building Locally

### Development Build

```bash
cargo build
cargo run
```

### Release Build

```bash
cargo build --release
./target/release/streaming-platform
```

### Cross-Platform Build Notes

**Important**: GStreamer has native dependencies. You must build on the target platform:
- Windows builds require Windows (or GitHub Actions Windows runner)
- Linux builds require Linux (or GitHub Actions Ubuntu runner)

## Windows Distribution

### 1. MSI Installer (Recommended)

The project uses `cargo-wix` to create MSI installers.

#### Prerequisites
- WiX Toolset v3.11+ installed
- GStreamer installed on build machine

#### Build

```bash
# Install cargo-wix
cargo install cargo-wix --version 0.9

# Build MSI
cargo wix --release
```

#### Output
- `target/wix/streaming-platform-<version>.msi`

#### WiX Configuration

The MSI includes:
- Application executable
- GStreamer DLLs (bundled)
- Start Menu shortcuts
- Desktop shortcut
- File associations (optional)
- Uninstaller

### 2. Portable ZIP

For simple distribution without installer:

```bash
# Create portable package
mkdir -p streaming-platform-portable
cp target/release/streaming-platform.exe streaming-platform-portable/
cp -r assets streaming-platform-portable/
# Copy GStreamer DLLs
cp C:\gstreamer\1.0\msvc_x86_64\bin\*.dll streaming-platform-portable/
# Create ZIP
7z a streaming-platform-windows-portable.zip streaming-platform-portable/
```

### 3. GStreamer DLLs for Windows

The following DLLs must be distributed with the application:

```
gstreamer-1.0.dll
gstvideo-1.0.dll
gstplayer-1.0.dll
gstapp-1.0.dll
gstbase-1.0.dll
gstpbutils-1.0.dll
gstaudio-1.0.dll
gsttag-1.0.dll
gstpbutils-1.0.dll
gstgl-1.0.dll
gstd3d11-1.0.dll
# Plus all plugins in gstreamer-1.0/ directory
```

## Linux Distribution

### 1. AppImage (Universal)

```bash
# Install cargo-appimage
cargo install cargo-appimage --version 0.2

# Build AppImage
cargo appimage --release
```

#### Output
- `target/release/appimage/streaming-platform-<version>-x86_64.AppImage`

#### AppImage Configuration

The AppImage includes:
- Application binary
- All Rust dependencies
- GStreamer libraries (bundled via `linuxdeploy`)
- Desktop entry
- Icon

### 2. DEB Package (Debian/Ubuntu)

```bash
# Install cargo-deb
cargo install cargo-deb --version 1.3

# Build DEB
cargo deb --no-build --target-dir target/release
```

#### Output
- `target/release/debian/streaming-platform_<version>_amd64.deb`

#### DEB Control File

Generated from `Cargo.toml` metadata. Includes:
- Package name: `streaming-platform`
- Version: from `Cargo.toml`
- Architecture: `amd64`
- Dependencies: GStreamer runtime packages
- Section: `video`
- Maintainer: from `Cargo.toml`

### 3. RPM Package (Fedora/RHEL)

```bash
# Install cargo-rpm
cargo install cargo-rpm --version 1.3

# Build RPM
cargo rpm --no-build --target-dir target/release
```

#### Output
- `target/release/rpmbuild/RPMS/x86_64/streaming-platform-<version>-1.x86_64.rpm`

### 4. Native Binary + System Dependencies

For minimal distribution:

```bash
# Build
cargo build --release

# Package
mkdir -p streaming-platform-linux
cp target/release/streaming-platform streaming-platform-linux/
cp -r assets streaming-platform-linux/
tar czf streaming-platform-linux.tar.gz streaming-platform-linux/
```

#### System Dependencies (document for users)

```bash
# Ubuntu/Debian
sudo apt install gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
    gstreamer1.0-plugins-bad gstreamer1.0-plugins-ugly gstreamer1.0-libav

# Fedora
sudo dnf install gstreamer1-plugins-base gstreamer1-plugins-good \
    gstreamer1-plugins-bad-free gstreamer1-plugins-ugly-free gstreamer1-libav
```

## GitHub Actions CI/CD

The project includes automated builds:

### Continuous Integration (`.github/workflows/ci.yml`)

Triggers on push/PR to main/develop:
- Linux (Ubuntu) build + test
- Windows build + test
- Documentation generation
- Security audit (cargo-audit)
- Dependency check (cargo-deny)
- Code coverage

### Release (`.github/workflows/release.yml`)

Triggers on version tags (`v*`):
1. **Windows**: Build MSI installer
2. **Linux**: Build AppImage, DEB, RPM, native binary
3. **Create GitHub Release** with all artifacts

#### Creating a Release

```bash
# Tag and push
git tag v1.0.0
git push origin v1.0.0

# Or use GitHub UI: Releases → Create new release
```

## Code Signing (Windows)

For production distribution, sign the MSI and executable:

### 1. Get Code Signing Certificate

- Purchase from trusted CA (DigiCert, Sectigo, etc.)
- Or use Microsoft Partner Center for Microsoft Store

### 2. Sign During Build

```bash
# Set environment variables
export WIX_CANDLE_FLAGS="-dAppVersion=1.0.0"
export SIGNTOOL_PATH="C:\Program Files (x86)\Windows Kits\10\bin\10.0.22621.0\x64\signtool.exe"
export CERT_THUMBPRINT="your-cert-thumbprint"
export CERT_PASSWORD="your-cert-password"
export TIMESTAMP_URL="http://timestamp.digicert.com"

# Build with signing
cargo wix --release
```

### 3. Sign Executable Post-Build

```bash
signtool sign /tr http://timestamp.digicert.com /td sha256 /sha1 $CERT_THUMBPRINT target/release/streaming-platform.exe
```

## Code Signing (Linux)

### AppImage

AppImages can be signed with GPG:

```bash
gpg --detach-sign streaming-platform-1.0.0-x86_64.AppImage
```

### DEB/RPM

Packages are signed automatically if GPG key configured:

```bash
# Configure GPG for cargo-deb
export DEB_SIGN_KEY="your-key-id"
export DEB_SIGN_PASSWORD="your-password"

# Configure GPG for cargo-rpm
export RPM_SIGN_KEY="your-key-id"
export RPM_SIGN_PASSWORD="your-password"
```

## Distribution Checklist

### Pre-Release
- [ ] All tests pass (`cargo test`)
- [ ] No clippy warnings (`cargo clippy -- -D warnings`)
- [ ] Code formatted (`cargo fmt --check`)
- [ ] Security audit clean (`cargo audit`)
- [ ] Version bumped in `Cargo.toml`
- [ ] CHANGELOG updated
- [ ] Firebase production config verified

### Windows Release
- [ ] MSI builds successfully
- [ ] MSI installs correctly on clean Windows VM
- [ ] Application launches and plays video
- [ ] GStreamer DLLs included
- [ ] Code signing verified (if applicable)
- [ ] Uninstaller works

### Linux Release
- [ ] AppImage runs on Ubuntu 22.04+, Fedora 38+, Debian 12+
- [ ] DEB installs on Ubuntu/Debian
- [ ] RPM installs on Fedora/RHEL
- [ ] Video playback works (HLS, DASH, MP4, MKV)
- [ ] Hardware acceleration detected
- [ ] Desktop entry appears in application menu
- [ ] Icon displays correctly

### Post-Release
- [ ] GitHub Release created with all artifacts
- [ ] Release notes published
- [ ] Download links tested
- [ ] Analytics/monitoring configured
- [ ] Feedback channels ready

## Testing Distribution

### Windows VM Testing

```powershell
# Create clean VM (Windows 10/11)
# 1. Download MSI from GitHub Releases
# 2. Install
# 3. Launch from Start Menu
# 4. Test: Sign in, browse, play video
# 5. Uninstall via Settings → Apps
```

### Linux Container Testing

```bash
# Test AppImage
docker run --rm -it -v $(pwd)/artifacts:/artifacts ubuntu:22.04 bash -c "
    apt update && apt install -y libfuse2 libgstreamer1.0-0 gstreamer1.0-plugins-base gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-libav
    chmod +x /artifacts/streaming-platform-*.AppImage
    /artifacts/streaming-platform-*.AppImage --help
"

# Test DEB
docker run --rm -it -v $(pwd)/artifacts:/artifacts ubuntu:22.04 bash -c "
    apt update && apt install -y /artifacts/streaming-platform-*.deb
    streaming-platform --help
"

# Test RPM
docker run --rm -it -v $(pwd)/artifacts:/artifacts fedora:38 bash -c "
    dnf install -y /artifacts/streaming-platform-*.rpm
    streaming-platform --help
"
```

## Updating

### Application Updates

The application can check for updates via GitHub Releases API:

```rust
// In app startup
async fn check_updates() -> Result<Option<Version>, Error> {
    let client = reqwest::Client::new();
    let release = client
        .get("https://api.github.com/repos/owner/repo/releases/latest")
        .header("User-Agent", "streaming-platform")
        .send()
        .await?
        .json::<GitHubRelease>()
        .await?;
    
    let latest = Version::parse(&release.tag_name)?;
    let current = Version::parse(env!("CARGO_PKG_VERSION"))?;
    
    if latest > current {
        Ok(Some(latest))
    } else {
        Ok(None)
    }
}
```

### GStreamer Updates

When updating GStreamer:
1. Test on all supported platforms
2. Update `build.rs` if plugin paths change
3. Update CI/CD workflows
4. Update documentation
5. Rebuild all distribution packages

## Rollback Procedure

If a release has critical issues:

1. **GitHub**: Mark release as "Pre-release" or delete
2. **Users**: Provide previous version download links
3. **Hotfix**: Create patch release (e.g., `v1.0.1`)
4. **Communicate**: Notify users via release notes, Discord, email

## Monitoring

### Crash Reporting

Integrate with:
- **Sentry**: `sentry` crate
- **Custom**: Send crash logs to your backend

### Analytics

Track (privacy-friendly):
- App launches
- Feature usage
- Playback success/failure
- Error rates

### Health Checks

```bash
# Application health endpoint (if web service added)
curl http://localhost:8080/health
```

## Support

### Common Issues

| Issue | Solution |
|-------|----------|
| "GStreamer not found" | Install GStreamer runtime |
| "Video doesn't play" | Install codec plugins (`gstreamer1.0-plugins-*`) |
| "No audio" | Check audio sink (PulseAudio/PipeWire/ALSA) |
| "AppImage won't run" | Install `libfuse2` |

### User Support Channels

- GitHub Issues: Bug reports, feature requests
- Discussions: Questions, community help
- Email: Direct support for paid tiers