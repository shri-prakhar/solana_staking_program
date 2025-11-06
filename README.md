# Solana Staking Program

A Solana blockchain program built with Anchor framework that implements a staking mechanism with a points-based reward system. Users can stake their SOL tokens and earn points based on the amount staked and duration.

## Project Structure

```
├── Anchor.toml              # Anchor configuration file
├── Cargo.toml              # Rust workspace dependencies
├── tsconfig.json           # TypeScript configuration
├── package.json            # Node.js dependencies
├── app/                    # Frontend application directory
├── programs/              
│   └── staking_program/    # Main program directory
│       ├── Cargo.toml      # Program-specific dependencies
│       ├── Xargo.toml      # Cross-compilation config
│       └── src/
│           └── lib.rs      # Main program logic
├── migrations/
│   └── deploy.ts          # Deployment scripts
├── tests/
│   └── staking_program.ts # Program tests
├── target/
│   ├── types/             # Generated TypeScript types
│   │   └── staking_program.ts
│   ├── deploy/
│   │   └── staking_program-keypair.json
│   └── idl/
│       └── staking_program.json  # Interface Definition
└── test-ledger/           # Local validator data
```

## Features

### Core Functionality
- **Account Creation**: Create PDA (Program Derived Address) accounts for staking
- **Staking Operations**:
  - Stake SOL tokens
  - Unstake tokens
  - Track staking duration
- **Points System**:
  - Earn points based on stake amount and duration
  - Points calculation: (staked_amount × time_elapsed × LAMPORTS_PER_SOL) / (POINT_PER_SOL × SECONDS_PER_DAY)
  - View and claim accumulated points

### Constants
- `POINT_PER_SOL`: 1,000,000 points
- `LAMPORTS_PER_SOL`: 1,000,000,000 lamports
- `SECONDS_PER_DAY`: 86,400 seconds

## Technical Implementation

### Program Instructions
1. `create_pda_account`
   - Creates a new staking account
   - Initializes account with zero stake and points

2. `stake`
   - Accepts SOL deposits
   - Updates points based on previous stake
   - Transfers SOL to program vault

3. `unstake`
   - Validates withdrawal amount
   - Updates points before unstaking
   - Returns SOL to user

4. `claim_points`
   - Calculates and records earned points
   - Resets point counter after claiming

5. `get_points`
   - Views current point balance
   - Updates points based on current timestamp

### Account Structures

#### StakeAccount
```rust
pub struct StakeAccount {
    pub owner: Pubkey,
    pub staked_amount: u64,
    pub total_points: u64,
    pub last_updated_time: i64,
    pub bump: u8,
    pub vault: Pubkey,
    pub vault_bump: u8,
}
```

## Development Setup

### Prerequisites

- Solana CLI
- Anchor Framework
- Node.js and npm
- Rust

### Installation

1. Clone the repository:
```bash
git clone https://github.com/shri-prakhar/solana_staking_program.git
cd solana_staking_program
```

2. Install dependencies:
```bash
yarn install
```

3. Build the program:
```bash
anchor build
```

4. Deploy to your desired Solana cluster:
```bash
anchor deploy
```

## Error Handling

The program implements comprehensive error handling through the `StakeError` enum:

- `Unauthorized`: Invalid account access attempt
- `InvalidTimeStamp`: Timestamp calculation error
- `OverFlow`: Arithmetic overflow protection
- `InvalidAmount`: Invalid stake/unstake amount

## Security Features

- PDA account validation
- Secure vault system for token storage
- Overflow protection in arithmetic operations
- Timestamp validation
- Owner-only access controls

## Generated Files

- **IDL**: `/target/idl/staking_program.json` - Interface Definition
- **Program Keypair**: `/target/deploy/staking_program-keypair.json`
- **TypeScript Types**: `/target/types/staking_program.ts`

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Author

shri-prakhar