# Stellar Token Swap Tracker
Contract Address:

```text
CBMOQ6J5JKSEYQUMX4SSFYNWF6EGOEBX62AB3LEP7O7I2MQKGOF2VTTG
## Project Overview

Stellar Token Swap Tracker is a Level 2 Stellar project built for the monthly challenge.

The project is based on the idea of a **Token Swap Interface**.  
Instead of executing a real token swap directly inside the smart contract, this version focuses on tracking swap requests, transaction status, and contract events.

The frontend or UI can create a swap request, update the transaction result, and read the latest swap status from the deployed Soroban smart contract.

This project demonstrates:

- Smart contract deployment on Stellar Testnet
- Contract interaction from a frontend / UI
- Transaction status tracking
- Error handling
- Event emission for real-time updates
- Basic swap intent tracking

---
## Project Vision

The long-term vision of this project is to build a beginner-friendly token swap interface on Stellar where users can compare swap quotes, submit swap intents, and track transaction status transparently.

In the current Level 2 version, the smart contract focuses on the tracking layer instead of executing the real swap directly. This makes the project easier to test while still demonstrating important Web3 application flows:

- user wallet connection
- smart contract interaction
- transaction status tracking
- event-based updates
- transparent on-chain records

In future versions, this project can evolve into a more complete swap assistant that helps users understand token swaps, expected receive amounts, transaction outcomes, and failure reasons in a simple interface.


## Level 2 Requirements

| Requirement | Status |
|---|---|
| 3 error types handled | Completed |
| Contract deployed on testnet | Completed |
| Contract called from frontend / UI | Completed |
| Transaction status visible | Completed |
| Minimum 2+ meaningful commits | Completed |
| README with setup instructions | Completed |

---
##screenshot:
### Deployed Contract Activity

![screenshots](contract2.png)
<img width="1366" height="611" alt="image" src="https://github.com/user-attachments/assets/60a5b329-79b7-4853-a8d1-918238153f4c" />

This screenshot shows the deployed contract on Stellar Expert Testnet, including the contract address, contract creation, and successful calls to `create_swap`, `mark_success`, and `mark_failed`.

## Project Idea

### Token Swap Interface

The original idea is a basic token swap interface using Stellar.

For this Level 2 version, the smart contract acts as a **swap tracker**:

1. User creates a swap request.
2. The contract stores the swap information.
3. The initial transaction status is `Pending`.
4. The user or frontend can update the swap status to `Success` or `Failed`.
5. The frontend can read the latest status from the contract.
6. Contract events are emitted when a swap is created, completed, or failed.

This design is useful for learning how frontend applications interact with deployed Soroban contracts.

---

## Smart Contract Features

The contract includes the following main functions:

| Function | Type | Description |
|---|---|---|
| `create_swap` | Write | Creates a new swap request |
| `mark_success` | Write | Updates a swap request to `Success` |
| `mark_failed` | Write | Updates a swap request to `Failed` |
| `get_swap` | Read-only | Reads the full swap order information |
| `get_status` | Read-only | Reads only the status of a swap order |

---

## Transaction Status Tracking

The project supports 3 transaction states:

| Status | Meaning |
|---|---|
| `Pending` | Swap request has been created |
| `Success` | Swap request has been completed successfully |
| `Failed` | Swap request failed |

Example flow:

```text
create_swap → Pending
mark_success → Success
mark_failed → Failed

## Future Scope

This Level 2 version focuses on smart contract deployment, contract calls, transaction tracking, and event-based state updates.

In future versions, the project can be expanded with the following features:

### 1. Real Stellar DEX Integration

The frontend can connect to Stellar DEX orderbook data to show real swap quotes between supported assets such as XLM and USDC.

Future improvements may include:

- live orderbook reading
- best price calculation
- expected receive estimation
- slippage warning
- price impact display

### 2. Real Swap Execution

The current contract tracks swap intent and transaction status only.

A future version could connect the frontend to real Stellar swap operations so users can execute actual swaps after reviewing the quote.

### 3. Multi-wallet Support

The project can be expanded with StellarWalletsKit to support multiple wallet options, including:

- Freighter
- xBull
- Lobstr
- WalletConnect-compatible wallets

### 4. Better Error Handling in Frontend

The frontend can display user-friendly error messages for common cases such as:

- wallet not found
- user rejected transaction
- insufficient balance
- invalid amount
- order not found
- transaction failed

### 5. Real-time Activity Feed

Contract events can be shown in a live activity feed so users can see updates such as:

- new swap request created
- swap marked as successful
- swap marked as failed

### 6. Better User Experience

The app can be improved with:

- loading states
- pending / success / failed badges
- transaction explorer links
- wallet balance display
- swap history page
## Deployed Contract Details

Network:

```text
Stellar Testnet
