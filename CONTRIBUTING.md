# Contributing to Navin

Thank you for your interest in contributing to Navin! We truly appreciate it!!
This guide will help you get started and ensure your contributions can be smoothly integrated.

## Table of Contents

- [Quick Start](#quick-start)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Making Contributions](#making-contributions)
- [Pre-PR Checklist](#pre-pr-checklist)
- [CI/CD Requirements](#cicd-requirements)
- [Code Standards](#code-standards)
- [Testing Guidelines](#testing-guidelines)
- [Getting Help](#getting-help)

## Quick Start

In a hurry? Here is the minimum loop for a contribution:

```bash
# 1. Fork, then clone your fork and add upstream
git clone https://github.com/YOUR-USERNAME/navin-contracts.git
cd navin-contracts
git remote add upstream https://github.com/Navin-xmr/navin-contracts.git

# 2. Create a branch
git checkout -b feature/your-feature-name

# 3. Make your changes, then run the full pre-commit check
make pre-commit

# 4. Commit and push
git add .
git commit -m "feat: add your feature description"
git push origin feature/your-feature-name

# 5. Open a PR against main and fill in the PR template
```

If `make pre-commit` passes locally, your PR will very likely pass CI.
See the sections below for full detail on each step, the CI/CD
requirements, and the project's code and testing standards.

## Getting Started

### Prerequisites

Before contributing, ensure you have the following installed:

**Rust** (latest stable version)

### Fork and Clone

1. Fork the repository on GitHub by clicking the "Fork" button

2. Clone your fork locally:

   ```bash
   git clone https://github.com/YOUR-USERNAME/navin-contracts.git
   cd navin-contracts
   ```

3. Add the upstream repository: (So you can pull and sync new updates)
   NB: This is optional as you can just sync fork through github website
   ```bash
   git remote add upstream https://github.com/Navin-xmr/navin-contracts.git
   ```

## Development Setup

### Verify Your Environment

Run these commands to ensure everything is set up correctly:

```bash
# Check Rust version
rustc --version

# Check cargo
cargo --version

```

## Branch model

This repository uses two long-lived branches:

- **`main`** — default development branch. Open pull requests against `main`. Feature work lands here first.
- **`prod`** — production/release line. Changes reach `prod` after they are on `main`. Do not open routine feature PRs against `prod`.

There is no `master` or `develop` branch. Do not target those names.

CI (`.github/workflows/test.yml`) runs on `push` and `pull_request` to **`main` and `prod`**, plus `workflow_dispatch`. The scheduled fuzz workflow is independent of these branch triggers.

## Making Contributions

### Step 1: Create a Branch

Always create a new branch for your work. Never commit directly to `main` or `prod`.

```bash
# Update your local main branch
git checkout main

```

If you added the upstream branch, pull the changes

(optional - you can just use github to sync your fork)

```
git pull upstream main
```

## Create a new branch with a descriptive name

git checkout -b issue#<number>

```
### Examples of good branch names:
 - issue#23
 - issue#45
```

### Step 2: Make Your Changes

1. Write your code following our [Code Standards](#code-standards)
2. Add or update tests for your changes
3. Update documentation if needed
4. Keep commits focused and precise

### Step 3: Test Your Changes Locally

Before pushing, **always run these commands locally** to ensure CI will pass:

```bash
# 1. Format your code
cargo fmt

# 2. Run clippy (linter) - must pass with no warnings
cargo clippy --all-targets --all-features -- -D warnings

# 3. Run all tests
cargo test

# 4. Build contracts (WASM target)
make build
```

**Important**: If any of these commands fail, fix the issues before pushing!

### Step 4: Commit Your Changes

```bash
# Stage your changes
git add .

# Commit with a descriptive message
git commit -m "type: brief description

Longer explanation if needed.

- Detail 1
- Detail 2"
```

**Commit Message Format we prefer:**

- `feat:` - New feature
- `fix:` - Bug fix
- `docs:` - Documentation changes
- `test:` - Adding or updating tests
- `refactor:` - Code refactoring
- `chore:` - Maintenance tasks

**Examples:**

```bash
git commit -m "feat: add delivery status tracking"
git commit -m "fix: resolve timestamp overflow in lock_assets"
git commit -m "docs: update installation instructions"
```

### Step 5: Push to Your Fork

```bash
git push origin issue#<number>
```

### Step 6: Create a Pull Request

1. Go to your fork on GitHub
2. Click "Compare & pull request"
3. Fill out the PR template:
   - **Title**: Clear, concise description
   - **Description**: Explain what and why
   - **Testing**: Describe how you tested
   - **Checklist**: Complete all items

## Pre-PR Checklist

Before submitting your PR, review the checklist in the [PR Template](.github/PULL_REQUEST_TEMPLATE.md) and ensure all items are complete.

## CI/CD Requirements

Our CI pipeline (see **Branch model** above) runs the following checks on `main` and `prod`. **All must pass** before your PR can be merged:

### 1. Code Formatting Check

```bash
# Command run by CI:
cargo fmt --check

# To fix formatting issues:
cargo fmt
```

### 2. Clippy Lints

```bash
# Command run by CI:
cargo clippy --workspace --all-targets --all-features -- -D warnings

# This fails on ANY warnings, so fix all clippy suggestions
```

### 3. Tests

```bash
# Command run by CI:
cargo test

# Make sure all tests pass locally
```

### 4. WASM Build

```bash
# Command run by CI:
make build

# Ensure contracts compile to WASM without errors
```

### 5. Security Audit

```bash
# Command run by CI:
cargo audit

# Checks for known security vulnerabilities in dependencies
```

### 6. WASM Size Budget

To ensure our contracts remain deployable on-chain, we enforce strict size limits on the generated WASM files.

```bash
# Command run by CI:
./scripts/check_wasm_size.sh
```

**Budget Update Policy:**
- **Thresholds**: Currently 192KB for `shipment` and 25KB for `token`.
- **Increases**: Budget increases must be justified in the PR description (e.g., due to critical new features) and approved by a maintainer.
- **Optimization**: Always attempt to optimize the code or reduce dependencies before requesting a budget increase.

### Merge requirements

Do not merge a pull request until the branch is up to date with its target
branch and every required check is green. The workflow's single aggregate
status check is **`Required Checks`**; it fails if any of the following jobs
fails or is cancelled:

- Format Check
- Run Tests
- Clippy
- Test Coverage
- ShellCheck
- Build WASM Contracts

Keep pull-request branches current with the latest target-branch changes and
rerun checks against that base before merging. The workflow also runs on the
`merge_group` event so a maintainer can use GitHub's merge queue to validate
the combined result before it lands.

Repository administrators must apply these branch protection settings to
`main` and `prod` (or equivalent rulesets):

1. Require a pull request before merging.
2. Require status checks to pass before merging, selecting the exact check
   **`Required Checks`**.
3. Require branches to be up to date before merging.
4. Enable a merge queue if the repository uses one; retain the
   `merge_group` trigger so queued merge candidates run the same checks.
5. Prevent administrators and other privileged users from bypassing the
   required checks.

## Code Standards

### Rust Style Guide

- Follow the official [Rust Style Guide](https://doc.rust-lang.org/nightly/style-guide/)
- Use `cargo fmt` to automatically format code
- Use descriptive variable names relevant to the feature

### Contract Package Versioning

Every contract crate stays at `version = "0.0.0"`. **Do not bump it.**

The `version` field is a crates.io publication mechanism, and nothing here publishes to a
registry: all three crates are `publish = false`, workspace members depend on each other by
path, no script or CI job reads the number, and deployments are identified by WASM hash
rather than version. It has already drifted once with no recorded decision, which is the
problem a fixed value removes.

Version the things that are actually verifiable instead: git commit SHA for a source
revision, WASM hash for a deployed binary, `schema_version` /
`EVENT_SCHEMA_VERSION_STR` for event payload compatibility, and [`docs/storage.md`](docs/storage.md)
for on-chain layout.

Full rationale and contributor rules: **[`docs/versioning.md`](docs/versioning.md)**.

### Contract-Specific Guidelines

1. **Error Handling**
   - Always use proper error types (don't use `panic!`)
   - Return `Result<T, Error>` for fallible operations

   ```rust
   // Good
   pub fn transfer(env: Env, from: Address, to: Address, amount: i128) -> Result<(), Error> {
       if amount <= 0 {
            return Err(Error::InvalidAmount);
       }
       Ok(())
   }

   // Bad
   pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
       assert!(amount > 0);  // Don't use assertions for validation
   }
   ```

2. **Authentication**
   - Always verify addresses with `require_auth()`

   ```rust
   pub fn withdraw(env: Env, from: Address, amount: i128) -> Result<(), Error> {
       from.require_auth();  // Always first!
       // ... rest of function
   }
   ```

3. **Storage**
   - Use type-safe storage keys
   - Document storage layout
   - Consider gas costs

4. **Documentation**
   - Add doc comments to all public functions
   - Explain complex logic
   - Document error conditions

   ```rust
   /// Deposits assets into the vault
   ///
   /// # Arguments
   /// * `from` - The address depositing assets
   /// * `amount` - Amount to deposit (must be positive)
   ///
   /// # Errors
   /// Returns `InvalidAmount` if amount <= 0
   pub fn deposit(env: Env, from: Address, amount: i128) -> Result<(), Error> {
       // implementation
   }
   ```

## Testing Guidelines

### Writing Tests

1. **Test Structure**

   ```rust
   #[test]
   fn test_descriptive_name() {
       // Setup
       let env = Env::default();
       let contract = setup_contract(&env);

       // Execute
       let result = contract.function_to_test();

       // Assert
       assert!(result.is_ok());
   }
   ```

2. **Test Coverage**
   - Test error conditions
   - Test edge cases (zero, negative, maximum values)
   - Test access control (for scenarios like admin or regular users)

3. **Test Organization**
   - Keep tests in `test.rs` or dedicated test modules
   - Group related tests together
   - Use descriptive test names

### Example Test

```rust
#[test]
fn test_withdraw_insufficient_funds() {
    let env = Env::default();
   let contract_id = env.register_contract(None, NavinShipment);
   let client = NavinShipmentClient::new(&env, &contract_id);

    let user = Address::generate(&env);

    // Try to withdraw more than deposited
    let result = client.try_withdraw(&user, &user, &1000);

    // Should fail with InsufficientFunds
    assert!(result.is_err());
}
```

## Common Issues and Solutions

### Issue: Clippy warnings about needless borrow

```rust
// Wrong
Vec::new(&env)

// Correct
Vec::new(env)
```

### Issue: Assertion on constants

```rust
// Wrong
assert!(true, "Always passes");

// Correct - Remove unnecessary assertions
// Just call the function or use proper assertions
```

### Issue: CI fails but local tests pass

1. Ensure you've run ALL pre-PR checklist items
2. Pull latest changes from upstream
3. Clear cargo cache and rebuild:
   ```bash
   cargo clean
   cargo test
   ```

## Getting Help

- **Bugs**: Open an [Issue](https://github.com/Navin-xmr/navin-contracts/issues)
- **Security**: Email navinxmr@gmail.com
- **General**: Join our Telegram - [Telegram Group Chat](https://t.me/+3svwFsQME6k1YjI0)

## Review Process

1. **Automated Checks**: CI must pass (typically 5 minutes)
2. **Code Review**: Maintainer reviews code (1-3 days)
3. **Revisions**: Address feedback. fix conflicts and push updates

### Disclaimer:

Please do not just combine both conflicts when trying to resolve merge conflicts then just push. Such PRs will not be merged. Actually check the differences, add and fix issues, ensure your build and tests work then you can push.

## Quick Command Reference

```bash
# Complete pre-submission checklist
cargo fmt
cargo clippy --all-targets --all-features -- -D warnings
cargo test
make build

# Create and switch to a new branch
git checkout -b issue#<number>

# Stage, commit, and push
git add .
git commit -m "feat: your change description"
git push origin issue#<number>

# Update your branch with latest upstream changes (Optional - Can be done on Website)
git checkout main
git pull upstream main
git checkout issue#<number>
git rebase main
```

---

Thank you for contributing to Navin!
Together, we're building a transparent and secure delivery tracking platform.
