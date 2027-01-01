# Documento Técnico de Decisiones - Streaming Desktop Platform

**Fecha:** 2026-12-31  
**Versión:** 1.0  
**Estado:** Aprobado para implementación

---

## 1. Resumen Ejecutivo

Este documento presenta el análisis técnico y las decisiones de arquitectura para el desarrollo de una plataforma de streaming de escritorio nativa en Rust, compatible con Windows 10/11 y Linux (Ubuntu, Debian, Fedora), conectada a Firebase Authentication y Cloud Firestore.

---

## 2. Decisiones Técnicas Fundamentales

### 2.1 Framework GUI: **Slint 1.19.1** ✅ SELECCIONADO

#### Justificación

| Criterio | Slint | Iced | GPUI |
|----------|-------|------|------|
| **Madurez** | 1.19.1 (estable, semver 1.x) | 0.14.0 (pre-1.0) | 0.3.0 (muy temprano) |
| **Descargas** | 3.9M | 4.2M | 1.4M |
| **Soporte Windows** | ✅ winit (nativo) | ✅ winit (nativo) | ✅ windows-manifest |
| **Soporte Linux** | ✅ X11/Wayland (winit + linuxkms) | ✅ X11/Wayland | ✅ X11/Wayland |
| **Paradigma** | Declarativo (.slint DSL) | Elm-like (Rust puro) | React-like (Rust) |
| **Rendimiento GPU** | ✅ Femtovg, Skia, Vello | ✅ wgpu, tiny-skia | ✅ GPU-native |
| **Herramientas** | Slint VS Code, Live Preview | Devtools, time-travel | Hot reload |
| **Comercial** | Slint.io (producción probada) | Comunidad | Zed (editor) |
| **Licencia** | MIT/Apache-2.0 | MIT | Apache-2.0/MIT |

#### Ventajas decisivas de Slint:
1. **DSL declarativo (.slint)**: Separación clara UI/lógica, hot-reload en desarrollo, fácil mantenimiento
2. **Backend multiplataforma robusto**: `backend-winit` (Windows/Linux), `backend-linuxkms` (Linux embebido/kiosk), `backend-qt` (opcional)
3. **Renderizadores múltiples**: `renderer-femtovg` (GPU, por defecto), `renderer-skia` (Skia/GPU), `renderer-vello` (GPU compute), `renderer-software` (CPU fallback)
4. **Ecosistema maduro**: Accesibilidad, system tray, internacionalización, testing
5. **Producción probada**: Usado en aplicaciones comerciales, no experimental

#### Configuración de features recomendada:
```toml
slint = { version = "1.19", features = ["backend-winit", "renderer-femtovg", "std", "accessibility", "system-tray", "image-default-formats", "serde", "log"] }
```

---

### 2.2 Motor Multimedia: **GStreamer 0.25.x** ✅ SELECCIONADO

#### Justificación

| Criterio | GStreamer | FFmpeg (ffmpeg-next) |
|----------|-----------|---------------------|
| **Bindings Rust** | 0.25.4 (15.5M descargas, oficial) | 9.1.0 (10.5M, wrapper seguro) |
| **Arquitectura** | Pipeline-based, elementos compuestos | Frame-based, bajo nivel |
| **HLS/DASH** | ✅ `hlsdemux`, `dashdemux` (nativo) | ⚠️ Manual/complejo |
| **Adaptive Bitrate** | ✅ `adaptivedemux` | ❌ No nativo |
| **Subtítulos** | ✅ `subtitleoverlay`, múltiples formatos | ⚠️ Manual |
| **Pistas audio** | ✅ Selector nativo | ⚠️ Manual |
| **Hardware decoding** | ✅ VA-API, NVDEC, DXVA2, VideoToolbox | ✅ Pero más trabajo |
| **Integración GUI** | `gstreamer-player`, `gstreamer-video` (GTK/Qt/Wayland/X11) | Manual |
| **Licencia** | LGPL (dinámico) | LGPL/GPL (estático problemático) |

#### Ventajas decisivas de GStreamer:
1. **Soporte nativo HLS/DASH**: Crítico para streaming moderno
2. **Pipeline declarativo**: Fácil composición de elementos complejos
3. **gstreamer-player**: API alto nivel para controles (play/pause/seek/volume/speed)
4. **gstreamer-video**: Integración nativa con Wayland/X11/Windows (hwnd)
5. **Subtítulos SRT/WebVTT**: `srtparse`, `webvttparse`, `subtitleoverlay`
6. **Selección de pistas**: `playbin`/`uridecodebin` maneja audio/subtítulos automáticamente
7. **Ecosistema Rust maduro**: `gstreamer`, `gstreamer-player`, `gstreamer-video`, `gstreamer-app`, `gstreamer-base`

#### Configuración de features:
```toml
gstreamer = { version = "0.25", features = ["v1_20", "v1_22", "v1_24", "v1_26"] }
gstreamer-player = "0.25"
gstreamer-video = "0.25"
gstreamer-app = "0.25"
gstreamer-base = "0.25"
gstreamer-pbutils = "0.25"
gstreamer-audio = "0.25"
```

> **Nota de licencia**: GStreamer es LGPL. Debe enlazarse dinámicamente. En Windows: distribuir DLLs. En Linux: dependencia del sistema.

---

### 2.3 Firebase: **API REST + SDK Admin (solo backend)** ✅ SELECCIONADO

#### Análisis de crates disponibles:
- `firestore` 0.72.1: Wrapper de **Google Cloud SDK (gRPC)**, diseñado para **servidor/backend** (requiere credenciales de cuenta de servicio)
- `firebase-auth` 0.5.1: Extractor para **Actix/Axum (servidor)**, no para cliente

#### Decisión: **API REST oficiales de Firebase** desde el cliente Rust

| Servicio | Endpoint REST | Autenticación |
|----------|---------------|---------------|
| **Auth (Email/Pass)** | `https://identitytoolkit.googleapis.com/v1/accounts:signUp/signInWithPassword/sendOobCode` | API Key |
| **Auth (Google OAuth)** | `https://www.googleapis.com/oauth2/v4/token` + `identitytoolkit.googleapis.com/v1/accounts:signInWithIdp` | OAuth 2.0 + API Key |
| **Auth (Token Refresh)** | `https://securetoken.googleapis.com/v1/token` | Refresh Token |
| **Firestore** | `https://firestore.googleapis.com/v1/projects/{projectId}/databases/(default)/documents` | Bearer Token (ID Token) |
| **Storage** | `https://firebasestorage.googleapis.com/v0/b/{bucket}/o` | Bearer Token |

#### Ventajas:
1. **Sin credenciales de admin en el cliente**: Solo API Key pública (restringida por dominio/IP en Firebase Console)
2. **Compatible 100% con Rust nativo**: `reqwest` + `serde_json`
3. **Control total**: Manejo explícito de tokens, renovación, errores
4. **Security Rules**: Aplicadas en servidor, cliente solo envía ID Token

#### Librerías Rust para implementación:
```toml
reqwest = { version = "0.13", features = ["json", "rustls", "cookies", "gzip", "brotli", "multipart"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
serde_with = "3.0"
toml = "0.8"
tokio = { version = "1.55", features = ["full", "tokio-macros"] }
oauth2 = { version = "5.0", features = ["pkce-plain", "reqwest"] }
url = "2.5"
thiserror = "2.0"
anyhow = "1.0"
tracing = { version = "0.1", features = ["std"] }
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt", "json"] }
keyring = { version = "5.0.0-beta.1" }
dirs = "7.0"
uuid = { version = "1.0", features = ["v4", "v7", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
once_cell = "1.19"
parking_lot = "0.12"
```

---

### 2.4 Almacenamiento Seguro: **keyring 5.0** ✅ SELECCIONADO

- **Windows**: Credential Manager (DPAPI)
- **Linux**: Secret Service (libsecret/gnome-keyring/kwallet)
- **Almacena**: Access Token, Refresh Token, ID Token, expiración
- **No almacena**: Contraseñas en texto plano (nunca)

---

### 2.5 Arquitectura General

```
┌─────────────────────────────────────────────────────────────────┐
│                        APLICACIÓN RUST                           │
├─────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐  │
│  │    SLINT     │  │  GSTREAMER   │  │    FIREBASE REST     │  │
│  │   (GUI)      │  │  (PLAYER)    │  │    (AUTH + FS)       │  │
│  └──────┬───────┘  └──────┬───────┘  └──────────┬───────────┘  │
│         │                 │                     │              │
│         └─────────────────┼─────────────────────┘              │
│                           ▼                                    │
│              ┌────────────────────────┐                         │
│              │   APP STATE (Tokio)    │                         │
│              │  - User Session        │                         │
│              │  - Categories Cache    │                         │
│              │  - Playback State      │                         │
│              │  - Navigation Stack    │                         │
│              └────────────────────────┘                         │
└─────────────────────────────────────────────────────────────────┘
                              │
          ┌───────────────────┼───────────────────┐
          ▼                   ▼                   ▼
   ┌─────────────┐    ┌─────────────┐    ┌─────────────┐
   │  FIREBASE   │    │  GSTREAMER  │    │   KEYRING   │
   │   AUTH/FS   │    │  (SYSTEM)   │    │  (SYSTEM)   │
   └─────────────┘    └─────────────┘    └─────────────┘
```

---

## 3. Estructura de Proyecto Final

```
streaming-platform/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── .env.example
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
├── config/
│   └── app.toml
├── assets/
│   ├── icons/
│   ├── images/
│   └── fonts/
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── core/
│   │   ├── mod.rs
│   │   ├── config.rs
│   │   ├── errors.rs
│   │   ├── state.rs
│   │   └── async_runtime.rs
│   ├── ui/
│   │   ├── mod.rs
│   │   ├── screens/
│   │   │   ├── mod.rs
│   │   │   ├── login.rs
│   │   │   ├── register.rs
│   │   │   ├── password_reset.rs
│   │   │   ├── home.rs
│   │   │   ├── browse.rs
│   │   │   ├── detail.rs
│   │   │   ├── player.rs
│   │   │   ├── history.rs
│   │   │   ├── my_list.rs
│   │   │   └── profile.rs
│   │   ├── components/
│   │   │   ├── mod.rs
│   │   │   ├── sidebar.rs
│   │   │   ├── header.rs
│   │   │   ├── content_card.rs
│   │   │   ├── carousel.rs
│   │   │   ├── category_section.rs
│   │   │   ├── loading.rs
│   │   │   └── error_state.rs
│   │   ├── themes/
│   │   │   ├── mod.rs
│   │   │   ├── dark.rs
│   │   │   └── colors.rs
│   │   └── navigation.rs
│   ├── auth/
│   │   ├── mod.rs
│   │   ├── firebase_rest.rs
│   │   ├── google_oauth.rs
│   │   ├── email_password.rs
│   │   ├── token_manager.rs
│   │   └── session.rs
│   ├── database/
│   │   ├── mod.rs
│   │   ├── firestore_rest.rs
│   │   ├── categories.rs
│   │   └── users.rs
│   ├── streaming/
│   │   ├── mod.rs
│   │   ├── player.rs
│   │   ├── subtitles.rs
│   │   ├── audio_tracks.rs
│   │   ├── playback_state.rs
│   │   └── gstreamer_bridge.rs
│   ├── services/
│   │   ├── mod.rs
│   │   ├── api_client.rs
│   │   ├── cache.rs
│   │   └── image_loader.rs
│   └── models/
│       ├── mod.rs
│       ├── user.rs
│       ├── category.rs
│       └── media.rs
├── tests/
│   ├── integration/
│   │   ├── auth_tests.rs
│   │   ├── firestore_tests.rs
│   │   └── player_tests.rs
│   └── unit/
│       ├── token_manager_tests.rs
│       └── cache_tests.rs
├── scripts/
│   ├── build_windows.ps1
│   ├── build_linux.sh
│   ├── package_appimage.sh
│   └── package_deb.sh
└── docs/
    ├── architecture.md
    ├── firebase_setup.md
    ├── gstreamer_setup.md
    └── deployment.md
```

---

## 4. Dependencias Cargo.toml (Resumen)

```toml
[package]
name = "streaming-platform"
version = "0.1.0"
edition = "2021"
license = "MIT OR Apache-2.0"
description = "Native desktop streaming platform for Windows and Linux"

[workspace]
members = ["."]
resolver = "2"

[profile.release]
lto = true
codegen-units = 1
panic = "abort"
strip = true
opt-level = "z"

[dependencies]
# === Async Runtime ===
tokio = { version = "1.55", features = ["full", "tokio-macros"] }
tracing = { version = "0.1", features = ["std"] }
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt", "json"] }
thiserror = "2.0"
anyhow = "1.0"

# === HTTP / Networking ===
reqwest = { version = "0.13", features = ["json", "rustls", "cookies", "gzip", "brotli", "multipart"] }
url = "2.5"
oauth2 = { version = "5.0", features = ["pkce-plain", "reqwest"] }

# === Serialization ===
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
serde_with = "3.0"
toml = "0.8"

# === GUI - Slint ===
slint = { version = "1.19", features = ["backend-winit", "renderer-femtovg", "std", "accessibility", "system-tray", "image-default-formats", "serde", "log"] }

# === Multimedia - GStreamer ===
gstreamer = { version = "0.25", features = ["v1_20", "v1_22", "v1_24", "v1_26"] }
gstreamer-player = "0.25"
gstreamer-video = "0.25"
gstreamer-app = "0.25"
gstreamer-base = "0.25"
gstreamer-pbutils = "0.25"
gstreamer-audio = "0.25"

# === Secure Storage ===
keyring = { version = "5.0.0-beta.1" }
dirs = "7.0"

# === Utilities ===
uuid = { version = "1.0", features = ["v4", "v7", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
once_cell = "1.19"
parking_lot = "0.12"
slint-build = "1.19"

[build-dependencies]
slint-build = "1.19"

[dev-dependencies]
tokio-test = "0.4"
mockito = { version = "1.0", features = [] }
tempfile = "3.0"
serial_test = "3.0"
```

---

## 5. Limitaciones y Riesgos Identificados

### 5.1 Firebase desde Cliente Rust
| Riesgo | Mitigación |
|--------|------------|
| No hay SDK oficial cliente Rust | Usar REST API directamente (bien documentada) |
| Renovación de tokens manual | Implementar `TokenManager` con refresh automático |
| Firestore REST más verbose que gRPC | Wrapper `FirestoreRestClient` con API ergonomica |
| Reglas de seguridad solo en servidor | Configurar reglas estrictas en Firebase Console |

### 5.2 GStreamer en Windows
| Riesgo | Mitigación |
|--------|------------|
| DLLs requeridas (LGPL) | Incluir en instalador MSI, documentar dependencias |
| Hardware decoding variable | Fallback a software, detectar capacidades en runtime |
| Pipeline complejo | Usar `gstreamer-player` (API alto nivel) |

### 5.3 Slint en Linux
| Riesgo | Mitigación |
|--------|------------|
| Wayland vs X11 | `backend-winit` maneja ambos, probar en ambos |
| Fuentes del sistema | `system-fonts` feature, fallback a fuentes embebidas |
| Tema del sistema | `linux-theme-detection` para seguir preferencia OS |

### 5.4 Compilación Cruzada
| Riesgo | Mitigación |
|--------|------------|
| GStreamer sys deps | Compilar nativamente en cada plataforma (CI/CD) |
| Slint winit | Cross-compile limitado, usar GitHub Actions matrix |

---

## 6. Configuración Firebase Requerida

### 6.1 Firebase Console Setup
1. **Authentication** → Sign-in method → Habilitar:
   - Email/Password
   - Google (configurar OAuth consent screen)
2. **Firestore Database** → Crear en modo producción
3. **Security Rules** (ver `docs/firebase_setup.md`):
   - `categories`: read: `true`, write: `request.auth.token.role == 'admin'`
   - `users/{uid}`: read/write: `request.auth.uid == uid`
3. **API Key restrictions**: HTTP referrers (localhost para dev), package name para release

### 6.2 Variables de Entorno (.env)
```env
FIREBASE_API_KEY=your_api_key
FIREBASE_PROJECT_ID=your_project_id
FIREBASE_AUTH_DOMAIN=your_project.firebaseapp.com
FIREBASE_STORAGE_BUCKET=your_project.appspot.com
GOOGLE_CLIENT_ID=your_google_client_id
GOOGLE_CLIENT_SECRET=your_google_client_secret  # Solo para flujo OAuth desktop
```

> **IMPORTANTE**: `GOOGLE_CLIENT_SECRET` en app desktop es de tipo "Público" (no se puede ocultar). Firebase maneja esto vía PKCE y dominio autorizado.

---

## 7. Próximos Pasos - FASE 1: Infraestructura

1. **Crear proyecto Cargo** con estructura definida
2. **Configurar Cargo.toml** con dependencias validadas
3. **Implementar `core/config.rs`**: Carga TOML + env vars
4. **Implementar `core/errors.rs`**: Tipos de error unificados
5. **Implementar `core/state.rs`**: Estado global (Arc<RwLock<>>)
6. **Configurar `tracing`** para logs estructurados
7. **Crear `.slint` base**: Ventana principal, tema oscuro
8. **Verificar compilación** en Windows y Linux (CI)

---

## 8. Criterios de Aceptación por Fase

| Fase | Criterio |
|------|----------|
| **FASE 1** | `cargo build --release` compila en Windows/Linux, ventana Slint abre |
| **FASE 2** | Navegación entre 10 pantallas, tema oscuro, componentes reutilizables |
| **FASE 3** | Login Google + Email/Pass, tokens en keyring, refresh automático, Firestore categories CRUD |
| **FASE 4** | Reproducción MP4/MKV/HLS/DASH, subtítulos SRT/VTT, pistas audio, historial persistente |
| **FASE 5** | <200MB RAM, <2% CPU idle, 60fps UI, cache imágenes, recovery red |
| **FASE 6** | MSI Windows, AppImage/.deb/.rpm Linux, docs completas |

---

## 9. Aprobación

**Decisiones técnicas validadas y aprobadas para implementación.**

- ✅ GUI: Slint 1.19
- ✅ Multimedia: GStreamer 0.25
- ✅ Firebase: REST API + reqwest
- ✅ Auth: OAuth 2.0 PKCE (Google) + Email/Pass
- ✅ Storage: keyring (OS credential manager)
- ✅ Arquitectura: Modular, trait-based, async Tokio

---

*Documento generado automáticamente tras análisis de crates.io, documentación oficial y mejores prácticas Rust 2024-2025.*