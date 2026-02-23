# WhisperingToad (MVP) – Cross‑Platform Setup (macOS / Windows / Linux)

This document gets you from a clean machine to running the WhisperingToad desktop app locally.

**Scope of MVP**
- Public sites only (no auth)
- No JavaScript rendering
- HTML extraction + issue detection
- Cross‑platform desktop via **Tauri** + **Rust** + **SQLite**
- UI: minimal, clean, Screaming Frog style tabs

---

## 0) What you will install (all OS)

1. **Git**
2. **Rust toolchain** (via `rustup`)
3. **Node.js LTS** (for the Tauri frontend tooling)
4. **System dependencies** (varies by OS, see below)
5. (Optional) **pnpm** via Corepack (recommended)

---

## 1) Install system dependencies

### macOS (10.15+)

If you only target desktop (we do), install Xcode Command Line Tools:

```bash
xcode-select --install
```

Notes:
- If you already have full Xcode installed, that also works.
- After installation, open a new terminal.

---

### Windows (Windows 10+ recommended)

Install these two things:

1) **Microsoft C++ Build Tools**
- Install Visual Studio Build Tools and select **Desktop development with C++**

2) **Microsoft Edge WebView2 Runtime**
- Windows 10 (1803+) often already has it.
- If not, install the WebView2 Evergreen Runtime.

Optional (only if you later want MSI installers):
- Ensure the **VBSCRIPT** optional Windows feature is enabled.

---

### Linux

You need WebKitGTK + build tooling. Pick your distro:

#### Debian/Ubuntu
```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev   build-essential curl wget file libxdo-dev libssl-dev   libayatana-appindicator3-dev librsvg2-dev
```

#### Arch
```bash
sudo pacman -Syu
sudo pacman -S --needed   webkit2gtk-4.1 base-devel curl wget file openssl   appmenu-gtk-module libappindicator-gtk3 librsvg xdotool
```

#### Fedora
```bash
sudo dnf check-update
sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file   libappindicator-gtk3-devel librsvg2-devel libxdo-devel
sudo dnf group install "c-development"
```

#### openSUSE
```bash
sudo zypper up
sudo zypper in webkit2gtk3-devel libopenssl-devel curl wget file   libappindicator3-1 librsvg-devel
sudo zypper in -t pattern devel_basis
```

If you’re on another distro, install equivalents for:
- webkit2gtk (4.1)
- gtk3
- openssl dev headers
- appindicator
- build tools (gcc, make, etc.)

---

## 2) Install Rust (all OS)

### macOS / Linux
```bash
curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
```

Then restart your terminal and verify:
```bash
rustc -V
cargo -V
```

### Windows
Install Rust from rustup and then verify in a new terminal:
```powershell
rustc -V
cargo -V
```

---

## 3) Install Node.js (all OS)

Install **Node.js LTS** from nodejs.org and verify:
```bash
node -v
npm -v
```

### Recommended: enable Corepack (for pnpm)
```bash
corepack enable
```

Optional: pin pnpm (example)
```bash
corepack prepare pnpm@latest --activate
pnpm -v
```

You *can* use npm instead. pnpm is just faster and cleaner.

---

## 4) Get the code

### If you already have a GitHub repo
```bash
git clone <YOUR_REPO_URL>
cd WhisperingToad
```

### If you are starting locally first
Create a folder and initialize git:
```bash
mkdir WhisperingToad
cd WhisperingToad
git init
```

---

## 5) Project commands (dev + build)

WhisperingToad is a **Tauri** app, so you run it through the frontend package manager.

### Install dependencies
(Choose one)

**pnpm**
```bash
pnpm install
```

**npm**
```bash
npm install
```

### Run in dev mode (hot reload)
**pnpm**
```bash
pnpm tauri dev
```

**npm**
```bash
npm run tauri dev
```

### Build a release bundle
**pnpm**
```bash
pnpm tauri build
```

**npm**
```bash
npm run tauri build
```

Output installers/bundles land under:
- `src-tauri/target/release/bundle/`

---

## 6) Common problems

### “WebKitGTK not found” (Linux)
You didn’t install the distro packages in section 1, or you installed the wrong WebKitGTK version.

### “C++ build tools missing” (Windows)
Install Visual Studio Build Tools and ensure **Desktop development with C++** is checked.

### “WebView2 missing” (Windows)
Install the Evergreen runtime.

### “Permission denied” / script issues (macOS/Linux)
Restart your terminal after installing rustup/node, and ensure your PATH updated.

---

## 7) Creating a fresh Tauri shell (reference)

If you ever need to scaffold a new Tauri project from scratch (not required if you’re using the WhisperingToad repo), Tauri provides `create-tauri-app`.

macOS/Linux (bash):
```bash
sh <(curl https://create.tauri.app/sh)
```

Windows (PowerShell):
```powershell
irm https://create.tauri.app/ps | iex
```

Choose:
- Frontend: TypeScript/JavaScript
- Template: Vanilla
- Package manager: pnpm (recommended)

---

## 8) Next: generating the actual WhisperingToad repo scaffold

Once you have the prerequisites installed, you’ll be ready for the generated codebase with:
- Rust crawler core (Tokio)
- SQLite schema (projects/profiles + current run)
- URL normalization + param controls
- HTML extraction + issue rules
- Minimal Tauri UI (tabs + tables)
- CSV export
- GitHub Actions builds for macOS/Windows/Linux
