# Rust Lambda

A Rust Lambda function using Axum, deployed with AWS CDK.

## Prerequisites

- [Rust](https://rustup.rs/)
- [Cargo Lambda](https://www.cargo-lambda.info/guide/installation.html)
- [Zig](https://ziglang.org/) - `brew install zig`
- [Node.js](https://nodejs.org/) (for CDK)
- AWS CLI configured with credentials

## Project Structure

```
RustLambda/
├── rust_lambda/           # Rust Lambda code
│   ├── src/
│   │   ├── lib.rs         # Handlers and router
│   │   ├── main.rs        # Lambda entry point
│   │   └── bin/
│   │       └── export_openapi.rs
│   └── Cargo.toml
├── infra/                 # CDK infrastructure
│   ├── bin/infra.ts
│   ├── lib/rust-lambda-stack.ts
│   └── package.json
└── deploy.sh              # Deployment script
```

## Quick Start

### First-time setup

```bash
# Install CDK dependencies
./deploy.sh install

# Bootstrap CDK (once per AWS account/region)
./deploy.sh bootstrap
```

### Deploy

```bash
./deploy.sh deploy
```

### Local Development

```bash
./deploy.sh dev
```

Starts the Lambda locally on port 9000. Test with:

```bash
curl http://localhost:9000/
curl -X POST http://localhost:9000/ -H "Content-Type: application/json" -d '{"name": "World"}'
```

## Deployment Script Commands

| Command | Description |
|---------|-------------|
| `./deploy.sh dev` | Run locally with cargo lambda watch |
| `./deploy.sh build` | Build Lambda for release |
| `./deploy.sh openapi` | Generate OpenAPI spec |
| `./deploy.sh install` | Install CDK dependencies |
| `./deploy.sh synth` | Preview CloudFormation template |
| `./deploy.sh deploy` | Deploy to AWS |
| `./deploy.sh destroy` | Tear down the stack |
| `./deploy.sh bootstrap` | Bootstrap CDK (first time only) |

## Infrastructure

The CDK stack creates:

- **HTTP API Gateway** - Routes all requests to the Lambda
- **Lambda Function** - Rust binary built with cargo-lambda
- **IAM Role** - Execution role for the Lambda

After deployment, the API URL is output to the console.

## OpenAPI

The API is documented with [utoipa](https://github.com/juhaku/utoipa). Generate the spec with:

```bash
./deploy.sh openapi
```

This creates `rust_lambda/openapi.json`.
