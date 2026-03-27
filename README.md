# 💸 CryptoPayroll — Soroban Smart Contract on Stellar

> Automate employee salaries on-chain. Trustless, transparent, and borderless payroll powered by the Stellar network.

---
# 🚀 Contract address
```
Link: https://stellar.expert/explorer/testnet/contract/CCPGENCKQ3POGZB5KQINKY45KWSVQZDBDOF3GDTHURHKAAZTNTWPOX6R
```
```
 Slug: CCPGENCKQ3POGZB5KQINKY45KWSVQZDBDOF3GDTHURHKAAZTNTWPOX6R
```
<img width="1834" height="942" alt="image" src="https://github.com/user-attachments/assets/492600bf-b87b-492a-bf0c-edfbf8dca9f2" />

## 📌 Project Description

**CryptoPayroll** is a decentralised payroll management system built as a [Soroban](https://soroban.stellar.org/) smart contract on the Stellar blockchain. It lets organisations pay employees in any Stellar-compatible token (XLM, USDC, or any SEP-41 asset) on a programmable schedule — without banks, intermediaries, or manual wire transfers.

Traditional payroll relies on fragmented banking rails, high fees, and slow settlement times — especially painful for global or remote teams. CryptoPayroll replaces that infrastructure with a single smart contract: every salary rule, payment history, and disbursement is recorded immutably on-chain.

---

## ⚙️ What It Does

1. **An admin** deploys the contract, picks a payment token, and sets the pay interval (e.g. monthly).
2. **Employees are registered** with a wallet address and a fixed salary per cycle.
3. **The contract is funded** by the organisation — tokens sit in escrow on-chain.
4. **Payroll is run** — either triggered by the admin for a single employee, or as a bulk run open to anyone once the interval has elapsed.
5. **Employees receive tokens** directly to their wallets. No middleman, no delay.

All disbursements are visible on the Stellar blockchain explorer the moment they happen.

---

## ✨ Features

### 🔐 Access Control
- Single **admin role** with the ability to transfer ownership.
- Only the admin can add, update, or deactivate employees.
- Admin key can be a multisig wallet or DAO contract for extra security.

### 👷 Employee Management
| Operation | Description |
|---|---|
| `add_employee` | Register a wallet address with a fixed per-cycle salary |
| `update_salary` | Change a salary without re-deploying the contract |
| `deactivate_employee` | Pause payments while keeping the employee's history on-chain |

### 💰 Payroll Execution
| Operation | Description |
|---|---|
| `run_payroll` | Bulk-pay all active employees who are due — callable by anyone |
| `pay_employee` | Instantly pay a single employee (admin only) |
| `fund` | Deposit tokens into the contract treasury |

### 📊 On-Chain Analytics
| Query | Description |
|---|---|
| `get_employee` | Fetch salary, active status, and last payment timestamp |
| `get_info` | Token address, pay interval, and cumulative disbursements |
| `get_balance` | Current token balance held by the contract |
| `get_total_disbursed` | Lifetime total paid out by this contract |

### ⏱️ Time-Based Pay Cycles
- Configurable **pay interval** (seconds) set at deployment — weekly, bi-weekly, monthly, or custom.
- `run_payroll` is **permissionless** once the interval passes, enabling automation bots or cron jobs to trigger it without admin involvement.

### 🔔 On-Chain Events
Every key action emits a Soroban event for easy off-chain indexing:
- `emp_add` — new employee registered
- `emp_del` — employee deactivated
- `pay_sent` — single payment dispatched
- `bulk_pay` — bulk payroll run completed

### 🪙 Any Stellar Token
Works with any SEP-41 compliant token — native XLM, Circle USDC on Stellar, or your own custom asset.

### 🧪 Test Coverage
Ships with a unit test suite using Soroban's built-in `testutils`:
- Add and pay an employee
- Bulk payroll with time advancement
- Salary updates
- Deactivation enforcement
- Non-admin access rejection

---

## 🗂️ Project Structure

```
crypto-payroll/
├── Cargo.toml                        # Workspace manifest
└── contracts/
    └── payroll/
        ├── Cargo.toml                # Contract crate
        └── src/
            └── lib.rs                # Contract source + tests
```

---

## 🚀 Getting Started

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add the WASM target
rustup target add wasm32-unknown-unknown

# Install the Stellar CLI
cargo install --locked stellar-cli --features opt
```

### Build

```bash
cd crypto-payroll
stellar contract build
```

The compiled `.wasm` will appear at:
```
target/wasm32-unknown-unknown/release/payroll.wasm
```

### Test

```bash
cargo test
```

### Deploy to Testnet
https://stellar.expert/explorer/testnet/contract/CCPGENCKQ3POGZB5KQINKY45KWSVQZDBDOF3GDTHURHKAAZTNTWPOX6R
```bash
# Configure testnet identity
stellar keys generate deployer --network testnet

# Deploy
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/payroll.wasm \
  --source deployer \
  --network testnet
```

### Initialise the Contract

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source deployer \
  --network testnet \
  -- initialize \
  --admin <ADMIN_ADDRESS> \
  --token <TOKEN_CONTRACT_ID> \
  --pay_interval 2592000   # 30 days in seconds
```

---

## 🗺️ Roadmap

- [ ] Multi-token payroll (pay different employees in different assets)
- [ ] Variable / performance-based pay top-ups
- [ ] Employee self-registration with admin approval flow
- [ ] Off-chain payroll report generation via events indexer
- [ ] Frontend dashboard (React + Freighter wallet)

---

## 📄 License

MIT © 2025 CryptoPayroll Contributors
