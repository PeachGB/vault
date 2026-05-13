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


## Build

```bash
anchor build
```

## Test

```bash
cargo test -- --nocapture
```

`Anchor.toml` currently points provider cluster to **devnet**.
