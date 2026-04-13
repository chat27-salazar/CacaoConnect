# 🍫 CacaoConnect

Decentralized escrow payments for the global cacao trade, built on Stellar.

---

## Problem

Local cacao farmers in the Philippines often face payment-on-delay risks when selling bulk harvests to manufacturers. Traditional bank transfers take days to settle, and manual cash payments lack security. Small-scale chocolate makers likewise risk paying for sub-par or undelivered beans. This trust gap leads to skipped harvests and financial instability for the farmers who form the backbone of the industry.

## Solution

CacaoConnect allows chocolate manufacturers to lock payments in a Soroban smart contract escrow the moment an order is placed. Funds are only released to the farmer once the buyer confirms delivery on-chain. Settlement happens in under 5 seconds with fees under $0.01, ensuring farmers get paid instantly and securely without middleman fees.

---

## Demo Flow (2 minutes)

1. Connect Freighter wallet (testnet)
2. Enter farmer's Stellar address and cacao payment amount
3. Submit — contract locks funds on-chain
4. Farmer sees escrow is funded and fulfills shipment
5. Buyer confirms delivery — funds release to farmer instantly

---

## Architecture

Browser (HTML5 + Tailwind CSS)
|-- Freighter Wallet API      (signing)
|-- @stellar/stellar-sdk      (transaction building, RPC)
|-- Soroban RPC               (on-chain reads and writes)

Stellar Testnet
|-- CacaoConnect Contract     (escrow logic)


No heavy backend server required. All escrow state lives on-chain for maximum transparency.

---

## Stellar Features Used

| Feature | Usage |
|---|---|
| Soroban Smart Contracts | Escrow logic — lock, release, state management |
| Freighter Integration | Secure, passwordless signing and account identification |
| Stellar Testnet | High-speed, low-cost settlement for agricultural trade |
| Persistent Storage | Mapping buyer-to-farmer order amounts on-ledger |

---

## Smart Contract

Deployed on Stellar Testnet: 
CABKS66QA74AFDRO77AHIZYZPHZAF3K77PBTTVCHRCSKPG3UPSSVJQLK


Explorer: [View on Stellar.Expert](https://stellar.expert/explorer/testnet/contract/CABKS66QA74AFDRO77AHIZYZPHZAF3K77PBTTVCHRCSKPG3UPSSVJQLK)

![CacaoConnect Deployment Screenshot](image/testnet.png)

### Contract Functions

| Function | Caller | Description |
|---|---|---|
| initialize(admin, token) | Admin | Sets up the contract admin and token address |
| create_order(buyer, farmer, amount) | Buyer | Locks payment for a specific farmer |
| confirm_delivery(buyer, farmer) | Buyer | Releases the locked payment to the farmer |
| get_order_amount(farmer) | Anyone | Read-only check of currently locked funds |

### Escrow Status Lifecycle

Order Created --> Payment Locked (create_order)
--> Funds Released (confirm_delivery)


---

## Prerequisites

For the smart contract:
- Rust (latest stable)
- Soroban CLI
- Stellar testnet account funded via Friendbot

For the frontend:
- Node.js 18+
- Freighter browser extension set to Testnet
- Testnet XLM (for gas)

---

## Setup

### Smart Contract

Build
cargo build --target wasm32-unknown-unknown --release

Test
cargo test

Optimize
stellar contract optimize --wasm target/wasm32-unknown-unknown/release/cacao_connect.wasm


### Frontend

Install dependencies
npm install

Run the local development server
npm run dev


The app runs at http://localhost:5173

---

## Sample CLI Invocations

Create order: buyer locks payment for farmer
stellar contract invoke

--id CABKS66QA74AFDRO77AHIZYZPHZAF3K77PBTTVCHRCSKPG3UPSSVJQLK

--source buyer

--network testnet

-- create_order

--buyer <BUYER_ADDRESS>

--farmer <FARMER_ADDRESS>

--amount 100000000

Confirm delivery and release funds
stellar contract invoke

--id CABKS66QA74AFDRO77AHIZYZPHZAF3K77PBTTVCHRCSKPG3UPSSVJQLK

--source buyer

--network testnet

-- confirm_delivery

--buyer <BUYER_ADDRESS>

--farmer <FARMER_ADDRESS>


---

## Why Stellar

No other chain gives sub-cent fees with native speed and the safety of built-in smar