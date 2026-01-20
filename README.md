# RentOps CLI

A command-line interface for monitoring and reclaiming dormant rent-exempt SOL from Kora Node operations.

## Features

- **Deep Scan:** Introspect transaction history to identify accounts funded by your Kora Node.
- **Status Classification:** Automatically distinguishes between RECLAIMABLE accounts (node-owned) and SPONSORED accounts (user-owned).
- **Rent Reclamation:** Safely closes eligible accounts and returns rent to the node treasury.
- **Safety Checks:** Prevents accidental closure of accounts with non-zero token balances or incorrect ownership.
- **Whitelist Management:** Maintain a list of protected accounts to exclude from scans.

## Usage

### General Syntax
```bash
rentops [COMMAND] [OPTIONS]
```

### Commands

**1. Scan**
Analyze a Kora Node's history to find rent-locked accounts.
```bash
rentops scan --kora-node <NODE_ADDRESS> --network mainnet
```

**2. Stats**
View current global metrics (total locked, reclaimed, active accounts).
```bash
rentops stats
```

**3. Reclaim**
Close a specific account and recover rent. Requires the private key of the account authority.
```bash
rentops reclaim --account <TARGET_ACCOUNT> --kora-node <DESTINATION_WALLET> --network mainnet
```
*Note: If the account is user-owned, you must provide the user's private key.*

**4. Whitelist**
Manage protected accounts.
```bash
rentops whitelist list
rentops whitelist add --account <ADDRESS>
rentops whitelist remove --account <ADDRESS>
```

## Installation

### Linux (x86_64)
Use the automated installer:
```bash
curl -sL https://raw.githubusercontent.com/rentops/binaries/main/install.sh | bash
```

### macOS / Windows / Other Linux
Build from source using Rust.

**Prerequisites:**
- Rust 1.75+ (https://rustup.rs)

**Build & Install:**
1. Clone the repository:
   ```bash
   git clone https://github.com/rentops/cli.git
   cd cli
   ```

2. Build and install to Cargo bin:
   ```bash
   cargo install --path .
   ```

3. Verify installation:
   ```bash
   rentops --help
   ```

## Configuration
The CLI connects to the RentOps backend. By default, it points to the public production API.
To use a custom backend (e.g., local instance), set the environment variable:
```bash
export RENTOPS_API_URL="http://localhost:3000"
```
