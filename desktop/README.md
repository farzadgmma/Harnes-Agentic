# MNA Studio Desktop Migration

React + TypeScript + Vite frontend and Tauri 2 desktop shell.

## Development

1. Start the Rust API with the repository script: powershell -ExecutionPolicy Bypass -File .\tools\Start-MNA-RustCore.ps1
2. In this folder run npm install.
3. Run npm run dev for the web workspace.
4. Run npm run tauri dev when Windows WebView2 and C++ build prerequisites are available.

The interface is a functional migration scaffold, not the final visual redesign. The final design system and panel composition intentionally wait for the user's visual reference.

The Tauri window currently hosts React. The Rust API is started separately for development; sidecar lifecycle bundling and installer wiring remain release work.
