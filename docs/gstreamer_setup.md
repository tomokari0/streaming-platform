# GStreamer Setup Guide

This guide covers installing and configuring GStreamer for the Streaming Platform.

## Overview

GStreamer is the multimedia framework used for video playback. The application requires GStreamer 1.20+ with specific plugins for HLS, DASH, and adaptive streaming support.

## Windows Installation

### Option 1: Official Installer (Recommended)

1. Download from [gstreamer.freedesktop.org](https://gstreamer.freedesktop.org/download/)
2. Select version 1.24.x (or latest 1.22+)
3. Choose `gstreamer-1.0-msvc-x86_64-<version>.msi`
4. Run installer with **Complete** installation
5. Add to PATH:
   ```
   C:\gstreamer\1.0\msvc_x86_64\bin
   ```

### Option 2: Chocolatey

```powershell
choco install gstreamer --version=1.24.0
```

### Option 3: Scoop

```powershell
scoop install gstreamer
```

### Verify Installation

Open PowerShell and run:
```powershell
gst-inspect-1.0.exe --version
# Should output: 1.24.x

gst-inspect-1.0.exe playbin
# Should show playbin element details
```

### Required Plugins (verify with gst-inspect-1.0.exe)

| Plugin | Purpose | Package |
|--------|---------|---------|
| `playbin` | High-level playback | gstreamer-plugins-base |
| `uridecodebin` | URI decoding | gstreamer-plugins-base |
| `hlsdemux` | HLS streaming | gstreamer-plugins-bad |
| `dashdemux` | DASH streaming | gstreamer-plugins-bad |
| `srtparse` | SRT subtitles | gstreamer-plugins-base |
| `webvttparse` | WebVTT subtitles | gstreamer-plugins-base |
| `subtitleoverlay` | Subtitle rendering | gstreamer-plugins-base |
| `vaapidecode` | Intel hardware decode | gstreamer-plugins-bad |
| `nvdec` | NVIDIA hardware decode | gstreamer-plugins-bad |
| `d3d11videosink` | Windows video sink | gstreamer-plugins-bad |

### Set Environment Variables

```powershell
# Permanent (System Properties → Environment Variables)
GSTREAMER_ROOT_X86_64=C:\gstreamer\1.0\msvc_x86_64
GST_PLUGIN_PATH=C:\gstreamer\1.0\msvc_x86_64\lib\gstreamer-1.0
GST_PLUGIN_SYSTEM_PATH=C:\gstreamer\1.0\msvc_x86_64\lib\gstreamer-1.0
```

Or temporary for build:
```powershell
$env:GSTREAMER_ROOT_X86_64 = "C:\gstreamer\1.0\msvc_x86_64"
$env:GST_PLUGIN_PATH = "C:\gstreamer\1.0\msvc_x86_64\lib\gstreamer-1.0"
```

## Linux Installation

### Ubuntu 22.04+ / Debian 12+

```bash
sudo apt update
sudo apt install -y \
    libgstreamer1.0-dev \
    libgstreamer-plugins-base1.0-dev \
    gstreamer1.0-plugins-base \
    gstreamer1.0-plugins-good \
    gstreamer1.0-plugins-bad \
    gstreamer1.0-plugins-ugly \
    gstreamer1.0-libav \
    gstreamer1.0-vaapi \
    gstreamer1.0-plugins-rtp \
    pkg-config \
    libssl-dev
```

### Fedora 38+

```bash
sudo dnf install -y \
    gstreamer1-devel \
    gstreamer1-plugins-base-devel \
    gstreamer1-plugins-base \
    gstreamer1-plugins-good \
    gstreamer1-plugins-bad-free \
    gstreamer1-plugins-ugly-free \
    gstreamer1-libav \
    gstreamer1-vaapi \
    pkg-config \
    openssl-devel
```

### Arch Linux

```bash
sudo pacman -S \
    gstreamer \
    gst-plugins-base \
    gst-plugins-good \
    gst-plugins-bad \
    gst-plugins-ugly \
    gst-libav \
    gst-plugin-va \
    pkg-config
```

### Verify Installation

```bash
gst-inspect-1.0 --version
# Should output: 1.22.x or 1.24.x

pkg-config --modversion gstreamer-1.0
pkg-config --modversion gstreamer-video-1.0
pkg-config --modversion gstreamer-player-1.0

gst-inspect-1.0 playbin
gst-inspect-1.0 hlsdemux
gst-inspect-1.0 dashdemux
```

## Hardware Acceleration

### Intel (VA-API) - Linux

```bash
# Ubuntu/Debian
sudo apt install -y intel-media-va-driver-non-free vainfo

# Fedora
sudo dnf install -y intel-media-driver

# Verify
vainfo
```

### NVIDIA (NVDEC) - Linux

```bash
# Requires proprietary NVIDIA driver
sudo dnf install -y nvidia-driver  # or use distribution's driver manager

# Verify
gst-inspect-1.0 nvdec
```

### Windows Hardware Acceleration

GStreamer on Windows uses:
- **D3D11** for video rendering (automatic)
- **NVDEC** if NVIDIA driver supports it
- **D3D11VA** for Intel/AMD (requires Windows 10 1903+)

No additional setup needed for basic hardware acceleration.

## Troubleshooting

### "GStreamer not found" at compile time

**Linux:**
```bash
# Ensure pkg-config can find GStreamer
pkg-config --cflags --libs gstreamer-1.0 gstreamer-video-1.0 gstreamer-player-1.0

# If missing, install dev packages
sudo apt install libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev
```

**Windows:**
- Ensure `GSTREAMER_ROOT_X86_64` is set correctly
- Check that `gstreamer-1.0.lib` exists in `lib/`
- Run `cargo clean && cargo build`

### "Plugin not found" at runtime

```bash
# List available plugins
gst-inspect-1.0 | grep -E "(hls|dash|srt|vtt)"

# Check plugin path
echo $GST_PLUGIN_PATH
gst-plugin-scanner --version
```

### Missing HLS/DASH support

```bash
# Linux: ensure bad plugins installed
sudo apt install gstreamer1.0-plugins-bad

# Windows: included in official installer
# Verify:
gst-inspect-1.0 hlsdemux
gst-inspect-1.0 dashdemux
```

### Video doesn't play (black screen)

1. **Check video sink:**
   ```bash
   # Linux - try different sinks
   gst-play-1.0 --videosink=waylandsink video.mp4
   gst-play-1.0 --videosink=xvimagesink video.mp4
   gst-play-1.0 --videosink=glimagesink video.mp4
   ```

2. **Check codec support:**
   ```bash
   gst-discoverer-1.0 video.mp4
   ```

3. **Enable debug logging:**
   ```bash
   GST_DEBUG=3 ./streaming-platform 2>&1 | grep -i gstreamer
   ```

### Audio not working

```bash
# Check audio sinks
gst-inspect-1.0 | grep audio.*sink

# Test audio
gst-play-1.0 --audiosink=pulsesink audio.mp3  # PulseAudio
gst-play-1.0 --audiosink=pipewiresink audio.mp3  # PipeWire
gst-play-1.0 --audiosink=alsasink audio.mp3  # ALSA
```

## Cross-Compilation Notes

### Windows from Linux (not recommended for GStreamer)

GStreamer has complex native dependencies. Cross-compiling is difficult. Use:
- GitHub Actions with Windows runners
- Separate Windows build machine

### Linux from Windows (WSL2)

```bash
# In WSL2 Ubuntu
sudo apt install -y \
    libgstreamer1.0-dev \
    libgstreamer-plugins-base1.0-dev \
    gstreamer1.0-plugins-base \
    gstreamer1.0-plugins-good \
    gstreamer1.0-plugins-bad \
    gstreamer1.0-plugins-ugly \
    gstreamer1.0-libav

# Build for Linux
cargo build --release --target x86_64-unknown-linux-gnu
```

## Plugin Requirements Summary

### Minimum Required (Core Playback)
- `gstreamer-plugins-base` (playbin, decodebin, audioconvert, videoconvert)
- `gstreamer-plugins-good` (isomp4/qtdemux for MP4, matroska for MKV)
- `gstreamer-plugins-bad` (hlsdemux, dashdemux, srtparse, webvttparse)
- `gstreamer-libav` (FFmpeg codecs: H.264, H.265, VP9, AV1, AAC, MP3)

### Recommended (Hardware Acceleration)
- `gstreamer-vaapi` (Intel/AMD on Linux)
- `gstreamer-plugins-bad` (nvdec, d3d11videosink)

### Optional (Additional Formats)
- `gstreamer-plugins-ugly` (some proprietary codecs)
- `gstreamer-plugins-rtp` (RTP streaming)

## Testing GStreamer Pipeline

```bash
# Test basic playback
gst-play-1.0 https://example.com/video.mp4

# Test HLS
gst-play-1.0 https://example.com/stream.m3u8

# Test DASH
gst-play-1.0 https://example.com/manifest.mpd

# Test with subtitles
gst-play-1.0 video.mp4 --suburi=subtitles.srt

# Discover media info
gst-discoverer-1.0 https://example.com/video.mp4
```

## Version Compatibility

| GStreamer | Rust Bindings | Status |
|-----------|---------------|--------|
| 1.20 | 0.20 | Supported |
| 1.22 | 0.21 | Supported |
| 1.24 | 0.22 | Recommended |
| 1.26 | 0.23+ | Future |

The project uses GStreamer 0.22 bindings which support 1.20-1.24.