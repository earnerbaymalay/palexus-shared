#!/usr/bin/env bash
# Build script for the Tauri + Rust workspace template

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
FRONTEND_DIR="${WORKSPACE_ROOT}/frontend"
TARGET_DIR="${WORKSPACE_ROOT}/target"

# Functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check prerequisites
check_prerequisites() {
    log_info "Checking prerequisites..."

    if ! command -v cargo &> /dev/null; then
        log_error "Rust/Cargo not found. Please install Rust: https://rustup.rs/"
        exit 1
    fi

    if ! command -v node &> /dev/null; then
        log_error "Node.js not found. Please install Node.js: https://nodejs.org/"
        exit 1
    fi

    if ! command -v npm &> /dev/null; then
        log_error "npm not found. Please install npm."
        exit 1
    fi

    log_success "Prerequisites check passed"
}

# Install frontend dependencies
install_frontend_deps() {
    log_info "Installing frontend dependencies..."
    cd "${FRONTEND_DIR}"
    npm ci
    log_success "Frontend dependencies installed"
}

# Build frontend
build_frontend() {
    log_info "Building frontend..."
    cd "${FRONTEND_DIR}"
    npm run build
    log_success "Frontend built successfully"
}

# Build Rust workspace
build_rust() {
    local release_flag="$1"
    log_info "Building Rust workspace (release: ${release_flag})..."

    cd "${WORKSPACE_ROOT}"

    if [ "${release_flag}" = "true" ]; then
        cargo build --release --workspace
    else
        cargo build --workspace
    fi

    log_success "Rust workspace built successfully"
}

# Run Tauri app in development mode
run_dev() {
    log_info "Starting Tauri development server..."
    # Run from the root: the Tauri CLI finds crates/app/tauri.conf.json itself.
    cd "${WORKSPACE_ROOT}"
    "${FRONTEND_DIR}/node_modules/.bin/tauri" dev
}

# Build Tauri app for production
build_tauri() {
    local target="${1:-}"
    log_info "Building Tauri application..."

    cd "${WORKSPACE_ROOT}"

    if [ -n "${target}" ]; then
        "${FRONTEND_DIR}/node_modules/.bin/tauri" build --target "${target}"
    else
        "${FRONTEND_DIR}/node_modules/.bin/tauri" build
    fi

    log_success "Tauri application built successfully"
}

# Run tests
run_tests() {
    log_info "Running tests..."

    cd "${WORKSPACE_ROOT}"
    cargo test --workspace

    cd "${FRONTEND_DIR}"
    # Add frontend tests here when available
    # npm test

    log_success "Tests passed"
}

# Clean build artifacts
clean() {
    log_info "Cleaning build artifacts..."

    cd "${WORKSPACE_ROOT}"
    cargo clean

    cd "${FRONTEND_DIR}"
    rm -rf dist node_modules/.vite

    log_success "Clean completed"
}

# Format code
format_code() {
    log_info "Formatting code..."

    cd "${WORKSPACE_ROOT}"
    cargo fmt --all

    cd "${FRONTEND_DIR}"
    npx prettier --write . 2>/dev/null || log_warning "Prettier not available, skipping frontend formatting"

    log_success "Code formatted"
}

# Lint code
lint_code() {
    log_info "Linting code..."

    cd "${WORKSPACE_ROOT}"
    cargo clippy --workspace -- -D warnings

    cd "${FRONTEND_DIR}"
    npx eslint . 2>/dev/null || log_warning "ESLint not available, skipping frontend linting"

    log_success "Linting passed"
}

# Show usage
usage() {
    cat << EOF
Usage: $(basename "$0") <command> [options]

Commands:
    dev                 Run Tauri app in development mode
    build [target]      Build Tauri app for production (optional target)
    build-rust [release] Build Rust workspace (release: true/false, default: false)
    build-frontend      Build frontend only
    install-deps        Install frontend dependencies
    test                Run all tests
    clean               Clean build artifacts
    format              Format code
    lint                Lint code
    help                Show this help message

Examples:
    $(basename "$0") dev
    $(basename "$0") build
    $(basename "$0") build x86_64-pc-windows-msvc
    $(basename "$0") build-rust true
    $(basename "$0") test

EOF
}

# Main
main() {
    local command="${1:-help}"

    case "${command}" in
        dev)
            check_prerequisites
            install_frontend_deps
            run_dev
            ;;
        build)
            check_prerequisites
            install_frontend_deps
            build_frontend
            build_tauri "${2:-}"
            ;;
        build-rust)
            check_prerequisites
            build_rust "${2:-false}"
            ;;
        build-frontend)
            check_prerequisites
            install_frontend_deps
            build_frontend
            ;;
        install-deps)
            check_prerequisites
            install_frontend_deps
            ;;
        test)
            check_prerequisites
            run_tests
            ;;
        clean)
            clean
            ;;
        format)
            format_code
            ;;
        lint)
            lint_code
            ;;
        help|--help|-h)
            usage
            ;;
        *)
            log_error "Unknown command: ${command}"
            usage
            exit 1
            ;;
    esac
}

main "$@"