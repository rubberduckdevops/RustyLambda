#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LAMBDA_DIR="$SCRIPT_DIR/rust_lambda"
INFRA_DIR="$SCRIPT_DIR/infra"

usage() {
    echo "Usage: $0 <command>"
    echo ""
    echo "Commands:"
    echo "  dev         Run Lambda locally with cargo lambda watch"
    echo "  build       Build Lambda for release"
    echo "  openapi     Generate OpenAPI spec"
    echo "  install     Install CDK dependencies"
    echo "  synth       Synthesize CloudFormation template"
    echo "  deploy      Deploy to AWS"
    echo "  destroy     Tear down the stack"
    echo "  bootstrap   Bootstrap CDK (first time only)"
    echo ""
}

cmd_dev() {
    echo "Starting local development server..."
    cd "$LAMBDA_DIR"
    cargo lambda watch
}

cmd_build() {
    echo "Building Lambda..."
    cd "$LAMBDA_DIR"
    cargo lambda build --release
}

cmd_openapi() {
    echo "Generating OpenAPI spec..."
    cd "$LAMBDA_DIR"
    cargo run --bin export_openapi
    echo "Generated: $LAMBDA_DIR/openapi.json"
}

cmd_install() {
    echo "Installing CDK dependencies..."
    cd "$INFRA_DIR"
    npm install
}

cmd_synth() {
    echo "Synthesizing CloudFormation template..."
    cd "$INFRA_DIR"
    npx cdk synth
}

cmd_deploy() {
    echo "Deploying to AWS..."
    cd "$INFRA_DIR"
    npx cdk deploy "$@"
}

cmd_destroy() {
    echo "Destroying stack..."
    cd "$INFRA_DIR"
    npx cdk destroy "$@"
}

cmd_bootstrap() {
    echo "Bootstrapping CDK..."
    cd "$INFRA_DIR"
    npx cdk bootstrap "$@"
}

case "${1:-}" in
    dev)       cmd_dev ;;
    build)     cmd_build ;;
    openapi)   cmd_openapi ;;
    install)   cmd_install ;;
    synth)     cmd_synth ;;
    deploy)    shift; cmd_deploy "$@" ;;
    destroy)   shift; cmd_destroy "$@" ;;
    bootstrap) shift; cmd_bootstrap "$@" ;;
    *)         usage; exit 1 ;;
esac
