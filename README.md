# Abatable

Abatable is a platform for environmental markets. It helps organisations procure environmental assets, run competitive RFPs across a global supplier network, and manage carbon portfolios with independent intelligence and advisory support. This repository is an editable web application that presents the Abatable site experience.

## What it is built on

- **Rust**, compiled to WebAssembly for the application logic.
- **Leptos 0.8 (CSR)** for the user interface and routing.
- **Trunk** for bundling and serving the WebAssembly app.
- **Tailwind CSS 3** for styling.
- **JSON data files** under `src/data` for all page copy, links, and media paths.

## How it was built

The site was built as a client-side Rust web app. Content is data-driven: page copy, navigation, footer links, and media references live in JSON and are read at compile time. Components render that data into typed views. Assets such as fonts, images, logos, and videos are stored locally under `src/assets`. Routes, pages, and components are organised under `src/` so the content and presentation stay separate and easy to edit.

## Why Rust

Rust was chosen for strong type safety, fast WebAssembly output, and a small, efficient bundle. It keeps the UI code reliable while producing a compact wasm build for the browser.

## Run it

Requirements: Rust with the `wasm32-unknown-unknown` target, Trunk 0.22+, and Node.js 18+.

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
npm install
npm run build:css
trunk serve --address 0.0.0.0 --port 3000
```

Open <http://localhost:3000>. For a production bundle, run `trunk build --release`; output goes to `dist/`.

## Project structure

```
Abatable/
├── Cargo.toml / Cargo.lock / Trunk.toml
├── index.html
├── package.json
├── tailwind.config.js
├── styles/
├── src/
│   ├── main.rs / app.rs
│   ├── data.rs
│   ├── utils.rs
│   ├── data/
│   ├── components/
│   ├── pages/
│   └── assets/
└── README.md
```

## Editing content

All visible copy, links, labels, dates, and media paths are read from JSON at compile time. Edit the files under `src/data/` and rebuild. Place new images or videos under `src/assets/` and point the JSON path at `/assets/...`.

## License

This project is released under the MIT License.

```
MIT License

Copyright (c) 2026 Akinmoldun

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Author

[Akinmoldun](https://github.com/Akinmoldun)