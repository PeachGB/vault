# Vault (Anchor Program)

A minimal Solana vault program built with **Anchor**.  
It stores SPL tokens in a vault ATA controlled by a PDA (`vault_state`) and tracks the deposited amount on-chain.

## Features

- `initialize`: creates the `vault_state` PDA and vault ATA for a given mint.
- `deposit(amount)`: transfers tokens from the owner ATA to the vault ATA.
- `withdraw(amount)`: transfers tokens back from the vault ATA to the owner ATA using PDA signer seeds.
- Custom errors:
  - `INVALID AMOUNT`
  - `INTEGER OVERFLOW`

## Program details

- **Program ID**: `A6UDzzqWKydwPvQMXECidfDYcnaVrjf2715ACJcGLNgw`
- **PDA seeds**: `["vault_state", owner_pubkey]`
- **VaultState layout**:
  - `owner: Pubkey`
  - `mint: Pubkey`
  - `amount: u64`
  - `bump: u8`

## Prerequisites

- Rust + Cargo
- Solana CLI
- Anchor CLI (`avm` recommended)
- Node.js (for TypeScript tests)

## Setup

```bash
git clone <your-repo-url>
cd vault
npm install
```

## Build

```bash
anchor build
```

## Test

```bash
anchor test
```

`Anchor.toml` currently points provider cluster to **devnet**.

## Project structure

```text
app/                      # Simple React frontend scaffold
programs/vault/src/
  lib.rs                  # Program entrypoints
  instructions/
    initialize.rs
    deposit.rs
    withdraw.rs
  state/
    vault_state.rs
  errors.rs
```

## Frontend scaffold

```bash
cd app
npm install
npm run dev
```

The frontend currently includes placeholder handlers for `initialize`, `deposit`, and `withdraw` in `app/src/lib/vaultClient.ts`.
