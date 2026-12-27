<p align="center"><img src="docs/assets/banner.png" alt="comp: A fast local diff viewer that looks like GitHub and supports GitLab themes" width="880"></p>
<p align="center"><strong>A fast local diff viewer that looks like GitHub and supports GitLab themes</strong></p>
<p align="center"><a href="https://github.com/conao3/rust-comp/actions/workflows/ci.yml"><img src="https://github.com/conao3/rust-comp/actions/workflows/ci.yml/badge.svg?branch=master" alt="CI"></a> <a href="https://github.com/conao3/rust-comp/stargazers"><img src="https://img.shields.io/github/stars/conao3/rust-comp?style=flat" alt="GitHub stars"></a></p>
<p align="center"><a href="#quick-start">Quick start</a> | <a href="#usage">Usage</a> | <a href="#screenshots">Screenshots</a> | <a href="#license">License</a></p>
<h1>comp</h1>

Checking large local diffs in a terminal makes side-by-side comparisons and file-tree navigation slow, while pushing a draft branch just to read a web diff adds unnecessary noise. `comp` is a Tauri desktop diff viewer built with a Rust diff parser and a React UI that renders local diffs with GitHub-style layouts and GitLab Pajamas themes.

## Quick start

`comp` is built from source. On Linux, install `webkit2gtk`, `gtk3`, and `libsoup` development packages first.

```bash
pnpm install && pnpm tauri build
```

The compiled binary is written to `src-tauri/target/release/comp`. Try it immediately with the included sample patch:

```bash
./src-tauri/target/release/comp test/sample.patch
```

## Usage

`comp` accepts diffs from standard input, patch files, forwarded `git diff` arguments, the current working tree, or environment variables:

```bash
# Unstaged working tree changes in the current repo
comp

# Pipe any unified diff over stdin
git diff | comp

# Open a saved patch file
comp changes.patch

# Forward git diff arguments directly
comp HEAD~1 -- src/

# Load from environment variables
COMP_DIFF_PATH=changes.patch comp
COMP_DIFF_TEXT="$(git diff)" comp
```

Interface features:

- **Unified and split views**: switch between inline and side-by-side diff rendering.
- **File-tree sidebar with path filter**: press `/` to focus the path filter and `Esc` to clear it.
- **Themes**: switch among GitHub Light, GitHub Dark, GitLab Light, and GitLab Dark (persisted in `localStorage`).

## Screenshots

### GitHub Light (Unified)

<p><img src="images/github-light.png" alt="GitHub Light unified diff view" width="800"></p>

### Split View

<p><img src="images/split-view.png" alt="Split diff view" width="800"></p>

### GitHub Dark

<p><img src="images/github-dark.png" alt="GitHub Dark diff view" width="800"></p>

### GitLab Light

<p><img src="images/gitlab-light.png" alt="GitLab Light diff view" width="800"></p>

### GitLab Dark


## License

Licensed under the [Apache-2.0](LICENSE) license. Copyright (c) conao3.
